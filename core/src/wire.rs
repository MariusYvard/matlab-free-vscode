//! A single client's response storage. The next command invalidates the
//! previous response. Keep independent slots so reading a matrix between
//! commands does not repeatedly shrink and zero its coefficient planes.
use crate::{dispatch, value::Data, Reply, Result, Session, Workspace};

pub(crate) const MAX_REUSE: usize = 1024 * 1024;

#[derive(Default)]
pub struct Responses {
    buffers: [Vec<u8>; 3],
    current: usize,
    summary: Summary,
}

// Silent numeric commands expose only these fields. Keep an exact,
// bounded description rather than a hash of the source or matrix data.
// The engine still executes every command, including all side effects.
#[derive(Default)]
struct Field {
    name: String,
    axes: Vec<usize>,
    class: String,
    bytes: usize,
}
#[derive(Default)]
struct Summary {
    fields: Vec<Field>,
    valid: bool,
    repeated: bool,
}

impl Summary {
    fn update(&mut self, vars: &Workspace) -> Option<bool> {
        if vars.len() > 128 {
            return None;
        }
        let mut same = vars.len() == self.fields.len();
        self.fields.resize_with(vars.len(), Field::default);
        for ((name, value), field) in vars.iter().zip(&mut self.fields) {
            let pair;
            let axes: &[usize] = match value {
                Data::Num(m) => {
                    pair = [m.rows, m.cols];
                    &pair
                }
                Data::Tensor(dims, _) if dims.len() <= 32 => dims,
                _ => return None,
            };
            if name.len() > 63 {
                return None;
            }
            let class = value.kind();
            let bytes = value.bytes();
            if field.name != *name
                || field.axes != axes
                || field.class != class
                || field.bytes != bytes
            {
                same = false;
                name.clone_into(&mut field.name);
                axes.clone_into(&mut field.axes);
                class.clone_into(&mut field.class);
                field.bytes = bytes;
            }
        }
        Some(same)
    }

    fn script(
        &mut self,
        session: &mut Session,
        op: u32,
        input: &[u8],
        mut out: Vec<u8>,
    ) -> Result<Vec<u8>> {
        // The script slot itself owns the last encoding. Invalidate before
        // executing, even for an error or an unsupported field after a hit.
        let valid = std::mem::take(&mut self.valid);
        let src = std::str::from_utf8(input).map_err(|e| e.to_string())?;
        let reply = session.execute(src, &std::collections::BTreeMap::new(), op != 0)?;
        let mut remember = false;
        if let Reply::Complete { text, plots, vars } = &reply {
            if text.is_empty() && plots.is_empty() {
                let hit = self.update(vars.0);
                if valid && hit == Some(true) {
                    self.valid = true;
                    self.repeated = true;
                    return Ok(out);
                }
                remember = hit.is_some();
            }
        }
        if op == 32 && !remember {
            return crate::plot_frame::project(reply, out);
        }
        out.clear();
        if out.capacity() == 0 {
            out.reserve(256);
        }
        serde_json::to_writer(&mut out, &reply).map_err(|e| e.to_string())?;
        self.valid = remember && out.len() <= 8192 && out.capacity() <= MAX_REUSE;
        Ok(out)
    }
}

impl Responses {
    /// Signed length, identical to the native and WebAssembly protocols.
    pub fn process(&mut self, session: &mut Session, op: u32, input: &[u8]) -> i32 {
        self.summary.repeated = false;
        // A matrix read has its own output slot. It can interrupt an MFV4
        // delta chain without destroying the complete serialized summary.
        let consecutive = self.current == 0;
        if !matches!(op, 0 | 23 | 30 | 32) {
            self.summary.valid = false;
        }
        let prior = &mut self.buffers[self.current];
        if self.current == 2 || prior.capacity() > MAX_REUSE {
            *prior = Vec::new();
        }
        self.current = match op {
            0 | 23 | 32 | 33 => 0,
            30 => 1,
            _ => 2,
        };
        let slot = &mut self.buffers[self.current];
        let out = std::mem::take(slot);
        let response = match op {
            0 | 23 | 32 => self.summary.script(session, op, input, out),
            _ => dispatch(session, op, input, out),
        };
        // Only consecutive silent commands can omit a frame on the wire.
        self.summary.repeated &= consecutive;
        let (success, result) = match response {
            Ok(data) => (true, data),
            Err(error) => (false, error.into_bytes()),
        };
        *slot = result;
        match i32::try_from(slot.len()) {
            Ok(len) if success => len,
            Ok(len) => -len,
            Err(_) => {
                *slot = b"Response too large".to_vec();
                -(slot.len() as i32)
            }
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.buffers[self.current]
    }

    /// Only MFV4 may omit an exactly repeated, consecutive silent report.
    pub fn repeated_summary(&self) -> bool {
        self.summary.repeated
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle;

    #[test]
    fn summary_deltas_are_consecutive_and_never_replay_the_computation() {
        let mut session = Session::default();
        let mut w = Responses::default();
        for (op, text, repeated) in [
            (0, "x=1;", false),
            (23, "x=x+1;", true),
            (32, "x=x+1;", true),
            (0, "assert(x==3);disp(x);", false),
            (0, "x=x+1;", false),
            (0, "x=0;assert(0);", false),
            (0, "x=x+1;", false),
            (30, "x", false),
            (32, "x=x+1;", false),
            (0, "assert(x==6);", true),
            (0, "x=ones(2);", false),
        ] {
            let n = w.process(&mut session, op, text.as_bytes());
            assert_eq!(n > 0, !text.contains("assert(0)"), "{text}");
            assert_eq!(w.repeated_summary(), repeated, "{text}");
        }
    }

    #[test]
    fn summaries_match_fresh_encoding_across_changes_and_unsupported_fields() {
        let mut reference = Session::default();
        let mut sampled = Session::default();
        let mut output = Responses::default();
        for (op, source) in [
            (0, "x=1; y=2;"),
            (23, "x=x+1;"),
            (32, "x=x+1;"),
            (0, "assert(x==3);"),
            (30, "x"),
            (0, "x=single([1 2]); y='text';"),
            (0, "y=3;"),
            (23, "x=single([1;2]);"),
            (32, "x=single([1;2i]);"),
            (0, "x=reshape(1:8,2,2,2);"),
            (23, "x=reshape(1:8,2,1,4);"),
            (0, "x=0;assert(0);"),
            (32, "plot(1:4);"),
            (23, "disp(x);"),
            (23, "clear y; a=4;"),
            (0, "clear;"),
        ] {
            let expected = handle(&mut reference, op, source.as_bytes());
            let n = output.process(&mut sampled, op, source.as_bytes());
            assert_eq!(n >= 0, expected.is_ok(), "{source}");
            let bytes = expected.unwrap_or_else(String::into_bytes);
            assert_eq!(bytes, output.bytes(), "{source}");
        }
    }

    #[test]
    fn interleaved_frames_keep_values_names_and_rollback() {
        let mut a = Session::default();
        let mut b = Session::default();
        let mut frames = Responses::default();
        for (op, text) in [
            (0, "LongName=[1+2i 2; 3 4]; x=[5 6; 7 8];"),
            (30, "LongName"),
            (30, "x"),
            (30, "missing"),
            (23, "x=[4 3;2 1];"),
            (30, "x"),
            (0, "x=123; unknown_value;"),
            (30, "x"),
            (32, "x=reshape(1:24,2,3,4);"),
            (32, "plot(1:5);"),
            (32, "disp(42)"),
            (0, "clear;"),
        ] {
            let reference = handle(&mut a, op, text.as_bytes());
            let n = frames.process(&mut b, op, text.as_bytes());
            let expected = match reference {
                Ok(v) => {
                    assert!(n > 0);
                    v
                }
                Err(e) => {
                    assert!(n < 0);
                    e.into_bytes()
                }
            };
            assert_eq!(frames.bytes(), expected);
            assert_eq!(n.unsigned_abs() as usize, expected.len());
            if op == 30 && text == "x" {
                assert_eq!(&expected[..4], b"MFM1");
                assert_eq!(expected[16], b'x');
                assert!(expected[17..80].iter().all(|&x| x == 0));
            }
        }
    }

    #[test]
    fn matrix_reads_keep_the_encoding_but_interrupt_the_delta_chain() {
        let mut s = Session::default();
        let mut w = Responses::default();
        assert!(w.process(&mut s, 0, b"x=[1 2];") > 0);
        let full = w.bytes().to_vec();
        for name in ["x", "missing", "x"] {
            let len = w.process(&mut s, 30, name.as_bytes());
            assert_eq!(len > 0, name == "x");
            assert!(w.summary.valid);
            assert!(!w.repeated_summary());
        }
        assert!(w.process(&mut s, 23, b"x=x+1;") > 0);
        assert_eq!(w.bytes(), full);
        assert!(!w.repeated_summary());
        assert!(w.process(&mut s, 23, b"x=x+1;") > 0);
        assert!(w.repeated_summary());
        assert!(w.process(&mut s, 30, b"x") > 0);
        assert_eq!(
            f64::from_le_bytes(w.bytes()[80..88].try_into().unwrap()),
            3.
        );
        assert!(w.process(&mut s, 0, b"x=1:4;") > 0);
        assert_ne!(w.bytes(), full);
        assert!(!w.repeated_summary());
    }

    #[test]
    fn output_slots_reuse_and_retire_large_buffers() {
        let mut s = Session::default();
        let mut w = Responses::default();
        assert!(w.process(&mut s, 0, b"z=1:4096;") > 0);
        let report = w.bytes().as_ptr();
        assert_eq!(w.process(&mut s, 30, b"z"), 80 + 8 * 4096);
        let matrix = w.bytes().as_ptr();
        assert!(w.process(&mut s, 0, b"z=2:4097;") > 0);
        assert_eq!(w.bytes().as_ptr(), report);
        assert_eq!(w.process(&mut s, 30, b"z"), 80 + 8 * 4096);
        assert_eq!(w.bytes().as_ptr(), matrix);
        assert_eq!(
            f64::from_le_bytes(w.bytes()[80..88].try_into().unwrap()),
            2.
        );
        w.buffers[1].reserve(MAX_REUSE + 1);
        assert!(w.process(&mut s, 0, b"clear;") > 0);
        assert_eq!(w.buffers[1].capacity(), 0);
    }
}
