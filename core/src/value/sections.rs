//! Digital filters in descending powers of z. Keep second-order sections
//! separate for root extraction and stability to avoid ill-conditioned
//! high-degree polynomials unless coefficients are explicitly requested.
use super::{
    construct::{dense, vector},
    Data as V, Matrix as M, Result, Z,
};
use crate::matrix::MAX;

const ORDER: usize = 4096;

pub(super) fn checked(value: &V) -> Result<&M> {
    let m = dense(value)?;
    if m.logical
        || m.cols != 6
        || (0..m.rows).any(|i| m.get(i, 3) != Z::from(1.))
        || m.data.iter().any(|z| !z.is_finite())
    {
        return Err("Sections finies [b0 b1 b2 1 a1 a2] attendues".into());
    }
    Ok(m)
}

fn output(coeff: &[Z], column: bool, single: bool) -> Result<V> {
    if coeff.is_empty() {
        return Ok(V::Empty);
    }
    let (r, c) = if column {
        (coeff.len(), 1)
    } else {
        (1, coeff.len())
    };
    Ok(V::Num(M::new(r, c, |i, j| coeff[i + j])?.precision(single)))
}

// Descending updates keep the previous coefficients intact during convolution.
fn multiply(poly: &mut Vec<Z>, factor: &[Z]) {
    poly.resize(poly.len() + factor.len() - 1, Z::default());
    for i in (0..poly.len()).rev() {
        poly[i] = factor
            .iter()
            .take(i + 1)
            .enumerate()
            .map(|(j, &a)| a * poly[i - j])
            .sum();
    }
}

fn triplet(m: &M, i: usize, start: usize) -> [Z; 3] {
    std::array::from_fn(|j| m.get(i, start + j))
}

fn divide(x: Z, y: Z) -> Z {
    let scale = y.re.abs().max(y.im.abs());
    (x / scale) / (y / scale)
}

// Compute the larger quadratic numerator first, then recover the smaller
// root from the product. This avoids cancellation for separated roots.
fn roots([a, b, c]: [Z; 3], out: &mut Vec<Z>) -> Z {
    if a == Z::default() {
        if b == Z::default() {
            return c;
        }
        out.push(divide(-c, b));
        return b;
    }
    let scale = [a, b, c]
        .into_iter()
        .map(|z| z.re.abs().max(z.im.abs()))
        .fold(0., f64::max);
    let (u, v, w) = (a / scale, b / scale, c / scale);
    let d = (v * v - u * w * 4.).sqrt();
    let q = if (v.conj() * d).re >= 0. {
        -(v + d) * 0.5
    } else {
        (d - v) * 0.5
    };
    if q == Z::default() {
        out.extend([Z::default(); 2]);
    } else {
        out.extend([divide(q, u), divide(w, q)]);
    }
    a
}

pub(crate) fn sections(name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let single = args.iter().any(|v| matches!(v,V::Num(m) if m.single));
    if nout > if name == "sos2zp" { 3 } else { 2 } {
        return Err(format!("{name} : trop de sorties"));
    }
    if name == "zp2tf" {
        return from_roots(&args, nout, single);
    }
    let gain = match args.as_slice() {
        [_] => 1.,
        [_, V::Num(g)] if !g.logical => g.number()?,
        _ => {
            return Err(format!(
                "{name} : sections et gain réel facultatif attendus"
            ))
        }
    };
    let s = checked(&args[0])?;
    if !gain.is_finite() {
        return Err("Gain non fini".into());
    }
    let mut result = Vec::new();
    if name == "sos2tf" {
        if s.rows > ORDER / 2 {
            return Err("Ordre de filtre trop élevé".into());
        }
        for start in [0, 3].into_iter().take(nout.max(1)) {
            let mut poly = vec![Z::from(if start == 0 { gain } else { 1. })];
            for i in 0..s.rows {
                multiply(&mut poly, &triplet(s, i, start));
            }
            result.push(output(&poly, false, single)?);
        }
    } else {
        let mut k = Z::from(gain);
        let mut z = Vec::with_capacity(2 * s.rows);
        let mut p = Vec::with_capacity(2 * s.rows);
        for i in 0..s.rows {
            k *= roots(triplet(s, i, 0), &mut z);
            if nout >= 2 {
                roots(triplet(s, i, 3), &mut p);
            }
        }
        result.push(output(&z, true, single)?);
        if nout >= 2 {
            result.push(output(&p, true, single)?);
        }
        if nout >= 3 {
            result.push(output(&[k], false, single)?);
        }
    }
    Ok(result)
}

fn columns(value: &V) -> Result<(usize, usize, &[Z])> {
    match value {
        V::Empty | V::EmptyRow => Ok((0, 1, &[])),
        V::Num(m) if !m.logical => Ok((m.rows, m.cols, &m.data)),
        _ => Err("Matrice de racines attendue".into()),
    }
}

fn polynomial(roots: &[Z], gain: f64, allow_inf: bool, single: bool) -> Result<Vec<Z>> {
    let mut factors = roots.to_vec();
    if allow_inf {
        factors.retain(|z| *z != Z::from(f64::INFINITY));
    }
    if factors.iter().any(|z| !z.is_finite()) {
        return Err("Racine invalide".into());
    }
    let mut poly = vec![Z::from(gain)];
    let eps = if single {
        f32::EPSILON as f64
    } else {
        f64::EPSILON
    };
    while let Some(z) = factors.pop() {
        if z.im == 0. {
            multiply(&mut poly, &[Z::from(1.), -z]);
        } else {
            let tol = 64. * eps * z.norm();
            let j = factors
                .iter()
                .position(|v| (z.conj() - *v).norm() <= tol)
                .ok_or("Racines complexes conjuguées attendues")?;
            factors.swap_remove(j);
            multiply(
                &mut poly,
                &[Z::from(1.), Z::from(-2. * z.re), Z::from(z.norm_sqr())],
            );
        }
    }
    Ok(poly)
}

fn from_roots(args: &[V], nout: usize, single: bool) -> Result<Vec<V>> {
    let [zeros, poles, gain] = args else {
        return Err("zp2tf : zéros, pôles et gains attendus".into());
    };
    let (nz, channels, z) = columns(zeros)?;
    let (np, count, p) = columns(poles)?;
    let k = dense(gain)?;
    if count != 1
        || k.logical
        || k.cols != 1
        || k.rows != channels
        || k.data.iter().any(|z| !z.is_finite() || z.im != 0.)
    {
        return Err("Pôles en colonne et un gain réel par sortie attendus".into());
    }
    let order = np.max(nz);
    if order > ORDER || channels > MAX / (order + 1) || channels > 32_000_000 / (nz + 1).pow(2) {
        return Err("Budget de calcul du filtre dépassé".into());
    }
    let a = polynomial(p, 1., false, single)?;
    let mut b = M::new(channels, order + 1, |_, _| 0.)?;
    for i in 0..channels {
        let row = polynomial(&z[i * nz..(i + 1) * nz], k.get(i, 0).re, true, single)?;
        for (j, value) in row.into_iter().rev().enumerate() {
            b.data[(order - j) * channels + i] = value;
        }
    }
    let mut result = vec![V::Num(b.precision(single))];
    if nout >= 2 {
        result.push(output(&a, false, single)?);
    }
    Ok(result)
}

// Schur recursion: the last reflection must lie strictly inside the
// unit disk. Normalize at each deflation to avoid cumulative scaling.
fn schur(a: &[Z]) -> Result<bool> {
    if a[0] == Z::default() {
        return Err("Premier coefficient du dénominateur nul".into());
    }
    if a.len() > ORDER + 1 {
        return Err("Ordre de filtre trop élevé".into());
    }
    let mut current = a.to_vec();
    let mut next = vec![Z::default(); a.len()];
    for n in (1..a.len()).rev() {
        if current[n].norm() >= current[0].norm() {
            return Ok(false);
        }
        let scale = current[0].norm();
        let reflect = divide(current[n], current[0].conj());
        for j in 0..n {
            next[j] = current[j] / scale - reflect * (current[n - j].conj() / scale);
        }
        std::mem::swap(&mut current, &mut next);
    }
    Ok(true)
}

pub(super) fn stable(args: &[V]) -> Result<V> {
    if args.len() == 1 {
        let s = checked(&args[0])?;
        for i in 0..s.rows {
            if !schur(&triplet(s, i, 3))? {
                return Ok(V::boolean(false));
            }
        }
        return Ok(V::boolean(true));
    }
    let (b, a) = (vector(&args[0])?, vector(&args[1])?);
    if a.logical || b.logical || a.data.iter().chain(b.data.iter()).any(|z| !z.is_finite()) {
        return Err("Coefficients finis attendus".into());
    }
    Ok(V::boolean(schur(&a.data)?))
}
