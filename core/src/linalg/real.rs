//! Real singular values only, for finite real matrices with at most 256
//! rows and columns. Householder reduction and implicit QR work directly
//! on the matrix and its bidiagonal form. No normal equations are formed.
use super::M;

#[inline(always)]
fn dot(a: &[f64], b: &[f64]) -> f64 {
    // Independent lanes allow vectorization without relaxed FP semantics.
    let n = a.len().min(b.len());
    let (a, ar) = a[..n].as_chunks::<4>();
    let (b, br) = b[..n].as_chunks::<4>();
    let mut acc = [0.; 4];
    for (x, y) in a.iter().zip(b) {
        for i in 0..4 {
            acc[i] += x[i] * y[i];
        }
    }
    (acc[0] + acc[2]) + (acc[1] + acc[3]) + ar.iter().zip(br).map(|(x, y)| x * y).sum::<f64>()
}

#[inline(always)]
fn add(dst: &mut [f64], src: &[f64], scale: f64) {
    for (d, x) in dst.iter_mut().zip(src) {
        *d += scale * x;
    }
}

// H = I - beta v v'. Opposite signs prevent cancellation in v[0].
fn reflector(v: &mut [f64]) -> Option<(f64, f64)> {
    let diag = -dot(v, v).sqrt().copysign(v[0]);
    if diag.abs() < 1e-100 {
        return None;
    }
    v[0] -= diag;
    Some((diag, -1. / (diag * v[0])))
}

#[cfg(test)]
pub(super) fn spectrum(m: &M) -> Option<Vec<f64>> {
    scaled_spectrum(m, super::amplitudes(m).ok()?.0)
}

pub(super) fn scaled_spectrum(m: &M, peak: f64) -> Option<Vec<f64>> {
    #[cfg(target_arch = "x86_64")]
    if std::is_x86_feature_detected!("avx2") {
        // SAFETY: the CPU and OS support AVX2. Same lane order as the portable path.
        return unsafe { spectrum_avx2(m, peak) };
    }
    spectrum_impl(m, peak)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn spectrum_avx2(m: &M, peak: f64) -> Option<Vec<f64>> {
    spectrum_impl(m, peak)
}

// Fixed-width chunks also let LLVM vectorize for NEON and wasm simd128.
#[inline(always)]
fn spectrum_impl(m: &M, peak: f64) -> Option<Vec<f64>> {
    let rows = m.rows.max(m.cols);
    let n = m.rows.min(m.cols);
    if !peak.is_normal() {
        return None;
    }
    let scale = 1. / peak;
    let mut a = if m.rows >= m.cols {
        m.data.iter().map(|z| z.re * scale).collect::<Vec<_>>()
    } else {
        (0..m.rows)
            .flat_map(|i| (0..m.cols).map(move |j| m.get(i, j).re * scale))
            .collect()
    };
    let energy = dot(&a, &a);
    let mut d = vec![0.; n];
    let mut e = [0.; 256];
    let mut row = [0.; 256];
    let mut work = [0.; 256];
    for k in 0..n {
        let (col, rest) = a[k * rows..].split_at_mut(rows);
        let v = &mut col[k..];
        let (diag, beta) = reflector(v)?;
        d[k] = diag;
        if k + 1 == n {
            break;
        }
        // Reflect the column. Gather the next row while it is still hot.
        let w = &mut row[..n - k - 1];
        for (c, x) in rest.chunks_exact_mut(rows).zip(w.iter_mut()) {
            let c = &mut c[k..];
            add(c, v, -beta * dot(c, v));
            *x = c[0];
        }
        if w.len() == 1 {
            e[k] = w[0];
            continue;
        }
        let (off, beta) = reflector(w)?;
        e[k] = off;
        // Apply the right reflector as a rank-one update, keeping both
        // traversals contiguous even for a tall input.
        let t = &mut work[..rows - k - 1];
        t.fill(0.);
        // Stream four columns into one accumulator at a time. Addition order
        // is unchanged and the short final group uses the original kernel.
        let mut blocks = rest.chunks_exact(4 * rows);
        let (weights, tail) = w.as_chunks::<4>();
        for (cols, x) in blocks.by_ref().zip(weights) {
            let (a, others) = cols.split_at(rows);
            let (b, others) = others.split_at(rows);
            let (c, d) = others.split_at(rows);
            let offset = k + 1;
            let (a, b, c, d) = (&a[offset..], &b[offset..], &c[offset..], &d[offset..]);
            for i in 0..t.len() {
                t[i] += x[0] * a[i];
                t[i] += x[1] * b[i];
                t[i] += x[2] * c[i];
                t[i] += x[3] * d[i];
            }
        }
        for (c, x) in blocks.remainder().chunks_exact(rows).zip(tail) {
            add(t, &c[k + 1..], *x);
        }
        for (c, x) in rest.chunks_exact_mut(rows).zip(w.iter()) {
            add(&mut c[k + 1..], t, -beta * x);
        }
    }
    qr(&mut d, &mut e[..n - 1])?;
    // A very small singular value, drift, or nonconvergence triggers the
    // general implementation on the untouched input, never a truncated SVD.
    let out_energy = dot(&d, &d);
    if !out_energy.is_finite() || (out_energy - energy).abs() > 5e-14 * energy {
        return None;
    }
    let floor = energy.sqrt() * 1e-8;
    for v in &mut d {
        if v.abs() < floor {
            return None;
        }
        *v = v.abs() * peak;
    }
    Some(d)
}

fn qr(d: &mut [f64], e: &mut [f64]) -> Option<()> {
    let mut hi = d.len() - 1;
    let mut budget = 32 * d.len();
    while hi > 0 {
        let mut lo = hi;
        while lo > 0 && e[lo - 1].abs() > f64::EPSILON * (d[lo - 1].abs() + d[lo].abs()) {
            lo -= 1;
        }
        if lo == hi {
            hi -= 1;
            continue;
        }
        budget = budget.checked_sub(1)?;
        // Wilkinson shift from the last two columns of the active block.
        let a = d[hi - 1] * d[hi - 1]
            + if hi - lo > 1 {
                e[hi - 2] * e[hi - 2]
            } else {
                0.
            };
        let b = d[hi - 1] * e[hi - 1];
        let c = d[hi] * d[hi] + e[hi - 1] * e[hi - 1];
        let delta = (a - c) * 0.5;
        let divisor = delta + (delta * delta + b * b).sqrt().copysign(delta);
        if divisor == 0. {
            return None;
        }
        let shift = c - b * b / divisor;
        let mut x = d[lo] * d[lo] - shift;
        let mut y = d[lo] * e[lo];
        for i in lo..hi {
            // Alternating right and left Givens rotations chase one
            // off-band element. Never construct full orthogonal factors.
            let r = (x * x + y * y).sqrt();
            if r < 1e-100 {
                return None;
            }
            if i > lo {
                e[i - 1] = r;
            }
            let inv = 1. / r;
            let (cos, sin) = (x * inv, y * inv);
            let top = cos * d[i] + sin * e[i];
            let right = cos * e[i] - sin * d[i];
            let bottom = sin * d[i + 1];
            let tail = cos * d[i + 1];
            let radius = (top * top + bottom * bottom).sqrt();
            if radius < 1e-100 {
                return None;
            }
            let inv = 1. / radius;
            let (cos, sin) = (top * inv, bottom * inv);
            d[i] = radius;
            e[i] = cos * right + sin * tail;
            d[i + 1] = cos * tail - sin * right;
            if i + 1 < hi {
                x = e[i];
                y = sin * e[i + 1];
                e[i + 1] *= cos;
            }
        }
    }
    Some(())
}
