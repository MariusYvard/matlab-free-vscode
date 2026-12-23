//! Run separately with --release --lib profile_plans_062 -- --ignored --nocapture.
use super::*;
use std::{hint::black_box, time::Instant};

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    a.clone().binary("*", b.clone()).unwrap()
}

fn identical(a: &Matrix, b: &Matrix) {
    assert_eq!((a.rows, a.cols), (b.rows, b.cols));
    for (i, (x, y)) in a.data.iter().zip(&b.data).enumerate() {
        assert_eq!(x.re.to_bits(), y.re.to_bits(), "real coefficient {i}");
        assert_eq!(x.im.to_bits(), y.im.to_bits(), "imaginary coefficient {i}");
    }
}

#[test]
fn traced_columns_require_matching_parent_and_final_finite_values() {
    let a = Matrix::new(128, 96, |i, j| (i + j) as f64).unwrap();
    let old = Matrix::new(96, 80, |i, j| (i + j) as f64).unwrap();
    let out = product(&a, &old);
    let mut b = old.clone();
    b.data.assign(
        &[0, 95, 95, 96, 96 * 79],
        &[
            Z::from(-0.),
            Z::from(2.),
            Z::from(95.),
            Z::from(1.),
            Z::from(-3.),
        ],
        false,
    );
    let changes = a.changed_columns(&old, &b, &out).unwrap();
    assert_eq!(&changes.indices[..changes.count], &[0, 79]);
    b.data.assign(&[96 * 79 + 1], &[Z::new(3., 1.)], false);
    assert!(a.changed_columns(&old, &b, &out).is_none());
    b.data
        .assign(&[96 * 79 + 1], &[Z::from(f64::INFINITY)], false);
    assert!(a.changed_columns(&old, &b, &out).is_none());
    b.data.assign(&[96 * 79 + 1], &[Z::from(80.)], false);
    assert_eq!(a.changed_columns(&old, &b, &out).unwrap().count, 2);
    let mut other = old.clone();
    other.data[3 * 96].re += 1.;
    assert_eq!(a.changed_columns(&other, &b, &out).unwrap().count, 3);
    for j in 1..=16 {
        b.data.assign(&[j * 96], &[Z::from(-2.)], false);
    }
    assert!(a.changed_columns(&old, &b, &out).is_none());
}

#[test]
fn simultaneous_rectangular_edits_and_rejections_preserve_snapshots() {
    for (m, k, n) in [
        (64, 64, 64),
        (128, 128, 128),
        (384, 64, 32),
        (512, 64, 32),
        (1024, 64, 32),
    ] {
        let mut a = Matrix::new(m, k, |i, j| ((i + j * m + 1) as f64).sin()).unwrap();
        let mut b = Matrix::new(k, n, |i, j| ((i + j * k + 1) as f64).cos()).unwrap();
        let mut result = product(&a, &b);
        assert!(!result.complex());
        let (mut left, mut right) = (None, None);
        for pass in 0..4 {
            let old_a = a.clone();
            let old_b = b.clone();
            let snapshot = result.clone();
            a.data
                .assign(&[0, m * k - 1, m - 1], &[Z::from(pass as f64)], false);
            b.data.assign(
                &[0, k * n - 1, k * n / 2],
                &[Z::from(3. + pass as f64)],
                false,
            );
            assert!(a.refresh_both(&old_a, &old_b, &b, &mut result, &mut right, &mut left));
            identical(&result, &product(&a, &b));
            identical(&snapshot, &product(&old_a, &old_b));
            let mut bad = b.clone();
            bad.data
                .assign(&[0, 1], &[Z::from(1.), Z::new(2., 3.)], false);
            let saved = result.clone();
            let mut changed = a.clone();
            changed.data.assign(&[m - 1], &[Z::from(7.)], false);
            assert!(!changed.refresh_both(&a, &b, &bad, &mut result, &mut right, &mut left));
            identical(&result, &saved);
            assert_eq!(left.as_ref().unwrap(), &a.packed());
            assert_eq!(right.as_ref().unwrap(), &b.packed());
        }
    }
}

fn time(f: impl FnOnce()) -> u128 {
    let start = Instant::now();
    f();
    start.elapsed().as_nanos()
}

// Short decisions can be faster than a Windows timer tick.
fn detection(mut f: impl FnMut()) -> u128 {
    time(|| {
        for _ in 0..16 {
            f();
        }
    })
    .div_ceil(16)
}

#[test]
#[ignore = "isolated release timing, no interpreter or IPC"]
fn profile_plans_062() {
    profile([
        (64, 64, 64, 1),
        (128, 128, 128, 3),
        (384, 64, 32, 1),
        (384, 64, 32, 3),
        (512, 64, 32, 1),
        (1024, 64, 32, 1),
    ]);
}

#[test]
#[ignore = "forced scan, trace and full product for the 0.63 regressions"]
fn profile_plans_064() {
    profile([
        (32, 32, 32, 1),
        (32, 32, 32, 3),
        (128, 128, 128, 1),
        (128, 128, 128, 3),
        (384, 64, 32, 1),
        (384, 64, 32, 3),
    ]);
}

fn profile(shapes: [(usize, usize, usize, usize); 6]) {
    println!("m,k,n,edits,pass,first,rows_scan_ns,rows_traced_ns,cols_scan_ns,cols_traced_ns,refresh_scan_ns,refresh_traced_ns,full_ns,left_scan_ns,left_traced_ns,left_full_ns");
    for (m, k, n, edits) in shapes {
        let old_a = Matrix::new(m, k, |i, j| ((i + j * m + 1) as f64).sin()).unwrap();
        let old_b = Matrix::new(k, n, |i, j| ((i + j * k + 1) as f64).cos()).unwrap();
        let old_out = product(&old_a, &old_b);
        assert!(!old_out.complex());
        let mut raw = Vec::new();
        for pass in 0..260 {
            let mut a = old_a.clone();
            let mut b = old_b.clone();
            let value = [Z::from(pass as f64 + 2.)];
            a.data.assign(
                &[0, (k / 2 - 1) * m + m / 2 - 1, k * m - 1][..edits],
                &value,
                false,
            );
            b.data.assign(
                &[0, (n / 2 - 1) * k + k / 2 - 1, n * k - 1][..edits],
                &value,
                false,
            );
            let mut plain_a = a.clone();
            let mut plain_b = b.clone();
            // Same values, no trace. This forces the normal scan.
            black_box(plain_a.data.as_mut_slice());
            black_box(plain_b.data.as_mut_slice());
            assert_eq!(a.data.edits_since(&old_a.data).unwrap().len(), edits);
            assert_eq!(b.data.edits_since(&old_b.data).unwrap().len(), edits);
            assert!(plain_a.data.edits_since(&old_a.data).is_none());
            assert!(plain_b.data.edits_since(&old_b.data).is_none());
            let mut times = [0u128; 10];
            let mut outputs = [old_out.clone(), old_out.clone(), old_out.clone()];
            let mut rows_only = outputs.clone();
            let plans = [(&plain_a, &plain_b), (&a, &b)];
            let mut packs = [
                (Some(old_a.packed()), Some(old_b.packed())),
                (Some(old_a.packed()), Some(old_b.packed())),
            ];
            let first = pass % 3;
            for step in 0..3 {
                let i = (first + step) % 3;
                if i == 2 {
                    times[6] = time(|| outputs[i] = black_box(product(&a, &b)));
                    times[9] = time(|| rows_only[i] = black_box(product(&a, &old_b)));
                    continue;
                }
                let (x, y) = plans[i];
                times[i] = detection(|| {
                    black_box(black_box(x).changed_rows(&old_a, true).unwrap());
                });
                times[2 + i] = detection(|| {
                    black_box(x.changed_columns(&old_b, black_box(y), &old_out).unwrap());
                });
                let (left, right) = &mut packs[i];
                times[7 + i] = time(|| {
                    assert!(x.refresh_product(&old_a, &old_b, &mut rows_only[i], right));
                });
                times[4 + i] = time(|| {
                    assert!(x.refresh_both(&old_a, &old_b, y, &mut outputs[i], right, left));
                });
            }
            identical(&outputs[0], &outputs[2]);
            identical(&outputs[1], &outputs[2]);
            identical(&rows_only[0], &rows_only[2]);
            identical(&rows_only[1], &rows_only[2]);
            if pass >= 20 {
                raw.push((first, times));
            }
        }
        for (i, (first, [ra, rb, ca, cb, ta, tb, full, la, lb, lf])) in raw.into_iter().enumerate()
        {
            println!("{m},{k},{n},{edits},{i},{first},{ra},{rb},{ca},{cb},{ta},{tb},{full},{la},{lb},{lf}");
        }
    }
}
