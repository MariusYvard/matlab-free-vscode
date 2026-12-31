//! Short real matrices. Reduce in input precision. Use the exterior square
//! to recover the two small singular values without subtracting close norms.
use super::{DMatrix, M, SVD};

macro_rules! bidiagonal {
    ($name:ident, $ty:ty) => {
        fn $name(m: &M) -> [f64; 5] {
            fn reflector(v: &mut [$ty]) -> ($ty, $ty) {
                let tail = v[1..].iter().map(|x| x * x).sum::<$ty>().sqrt();
                if tail == 0. {
                    return (v[0], 0.);
                }
                let large = v[0].abs().max(tail);
                let ratio = v[0].abs().min(tail) / large;
                let beta = -(large * (1. + ratio * ratio).sqrt()).copysign(v[0]);
                let tau = (beta - v[0]) / beta;
                let scale = 1. / (v[0] - beta);
                for x in &mut v[1..] {
                    *x *= scale;
                }
                (beta, tau)
            }

            fn left(x: &[$ty], tau: $ty, y: &mut [$ty]) {
                // Keep the scalar rounding policy of pair.rs on both sides.
                // A fused update can turn a zero pivot into a small nonzero.
                let dot = x[1..].iter().zip(&y[1..]).fold(y[0], |s, (a, b)| s + a * b);
                let update = -tau * dot;
                y[0] += update;
                for (&v, z) in x[1..].iter().zip(&mut y[1..]) {
                    *z += update * v;
                }
            }

            let n = m.rows.max(m.cols);
            let col = |j| {
                (0..n)
                    .map(|i| {
                        let z = if m.cols == 3 {
                            m.get(i, j)
                        } else {
                            m.get(j, i)
                        };
                        z.re as $ty
                    })
                    .collect::<Vec<_>>()
            };
            let (mut x, mut y, mut z) = (col(0), col(1), col(2));
            let (a, t) = reflector(&mut x);
            left(&x, t, &mut y);
            left(&x, t, &mut z);

            let mut row = [y[0], z[0]];
            let (b, t) = reflector(&mut row);
            let v = row[1];
            for i in 1..n {
                let dot = y[i] + v * z[i];
                y[i] -= t * dot;
                z[i] -= (t * v) * dot;
            }
            let (c, t) = reflector(&mut y[1..]);
            left(&y[1..], t, &mut z[1..]);
            let e = z[2..].iter().fold(0. as $ty, |r, &v| r.hypot(v));
            [a, b, c, z[1], e].map(f64::from)
        }
    };
}
bidiagonal!(single, f32);
bidiagonal!(double, f64);

fn largest(values: [f64; 9]) -> Option<f64> {
    let a = DMatrix::from_row_slice(3, 3, &values);
    Some(
        SVD::try_new_unordered(a, false, false, 4. * f64::EPSILON, 128)?
            .singular_values
            .max(),
    )
}

pub(super) fn spectrum(m: &M) -> Option<Vec<f64>> {
    if m.rows.min(m.cols) != 3 {
        return None;
    }
    // Leave room for the squared norms and the products of three entries.
    let safe = if m.single { 1e-12..=1e12 } else { 1e-65..=1e65 };
    if m.data
        .iter()
        .any(|z| z.re != 0. && !safe.contains(&z.re.abs()))
    {
        return None;
    }
    let [a, b, c, d, e] = if m.single { single(m) } else { double(m) };
    let first = largest([a, b, 0., 0., c, d, 0., 0., e])?;
    if first == 0. {
        return None;
    }
    // For bidiagonal B there is no cancellation in its cofactors.
    // ||adj(B)||₂ = σ₁ σ₂ and |det(B)| = σ₁ σ₂ σ₃, also for singular B.
    let area = largest([c * e, -b * e, b * d, 0., a * e, -a * d, 0., 0., a * c])?;
    let second = area / first;
    let last = if area == 0. {
        0.
    } else {
        (a * c * e).abs() / area
    };
    let norm2 = m.data.iter().map(|z| z.re * z.re).sum::<f64>();
    let error = (first * first + second * second + last * last - norm2).abs();
    let eps = if m.single {
        f64::from(f32::EPSILON)
    } else {
        f64::EPSILON
    };
    (error <= 64. * eps * norm2).then_some(vec![first, second, last])
}
