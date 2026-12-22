//! cargo run --release --example fft058 -- 1000 > fft058.csv
//! cargo run --release --example fft058 -- 1000 scratch > scratch059.csv
//! cargo run --release --example fft058 -- 1000 mirror > mirror060.csv
//! No IPC, interpreter, result cache, cross-process clocks or dependencies
//! beyond the FFT library used by the engine.
#[allow(dead_code)]
#[path = "../src/fourier/kernel.rs"]
mod kernel;
use kernel::{finish_real, pack_real, Plan};
use rustfft::num_complex::Complex64 as Z;
use std::{hint::black_box, time::Instant};

fn old_pack(src: &[Z], dst: &mut [Z]) -> bool {
    if src
        .as_chunks::<8>()
        .0
        .iter()
        .any(|block| block.iter().fold(0u64, |v, z| v | z.im.to_bits()) << 1 != 0)
    {
        return false;
    }
    for ([a, b], z) in src.as_chunks::<2>().0.iter().zip(dst) {
        if !a.re.is_finite() || !b.re.is_finite() {
            return false;
        }
        *z = Z::new(a.re, b.re);
    }
    true
}

fn main() {
    let count = std::env::args()
        .nth(1)
        .map_or(1000, |v| v.parse::<usize>().unwrap());
    assert!((1..=100_000).contains(&count));
    let (scratch, mirror) = match std::env::args().nth(2).as_deref() {
        None => (false, false),
        Some("scratch") => (true, false),
        Some("mirror") => (false, true),
        _ => panic!("expected optional scratch or mirror argument"),
    };
    let extra = if scratch {
        ",a_scratch_bytes,b_scratch_bytes"
    } else {
        ""
    };
    println!("arch,os,n,kind,pass,first,a_ns,b_ns{extra}");
    for n in [512, 1024, 2048, 4096, 8192, 16384] {
        for real in [true, false] {
            if (scratch || mirror) && !real {
                continue;
            }
            let mut input: Vec<Z> = (0..n)
                .map(|k| {
                    Z::new(
                        (k as f64 / 31.).sin(),
                        if real { 0. } else { (k as f64 / 17.).cos() },
                    )
                })
                .collect();
            let mut dst = [vec![Z::default(); n], vec![Z::default(); n]];
            let mut plan = Plan::new(if real { n / 2 } else { n }, false);
            let mut other = scratch.then(|| Plan::new(n / 2, false));
            let mut raw = Vec::with_capacity(count);
            for pass in 0..count + 50 {
                input[(pass * 37) % n].re += 0.03125;
                let mut ns = [0; 2];
                for j in [pass % 2, 1 - pass % 2] {
                    let out = &mut dst[j];
                    let src = black_box(input.as_slice());
                    let start = Instant::now();
                    if let Some(other) = &mut other {
                        assert!(pack_real(src, &mut out[..n / 2]));
                        if j == 0 {
                            finish_real(&mut plan, out);
                        } else {
                            kernel::finish_real_reusing(other, out);
                        }
                    } else if mirror {
                        assert!(pack_real(src, &mut out[..n / 2]));
                        if j == 0 {
                            kernel::finish_real_reusing(&mut plan, out);
                        } else {
                            kernel::finish_real_fused(&mut plan, out);
                        }
                    } else if real {
                        let pack = if j == 0 { old_pack } else { pack_real };
                        assert!(pack(src, &mut out[..n / 2]));
                        finish_real(&mut plan, out);
                    } else if j == 0 {
                        plan.read_into(src, out);
                    } else {
                        out.copy_from_slice(src);
                        plan.run(out);
                    }
                    black_box(&out);
                    ns[j] = start.elapsed().as_nanos();
                }
                for (a, b) in dst[0].iter().zip(&dst[1]) {
                    assert_eq!(a.re.to_bits(), b.re.to_bits());
                    assert_eq!(a.im.to_bits(), b.im.to_bits());
                    assert!(a.re.is_finite() && a.im.is_finite());
                }
                if pass >= 50 {
                    raw.push(ns)
                }
            }
            let bytes = other.map_or_else(String::new, |p| {
                let unit = std::mem::size_of::<Z>();
                format!(
                    ",{},{}",
                    plan.scratch.capacity() * unit,
                    p.scratch.capacity() * unit
                )
            });
            for (i, [a, b]) in raw.into_iter().enumerate() {
                println!(
                    "{},{},{n},{},{i},{},{a},{b}{bytes}",
                    std::env::consts::ARCH,
                    std::env::consts::OS,
                    if real { "real" } else { "complex" },
                    if i.is_multiple_of(2) { "a" } else { "b" }
                );
            }
        }
    }
}
