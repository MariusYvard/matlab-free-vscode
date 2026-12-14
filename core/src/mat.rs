//! MAT Level 4 and Level 5. Unknown array classes remain visible but are never executed.
use crate::{
    matrix::{Matrix, MAX},
    script, Result, Workspace,
};
use flate2::read::ZlibDecoder;
use serde_json::{json, Value};
use std::io::Read;

const LIMIT: usize = 64 * 1024 * 1024;
#[derive(Clone, Copy)]
struct Reader<'a> {
    bytes: &'a [u8],
    be: bool,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (head, rest) = self.bytes.split_at_checked(n).ok_or("MAT tronqué")?;
        self.bytes = rest;
        Ok(head)
    }
    fn word(&mut self) -> Result<u32> {
        let b = self.take(4)?.try_into().unwrap();
        Ok(if self.be {
            u32::from_be_bytes(b)
        } else {
            u32::from_le_bytes(b)
        })
    }
    fn element(&mut self) -> Result<(u32, Reader<'a>)> {
        let tag = self.word()?;
        let (kind, n, padding) = if tag >> 16 != 0 {
            let (kind, n) = (tag & 65535, tag >> 16);
            if n > 4 {
                return Err("Petit élément MAT invalide".into());
            }
            (kind, n, 4 - n)
        } else {
            let n = self.word()?;
            (tag, n, if tag == 15 { 0 } else { (8 - n % 8) % 8 })
        };
        let bytes = self.take(n as usize)?;
        self.take(padding as usize)?;
        Ok((kind, Reader { bytes, be: self.be }))
    }
    fn numbers(self, kind: u32, n: usize) -> Result<Vec<f64>> {
        let d = self;
        let width = match kind {
            1 | 2 => 1,
            3 | 4 => 2,
            5..=7 => 4,
            9 | 12 | 13 => 8,
            _ => return Err("Stockage numérique MAT inconnu".into()),
        };
        if d.bytes.len() != n * width {
            return Err("Taille des données incohérente".into());
        }
        d.bytes
            .chunks_exact(width)
            .map(|s| {
                let mut buf = [0; 8];
                buf[..width].copy_from_slice(s);
                if self.be {
                    buf[..width].reverse()
                }
                let v = u64::from_le_bytes(buf);
                Ok(match kind {
                    1 => v as i8 as f64,
                    2 | 4 | 6 => v as f64,
                    3 => v as i16 as f64,
                    5 => v as i32 as f64,
                    7 => f32::from_bits(v as u32) as f64,
                    9 => f64::from_bits(v),
                    12 if (v as i64).unsigned_abs() <= 1 << 53 => v as i64 as f64,
                    13 if v <= 1 << 53 => v as f64,
                    _ => return Err("Entier non représentable exactement en double".into()),
                })
            })
            .collect()
    }
}

#[derive(Default)]
pub struct File {
    pub info: Vec<Value>,
    pub vars: Workspace,
    expanded: usize,
    values: usize,
}

impl File {
    fn matrix(&mut self, mut d: Reader) -> Result<()> {
        if self.info.len() >= 1024 {
            return Err("Plus de 1 024 variables MAT".into());
        }
        let (ft, mut flags) = d.element()?;
        if ft == 6 && flags.bytes.len() == 8 && flags.bytes[if flags.be { 3 } else { 0 }] == 17 {
            let (_, name) = d.element()?;
            if name.bytes.len() > 256 {
                return Err("Nom d’objet MAT invalide".into());
            }
            self.info.push(json!({"name":String::from_utf8_lossy(name.bytes),"shape":[],"class":"opaque","complex":false,"loaded":false}));
            return Ok(());
        }
        let (dt, mut dims) = d.element()?;
        let (nt, label) = d.element()?;
        if ft != 6
            || flags.bytes.len() != 8
            || dt != 5
            || !(8..=128).contains(&dims.bytes.len())
            || nt != 1
            || label.bytes.len() > 256
        {
            return Err("En-tête de matrice incorrect".into());
        }
        let name = String::from_utf8_lossy(label.bytes);
        let mut shape = Vec::new();
        while !dims.bytes.is_empty() {
            shape.push(dims.word()? as usize)
        }
        let bits = flags.word()?;
        let class = (bits & 255) as usize;
        let complex = bits & 0x800 != 0;
        let logical = bits & 0x200 != 0;
        let kind = if logical {
            "logical"
        } else {
            [
                "unknown", "cell", "struct", "object", "char", "sparse", "double", "single",
                "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64",
            ]
            .get(class)
            .copied()
            .unwrap_or("opaque")
        };
        let mut item =
            json!({"name":name,"shape":shape,"class":kind,"complex":complex,"loaded":false});
        let (rows, cols) = (shape[0], shape[1]);
        let n = rows.saturating_mul(cols);
        if (6..=15).contains(&class)
            && !complex
            && shape.len() == 2
            && (1..=MAX).contains(&n)
            && self.values + n <= 2 * MAX
            && self.vars.len() < 256
            && script::valid_name(&name)
        {
            let (format, raw) = d.element()?;
            let data = match raw.numbers(format, n) {
                Ok(data) => data,
                Err(e) if matches!(class, 14 | 15) => {
                    item["reason"] = json!(e);
                    self.info.push(item);
                    return Ok(());
                }
                Err(e) => return Err(e),
            };
            let m = Matrix { rows, cols, data };
            item["preview"] = json!(m.display());
            item["loaded"] = json!(true);
            if self.vars.insert(name.to_string(), m).is_some() {
                return Err(format!("Variable MAT ambiguë : {name}"));
            }
            self.values += n;
        }
        self.info.push(item);
        Ok(())
    }
    fn elements(&mut self, mut r: Reader, compressed: bool) -> Result<()> {
        while !r.bytes.is_empty() {
            let (kind, body) = r.element()?;
            match kind {
                14 => self.matrix(body)?,
                15 if !compressed => {
                    let mut raw = vec![];
                    let mut decoder = ZlibDecoder::new(body.bytes);
                    decoder
                        .by_ref()
                        .take((LIMIT - self.expanded + 1) as u64)
                        .read_to_end(&mut raw)
                        .map_err(|_| "Compression MAT invalide")?;
                    self.expanded += raw.len();
                    if self.expanded > LIMIT
                        || raw.is_empty()
                        || decoder.total_in() != body.bytes.len() as u64
                    {
                        return Err("Bloc compressé invalide ou trop grand".into());
                    }
                    self.elements(
                        Reader {
                            bytes: &raw,
                            be: r.be,
                        },
                        true,
                    )?
                }
                _ => return Err(format!("Élément MAT non pris en charge ({kind})")),
            }
        }
        Ok(())
    }
}

fn level4(bytes: &[u8]) -> Result<File> {
    let be = bytes.starts_with(&[0, 0, 3]) || bytes.starts_with(&[0, 0, 4]);
    let mut r = Reader { bytes, be };
    let mut f = File::default();
    if bytes.len() < 20 {
        return Err("En-tête MAT absent".into());
    }
    while !r.bytes.is_empty() {
        let mopt = r.word()?;
        let rows = r.word()? as usize;
        let cols = r.word()? as usize;
        let imag = r.word()?;
        let length = r.word()? as usize;
        let class = mopt % 10;
        if mopt / 100 != if be { 10 } else { 0 }
            || class > 2
            || imag > 1
            || !(1..=256).contains(&length)
            || f.info.len() >= 1024
        {
            return Err("En-tête MAT v4 inconnu ou invalide".into());
        }
        let (kind, width, label) = match (mopt / 10) % 10 {
            0 => (9, 8, "double"),
            1 => (7, 4, "single"),
            2 => (5, 4, "int32"),
            3 => (3, 2, "int16"),
            4 => (4, 2, "uint16"),
            5 => (2, 1, "uint8"),
            _ => return Err("Précision MAT v4 inconnue".into()),
        };
        let raw = r.take(length)?;
        let name = String::from_utf8_lossy(raw.strip_suffix(&[0]).ok_or("Nom MAT v4 invalide")?);
        let n = rows.saturating_mul(cols);
        let size = n.saturating_mul(width);
        let body = Reader {
            bytes: r.take(size)?,
            be,
        };
        if imag == 1 {
            r.take(size)?;
        }
        let label = match class {
            1 => "char",
            2 => "sparse",
            _ => label,
        };
        let shape = if class == 2 { vec![] } else { vec![rows, cols] };
        let mut item = json!({"name":name,"shape":shape,"class":label,"complex":imag==1||class==2&&cols==4,"loaded":false});
        if class == 0
            && imag == 0
            && (1..=MAX).contains(&n)
            && f.values + n <= 2 * MAX
            && f.vars.len() < 256
            && script::valid_name(&name)
        {
            let m = Matrix {
                rows,
                cols,
                data: body.numbers(kind, n)?,
            };
            item["preview"] = json!(m.display());
            item["loaded"] = json!(true);
            if f.vars.insert(name.to_string(), m).is_some() {
                return Err("Nom MAT v4 dupliqué".into());
            }
            f.values += n;
        }
        f.info.push(item);
    }
    Ok(f)
}

// MATLAB reverses the dimensions in HDF5 so the payload stays column-major.
// Read only root datasets with an explicit MATLAB_class, never infer from a filename.
fn level73(bytes: &[u8]) -> Result<File> {
    use hdf5_pure::{Datatype, File as Hdf};
    let root = Hdf::from_bytes(bytes.to_vec())
        .map_err(|e| e.to_string())?
        .root();
    let groups = root.groups().map_err(|e| e.to_string())?;
    let sets = root.iter_datasets().map_err(|e| e.to_string())?;
    if groups.len() + sets.len() > 1024 {
        return Err("Trop de variables".into());
    }
    let mut f = File::default();
    for name in groups.into_iter().filter(|n| !n.starts_with('#')) {
        f.info
            .push(json!({"name":name,"class":"group","shape":[],"complex":false,"loaded":false}));
    }
    for (name, ds) in sets {
        if name.starts_with('#') {
            continue;
        }
        let attrs = ds.attrs().map_err(|e| e.to_string())?;
        let kind = attrs
            .get("MATLAB_class")
            .and_then(|a| a.as_str())
            .unwrap_or("unknown");
        let mut shape = ds.shape().map_err(|e| e.to_string())?;
        shape.reverse();
        let dt = ds.datatype().map_err(|e| e.to_string())?;
        let complex = matches!(dt, Datatype::Compound { .. });
        let mut item =
            json!({"name":name,"class":kind,"shape":shape,"complex":complex,"loaded":false});
        if let [r, c] = shape[..] {
            let n = r.saturating_mul(c);
            if matches!(
                kind,
                "double"
                    | "single"
                    | "logical"
                    | "uint8"
                    | "int8"
                    | "int16"
                    | "uint16"
                    | "int32"
                    | "uint32"
            ) && !complex
                && !attrs.contains_key("MATLAB_empty")
                && dt.type_size() <= 8
                && script::valid_name(&name)
                && (1..=MAX as u64).contains(&n)
                && f.vars.len() < 256
                && f.values + n as usize <= 2 * MAX
            {
                let data = match ds.read_f64() {
                    Ok(v) => v,
                    Err(e) => {
                        item["reason"] = json!(format!("Lecture HDF5 non disponible : {e}"));
                        f.info.push(item);
                        continue;
                    }
                };
                if data.len() != n as usize {
                    return Err("Dimensions HDF5 incompatibles".into());
                }
                let m = Matrix {
                    rows: r as usize,
                    cols: c as usize,
                    data,
                };
                item["preview"] = json!(m.display());
                item["loaded"] = json!(true);
                f.vars.insert(name, m);
                f.values += n as usize;
            }
        }
        f.info.push(item);
    }
    Ok(f)
}

pub fn read(bytes: &[u8]) -> Result<File> {
    if bytes.starts_with(b"MATLAB 7.3")
        || bytes.starts_with(b"\x89HDF")
        || bytes.get(512..520) == Some(b"\x89HDF\r\n\x1a\n")
    {
        return level73(bytes).map_err(|e| format!("MAT v7.3 / HDF5 : {e}"));
    }
    let be = match bytes.get(126..128) {
        Some(b"IM") => false,
        Some(b"MI") => true,
        _ => return level4(bytes),
    };
    let mut f = File::default();
    f.elements(
        Reader {
            bytes: &bytes[128..],
            be,
        },
        false,
    )?;
    Ok(f)
}

fn emit(out: &mut Vec<u8>, kind: u32, data: &[u8]) {
    out.extend(kind.to_le_bytes());
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out.resize(out.len().next_multiple_of(8), 0);
}
pub fn write(vars: &Workspace) -> Vec<u8> {
    let mut out = b"MATLAB 5.0 MAT-file, written by mfv-core".to_vec();
    out.resize(116, b' ');
    out.resize(124, 0);
    out.extend(b"\0\x01IM");
    for (name, m) in vars {
        let mut body = vec![];
        emit(&mut body, 6, &6u64.to_le_bytes());
        emit(
            &mut body,
            5,
            &[(m.rows as u32).to_le_bytes(), (m.cols as u32).to_le_bytes()].concat(),
        );
        emit(&mut body, 1, name.as_bytes());
        emit(
            &mut body,
            9,
            &m.data
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>(),
        );
        emit(&mut out, 14, &body)
    }
    out
}
