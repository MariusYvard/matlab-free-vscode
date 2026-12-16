//! MFP1 stores metadata separately from consecutive little-endian f64 columns.
use super::{Reply, Result};
use serde_json::Value;

const AXES: [&str; 9] = ["x", "y", "z", "u", "v", "theta", "radius", "omega", "edges"];

fn take(obj: &mut Value, names: &[&str], columns: &mut Vec<Vec<Value>>) {
    for name in names {
        if let Some(Value::Array(values)) = obj.get_mut(*name) {
            let count = values.len();
            columns.push(std::mem::take(values));
            obj[*name] = count.into();
        }
    }
}

fn encode<T: serde::Serialize>(report: T, columns: Vec<Vec<Value>>) -> Result<Vec<u8>> {
    if columns.is_empty() {
        return serde_json::to_vec(&report).map_err(|e| e.to_string());
    }
    let count: usize = columns.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(8 * count + 512);
    out.extend_from_slice(b"MFP1\0\0\0\0");
    serde_json::to_writer(&mut out, &report).map_err(|e| e.to_string())?;
    let len = (out.len() - 8) as u32;
    out[4..8].copy_from_slice(&len.to_le_bytes());
    out.resize(out.len().next_multiple_of(8), 0);
    out.reserve(8 * count);
    for column in columns {
        for v in column {
            out.extend_from_slice(&v.as_f64().unwrap_or(f64::NAN).to_le_bytes());
        }
    }
    Ok(out)
}

fn extract(plots: &mut [Value]) -> Vec<Vec<Value>> {
    let mut columns = Vec::new();
    for plot in plots {
        take(plot, &AXES, &mut columns);
        if let Some(band) = plot.get_mut("intervals") {
            take(band, &["lower", "upper"], &mut columns);
        }
    }
    columns
}

pub(super) fn project(mut reply: Reply<'_>) -> Result<Vec<u8>> {
    let columns = match &mut reply {
        Reply::Complete { plots, .. } => extract(plots),
        Reply::Missing { .. } => Vec::new(),
    };
    encode(reply, columns)
}

pub(super) fn figure(mut reply: Value) -> Result<Vec<u8>> {
    let columns = reply
        .get_mut("plots")
        .and_then(Value::as_array_mut)
        .map_or_else(Vec::new, |plots| extract(plots));
    encode(reply, columns)
}

#[cfg(test)]
mod tests {
    use crate::{handle, Session};
    #[test]
    fn columns_keep_order_and_leave_plain_replies_alone() {
        let mut session = Session::default();
        for code in ["x=3;", "fooMissing(1)"] {
            let plain = handle(&mut session, 23, code.as_bytes()).unwrap();
            assert_eq!(handle(&mut session, 32, code.as_bytes()).unwrap(), plain);
        }
        let bytes = handle(
            &mut session,
            32,
            b"plot([1 2],[3 4]); plot3([5 6],[7 8],[9 10]);",
        )
        .unwrap();
        assert_eq!(&bytes[..4], b"MFP1");
        let n = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        let meta: serde_json::Value = serde_json::from_slice(&bytes[8..8 + n]).unwrap();
        assert_eq!(meta["plots"][1]["z"], 2);
        let data = &bytes[(8 + n).next_multiple_of(8)..];
        assert_eq!(data.len(), 80);
        for (i, d) in data.chunks_exact(8).enumerate() {
            assert_eq!(f64::from_le_bytes(d.try_into().unwrap()), (i + 1) as f64);
        }
    }
}
