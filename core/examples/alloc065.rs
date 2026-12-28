//! Same public API and allocator probe for both revisions. I/O and checks
//! are deliberately outside the measured session operation.
mod meter;
use mfv_core::{handle, Session};

fn minor_faults() -> u64 {
    #[cfg(target_os = "linux")]
    {
        let stat = std::fs::read_to_string("/proc/self/stat").unwrap();
        stat.rsplit_once(')')
            .unwrap()
            .1
            .split_whitespace()
            .nth(7)
            .unwrap()
            .parse()
            .unwrap()
    }
    #[cfg(not(target_os = "linux"))]
    0
}

fn main() {
    println!("case,pass,ns,allocations,requested_bytes,minflt_linux");
    for n in [32, 128, 192, 256, 1025] {
        let mut s = Session::default();
        let fft = n == 1025;
        let setup = if fft {
            format!("A=sin(1:{n});")
        } else {
            format!(
                "A=reshape(sin(1:{}),{n},{n}); B=reshape(cos(1:{}),{n},{n});",
                n * n,
                n * n
            )
        };
        s.run(&setup).unwrap();
        let mut last = None;
        for i in 1..=520 {
            let code = format!("A(1,1)={i}; answer={};", if fft { "fft(A)" } else { "A*B" });
            let start = minor_faults();
            let (ns, calls, bytes) = meter::timed(|| {
                s.run(&code).unwrap();
            });
            let delta = minor_faults().saturating_sub(start);
            let frame = handle(&mut s, 30, b"answer").unwrap();
            assert_eq!(&frame[..4], b"MFM1");
            let first = f64::from_le_bytes(frame[80..88].try_into().unwrap());
            assert!(first.is_finite());
            if let Some(old) = last {
                let step = if fft { 1.0 } else { 1.0_f64.cos() };
                assert!(f64::abs(first - old - step) < 1e-10);
            }
            last = Some(first);
            if i > 20 {
                println!("{n},{i},{ns},{calls},{bytes},{delta}");
            }
        }
    }
}
