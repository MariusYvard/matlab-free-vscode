//! cargo run --locked --release --example fft063 -- 1200 > fft063.csv
//! This executable uses only the public session API and the existing FFT kernel.
//! It can also be built against 0.62 for a paired comparison.
#[allow(dead_code)]
#[path = "../src/fourier/kernel.rs"]
mod kernel;
use mfv_core::{handle, Session};
use rustfft::num_complex::Complex64 as Z;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Instant,
};

struct Meter;
#[global_allocator]
static ALLOCATOR: Meter = Meter;
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

fn record(size: usize) {
    CALLS.fetch_add(1, Relaxed);
    BYTES.fetch_add(size, Relaxed);
}

// SAFETY: this example only counts requests. All operations forward the
// original pointer, size and alignment unchanged to the same System allocator.
// The counters allocate no memory, including during runtime startup.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        record(size);
        unsafe { System.realloc(ptr, layout, size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn timed(f: impl FnOnce()) -> (u128, usize, usize) {
    let calls = CALLS.load(Relaxed);
    let bytes = BYTES.load(Relaxed);
    let start = Instant::now();
    f();
    (
        start.elapsed().as_nanos(),
        CALLS.load(Relaxed).wrapping_sub(calls),
        BYTES.load(Relaxed).wrapping_sub(bytes),
    )
}

fn read(session: &mut Session, name: &str, n: usize) -> Vec<Z> {
    let data = handle(session, 30, name.as_bytes()).unwrap();
    assert_eq!(&data[..4], b"MFM1");
    assert_eq!(u32::from_le_bytes(data[4..8].try_into().unwrap()), 1);
    assert_eq!(
        u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize,
        n
    );
    let (a, b) = data[80..].split_at(n * 8);
    let at = |buf: &[u8], i: usize| f64::from_le_bytes(buf[8 * i..8 * i + 8].try_into().unwrap());
    (0..n)
        .map(|i| Z::new(at(a, i), if b.is_empty() { 0. } else { at(b, i) }))
        .collect()
}

fn identical(a: &[Z], b: &[Z]) {
    assert_eq!(a.len(), b.len());
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        assert_eq!(x.re.to_bits(), y.re.to_bits(), "real bin {i}");
        assert_eq!(x.im.to_bits(), y.im.to_bits(), "imaginary bin {i}");
    }
}

fn main() {
    let count = std::env::args()
        .nth(1)
        .map_or(1200, |v| v.parse::<usize>().unwrap());
    assert!((1..=100_000).contains(&count));
    println!("arch,os,n,kind,mode,pass,ns,allocations,requested_bytes");
    for n in [997, 4096] {
        for real in [true, false] {
            let kind = if real { "real" } else { "complex" };
            let setup = format!(
                "t=0:{}; x=sin(t/31){}; answer=fft(x); keep=answer; saved=answer;",
                n - 1,
                if real { "" } else { "+1i*cos(t/17)" }
            );
            let mut sessions = [Session::default(), Session::default()];
            for s in &mut sessions {
                s.run(&setup).unwrap();
            }
            let mut input = read(&mut sessions[0], "x", n);
            let mut out = vec![Z::default(); n];
            let mut previous = read(&mut sessions[0], "answer", n);
            let packed = real && n.is_multiple_of(2);
            let mut plan = kernel::Plan::new(if packed { n / 2 } else { n }, false);
            let mut rows = Vec::with_capacity(count);
            for pass in 0..count + 30 {
                input[0] = Z::from((pass + 1) as f64);
                let commands = ["keep", "answer"]
                    .map(|v| format!("saved={v}; x(1)={}; answer=fft(x);", pass + 1));
                let mut times = [(0, 0, 0); 3];
                for offset in 0..3 {
                    let i = (pass + offset) % 3;
                    times[i] = timed(|| {
                        if i == 0 {
                            let src = black_box(&input[..]);
                            if packed {
                                assert!(kernel::pack_real(src, &mut out[..n / 2]));
                                kernel::finish_real_fused(&mut plan, &mut out);
                            } else if cfg!(target_arch = "aarch64") && n % 2 == 1 {
                                out.copy_from_slice(src);
                                plan.run(&mut out);
                            } else {
                                plan.read_into(src, &mut out);
                            }
                            black_box(&out);
                        } else {
                            black_box(sessions[i - 1].run(&commands[i - 1]).unwrap());
                        }
                    });
                }
                // Validate all coefficients, including warm-up runs, off the clock.
                for s in &mut sessions {
                    identical(&out, &read(s, "answer", n));
                }
                identical(&previous, &read(&mut sessions[1], "saved", n));
                previous.copy_from_slice(&out);
                if pass >= 30 {
                    rows.push(times);
                }
            }
            for (pass, times) in rows.into_iter().enumerate() {
                for (mode, (ns, calls, bytes)) in
                    ["kernel", "session", "held"].into_iter().zip(times)
                {
                    println!(
                        "{},{},{n},{kind},{mode},{pass},{ns},{calls},{bytes}",
                        std::env::consts::ARCH,
                        std::env::consts::OS
                    );
                }
            }
        }
    }
}
