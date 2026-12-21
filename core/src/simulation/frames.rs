//! Only the standalone binary simulator is independent of the workspace.
//! Cache at most one exact serialized request and its completed trace.
//! Changes in topology, bindings, input, time grid or solver all miss.
use super::{simulate_into, Result, Value};
use crate::binary;

#[derive(Default)]
pub(crate) struct FrameCache(Option<(Vec<u8>, Vec<u8>)>);

impl FrameCache {
    pub fn run(&mut self, bytes: &[u8]) -> Result<Vec<u8>> {
        if let Some((key, result)) = &self.0 {
            if key.as_slice() == bytes {
                return Ok(result.clone());
            }
        }
        let (system, duration, step, input): (Value, f64, f64, f64) =
            serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let mut columns = Vec::new();
        let report = simulate_into(&system, duration, step, input, Some(&mut columns))?;
        let frame = binary::traces(report, columns)?;
        if bytes.len() <= 64 * 1024 && frame.len() <= 256 * 1024 {
            self.0 = Some((bytes.to_vec(), frame.clone()));
        }
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_requests_preserve_output_ownership_and_reject_bad_grids() {
        let mut cache = FrameCache::default();
        let doc = crate::diagram(include_bytes!("../../../examples/feedback.mdl")).unwrap();
        let request = |step: f64| serde_json::to_vec(&(&doc["systems"][0], 2., step, 1.)).unwrap();
        let mut first = cache.run(&request(0.01)).unwrap();
        let second = cache.run(&request(0.01)).unwrap();
        assert_eq!(first, second);
        first.fill(0);
        assert_eq!(second, cache.run(&request(0.01)).unwrap());
        assert!(cache.run(&request(0.)).is_err());
        assert_ne!(second, cache.run(&request(0.02)).unwrap());
        assert_eq!(second, cache.run(&request(0.01)).unwrap());
    }
}
