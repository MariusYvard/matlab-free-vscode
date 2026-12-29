//! A single client's response storage. The next command invalidates the
//! previous response. Keep independent slots so reading a matrix between
//! commands does not repeatedly shrink and zero its coefficient planes.
use crate::{dispatch, Session};

pub(crate) const MAX_REUSE: usize = 1024 * 1024;

#[derive(Default)]
pub struct Responses {
    buffers: [Vec<u8>; 3],
    current: usize,
}

impl Responses {
    /// Signed length, identical to the native and WebAssembly protocols.
    pub fn process(&mut self, session: &mut Session, op: u32, input: &[u8]) -> i32 {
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
        let (success, result) = match dispatch(session, op, input, std::mem::take(slot)) {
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle;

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
