//! Single client, binary pipes only. No path, CLI or shell operations.
use mfv_core::{Responses, Session};
#[cfg(any(unix, test))]
use std::io::IoSlice;
use std::io::{self, Read, Write};

const LAST_OPERATION: u32 = 35;
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Standard,
    Delta,
    Profile,
    Transport(usize),
}

// A response larger than the normal native buffer used to force two
// writes, waking the client for a standalone header. On Unix, send both
// slices together and handle partial writes without copying the payload.
#[cfg(any(unix, test))]
fn send_parts(out: &mut impl Write, header: &[u8], data: &[u8]) -> io::Result<()> {
    let mut parts = &mut [IoSlice::new(header), IoSlice::new(data)][..];
    while !parts.is_empty() {
        match out.write_vectored(parts) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(n) => IoSlice::advance_slices(&mut parts, n),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    out.flush()
}

fn serve(mut input: impl Read, output: impl Write, mode: Mode) -> io::Result<()> {
    let normal = if cfg!(unix) { 8 } else { 66 };
    let (magic, capacity) = match mode {
        Mode::Standard => (b"MFV1", normal),
        Mode::Delta => (b"MFV4", normal),
        Mode::Profile => (b"MFV2", normal),
        Mode::Transport(kib) => (b"MFV3", kib),
    };
    let transport = matches!(mode, Mode::Transport(_));
    // Unix can send the header and borrowed payload together with writev.
    // Keep only small replies in the 8 KiB buffer. On Windows retain enough
    // space for a 4096-element complex frame, avoiding two separate writes.
    let mut output = io::BufWriter::with_capacity(capacity * 1024, output);
    output.write_all(magic)?;
    output.flush()?;
    let mut session = Session::default();
    let mut responses = Responses::default();
    let mut header = [0; 8];
    let mut buf = Vec::new();
    let mut previous = None;
    let timed = mode == Mode::Profile || transport;
    let mut previous_write = 0u64;
    let mut waiting = transport.then(std::time::Instant::now);
    while input.read(&mut header[..1])? != 0 {
        let woke = transport.then(std::time::Instant::now);
        input.read_exact(&mut header[1..])?;
        let raw = u32::from_le_bytes(header[..4].try_into().unwrap());
        let repeat = mode == Mode::Delta && raw & (1 << 31) != 0;
        let op = if repeat { raw & !(1 << 31) } else { raw };
        let len = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
        let limit = if op == 17 { 128 } else { 32 };
        if op > LAST_OPERATION || len > limit * 1024 * 1024 || (op == 26 && len > 1024 * 1024) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        // A source reference consumes no body and still invokes process().
        // Only the immediately preceding short script of the same kind
        // can be referenced. A new process starts with no reference.
        if repeat {
            if len != 0 || previous != Some(op) {
                return Err(io::ErrorKind::InvalidData.into());
            }
        } else {
            buf.resize(len, 0);
            input.read_exact(&mut buf)?;
            previous = (matches!(op, 0 | 23 | 32) && len <= 16384).then_some(op);
        }
        // Signed response length mirrors the WASM ABI. Negative means a script error.
        let start = timed.then(std::time::Instant::now);
        let size = responses.process(&mut session, op, &buf);
        let (size, bytes) = if mode == Mode::Delta && responses.repeated_summary() {
            (0i32, &[][..])
        } else {
            (size, responses.bytes())
        };
        // V2 is opt-in. Time only the dispatcher, never pipe writes.
        let writing = timed.then(std::time::Instant::now);
        let mut header_bytes = [0; 36];
        let mut head = &mut header_bytes[..];
        if let (Some(start), Some(end)) = (start, writing) {
            head.write_all(&(end.duration_since(start).as_nanos() as u64).to_le_bytes())?;
            // Diagnostic V3 only. Report write+flush on the NEXT reply so
            // instrumentation never requires a second flush. The wait includes
            // time on the client between requests, not just OS wake-up.
            if let (Some(wait), Some(read)) = (waiting, woke) {
                for ns in [
                    previous_write,
                    read.duration_since(wait).as_nanos() as u64,
                    start.duration_since(read).as_nanos() as u64,
                ] {
                    head.write_all(&ns.to_le_bytes())?;
                }
            }
        }
        head.write_all(&size.to_le_bytes())?;
        let used = 36 - head.len();
        let header_bytes = &header_bytes[..used];
        #[cfg(unix)]
        let grouped = (!transport || capacity == 66) && bytes.len() + used > output.capacity();
        #[cfg(not(unix))]
        let grouped = false;
        if grouped {
            #[cfg(unix)]
            send_parts(output.get_mut(), header_bytes, bytes)?;
        } else {
            output.write_all(header_bytes)?;
            output.write_all(bytes)?;
            output.flush()?;
        }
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
            Some("--delta-v4") => Mode::Delta,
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
    fn large_response_handles_interrupted_and_short_writes() {
        #[derive(Default)]
        struct Short(Vec<u8>, bool);
        impl Write for Short {
            fn write(&mut self, data: &[u8]) -> io::Result<usize> {
                if !self.1 {
                    self.1 = true;
                    return Err(io::ErrorKind::Interrupted.into());
                }
                let n = data.len().min(3);
                self.0.extend_from_slice(&data[..n]);
                Ok(n)
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut out = Short::default();
        send_parts(&mut out, b"head", b"body with newline\n").unwrap();
        assert_eq!(out.0, b"headbody with newline\n");
    }
    #[test]
    fn large_matrix_followed_by_scalar_preserves_frame_boundaries() {
        let mut input = Vec::new();
        for (op, code) in [(0u32, "x=ones(1,4096);"), (30, "x"), (0, "disp(x(1))")] {
            input.extend(op.to_le_bytes());
            input.extend((code.len() as u32).to_le_bytes());
            input.extend(code.as_bytes());
        }
        let mut output = Vec::new();
        serve(&input[..], &mut output, Mode::Standard).unwrap();
        let mut rest = &output[4..];
        for i in 0..3 {
            let n = i32::from_le_bytes(rest[..4].try_into().unwrap());
            assert!(n > 0);
            let end = n as usize + 4;
            if i == 1 {
                assert_eq!(&rest[4..8], b"MFM1");
                assert_eq!(n, 80 + 4096 * 8);
                assert!(rest[84..end]
                    .as_chunks::<8>()
                    .0
                    .iter()
                    .all(|x| *x == 1f64.to_le_bytes()));
            }
            rest = &rest[end..];
        }
        assert!(rest.is_empty());
    }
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
    fn delta_frames_run_every_command_and_require_consecutive_sources() {
        let frame = |op: u32, text: &str| {
            let mut data = op.to_le_bytes().to_vec();
            data.extend((text.len() as u32).to_le_bytes());
            data.extend(text.as_bytes());
            data
        };
        let source = frame(0, "x=x+1;");
        let again = frame(1 << 31, "");
        for invalid in [
            again.clone(),
            [source.clone(), frame((1 << 31) | 23, "")].concat(),
            [source.clone(), frame(1 << 31, "x=1;")].concat(),
            [frame(30, "x"), frame((1 << 31) | 30, "")].concat(),
        ] {
            assert!(serve(&invalid[..], io::sink(), Mode::Delta).is_err());
        }
        let input = [
            frame(0, "x=1;"),
            source,
            again.clone(),
            again,
            frame(0, "disp(x)"),
            frame(0, "assert(0);"),
            frame(0, "x=x+1;"),
        ]
        .concat();
        let mut output = Vec::new();
        serve(&input[..], &mut output, Mode::Delta).unwrap();
        assert_eq!(&output[..4], b"MFV4");
        let mut rest = &output[4..];
        for i in 0..7 {
            let n = i32::from_le_bytes(rest[..4].try_into().unwrap());
            assert_eq!(n.signum(), [1, 0, 0, 0, 1, -1, 1][i]);
            if i == 4 {
                assert!(rest[4..].starts_with(br#"{"text":"4\n""#));
            }
            rest = &rest[4 + n.unsigned_abs() as usize..];
        }
        assert!(rest.is_empty());
    }

    #[test]
    fn checkpoint_errors_are_framed_in_all_protocols() {
        for (mode, magic, offset) in [
            (Mode::Standard, b"MFV1", 4),
            (Mode::Delta, b"MFV4", 4),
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
