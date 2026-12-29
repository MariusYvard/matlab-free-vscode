use super::*;

fn identical(a: &Matrix, b: &Matrix) {
    assert_eq!((a.rows, a.cols), (b.rows, b.cols));
    for (x, y) in a.data.iter().zip(&b.data) {
        assert_eq!(x.re.to_bits(), y.re.to_bits());
        assert_eq!(x.im.to_bits(), y.im.to_bits());
    }
}

#[test]
fn sparse_row_plans_validate_repeated_rows_and_ignore_restored_values() {
    let a = Matrix::new(128, 96, |i, j| (i + j * 128) as f64).unwrap();
    let mut b = a.clone();
    b.data.assign(
        &[0, 128, 128, 3, 7, 22, 22],
        &[
            Z::from(-0.),
            Z::from(-5.),
            Z::from(128.),
            Z::from(-3.),
            Z::from(-7.),
            Z::from(-22.),
            Z::from(-8.),
        ],
        false,
    );
    let rows = b.changed_rows(&a, true).unwrap();
    assert_eq!((rows.changes, rows.used), (4, 2));
    assert_eq!(&rows.dirty[..2], &[0b10001001, 0b01000000]);
    b.data.assign(&[128 + 3], &[Z::new(4., 2.)], false);
    assert!(b.changed_rows(&a, true).is_none());
    b.data.assign(&[128 + 3], &[Z::from(f64::NAN)], false);
    assert!(b.changed_rows(&a, true).is_none());
    b.data.assign(&[128 + 3], &[Z::from(131.)], false);
    assert_eq!(b.changed_rows(&a, true).unwrap().changes, 4);
    let ids = (0..33).collect::<Vec<_>>();
    b.data.assign(&ids, &[Z::from(-1.)], false);
    assert!(b.changed_rows(&a, true).is_none());
}

#[test]
fn traced_and_scanned_plans_match_full_products_at_policy_boundaries() {
    let old = Matrix::new(128, 96, |i, j| ((i + j * 128) as f64).sin()).unwrap();
    let rhs = Matrix::new(96, 64, |i, j| ((i + j * 96) as f64).cos()).unwrap();
    let base = old.clone().binary("*", rhs.clone()).unwrap();
    let mut right = Some(rhs.packed());
    for edits in [1, 2, 3, 4, 5, 8, 9, 12, 16, 24, 32, 33, 48, 64] {
        for step in [1, 31] {
            let ids = (0..edits)
                .map(|k| (k * step) % 128 + 128 * ((95 - k) % 96))
                .collect::<Vec<_>>();
            let mut a = old.clone();
            a.data.assign(&ids, &[Z::from(-0.), Z::from(-19.)], false);
            let mut scanned = a.clone();
            let _ = scanned.data.as_mut_slice();
            let full = a.clone().binary("*", rhs.clone()).unwrap();
            for input in [&a, &scanned] {
                let mut out = base.clone();
                let accepted = input.refresh_product(&old, &rhs, &mut out, &mut right);
                assert_eq!(accepted, edits <= 32);
                identical(&out, if accepted { &full } else { &base });
            }
        }
    }
}

#[test]
fn detached_block_updates_skip_overwritten_runs_and_retain_live_aliases() {
    let mut session = crate::Session::default();
    session
        .run("A=reshape(1:8192,64,32,4); old=A; mask=false(64,32,4);")
        .unwrap();
    session
        .run("A(9:56,2:31,:)=old(1:48,1:30,:); mask(:,:,2:4)=A(:,:,1:3);")
        .unwrap();
    let get = |s: &crate::Session, name: &str| {
        let crate::value::Data::Tensor(_, m) = &s.vars[name] else {
            panic!()
        };
        m.clone()
    };
    let a = get(&session, "A");
    let old = get(&session, "old");
    let mask = get(&session, "mask");
    assert!(a.data.known_real() && mask.logical);
    for (i, &z) in a.data.iter().enumerate() {
        let r = i % 64;
        let c = i / 64 % 32;
        let expected = if (8..56).contains(&r) && (1..31).contains(&c) {
            i - 72
        } else {
            i
        };
        assert_eq!(z, Z::from((expected + 1) as f64));
        assert_eq!(old.data[i], Z::from((i + 1) as f64));
        assert_eq!(mask.data[i], Z::from(if i >= 2048 { 1. } else { 0. }));
    }
    assert!(session.run("A(:,:,1:3)=8; A(0)=1;").is_err());
    identical(&get(&session, "A"), &a);
    session
        .run("A(:,:,[3 2 3])=old(:,:,1:3); A(:,:,4)=3i;")
        .unwrap();
    let changed = get(&session, "A");
    assert!(changed.complex());
    assert_eq!(changed.data[4096], old.data[4096]);
    assert_eq!(changed.data[6144], Z::new(0., 3.));
    assert!(!a.complex());
}

#[test]
fn one_row_kernel_preserves_reduction_order_and_output_bounds() {
    for (m, k, n) in [(32, 32, 32), (384, 64, 32), (72, 71, 56), (512, 128, 128)] {
        let a = Matrix::new(m, k, |i, j| ((i + j * m + 1) as f64).sin()).unwrap();
        let b = Matrix::new(k, n, |i, j| ((i + j * k + 3) as f64).cos()).unwrap();
        let right = b.packed();
        for row in [0, m / 2, m - 1] {
            for fused in [true, false] {
                let mut out = vec![f64::NAN; n + 2];
                a.single_row(row, right.as_slice(), &mut out[1..=n], fused);
                assert!(out[0].is_nan() && out[n + 1].is_nan());
                for j in 0..n {
                    let expected = (0..k).fold(0., |sum, i| {
                        let x = a.get(row, i).re;
                        let y = b.get(i, j).re;
                        if fused {
                            x.mul_add(y, sum)
                        } else {
                            sum + x * y
                        }
                    });
                    assert_eq!(out[j + 1].to_bits(), expected.to_bits());
                }
            }
        }
    }
}
