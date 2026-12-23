use super::*;
fn s(x: f64) -> V {
    V::scalar(x)
}
fn row(xs: &[f64]) -> V {
    V::Num(M::new(1, xs.len(), |_, j| xs[j]).unwrap())
}
fn text(x: &str) -> V {
    V::Text(x.into())
}
fn close(a: Z, b: Z) {
    assert!((a - b).norm() < 1e-10, "{a} != {b}");
}
fn values(x: &V, expected: &[f64]) {
    let m = numeric(x).unwrap();
    assert_eq!(m.data.len(), expected.len());
    for (&a, &b) in m.data.iter().zip(expected) {
        close(a, Z::from(b));
    }
}

#[test]
fn page_products_broadcast_independent_axes_without_conjugating_the_source() {
    let a = V::shaped(
        vec![2, 3, 2],
        M::new(2, 6, |i, j| Z::new((2 * j + i) as f64, 1.)).unwrap(),
    )
    .unwrap();
    let b = V::shaped(
        vec![2, 4, 1, 3],
        M::new(2, 12, |i, j| (2 * j + i) as f64).unwrap(),
    )
    .unwrap();
    let c = call(
        "pagemtimes",
        vec![a.clone(), text("ctranspose"), b.clone(), text("none")],
    )
    .unwrap();
    assert_eq!(c.dims(), [3, 4, 2, 3]);
    for (n, &z) in numeric(&c).unwrap().data.iter().enumerate() {
        let p = n % 3 + 3 * (n / 12 % 2);
        let q = n / 3 % 4 + 4 * (n / 24);
        let expected = (0..2)
            .map(|k| Z::new((2 * p + k) as f64, -1.) * ((2 * q + k) as f64))
            .sum();
        close(z, expected);
    }
    let at = call("pagetranspose", vec![a.clone()]).unwrap();
    let ah = call("pagectranspose", vec![a.clone()]).unwrap();
    assert_eq!(at.dims(), [3, 2, 2]);
    assert_eq!(numeric(&at).unwrap().get(1, 2), Z::new(8., 1.));
    assert_eq!(numeric(&ah).unwrap().get(1, 2), Z::new(8., -1.));
    assert_eq!(numeric(&a).unwrap().get(0, 4), Z::new(8., 1.));
    assert!(call("pagemtimes", vec![a, b]).is_err());
}

#[test]
fn page_output_and_total_work_are_bounded_before_allocating() {
    let pages = |d: Vec<usize>| {
        V::shaped(
            d.clone(),
            M::new(volume(&d).unwrap(), 1, |_, _| 1.).unwrap(),
        )
        .unwrap()
    };
    for (a, b) in [
        (vec![2, 2, 3], vec![2, 2, 4]),
        (vec![10, 10, 101], vec![10, 10, 1, 100]),
        (vec![100, 100, 10], vec![100, 100, 1, 6]),
    ] {
        assert!(call("pagemtimes", vec![pages(a), pages(b)]).is_err());
    }
}

#[test]
fn phases_preserve_orientation_and_distinct_channels() {
    let x = row(&[1., 2., 3.]);
    let u = call("upsample", vec![x.clone(), s(3.), s(2.)]).unwrap();
    assert_eq!(u.dims(), [1, 9]);
    values(&u, &[0., 0., 1., 0., 0., 2., 0., 0., 3.]);
    values(
        &call("downsample", vec![u, s(3.), s(2.)]).unwrap(),
        &[1., 2., 3.],
    );
    let c = call("convmtx", vec![x.clone(), s(2.)]).unwrap();
    assert_eq!(c.dims(), [2, 4]);
    values(&c, &[1., 0., 2., 1., 3., 2., 0., 3.]);
    let h = V::Num(M::new(2, 2, |i, j| (i + 1 + j * 2) as f64).unwrap());
    let y = call("upfirdn", vec![x, h, s(3.), s(2.)]).unwrap();
    assert_eq!(y.dims(), [4, 2]);
    values(&y, &[1., 0., 4., 3., 3., 0., 8., 9.]);
}

#[test]
fn polyphase_samples_and_fft_blocks_match_complex_direct_convolution() {
    let x = M::new(17, 2, |i, j| Z::new((i + j) as f64, 1. - j as f64)).unwrap();
    let b = M::new(5, 2, |i, j| Z::new((i * j) as f64, i as f64 - 3.)).unwrap();
    for (p, q) in [(1, 1), (3, 2), (4, 7), (9, 2)] {
        let y = call(
            "upfirdn",
            vec![
                V::Num(x.clone()),
                V::Num(b.clone()),
                s(p as f64),
                s(q as f64),
            ],
        )
        .unwrap()
        .matrix()
        .unwrap();
        for j in 0..2 {
            let mut reference = vec![Z::default(); 16 * p + 5];
            for i in 0..17 {
                for k in 0..5 {
                    reference[p * i + k] += x.get(i, j) * b.get(k, j);
                }
            }
            assert_eq!(y.rows, reference.len().div_ceil(q));
            for (i, &sample) in reference.iter().step_by(q).enumerate() {
                close(y.get(i, j), sample);
            }
            if p == 1 {
                for nfft in [3., 8., 9., 64.] {
                    let z = call(
                        "fftfilt",
                        vec![V::Num(b.clone()), V::Num(x.clone()), s(nfft)],
                    )
                    .unwrap()
                    .matrix()
                    .unwrap();
                    assert_eq!((z.rows, z.cols), (17, 2));
                    for (i, &sample) in reference.iter().take(17).enumerate() {
                        close(z.get(i, j), sample);
                    }
                }
            }
        }
    }
}

#[test]
fn fractional_and_spiral_indices_match_direct_sum_on_strided_lanes() {
    let x = V::shaped(
        vec![2, 3, 4],
        M::new(2, 12, |i, j| Z::new(j as f64, i as f64)).unwrap(),
    )
    .unwrap();
    let bins = [1.25, 2., 2.8, 1.25];
    let y = call("goertzel", vec![x.clone(), row(&bins), s(2.)]).unwrap();
    assert_eq!(y.dims(), [2, 4, 4]);
    for (i, &got) in numeric(&y).unwrap().data.iter().enumerate() {
        let bin = bins[i / 2 % 4] - 1.;
        let direct = (0..3)
            .map(|k| {
                numeric(&x).unwrap().get(i % 2, i / 8 * 3 + k)
                    * Z::from_polar(1., -TAU * bin * k as f64 / 3.)
            })
            .sum();
        close(got, direct);
    }
    let seq = row(&[1., 2., 3., 4., 5.]);
    let w = Z::new(0.8, -0.4);
    let a = Z::new(1., 0.1);
    let spiral = call("czt", vec![seq.clone(), s(7.), V::scalar(w), V::scalar(a)]).unwrap();
    for (i, &z) in numeric(&spiral).unwrap().data.iter().enumerate() {
        let direct = (0..5)
            .map(|k| w.powu(i as u32 * k) / a.powu(k) * (k + 1) as f64)
            .sum();
        close(z, direct);
    }
    let folded = call("czt", vec![seq.clone(), s(2.)]).unwrap();
    values(&folded, &[15., 3.]);
    let _ = call("goertzel", vec![seq.clone()]).unwrap();
    values(&seq, &[1., 2., 3., 4., 5.]);
}

#[test]
fn pulse_edges_and_sweep_phase_are_explicit() {
    let x = row(&[-1., -0.5, 0., 0.5, 1.]);
    values(
        &call("rectpuls", vec![x.clone()]).unwrap(),
        &[0., 1., 1., 0., 0.],
    );
    values(
        &call("tripuls", vec![x.clone(), s(2.), s(-0.5)]).unwrap(),
        &[0., 1., 2. / 3., 1. / 3., 0.],
    );
    let t = row(&[-TAU / 4., 0., TAU / 4., TAU / 2., TAU]);
    values(
        &call("square", vec![t.clone()]).unwrap(),
        &[-1., 1., 1., -1., 1.],
    );
    values(
        &call("sawtooth", vec![t, s(0.5)]).unwrap(),
        &[0., -1., 0., 1., -1.],
    );
    let z = call(
        "chirp",
        vec![
            x.clone(),
            s(1.),
            s(1.),
            s(4.),
            text("quadratic"),
            s(90.),
            text("complex"),
        ],
    )
    .unwrap();
    for (&got, t) in numeric(&z)
        .unwrap()
        .data
        .iter()
        .zip(numeric(&x).unwrap().data.iter())
    {
        close(got, Z::from_polar(1., TAU * (t.re + t.re.powi(3) + 0.25)));
    }
}

#[test]
fn invalid_shapes_parameters_and_excessive_work_are_rejected() {
    let x = row(&[1., 2., 3.]);
    let two = V::Num(M::new(2, 2, |_, _| 1.).unwrap());
    let three = V::Num(M::new(2, 3, |_, _| 1.).unwrap());
    let long = V::Num(M::new(1, 8000, |_, _| 1.).unwrap());
    for (name, args) in [
        (
            "pagemtimes",
            vec![x.clone(), text("bad"), x.clone(), text("none")],
        ),
        ("convmtx", vec![two.clone(), s(3.)]),
        ("upsample", vec![x.clone(), s(2.), s(-1.)]),
        ("downsample", vec![x.clone(), s(3.), s(3.)]),
        ("upfirdn", vec![x.clone(), x.clone(), s(1e6)]),
        ("fftfilt", vec![two.clone(), three]),
        ("goertzel", vec![x.clone(), two]),
        ("goertzel", vec![long.clone(), long]),
        ("czt", vec![x.clone(), s(2.), s(0.)]),
        ("square", vec![x.clone(), s(101.)]),
        ("tripuls", vec![x.clone(), s(1.), s(-2.)]),
        ("sawtooth", vec![x.clone(), s(-1.)]),
        (
            "chirp",
            vec![x.clone(), s(0.), s(1.), s(10.), text("logarithmic")],
        ),
    ] {
        assert!(supports(name));
        assert!(call(name, args).is_err(), "{name}");
    }
    values(&x, &[1., 2., 3.]);
}
