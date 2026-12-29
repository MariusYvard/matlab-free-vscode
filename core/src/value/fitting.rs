//! Polynomial and geometric operations on dense values.
use super::{
    construct::{dense, vector},
    Data as V, Matrix as M, Result, Z,
};
use nalgebra::{linalg::Schur, DMatrix, DVector};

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
        for &root in x.data.iter() {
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
fn roots(x: &M) -> Result<V> {
    let p = &x.data;
    let Some(i) = p.iter().position(|&z| z != Z::default()) else {
        return Ok(V::Empty);
    };
    let n = p.len() - i - 1;
    if n == 0 {
        return Ok(V::Empty);
    }
    if n > 128 || x.logical || x.complex() || p.iter().any(|z| !z.is_finite()) {
        return Err("Coefficients réels finis de degré ≤ 128 attendus".into());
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
    let z = Schur::try_new(c, f64::EPSILON, 10000)
        .ok_or("Calcul des racines non convergent")?
        .complex_eigenvalues();
    Ok(V::Num(M::new(n, 1, |k, _| z[k])?))
}
fn area(args: &[V]) -> Result<V> {
    let a = dense(&args[0])?;
    let b = dense(&args[1])?;
    if a.complex() || b.complex() || a.rows != b.rows || a.cols != b.cols {
        return Err("Matrices de coordonnées réelles de même forme attendues".into());
    }
    let rows = match args.get(2).map(|v| v.clone().number()).transpose()? {
        Some(1.) => true,
        Some(2.) => false,
        None => a.rows != 1,
        _ => return Err("Axe 1 ou 2 attendu".into()),
    };
    let (n, c) = if rows {
        (a.rows, a.cols)
    } else {
        (a.cols, a.rows)
    };
    let sum = |k: usize| {
        let pt = |i: usize| {
            let j = if rows { k * n + i } else { i * c + k };
            (a.data[j].re, b.data[j].re)
        };
        let (x, y) = pt(0);
        let mut total = 0.;
        for i in 2..n {
            let (p, q) = pt(i - 1);
            let (u, v) = pt(i);
            total += (p - x) * (v - y) - (q - y) * (u - x)
        }
        0.5 * total.abs()
    };
    Ok(V::Num(M::new(
        if rows { 1 } else { c },
        if rows { c } else { 1 },
        |i, j| sum(i + j),
    )?))
}
pub(super) fn evaluate(name: &str, args: &[V]) -> Result<V> {
    match name {
        "polyfit" => fit(args),
        "poly" => polynomial(dense(&args[0])?),
        "polyarea" => area(args),
        "roots" => roots(vector(&args[0])?),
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
