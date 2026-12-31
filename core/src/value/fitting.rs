//! Polynomial and geometric operations on dense values.
use super::{
    construct::{dense, vector},
    Data as V, Matrix as M, Result, Z,
};
use nalgebra::{linalg::Schur, DMatrix, DVector};
mod companion;

fn row(values: &[Z]) -> Result<V> {
    Ok(V::Num(M::new(1, values.len(), |_, i| values[i])?))
}
fn polynomial(x: &M) -> Result<V> {
    if x.logical && x.rows == x.cols {
        return Err("Matrice numérique attendue".into());
    }
    if x.rows.min(x.cols) == 1 {
        if x.data.len() > 2048 {
            return Err("Polynôme trop long".into());
        }
        let mut c = vec![Z::from(1.)];
        for &root in x.data.iter().filter(|z| z.is_finite()) {
            c.push(Z::default());
            for j in (1..c.len()).rev() {
                let delta = root * c[j - 1];
                c[j] -= delta
            }
        }
        return row(&c);
    }
    // Faddeev-LeVerrier, bounded to small characteristic polynomials.
    let n = x.rows;
    if n != x.cols || n > 40 {
        return Err("Matrice carrée de taille ≤ 40 attendue".into());
    }
    let a = DMatrix::from_column_slice(n, n, &x.data);
    let mut b = DMatrix::<Z>::identity(n, n);
    let mut c = vec![Z::from(1.)];
    for k in 1..=n {
        b = &a * b;
        let z = -b.trace() / k as f64;
        for i in 0..n {
            b[(i, i)] += z
        }
        c.push(z)
    }
    row(&c)
}
fn fit(args: &[V]) -> Result<V> {
    let x = vector(&args[0])?.real_data()?;
    let y = vector(&args[1])?;
    let deg = args[2].clone().number()?;
    if deg.fract() != 0.
        || !(0.0..=32.).contains(&deg)
        || deg >= x.len() as f64
        || y.data.len() != x.len()
        || x.len() > 1_000_000 / (deg as usize + 1)
        || x.iter().any(|v| !v.is_finite())
        || y.data.iter().any(|v| !v.is_finite())
    {
        return Err("polyfit attend des vecteurs finis appariés et un degré de 0 à 32 inférieur au nombre de points".into());
    }
    let n = deg as usize + 1;
    let design = DMatrix::from_fn(x.len(), n, |i, j| x[i].powi((n - 1 - j) as i32));
    if design.iter().any(|v| !v.is_finite()) {
        return Err("Base polynomiale hors domaine".into());
    }
    let (q, r) = design.qr().unpack();
    let solve = |imag: bool| -> Result<_> {
        let rhs = DVector::from_iterator(
            x.len(),
            y.data.iter().map(|z| if imag { z.im } else { z.re }),
        );
        r.solve_upper_triangular(&(q.transpose() * rhs))
            .ok_or_else(|| "Ajustement singulier".into())
    };
    let re = solve(false)?;
    let im = if y.complex() {
        Some(solve(true)?)
    } else {
        None
    };
    Ok(V::Num(M::new(1, n, |_, i| {
        Z::new(re[i], im.as_ref().map_or(0., |v| v[i]))
    })?))
}
fn roots(input: &V) -> Result<V> {
    let x = vector(input)?;
    let p = &x.data;
    let Some(i) = p.iter().position(|&z| z != Z::default()) else {
        return V::vacant(0, 1, input.kind());
    };
    let n = p.len() - i - 1;
    if n == 0 {
        return V::vacant(0, 1, input.kind());
    }
    if n > 128 || x.logical || p.iter().any(|z| !z.is_finite()) {
        return Err("Coefficients finis de degré ≤ 128 attendus".into());
    }
    // Factor out exact powers of x before forming the companion matrix.
    // The reduced polynomial ends in a nonzero coefficient, so this
    // recurses at most once and preserves every zero multiplicity.
    let zeros = p.iter().rev().take_while(|z| **z == Z::default()).count();
    if zeros == n {
        return Ok(V::Num(M::new(n, 1, |_, _| 0.)?));
    }
    if zeros > 0 {
        let mut reduced = M::new(1, n - zeros + 1, |_, j| p[i + j])?;
        reduced.single = x.single;
        let V::Num(tail) = roots(&V::Num(reduced))? else {
            return Err("Polynôme réduit invalide".into());
        };
        return Ok(V::Num(M::new(n, 1, |k, _| {
            if k < zeros {
                Z::default()
            } else {
                tail.data[k - zeros]
            }
        })?));
    }
    if x.complex() {
        let c = DMatrix::from_fn(n, n, |r, j| {
            if r == 0 {
                (-p[i + j + 1]).fdiv(p[i])
            } else {
                Z::from(f64::from(r == j + 1))
            }
        });
        if c.iter().any(|v| !v.is_finite()) {
            return Err("Coefficient non représentable".into());
        }
        // In the quadratic case obtain the smaller root from the product.
        // This avoids cancellation when one root is close to zero.
        let z = if n == 1 {
            DVector::from_element(1, c[(0, 0)])
        } else if n == 2 {
            let half = c[(0, 0)] * 0.5;
            let constant = c[(0, 1)];
            let scale = half.norm().max(constant.norm().sqrt());
            let delta = if scale == 0. {
                Z::default()
            } else {
                let h = half / scale;
                (h * h + constant / scale / scale).sqrt() * scale
            };
            let (a, b) = (half + delta, half - delta);
            let large = if a.norm() >= b.norm() { a } else { b };
            let small = if large == Z::default() {
                large
            } else {
                (-c[(0, 1)]).fdiv(large)
            };
            DVector::from_vec(vec![large, small])
        } else if p[i + 1..i + n].iter().all(|&x| x == Z::default()) {
            // A pure binomial gives a cyclic companion matrix whose
            // trailing QR shifts can stay zero indefinitely.
            let ratio = c[(0, n - 1)];
            let radius = ratio.norm().powf(1. / n as f64);
            DVector::from_fn(n, |j, _| {
                let angle = (ratio.arg() + std::f64::consts::TAU * j as f64) / n as f64;
                Z::from_polar(radius, angle)
            })
        } else {
            let (_, t) = Schur::try_new(c, f64::EPSILON, 10000)
                .ok_or("Calcul des racines non convergent")?
                .unpack();
            t.diagonal()
        };
        if z.iter().any(|v| !v.is_finite()) {
            return Err("Racine non représentable".into());
        }
        return Ok(V::Num(M::new(n, 1, |k, _| z[k])?));
    }
    let c = DMatrix::from_fn(n, n, |r, j| {
        if r == 0 {
            -p[i + j + 1].re / p[i].re
        } else {
            f64::from(r == j + 1)
        }
    });
    if c.iter().any(|v| !v.is_finite()) {
        return Err("Coefficient non représentable".into());
    }
    if let Some(z) = companion::spectrum(&c, x.single) {
        return Ok(V::Num(M::new(n, 1, |k, _| z[k])?));
    }
    let z = Schur::try_new(c, f64::EPSILON, 10000)
        .ok_or("Calcul des racines non convergent")?
        .complex_eigenvalues();
    Ok(V::Num(M::new(n, 1, |k, _| z[k])?))
}
fn area(args: &[V]) -> Result<V> {
    let (a, b) = match (&args[0], &args[1]) {
        (V::Num(a) | V::Tensor(_, a), V::Num(b) | V::Tensor(_, b))
            if args[0].dims() == args[1].dims() =>
        {
            (a, b)
        }
        _ => return Err("Coordonnées de même forme attendues".into()),
    };
    let mut dims = args[0].dims();
    let axis = match args.get(2) {
        Some(dim) => crate::matrix::count(dim.clone().number()?)? - 1,
        None => dims.iter().position(|&n| n != 1).unwrap_or(0),
    };
    if axis >= 16 {
        return Err("Dimension supérieure à 16".into());
    }
    let width = dims.get(axis).copied().unwrap_or(1);
    let stride: usize = dims.iter().take(axis).product();
    if axis < dims.len() {
        dims[axis] = 1;
    }
    // Fan triangulation about the first vertex avoids subtracting
    // large absolute products for polygons far from the origin.
    let mut out = M::new(a.data.len() / width, 1, |_, _| 0.)?;
    for (lane, result) in out.data.iter_mut().enumerate() {
        let offset = lane / stride * stride * width + lane % stride;
        let x = a.data[offset];
        let y = b.data[offset];
        let mut sum = Z::default();
        for j in 2..width {
            let i = offset + j * stride;
            sum += (a.data[i - stride] - x) * (b.data[i] - y)
                - (b.data[i - stride] - y) * (a.data[i] - x);
        }
        *result = Z::from(0.5 * sum.norm());
    }
    V::shaped(dims, out)
}
pub(super) fn evaluate(name: &str, args: &[V]) -> Result<V> {
    match name {
        "polyfit" => fit(args),
        "poly" => polynomial(dense(&args[0])?),
        "polyarea" => area(args),
        "roots" => roots(&args[0]),
        _ => {
            let y = vector(&args[0])?;
            let h = &vector(&args[1])?.data;
            if h[0] == Z::default() {
                return Err("Premier coefficient nul".into());
            }
            if y.data.len() < h.len() {
                return Ok(V::scalar(0.));
            }
            let len = y.data.len() - h.len() + 1;
            if len > 32_000_000 / h.len() {
                return Err("Division polynomiale trop grande".into());
            }
            let mut work = y.data.to_vec();
            for i in 0..len {
                let v = work[i] / h[0];
                for j in 1..h.len() {
                    work[i + j] -= v * h[j]
                }
                work[i] = v
            }
            if y.rows == 1 {
                row(&work[..len])
            } else {
                Ok(V::Num(M::new(len, 1, |i, _| work[i])?))
            }
        }
    }
}
