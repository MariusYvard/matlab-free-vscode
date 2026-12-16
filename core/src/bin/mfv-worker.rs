//! Single client, binary pipes only. No path, CLI or shell operations.
use mfv_core::{handle, Session};
use std::io::{self, Read, Write};

fn serve(mut input: impl Read, output: impl Write) -> io::Result<()> {
    // A single write for a small header + payload. Large payloads bypass the buffer.
    let mut output = io::BufWriter::with_capacity(16 * 1024, output);
    output.write_all(b"MFV1")?;
    output.flush()?;
    let mut session = Session::default();
    let mut header = [0; 8];
    let mut buf = Vec::new();
    while input.read(&mut header[..1])? != 0 {
        input.read_exact(&mut header[1..])?;
        let op = u32::from_le_bytes(header[..4].try_into().unwrap());
        let len = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
        let limit = if op == 17 { 128 } else { 32 };
        if op > 31 || len > limit * 1024 * 1024 || (op == 26 && len > 1024 * 1024) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        buf.resize(len, 0);
        input.read_exact(&mut buf)?;
        // Signed response length mirrors the WASM ABI. Negative means a script error.
        let (sign, bytes) = match handle(&mut session, op, &buf) {
            Ok(data) => (1, data),
            Err(message) => (-1, message.into_bytes()),
        };
        let size = i32::try_from(bytes.len()).map_err(|_| io::ErrorKind::InvalidData)?;
        output.write_all(&(sign * size).to_le_bytes())?;
        output.write_all(&bytes)?;
        output.flush()?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    serve(io::stdin().lock(), io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn errors_preserve_state_and_framing() {
        let mut input = Vec::new();
        for code in ["x=40;", "x=1; bad_name;", "disp(x+2)"] {
            input.extend(0u32.to_le_bytes());
            input.extend((code.len() as u32).to_le_bytes());
            input.extend(code.as_bytes());
        }
        let mut output = Vec::new();
        serve(&input[..], &mut output).unwrap();
        assert_eq!(&output[..4], b"MFV1");
        let mut rest = &output[4..];
        for i in 0..3 {
            let n = i32::from_le_bytes(rest[..4].try_into().unwrap());
            assert_eq!(n < 0, i == 1);
            let end = n.unsigned_abs() as usize + 4;
            if i == 2 {
                assert!(std::str::from_utf8(&rest[4..end]).unwrap().contains("42"));
            }
            rest = &rest[end..];
        }
        assert!(rest.is_empty());
    }
    #[test]
    fn reject_invalid_frames() {
        for input in [
            &[0][..],
            &[0, 0, 0, 0, 5, 0, 0, 0, 1],
            &[0, 0, 0, 0, 1, 0, 0, 2],
            &[32, 0, 0, 0, 0, 0, 0, 0],
        ] {
            assert!(serve(input, io::sink()).is_err());
        }
    }
}
