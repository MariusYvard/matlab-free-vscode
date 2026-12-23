//! Orthonormal cosine transforms. Each axis uses one plan and a scratch
//! lane shared by all columns, rows or pages. Complex inputs stay linear.
use super::{with_plan, Z};
use crate::Result;

pub(super) fn transform(
    data: &mut [Z],
    stride: usize,
    n: usize,
    kind: usize,
    real: bool,
) -> Result<()> {
    if kind == 1 && n == 1 {
        return Err("La DCT de type 1 exige au moins deux valeurs".into());
    }
    if n == 1 {
        return Ok(());
    }
    let len = match kind {
        1 => 2 * (n - 1),
        4 => 2 * n,
        _ => n,
    };
    let scale = (2. / n as f64).sqrt();
    let root = (n as f64).sqrt();
    // DCT-IV takes odd frequencies of a zero-padded DCT-II of length 2n.
    let bin = |k| if kind == 4 { 2 * k + 1 } else { k };
    let rotations: Vec<_> = if kind == 1 {
        Vec::new()
    } else {
        (0..n)
            .map(|k| {
                Z::from_polar(
                    1.,
                    -std::f64::consts::FRAC_PI_2 * bin(k) as f64 / len as f64,
                )
            })
            .collect()
    };
    let pos = |i: usize| {
        if i.is_multiple_of(2) {
            i / 2
        } else {
            len - 1 - i / 2
        }
    };
    let output = |v: Z| if real { Z::from(v.re) } else { v };
    let mut work = vec![Z::default(); len];
    with_plan(len, kind == 3, |plan| {
        for page in data.chunks_exact_mut(stride * n) {
            for offset in 0..stride {
                let lane = &mut page[offset..];
                match kind {
                    1 => {
                        // Reflect the interior samples. The two endpoints
                        // occur once and have distinct unitary weights.
                        let edge = |i| {
                            if i == 0 || i == n - 1 {
                                std::f64::consts::SQRT_2
                            } else {
                                1.
                            }
                        };
                        for k in 0..n {
                            work[k] = lane[k * stride] * edge(k);
                        }
                        for k in 1..n - 1 {
                            work[len - k] = work[k];
                        }
                        plan.run(&mut work);
                        for k in 0..n {
                            lane[k * stride] = output(work[k] / ((len as f64).sqrt() * edge(k)));
                        }
                    }
                    3 => {
                        // Rebuild the complex spectrum before unpermuting.
                        work[0] = lane[0] * root;
                        for k in 1..n {
                            let b = lane[(n - k) * stride];
                            work[k] = (lane[k * stride] + Z::new(b.im, -b.re))
                                * rotations[k].conj()
                                / scale;
                        }
                        plan.run(&mut work);
                        for k in 0..n {
                            lane[k * stride] = output(work[pos(k)] / n as f64);
                        }
                    }
                    _ => {
                        if kind == 4 {
                            work.fill(Z::default());
                        }
                        // Even samples in order followed by reversed odd samples.
                        for k in 0..n {
                            work[pos(k)] = lane[k * stride];
                        }
                        plan.run(&mut work);
                        for k in 0..n {
                            let q = bin(k);
                            let left = work[q] * rotations[k];
                            let value = if q == 0 {
                                left / root
                            } else if real {
                                left * scale
                            } else {
                                (left + work[len - q] * rotations[k].conj()) * (0.5 * scale)
                            };
                            lane[k * stride] = output(value);
                        }
                    }
                }
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cosine_types_match_cosine_sums_including_complex_lanes() {
        for n in [2, 3, 7, 8, 31, 128] {
            let input: Vec<_> = (0..n)
                .map(|k| Z::new((k as f64).cos(), (k as f64 / 3.).sin()))
                .collect();
            for kind in 1..=4 {
                let mut out = input.clone();
                transform(&mut out, 1, n, kind, false).unwrap();
                let denom = if kind == 1 { n - 1 } else { n } as f64;
                let edge = |i| {
                    if i == 0 || i == n - 1 {
                        std::f64::consts::FRAC_1_SQRT_2
                    } else {
                        1.
                    }
                };
                for (k, y) in out.iter().enumerate() {
                    let mut reference = Z::default();
                    for (j, x) in input.iter().enumerate() {
                        let u = j as f64 + if matches!(kind, 2 | 4) { 0.5 } else { 0. };
                        let v = k as f64 + if matches!(kind, 3 | 4) { 0.5 } else { 0. };
                        let weight = match kind {
                            1 => edge(j) * edge(k),
                            2 if k == 0 => std::f64::consts::FRAC_1_SQRT_2,
                            3 if j == 0 => std::f64::consts::FRAC_1_SQRT_2,
                            _ => 1.,
                        };
                        reference += *x * (std::f64::consts::PI * u * v / denom).cos() * weight;
                    }
                    assert!(
                        (*y - reference * (2. / denom).sqrt()).norm() < 2e-12,
                        "type={kind} n={n} bin={k}"
                    );
                }
                let inverse = if matches!(kind, 2 | 3) {
                    5 - kind
                } else {
                    kind
                };
                transform(&mut out, 1, n, inverse, false).unwrap();
                assert!(out
                    .iter()
                    .zip(&input)
                    .all(|(x, y)| (*x - *y).norm() < 1e-12));
            }
        }
    }

    #[test]
    fn invalid_lengths_signatures_and_types_do_not_change_inputs() {
        let mut s = crate::Session::default();
        s.run("A=reshape(1:24,2,3,4); B=A;").unwrap();
        for code in [
            "dct(A,0)",
            "dct(A,[],17)",
            "dct2(A)",
            "idct2(1,[2 3 4])",
            "dct(1,'Type',1)",
            "dct(1:7,'Type',5)",
            "idct(1:7,'Type',0)",
            "dftmtx(1001)",
            "dctmtx(1001)",
            "interpft(A,[])",
            "interpft(A,1e6,3)",
        ] {
            assert!(s.run(code).is_err(), "{code}");
        }
        let crate::value::Data::Tensor(_, a) = &s.vars["A"] else {
            panic!()
        };
        let crate::value::Data::Tensor(_, b) = &s.vars["B"] else {
            panic!()
        };
        assert_eq!(a.data.as_ptr(), b.data.as_ptr());
    }
}
