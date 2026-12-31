//! Real companion matrices are already upper Hessenberg. Preserve their
//! structure through a Francis double shift and read roots in deflation order.
use super::{DMatrix, Z};

// Diagonal similarity with powers of two preserves the nonzero pattern.
// Ignore the diagonal since the transformation leaves it unchanged.
fn balance(h: &mut DMatrix<f64>) {
    let n = h.nrows();
    for _ in 0..32 {
        let mut moved = false;
        for i in 0..n {
            let mut row = 0.0_f64;
            let mut col = 0.0_f64;
            for j in 0..n {
                if i != j {
                    row = row.hypot(h[(i, j)]);
                    col = col.hypot(h[(j, i)]);
                }
            }
            if row == 0. || col == 0. || !(row + col).is_finite() {
                continue;
            }
            let mut factor = 1.;
            let before = row + col;
            while col < 0.5 * row && factor < 1e100 {
                col *= 2.;
                row *= 0.5;
                factor *= 2.;
            }
            while row <= 0.5 * col && factor > 1e-100 {
                col *= 0.5;
                row *= 2.;
                factor *= 0.5;
            }
            if row + col < 0.95 * before {
                for j in 0..n {
                    if i != j {
                        h[(i, j)] /= factor;
                        h[(j, i)] *= factor;
                    }
                }
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
}

// Apply a real Householder transformation to the active diagonal block
// from both sides. The bulge has height three except at the last column.
fn chase(h: &mut DMatrix<f64>, lo: usize, end: usize, mut v: [f64; 3]) -> Option<()> {
    for k in lo..end - 1 {
        let len = (end - k).min(3);
        if k != lo {
            for j in 0..len {
                v[j] = h[(k + j, k - 1)];
            }
        }
        let v = &mut v[..len];
        let norm = v.iter().fold(0.0_f64, |s, &x| s.hypot(x));
        if !norm.is_finite() || norm == 0. {
            return None;
        }
        let beta = -norm.copysign(v[0]);
        let tau = (beta - v[0]) / beta;
        let divisor = v[0] - beta;
        v[0] = 1.;
        for x in &mut v[1..] {
            *x /= divisor;
        }
        if k != lo {
            h[(k, k - 1)] = beta;
            for t in 1..len {
                h[(k + t, k - 1)] = 0.;
            }
        }
        for j in k..end {
            let s = tau * (0..len).map(|t| v[t] * h[(k + t, j)]).sum::<f64>();
            for t in 0..len {
                h[(k + t, j)] -= s * v[t];
            }
        }
        for i in lo..end.min(k + len + 1) {
            let s = tau * (0..len).map(|t| h[(i, k + t)] * v[t]).sum::<f64>();
            for t in 0..len {
                h[(i, k + t)] -= s * v[t];
            }
        }
    }
    Some(())
}

fn residual(c: &DMatrix<f64>, root: Z) -> bool {
    // Horner evaluation of p and its absolute coefficient majorant. Invert
    // outside the unit circle to avoid powers of large roots.
    let n = c.nrows();
    let reciprocal = root.norm() > 1.;
    let z = if reciprocal { Z::from(1.) / root } else { root };
    let mut p = Z::default();
    let mut bound = 0.;
    for i in 0..=n {
        let j = if reciprocal { n - i } else { i };
        let a = if j == 0 { 1. } else { -c[(0, j - 1)] };
        p = p * z + a;
        bound = bound * z.norm() + a.abs();
    }
    p.is_finite() && bound.is_finite() && p.norm() <= 256. * n as f64 * f64::EPSILON * bound
}

pub(super) fn spectrum(c: &DMatrix<f64>) -> Option<Vec<Z>> {
    let n = c.nrows();
    // Use the general Schur path for extreme coefficients or when a
    // deflation stalls. No partial decomposition ever escapes this routine.
    if n < 3
        || c.iter()
            .any(|x| *x != 0. && !(1e-100..=1e100).contains(&x.abs()))
    {
        return None;
    }
    let mut h = c.clone();
    balance(&mut h);
    let mut roots = vec![Z::default(); n];
    let mut end = n;
    let mut steps = 0usize;
    while end > 0 {
        let j = end - 1;
        let mut lo = j;
        while lo > 0 {
            let scale = h[(lo - 1, lo - 1)].abs() + h[(lo, lo)].abs();
            if h[(lo, lo - 1)].abs() <= f64::EPSILON * scale {
                h[(lo, lo - 1)] = 0.;
                break;
            }
            lo -= 1;
        }
        if lo == j {
            roots[j] = Z::from(h[(j, j)]);
            end -= 1;
            steps = 0;
            continue;
        }
        let i = j - 1;
        let (a, b, cc, d) = (h[(i, i)], h[(i, j)], h[(j, i)], h[(j, j)]);
        let center = (a + d) * 0.5;
        let half = (a - d) * 0.5;
        let disc = half * half + b * cc;
        if lo == i {
            if disc < 0. {
                roots[i] = Z::new(center, (-disc).sqrt());
                roots[j] = roots[i].conj();
            } else {
                let offset = half + disc.sqrt().copysign(half);
                let correction = if offset == 0. { 0. } else { b * cc / offset };
                roots[i] = Z::from(a + correction);
                roots[j] = Z::from(d - correction);
            }
            end -= 2;
            steps = 0;
            continue;
        }
        steps += 1;
        if steps > 64 {
            return None;
        }
        // Complex shifts use both conjugates. For two real shifts, repeat
        // the one closest to the trailing diagonal to speed deflation.
        let (shift, imag2) = if steps.is_multiple_of(10) {
            // Exceptional Francis shift breaks zero-shift cycles of even
            // polynomials. Alternate the ends of the active block to
            // avoid repeating the same exceptional shift on long cycles.
            let (origin, span) = if steps.is_multiple_of(20) {
                (d, cc.abs() + h[(i, i - 1)].abs())
            } else {
                (
                    h[(lo, lo)],
                    h[(lo + 1, lo)].abs() + h[(lo + 2, lo + 1)].abs(),
                )
            };
            (origin + 0.75 * span, 0.4375 * span * span)
        } else if disc < 0. {
            (center, -disc)
        } else {
            (center - disc.sqrt().copysign(half), 0.)
        };
        let x = h[(lo, lo)] - shift;
        let y = h[(lo + 1, lo)];
        let first = [
            x * x + imag2 + h[(lo, lo + 1)] * y,
            y * (x + (h[(lo + 1, lo + 1)] - shift)),
            y * h[(lo + 2, lo + 1)],
        ];
        chase(&mut h, lo, end, first)?;
    }
    roots
        .iter()
        .all(|&r| r.is_finite() && residual(c, r))
        .then_some(roots)
}
