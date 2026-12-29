//! Little-endian, aligned wire formats. No pointers into the workspace escape.
use crate::{
    matrix::{Matrix, MAX, Z},
    value::{self, Data},
    Result, Session,
};
use serde_json::Value;

/// MFT1 carries time plus one column per observed or derived quantity.
pub(crate) const MAX_TRACES: usize = 64;

pub fn traces(mut report: Value, mut columns: Vec<Vec<f64>>) -> Result<Vec<u8>> {
    // Physical solvers and projects with workspace exports still need the
    // structured result locally. Only the metadata crosses the wire as JSON.
    if columns.is_empty() {
        let data = if report["result"].is_object() {
            &mut report["result"]
        } else {
            &mut report
        };
        let unpack = |v: Value| serde_json::from_value::<Vec<f64>>(v).map_err(|e| e.to_string());
        columns.push(unpack(data["time"].take())?);
        for trace in data["traces"].as_array_mut().ok_or("Traces absentes")? {
            columns.push(unpack(trace["values"].take())?);
        }
    }
    let n = columns[0].len();
    if !(1..=20001).contains(&n)
        || !(2..=MAX_TRACES + 1).contains(&columns.len())
        || columns.iter().any(|c| c.len() != n)
    {
        return Err("Dimensions des traces incohérentes".into());
    }
    let mut out = vec![0; 16];
    serde_json::to_writer(&mut out, &report).map_err(|e| e.to_string())?;
    let len = (out.len() - 16) as u32;
    out[..4].copy_from_slice(b"MFT1");
    out[4..8].copy_from_slice(&len.to_le_bytes());
    out[8..12].copy_from_slice(&(n as u32).to_le_bytes());
    out[12..16].copy_from_slice(&(columns.len() as u32).to_le_bytes());
    out.reserve(7 + n * columns.len() * 8);
    out.resize(out.len().next_multiple_of(8), 0);
    for column in columns {
        for x in column {
            out.extend_from_slice(&x.to_le_bytes());
        }
    }
    Ok(out)
}

fn identifier(name: &str) -> Result<()> {
    if name.len() > 63
        || !name.starts_with(|c: char| c.is_ascii_alphabetic())
        || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
    {
        return Err("Nom de matrice incorrect".into());
    }
    Ok(())
}

pub fn put(session: &mut Session, bytes: &[u8]) -> Result<Vec<u8>> {
    const ERR: &str = "Trame de matrice incorrecte";
    let insert = bytes.starts_with(b"MFI1");
    if bytes.len() < 80 || (!insert && &bytes[..4] != b"MFM1") {
        return Err(ERR.into());
    }
    let word = |i| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
    let (rows, cols, planes) = (word(4), word(8), word(12));
    let n = rows.checked_mul(cols).ok_or(ERR)?;
    if !(1..=MAX).contains(&n) || !(1..=2).contains(&planes) || bytes.len() != 80 + n * 8 * planes {
        return Err(ERR.into());
    }
    let name = std::str::from_utf8(&bytes[16..80])
        .map_err(|_| ERR)?
        .trim_end_matches('\0');
    identifier(name)?;
    if insert && session.vars.contains_key(name) {
        return Err("MFV_NAME_EXISTS".into());
    }
    // MFM1 carries doubles only. A stale editor must not overwrite a newer
    // single array, even if its rounded coefficients still match the preview.
    if matches!(session.vars.get(name), Some(Data::Num(m) | Data::Tensor(_,m)) if m.single) {
        return Err("Édition double impossible sur une variable single".into());
    }
    let read = |k| {
        let p = 80 + k * 8;
        f64::from_le_bytes(bytes[p..p + 8].try_into().unwrap())
    };
    let m = Matrix::new(rows, cols, |r, c| {
        let i = r + rows * c;
        Z::new(read(i), if planes == 2 { read(i + n) } else { 0. })
    })?;
    let mut next = session.vars.clone();
    next.insert(name.to_string(), Data::Num(m));
    value::check(&next)?;
    if insert {
        let reply = serde_json::to_vec(&serde_json::json!({"vars":crate::variables(&next)}))
            .map_err(|e| e.to_string())?;
        session.vars = next;
        return Ok(reply);
    }
    session.vars = next;
    Ok(b"true".to_vec())
}

#[cfg(test)]
fn get(session: &Session, name: &str) -> Result<Vec<u8>> {
    get_into(session, name, Vec::new())
}
pub fn get_into(session: &Session, name: &str, mut out: Vec<u8>) -> Result<Vec<u8>> {
    identifier(name)?;
    let Some(Data::Num(m)) = session.vars.get(name) else {
        return Err("Matrice dense double attendue".into());
    };
    if m.single {
        return Err("Matrice single non éditable en double".into());
    }
    if m.logical || m.data.is_empty() {
        return Err("Matrice double non vide attendue".into());
    }
    let planes = if m.complex() { 2u32 } else { 1 };
    // Preserve the allocated planes when their size is unchanged. Every
    // output byte is overwritten, including padding after shorter names.
    let values = m.data.as_slice();
    out.resize(80 + values.len() * 8 * planes as usize, 0);
    out[..4].copy_from_slice(b"MFM1");
    out[4..8].copy_from_slice(&(m.rows as u32).to_le_bytes());
    out[8..12].copy_from_slice(&(m.cols as u32).to_le_bytes());
    out[12..16].copy_from_slice(&planes.to_le_bytes());
    out[16..80].fill(0);
    out[16..16 + name.len()].copy_from_slice(name.as_bytes());
    let (real, imag) = out[80..].split_at_mut(values.len() * 8);
    for (dst, z) in real.as_chunks_mut::<8>().0.iter_mut().zip(values) {
        dst.copy_from_slice(&z.re.to_le_bytes());
    }
    if planes == 2 {
        for (dst, z) in imag.as_chunks_mut::<8>().0.iter_mut().zip(values) {
            dst.copy_from_slice(&z.im.to_le_bytes());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_bad_frames_without_committing() {
        let mut s = Session::default();
        s.run("A=[1+2i 3;4 5];").unwrap();
        let original = get(&s, "A").unwrap();
        for offset in [0, 4, 8, 12, 16, 19] {
            let mut bad = original.clone();
            bad[offset] = 255;
            assert!(put(&mut s, &bad).is_err());
        }
        assert!(put(&mut s, &original[..original.len() - 1]).is_err());
        assert_eq!(get(&s, "A").unwrap(), original);
        let mut other = Session::default();
        put(&mut other, &original).unwrap();
        assert_eq!(other.save().unwrap(), s.save().unwrap());
    }
    #[test]
    fn double_editor_rejects_stale_frames_after_precision_change() {
        let mut s = Session::default();
        s.run("A=[1 2];").unwrap();
        let old = get(&s, "A").unwrap();
        s.run("A=single(A);").unwrap();
        assert!(get(&s, "A").unwrap_err().contains("single"));
        assert!(put(&mut s, &old).unwrap_err().contains("single"));
        assert!(matches!(&s.vars["A"],Data::Num(m) if m.single && m.data[1].re==2.));
        s.run("A=double(A);").unwrap();
        assert_eq!(get(&s, "A").unwrap(), old);
    }
    #[test]
    fn trace_limit_includes_a_separate_time_column() {
        assert!(traces(Value::Null, vec![vec![0.]; MAX_TRACES + 1]).is_ok());
        assert!(traces(Value::Null, vec![vec![0.]; MAX_TRACES + 2]).is_err());
    }
    #[test]
    fn rejects_misaligned_trace_lengths() {
        assert!(traces(Value::Null, vec![vec![0.], vec![0., 1.]]).is_err());
    }
}
