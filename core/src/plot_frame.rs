//! MFP1 stores metadata separately from consecutive little-endian f64 columns.
use super::{Reply, Result};
use serde::ser::SerializeMap;
use serde_json::Value;

const AXES: [&str; 9] = ["x", "y", "z", "u", "v", "theta", "radius", "omega", "edges"];

// Dense script plots carry x, y and optionally z as contiguous doubles.
// The metadata contains their lengths, exactly as required on the MFP1 wire.
// Keeping them together also makes subplot replacement drop obsolete data.
pub(crate) struct Plot {
    pub meta: Value,
    pub coordinates: Vec<Vec<f64>>,
}

impl From<Value> for Plot {
    fn from(meta: Value) -> Self {
        Self {
            meta,
            coordinates: Vec::new(),
        }
    }
}

impl serde::Serialize for Plot {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        if self.coordinates.is_empty() {
            return self.meta.serialize(serializer);
        }
        // The CLI, script API and sequential runs still receive JSON arrays.
        let fields = self.meta.as_object().expect("plot metadata");
        let mut map = serializer.serialize_map(Some(fields.len()))?;
        for (key, value) in fields {
            match AXES[..self.coordinates.len()].iter().position(|k| k == key) {
                Some(i) => map.serialize_entry(key, &self.coordinates[i])?,
                None => map.serialize_entry(key, value)?,
            }
        }
        map.end()
    }
}

fn take(obj: &mut Value, names: &[&str], columns: &mut Vec<Vec<f64>>) {
    for name in names {
        if let Some(Value::Array(values)) = obj.get_mut(*name) {
            let count = values.len();
            columns.push(
                values
                    .iter()
                    .map(|v| v.as_f64().unwrap_or(f64::NAN))
                    .collect(),
            );
            obj[*name] = count.into();
        }
    }
}

fn encode<T: serde::Serialize>(
    report: T,
    columns: Vec<Vec<f64>>,
    mut out: Vec<u8>,
) -> Result<Vec<u8>> {
    out.clear();
    if columns.is_empty() {
        if out.capacity() == 0 {
            out.reserve(256);
        }
        serde_json::to_writer(&mut out, &report).map_err(|e| e.to_string())?;
        return Ok(out);
    }
    let count: usize = columns.iter().map(Vec::len).sum();
    // Reserve the payload only after the actual metadata length is known.
    out.reserve(512);
    out.extend_from_slice(b"MFP1\0\0\0\0");
    serde_json::to_writer(&mut out, &report).map_err(|e| e.to_string())?;
    let len = (out.len() - 8) as u32;
    out[4..8].copy_from_slice(&len.to_le_bytes());
    out.resize(out.len().next_multiple_of(8), 0);
    out.reserve_exact(8 * count);
    for column in columns {
        #[cfg(target_endian = "little")]
        out.extend_from_slice(bytemuck::cast_slice(&column));
        #[cfg(target_endian = "big")]
        {
            let start = out.len();
            out.resize(start + 8 * column.len(), 0);
            for (dst, v) in out[start..].as_chunks_mut::<8>().0.iter_mut().zip(column) {
                dst.copy_from_slice(&v.to_le_bytes());
            }
        }
    }
    Ok(out)
}

fn extract(plot: &mut Value, columns: &mut Vec<Vec<f64>>) {
    take(plot, &AXES, columns);
    if let Some(band) = plot.get_mut("intervals") {
        take(band, &["lower", "upper"], columns);
    }
}

pub(super) fn project(mut reply: Reply<'_>, out: Vec<u8>) -> Result<Vec<u8>> {
    let mut columns = Vec::new();
    if let Reply::Complete { plots, .. } = &mut reply {
        for plot in plots {
            if plot.coordinates.is_empty() {
                extract(&mut plot.meta, &mut columns);
            } else {
                columns.append(&mut plot.coordinates);
            }
        }
    }
    encode(reply, columns, out)
}

pub(super) fn figure(mut reply: Value) -> Result<Vec<u8>> {
    let mut columns = Vec::new();
    if let Some(plots) = reply.get_mut("plots").and_then(Value::as_array_mut) {
        for plot in plots {
            extract(plot, &mut columns);
        }
    }
    encode(reply, columns, Vec::new())
}

#[cfg(test)]
mod tests {
    use crate::{handle, Session};
    #[test]
    fn dense_and_legacy_columns_survive_subplot_replacement() {
        let mut session = Session::default();
        let src=b"subplot(1,2,1); plot3(1:10,1:10,1:10); subplot(1,2,1); scatter3([1 2],[3 4],[5 6]); title('six'); subplot(1,2,2); errorbar([7 8],[9 10],[1 1]);";
        let plain: serde_json::Value =
            serde_json::from_slice(&handle(&mut session, 23, src).unwrap()).unwrap();
        let mut expected = plain.clone();
        let mut columns = vec![];
        for plot in expected["plots"].as_array_mut().unwrap() {
            super::extract(plot, &mut columns);
        }
        assert_eq!(plain["plots"][0]["title"], "six");
        assert_eq!(columns.len(), 7);
        let frame = handle(&mut session, 32, src).unwrap();
        let n = u32::from_le_bytes(frame[4..8].try_into().unwrap()) as usize;
        // The Reply struct and a JSON map can order object fields differently.
        let meta: serde_json::Value = serde_json::from_slice(&frame[8..8 + n]).unwrap();
        assert_eq!(meta, expected);
        let numbers = &frame[(8 + n).next_multiple_of(8)..];
        let bytes: Vec<_> = columns
            .into_iter()
            .flatten()
            .flat_map(f64::to_le_bytes)
            .collect();
        assert_eq!(numbers, bytes);
    }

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
        for (i, &bytes) in data.as_chunks::<8>().0.iter().enumerate() {
            assert_eq!(f64::from_le_bytes(bytes), (i + 1) as f64);
        }
    }
}
