//! Run with --release --example fft064 -- 1200 > fft064.csv.
//! Exact binary fractions remove platform libm differences in the input.
//! Strided permutation costs are a separate probe, not part of a vector FFT.
#[allow(dead_code)]
#[path = "../src/fourier/kernel.rs"]
mod kernel;
#[path = "../src/fourier/lanes.rs"]
mod lanes;
use mfv_core::{handle, Session};
use rustfft::num_complex::Complex64 as Z;
use std::{hint::black_box, time::Instant};

fn elapsed(f: impl FnOnce()) -> u128 {
    let start = Instant::now();
    f();
    start.elapsed().as_nanos()
}

fn tag(values: &[Z]) -> u64 {
    // Diagnostic only. Validation below always compares each IEEE component.
    values
        .iter()
        .flat_map(|z| [z.re, z.im])
        .fold(0u64, |acc, z| {
            (acc.rotate_left(11) ^ z.to_bits()).wrapping_mul(0x9e3779b97f4a7c15)
        })
}

fn planes(session: &mut Session, n: usize, real: bool) -> (Vec<f64>, Vec<f64>) {
    let mut frame = vec![0u8; 80];
    frame[..4].copy_from_slice(b"MFM1");
    frame[4..8].copy_from_slice(&1u32.to_le_bytes());
    frame[8..12].copy_from_slice(&(n as u32).to_le_bytes());
    frame[12] = if real { 1 } else { 2 };
    frame[16] = b'x';
    let re: Vec<_> = (0..n)
        .map(|i| ((i * 37 % 521) as f64 - 260.) / 256.)
        .collect();
    let im: Vec<_> = (0..n)
        .map(|i| {
            if real {
                0.
            } else {
                ((i * 101 % 1021) as f64 - 510.) / 512.
            }
        })
        .collect();
    frame.extend(re.iter().flat_map(|x| x.to_le_bytes()));
    if !real {
        frame.extend(im.iter().flat_map(|x| x.to_le_bytes()));
    }
    handle(session, 29, &frame).unwrap();
    (re, im)
}

fn check(session: &mut Session, expected: &[Z], planes: &[f64]) {
    let raw = handle(session, 30, b"answer").unwrap();
    let n = expected.len();
    assert_eq!(raw.len(), 80 + 16 * n);
    assert_eq!(u32::from_le_bytes(raw[4..8].try_into().unwrap()), 1);
    assert_eq!(
        u32::from_le_bytes(raw[8..12].try_into().unwrap()) as usize,
        n
    );
    for (i, (z, bytes)) in planes.iter().zip(raw[80..].as_chunks::<8>().0).enumerate() {
        let x = if i < n {
            expected[i].re
        } else {
            expected[i - n].im
        };
        assert_eq!(x.to_bits(), z.to_bits(), "plane component {i}");
        assert_eq!(x.to_le_bytes().as_slice(), bytes, "session component {i}");
    }
}

fn run(n: usize, real: bool, count: usize) {
    let kind = if real { "real" } else { "complex" };
    let mut session = Session::default();
    let (mut re, mut im) = planes(&mut session, n, real);
    let mut src = vec![Z::default(); n];
    let mut a = src.clone();
    let mut b = src.clone();
    let mut inplace = kernel::Plan::new(n, false);
    let mut immutable = kernel::Plan::new(n, false);
    let mut packed = vec![Z::default(); 4 * n];
    let mut scattered = packed.clone();
    let mut gathered = packed.clone();
    let mut copied = vec![0.; 2 * n];
    let mut rows = Vec::with_capacity(count);
    // Session and both plans see the same coefficients, with no sin/cos.
    for pass in 0..count + 30 {
        re[0] = (pass + 1) as f64;
        im[0] = 0.;
        let command = format!("x(1)={}; answer=fft(x);", pass + 1);
        let prepare = elapsed(|| {
            for ((dst, &x), &y) in src.iter_mut().zip(black_box(&re)).zip(black_box(&im)) {
                *dst = Z::new(x, y);
            }
            black_box(&src);
        });
        for (i, lane) in packed.chunks_exact_mut(n).enumerate() {
            lane.copy_from_slice(&src);
            lane.rotate_left(i);
        }
        let scatter = elapsed(|| {
            lanes::scatter(black_box(&packed), &mut scattered, 4);
            black_box(&scattered);
        });
        let gather = elapsed(|| {
            lanes::gather(black_box(&scattered), 4, &mut gathered);
            black_box(&gathered);
        });
        assert_eq!(packed, gathered);
        let first = pass % 3;
        let mut times = [0u128; 4];
        for step in 0..3 {
            match (first + step) % 3 {
                0 => {
                    times[0] = elapsed(|| {
                        a.copy_from_slice(black_box(&src));
                        black_box(&a);
                    });
                    times[1] = elapsed(|| {
                        inplace.run(black_box(&mut a));
                        black_box(&a);
                    });
                }
                1 => {
                    times[2] = elapsed(|| {
                        immutable.read_into(black_box(&src), &mut b);
                        black_box(&b);
                    })
                }
                _ => {
                    times[3] = elapsed(|| {
                        black_box(session.run(&command).unwrap());
                    })
                }
            }
        }
        // Keep the 0.63 architecture-specific odd-length choice. The
        // alternative plan is diagnostic and may round differently.
        let expected = if cfg!(target_arch = "aarch64") && !n.is_power_of_two() {
            &a
        } else {
            &b
        };
        let copy_out = elapsed(|| {
            let (r, i) = copied.split_at_mut(n);
            for ((r, i), v) in r.iter_mut().zip(i).zip(black_box(expected)) {
                *r = v.re;
                *i = v.im;
            }
            black_box(&copied);
        });
        check(&mut session, expected, &copied);
        let mut count_diff = 0;
        let mut max_diff = 0.0f64;
        for (x, y) in a.iter().zip(&b) {
            for (p, q) in [(x.re, y.re), (x.im, y.im)] {
                assert!(p.is_finite() && q.is_finite());
                count_diff += usize::from(p.to_bits() != q.to_bits());
                max_diff = max_diff.max((p - q).abs());
            }
        }
        if pass >= 30 {
            rows.push((
                first,
                prepare,
                scatter,
                gather,
                times,
                copy_out,
                count_diff,
                max_diff,
                tag(&src),
                tag(expected),
            ));
        }
    }
    let arch = std::env::consts::ARCH;
    let os = std::env::consts::OS;
    let sa = inplace.scratch.len() * size_of::<Z>();
    let sb = immutable.scratch.len() * size_of::<Z>();
    for (
        pass,
        (
            first,
            prep,
            scatter,
            gather,
            [copy, ip, im, session],
            out,
            diff,
            max,
            input_tag,
            output_tag,
        ),
    ) in rows.into_iter().enumerate()
    {
        println!("{arch},{os},{n},{kind},{pass},{first},{prep},{scatter},{gather},{copy},{ip},{im},{out},{session},{sa},{sb},{diff},{max:e},{input_tag:016x},{output_tag:016x}");
    }
}

fn main() {
    let count = std::env::args()
        .nth(1)
        .map_or(1200, |v| v.parse::<usize>().unwrap());
    assert!((1..=100_000).contains(&count));
    println!("arch,os,n,kind,pass,first,prepare_ns,scatter_ns,gather_ns,copy_in_ns,inplace_ns,immutable_ns,copy_out_ns,session_ns,inplace_scratch_bytes,immutable_scratch_bytes,different_components,max_abs_diff,input_tag,output_tag");
    for n in [997, 1025] {
        for real in [true, false] {
            run(n, real, count);
        }
    }
    if std::env::args().nth(2).as_deref() == Some("extended") {
        run(4096, false, count);
    }
}
