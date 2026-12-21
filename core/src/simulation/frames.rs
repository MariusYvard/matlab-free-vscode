//! One bounded, session-local cache for standalone binary simulations only.
//! Exact hits can borrow the last successful output for copying. An isolated
//! change in duration may reuse a compiled plan, never the numerical trajectory.
use super::{
    driver::{self, Prepared},
    Result, Value,
};
use crate::binary;

const MAX_REQUEST: usize = 64 * 1024;
const MAX_FRAME: usize = 256 * 1024;

#[derive(Default)]
pub(crate) struct FrameCache(Option<Box<Entry>>);

struct Entry {
    request: Vec<u8>,
    frame: Option<Vec<u8>>,
    plan: Option<Plan>,
}

struct Plan {
    system: Value,
    network: Prepared,
    prefix: usize,
    step: f64,
    input: f64,
}

impl Plan {
    fn duration(&self, previous: &[u8], request: &[u8]) -> Option<f64> {
        // Prefix ends after the comma following the fully validated system.
        // Reparse the complete numeric tail including its closing bracket.
        let tail = request.strip_prefix(&previous[..self.prefix])?;
        let mut triple = [0u8; 128];
        if tail.len() >= triple.len() {
            return None;
        }
        triple[0] = b'[';
        triple[1..1 + tail.len()].copy_from_slice(tail);
        let (duration, step, input): (f64, f64, f64) =
            serde_json::from_slice(&triple[..1 + tail.len()]).ok()?;
        (self.step.to_bits() == step.to_bits() && self.input.to_bits() == input.to_bits())
            .then_some(duration)
    }
}

impl FrameCache {
    pub fn run(&mut self, bytes: &[u8]) -> Result<Vec<u8>> {
        let small = bytes.len() <= MAX_REQUEST;
        if let Some(entry) = self.0.as_deref_mut().filter(|_| small) {
            let repeated = entry.request == bytes;
            if repeated {
                if let Some(frame) = &entry.frame {
                    return Ok(frame.clone());
                }
            }
            if let Some(plan) = &mut entry.plan {
                if let Some(duration) = plan.duration(&entry.request, bytes) {
                    let mut columns = Vec::new();
                    let report = plan.network.restart(
                        &plan.system,
                        duration,
                        plan.step,
                        plan.input,
                        &mut columns,
                    )?;
                    let frame = binary::traces(report, columns)?;
                    // A sweep pays no output copy. Re-establish the frame cache
                    // only if the new duration is requested a second time.
                    entry.frame = (repeated && frame.len() <= MAX_FRAME).then(|| frame.clone());
                    entry.request.truncate(plan.prefix);
                    entry.request.extend_from_slice(&bytes[plan.prefix..]);
                    return Ok(frame);
                }
            }
        }
        let (system, duration, step, input): (Value, f64, f64, f64) =
            serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let mut columns = Vec::new();
        let mut prepared = None;
        let report = driver::compile_and_run(
            &system,
            duration,
            step,
            input,
            Some(&mut columns),
            small.then_some(&mut prepared),
        )?;
        let frame = binary::traces(report, columns)?;
        if small {
            let plan = prepared.and_then(|network| {
                // Three trailing JSON numbers cannot contain commas.
                let prefix = bytes
                    .iter()
                    .enumerate()
                    .rev()
                    .filter(|(_, c)| **c == b',')
                    .nth(2)?
                    .0
                    + 1;
                Some(Plan {
                    system,
                    network,
                    prefix,
                    step,
                    input,
                })
            });
            self.0 = Some(Box::new(Entry {
                request: bytes.to_vec(),
                frame: (frame.len() <= MAX_FRAME).then(|| frame.clone()),
                plan,
            }));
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

    #[test]
    fn sweeps_restart_initial_state_validate_grid_and_invalidate_parameters() {
        let mut cache = FrameCache::default();
        let doc = crate::diagram(include_bytes!("../../../examples/feedback.mdl")).unwrap();
        let mut sys = doc["systems"][0].clone();
        let encode = |s: &Value, duration: f64, h: f64, input: f64| {
            serde_json::to_vec(&(s, duration, h, input)).unwrap()
        };
        let run = |cache: &mut FrameCache, bytes: Vec<u8>| {
            let expected = FrameCache::default().run(&bytes).unwrap();
            assert_eq!(cache.run(&bytes).unwrap(), expected);
        };
        for t in [0.41, 0.5, 0.523, 4.07, 0.31, 0.777] {
            run(&mut cache, encode(&sys, t, 0.01, 1.));
        }
        let entry = cache.0.as_ref().unwrap();
        assert!(entry.plan.is_some() && entry.frame.is_none());
        let mut broken = entry.request.clone();
        broken.push(b',');
        assert!(cache.run(&broken).is_err());
        assert!(cache.run(&encode(&sys, 210., 0.01, 1.)).is_err());
        run(&mut cache, encode(&sys, 0.777, 0.01, 1.));
        assert!(cache.0.as_ref().unwrap().frame.is_some());
        run(&mut cache, encode(&sys, 1.2, 0.02, 1.));
        run(&mut cache, encode(&sys, 1.2, 0.02, -0.));
        assert_eq!(
            cache
                .0
                .as_ref()
                .unwrap()
                .plan
                .as_ref()
                .unwrap()
                .input
                .to_bits(),
            (-0f64).to_bits()
        );
        sys["blocks"][2]["params"]["Gain"] = Value::from("3");
        run(&mut cache, encode(&sys, 1.2, 0.02, -0.));
        sys["solver"] = Value::from("stiff");
        run(&mut cache, encode(&sys, 1.2, 0.02, 1.));
        assert!(cache.0.as_ref().unwrap().plan.is_none());
    }
}
