//! Single client, binary pipes only. No path, CLI or shell operations.
use mfv_core::{handle, Session};
use std::io::{self, Read, Write};

const LAST_OPERATION: u32 = 35;
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Standard,
    Profile,
    Transport(usize),
}

fn serve(mut input: impl Read, output: impl Write, mode: Mode) -> io::Result<()> {
    let (magic, capacity) = match mode {
        Mode::Standard => (b"MFV1", 66),
        Mode::Profile => (b"MFV2", 66),
        Mode::Transport(kib) => (b"MFV3", kib),
    };
    let transport = matches!(mode, Mode::Transport(_));
    // Keep the frame header and a 4096-element complex vector (including
    // metadata) in one flush. Larger responses still bypass this buffer.
    let mut output = io::BufWriter::with_capacity(capacity * 1024, output);
    output.write_all(magic)?;
    output.flush()?;
    let mut session = Session::default();
    let mut header = [0; 8];
    let mut buf = Vec::new();
    let mut previous_write = 0u64;
    let mut waiting = transport.then(std::time::Instant::now);
    while input.read(&mut header[..1])? != 0 {
        let woke = transport.then(std::time::Instant::now);
        input.read_exact(&mut header[1..])?;
        let op = u32::from_le_bytes(header[..4].try_into().unwrap());
        let len = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
        let limit = if op == 17 { 128 } else { 32 };
        if op > LAST_OPERATION || len > limit * 1024 * 1024 || (op == 26 && len > 1024 * 1024) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        buf.resize(len, 0);
        input.read_exact(&mut buf)?;
        // Signed response length mirrors the WASM ABI. Negative means a script error.
        let start = (mode != Mode::Standard).then(std::time::Instant::now);
        let (sign, bytes) = match handle(&mut session, op, &buf) {
            Ok(data) => (1, data),
            Err(message) => (-1, message.into_bytes()),
        };
        // V2 is opt-in. Time only the dispatcher, never pipe writes.
        let writing = (mode != Mode::Standard).then(std::time::Instant::now);
        if let (Some(start), Some(end)) = (start, writing) {
            output.write_all(&(end.duration_since(start).as_nanos() as u64).to_le_bytes())?;
            // Diagnostic V3 only. Report write+flush on the NEXT reply so
            // instrumentation never requires a second flush. The wait includes
            // time on the client between requests, not just OS wake-up.
            if let (Some(wait), Some(read)) = (waiting, woke) {
                for ns in [
                    previous_write,
                    read.duration_since(wait).as_nanos() as u64,
                    start.duration_since(read).as_nanos() as u64,
                ] {
                    output.write_all(&ns.to_le_bytes())?;
                }
            }
        }
        let size = i32::try_from(bytes.len()).map_err(|_| io::ErrorKind::InvalidData)?;
        output.write_all(&(sign * size).to_le_bytes())?;
        output.write_all(&bytes)?;
        output.flush()?;
        if transport {
            waiting = Some(std::time::Instant::now());
            if let (Some(begin), Some(end)) = (writing, waiting) {
                previous_write = end.duration_since(begin).as_nanos() as u64;
            }
        }
    }
    Ok(())
}

// Stdout is line-buffered. An arbitrary LF inside an MFM1 payload can
// split one flush into multiple OS writes. Use the binary handle directly
// on supported native targets without taking ownership of stdout itself.
#[cfg(unix)]
fn binary_output() -> io::Result<std::fs::File> {
    use std::os::fd::AsFd;
    Ok(io::stdout().as_fd().try_clone_to_owned()?.into())
}
#[cfg(windows)]
fn binary_output() -> io::Result<std::fs::File> {
    use std::os::windows::io::AsHandle;
    Ok(io::stdout().as_handle().try_clone_to_owned()?.into())
}
#[cfg(not(any(unix, windows)))]
fn binary_output() -> io::Result<io::Stdout> {
    Ok(io::stdout())
}

fn main() -> io::Result<()> {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--line-v2")) {
        return serve(io::stdin().lock(), io::stdout().lock(), Mode::Profile);
    }
    serve(
        io::stdin().lock(),
        binary_output()?,
        match std::env::args_os()
            .nth(1)
            .as_deref()
            .and_then(|a| a.to_str())
        {
            Some("--profile-v2") => Mode::Profile,
            Some("--transport-8") => Mode::Transport(8),
            Some("--transport-66") => Mode::Transport(66),
            _ => Mode::Standard,
        },
    )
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
        serve(&input[..], &mut output, Mode::Standard).unwrap();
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
    fn checkpoint_errors_are_framed_in_all_protocols() {
        for (mode, magic, offset) in [
            (Mode::Standard, b"MFV1", 4),
            (Mode::Profile, b"MFV2", 12),
            (Mode::Transport(8), b"MFV3", 36),
            (Mode::Transport(66), b"MFV3", 36),
        ] {
            let mut out = vec![];
            serve(&[35, 0, 0, 0, 0, 0, 0, 0][..], &mut out, mode).unwrap();
            assert_eq!(&out[..4], magic);
            let n = i32::from_le_bytes(out[offset..offset + 4].try_into().unwrap());
            assert!(n < 0);
            assert_eq!(out.len(), offset + 4 + n.unsigned_abs() as usize);
        }
    }
    #[test]
    fn reject_invalid_frames() {
        for input in [
            &[0][..],
            &[0, 0, 0, 0, 5, 0, 0, 0, 1],
            &[0, 0, 0, 0, 1, 0, 0, 2],
            &[36, 0, 0, 0, 0, 0, 0, 0],
        ] {
            assert!(serve(input, io::sink(), Mode::Standard).is_err());
        }
    }
}
