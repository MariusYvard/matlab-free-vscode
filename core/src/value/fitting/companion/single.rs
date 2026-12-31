//! Real Francis iteration in single precision. Close eigenvalues can
//! separate differently even when the input coefficients are identical.
use super::{DMatrix, Z};

fn length(x: f32, y: f32) -> f32 {
    let high = x.abs().max(y.abs());
    if high == 0. {
        return 0.;
    }
    let ratio = x.abs().min(y.abs()) / high;
    high * (1. + ratio * ratio).sqrt()
}

// Equalize the two diagonal entries by a real plane rotation before
// extracting the imaginary part. This avoids direct cancellation in the
// discriminant of a highly nonnormal two-by-two block.
fn pair([a, b, c, d]: [f32; 4]) -> [Z; 2] {
    let half = (a - d) * 0.5;
    let disc = half * half + b * c;
    let scale = half.abs().max(b.abs()).max(c.abs());
    if disc > 4. * f32::EPSILON * scale * scale {
        let q = half + disc.sqrt().copysign(half);
        let x = if q == 0. { 0. } else { b * c / q };
        return [Z::from(f64::from(a + x)), Z::from(f64::from(d - x))];
    }
    let tilt = b + c;
    let radius = length(tilt, a - d);
    let (cs, sn) = if radius == 0. {
        (1., 0.)
    } else {
        let cs = (0.5 * (1. + tilt.abs() / radius)).sqrt();
        (cs, -(half / (radius * cs)) * 1_f32.copysign(tilt))
    };
    let x = a * cs + b * sn;
    let y = b * cs - a * sn;
    let u = c * cs + d * sn;
    let v = d * cs - c * sn;
    let top = y * cs + v * sn;
    let bottom = u * cs - x * sn;
    let re = 0.5 * ((x * cs + u * sn) + (v * cs - y * sn));
    let im = top.abs().sqrt() * bottom.abs().sqrt();
    if top * bottom >= 0. {
        let delta = im.copysign(top);
        return [
            Z::from(f64::from(re + delta)),
            Z::from(f64::from(re - delta)),
        ];
    }
    let value = Z::new(f64::from(re), f64::from(im));
    [value, value.conj()]
}

fn shift([a, b, c, d]: [f32; 4]) -> (f32, f32) {
    let scale = a.abs() + b.abs() + c.abs() + d.abs();
    if scale == 0. {
        return (0., 0.);
    }
    let [a, b, c, d] = [a, b, c, d].map(|x| x / scale);
    let center = (a + d) * 0.5;
    let det = (a - center) * (d - center) - b * c;
    let delta = det.abs().sqrt();
    if det >= 0. {
        return (center * scale, delta * scale);
    }
    let (low, high) = (center - delta, center + delta);
    let near = if (high - d).abs() <= (low - d).abs() {
        high
    } else {
        low
    };
    (near * scale, 0.)
}

fn split(h: &DMatrix<f32>, i: usize) -> bool {
    let (a, b, c, d) = (
        h[(i - 1, i - 1)],
        h[(i - 1, i)].abs(),
        h[(i, i - 1)].abs(),
        h[(i, i)],
    );
    if c == 0. {
        return true;
    }
    // Protect close eigenvalues: also compare the off-diagonal product
    // with the scale of the separation of the two diagonal entries.
    c <= f32::EPSILON * (a.abs() + d.abs()) && b * c <= f32::EPSILON * d.abs() * (a - d).abs()
}

fn step(h: &mut DMatrix<f32>, lo: usize, end: usize, (s, t): (f32, f32)) -> Option<()> {
    let mut start = lo;
    let mut v = [0.; 3];
    for k in (lo..end - 2).rev() {
        let a = h[(k, k)];
        let d = h[(k + 1, k + 1)];
        let x = a - s;
        let y = h[(k + 1, k)];
        let den = x.abs() + t + y.abs();
        let w = y / den;
        let trial = [
            w * h[(k, k + 1)] + x * (x / den) + t * (t / den),
            w * (a + d - s - s),
            w * h[(k + 2, k + 1)],
        ];
        let norm = trial.iter().map(|x| x.abs()).sum::<f32>();
        if norm == 0. || !norm.is_finite() {
            return None;
        }
        v = trial.map(|x| x / norm);
        // Start lower when the first rotation would discard at most
        // a rounding error in the preceding column.
        if k == lo
            || h[(k, k - 1)].abs() * (v[1].abs() + v[2].abs())
                <= f32::EPSILON * v[0].abs() * (h[(k - 1, k - 1)].abs() + a.abs() + d.abs())
        {
            start = k;
            break;
        }
    }
    for k in start..end - 1 {
        let n = (end - k).min(3);
        if k > start {
            for j in 0..n {
                v[j] = h[(k + j, k - 1)];
            }
        }
        let tail = length(v[1], if n == 3 { v[2] } else { 0. });
        if tail == 0. {
            continue;
        }
        let beta = -length(v[0], tail).copysign(v[0]);
        let tau = (beta - v[0]) / beta;
        let inv = 1. / (v[0] - beta);
        if !inv.is_finite() {
            return None;
        }
        v[0] = 1.;
        for x in &mut v[1..n] {
            *x *= inv;
        }
        let weights = v.map(|x| tau * x);
        if k > start {
            h[(k, k - 1)] = beta;
            for j in 1..n {
                h[(k + j, k - 1)] = 0.;
            }
        } else if start > lo {
            h[(k, k - 1)] *= 1. - tau;
        }
        for j in k..end {
            let dot = (0..n).map(|i| v[i] * h[(k + i, j)]).sum::<f32>();
            for i in 0..n {
                h[(k + i, j)] -= dot * weights[i];
            }
        }
        for i in lo..end.min(k + n + 1) {
            let dot = (0..n).map(|j| v[j] * h[(i, k + j)]).sum::<f32>();
            for j in 0..n {
                h[(i, k + j)] -= dot * weights[j];
            }
        }
    }
    Some(())
}

pub(super) fn spectrum(c: &DMatrix<f64>) -> Option<Vec<Z>> {
    let n = c.nrows();
    if n < 3
        || c.iter()
            .any(|x| *x != 0. && !(1e-12..=1e12).contains(&x.abs()))
    {
        return None;
    }
    let mut balanced = c.clone();
    super::balance(&mut balanced);
    let mut h = balanced.map(|x| x as f32);
    let mut roots = vec![Z::default(); n];
    let mut end = n;
    let mut steps = 0usize;
    while end > 0 {
        let j = end - 1;
        let mut lo = j;
        while lo > 0 && !split(&h, lo) {
            lo -= 1;
        }
        if lo > 0 {
            h[(lo, lo - 1)] = 0.;
        }
        if lo == j {
            roots[j] = Z::from(f64::from(h[(j, j)]));
            end -= 1;
            steps = 0;
            continue;
        }
        let i = j - 1;
        let block = [h[(i, i)], h[(i, j)], h[(j, i)], h[(j, j)]];
        if lo == i {
            let [u, v] = pair(block);
            roots[i] = u;
            roots[j] = v;
            end -= 2;
            steps = 0;
            continue;
        }
        if steps >= 64 {
            return None;
        }
        // Use the ordinary shift for ten full unsuccessful iterations.
        let shifts = if steps > 0 && steps.is_multiple_of(10) {
            let span = h[(j, i)].abs() + h[(i, i - 1)].abs();
            let origin = h[(j, j)] + 0.75 * span;
            shift([origin, -0.4375 * span, span, origin])
        } else {
            shift(block)
        };
        step(&mut h, lo, end, shifts)?;
        steps += 1;
    }
    // Bound the backward error in the actual working precision.
    let tol = 8. * n as f64 * f64::from(f32::EPSILON);
    roots
        .iter()
        .all(|&z| super::evaluate(c, z).is_some_and(|v| v.p.norm() <= tol * v.bound))
        .then_some(roots)
}
