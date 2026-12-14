//! Real, fully implicit residual F(t,y,y')=0. Backward Euler with step
//! doubling and extrapolation. Never invert a singular mass matrix.
use crate::{
    matrix::{Matrix, MAX},
    value::Data,
    Result,
};
use nalgebra::{DMatrix, DVector};
type Residual<'a> = dyn FnMut(f64, &[f64], &[f64]) -> Result<Vec<f64>> + 'a;

fn step(f: &mut Residual<'_>, y: &[f64], start: f64, end: f64) -> Result<Option<Vec<f64>>> {
    let n = y.len();
    let mut x = y.to_vec();
    let mut eval = |v: &[f64]| {
        let yp: Vec<_> = v
            .iter()
            .zip(y)
            .map(|(a, b)| (a - b) / (end - start))
            .collect();
        f(end, v, &yp)
    };
    for _ in 0..10 {
        let r = eval(&x)?;
        let mut jac = DMatrix::zeros(n, n);
        for col in 0..n {
            let original = x[col];
            let h = f64::EPSILON.sqrt() * original.abs().max(1.);
            x[col] += h;
            let p = eval(&x)?;
            x[col] = original;
            for row in 0..n {
                jac[(row, col)] = (p[row] - r[row]) / h
            }
        }
        let delta = jac
            .lu()
            .solve(&DVector::from_vec(r))
            .ok_or("Jacobienne singulière dans ode15i")?;
        let mut small = true;
        for (u, d) in x.iter_mut().zip(delta.iter()) {
            *u -= d;
            if !u.is_finite() {
                return Ok(None);
            }
            small &= d.abs() <= 1e-10 * (1. + u.abs())
        }
        if small {
            return Ok(Some(x));
        }
    }
    Ok(None)
}
pub fn integrate(
    grid: Matrix,
    y0: Matrix,
    yp0: Matrix,
    mut f: impl FnMut(f64, &[f64], &[f64]) -> Result<Vec<f64>>,
) -> Result<Vec<Data>> {
    let n = y0.data.len();
    if grid.rows.min(grid.cols) != 1
        || !(2..=10000).contains(&grid.data.len())
        || y0.rows.min(y0.cols) != 1
        || yp0.rows.min(yp0.cols) != 1
        || !(1..=16).contains(&n)
        || yp0.data.len() != n
    {
        return Err("ode15i attend des vecteurs réels et 1 à 16 états".into());
    }
    let times = grid.real_data()?;
    let mut y = y0.real_data()?;
    let yp = yp0.real_data()?;
    let mut t = times[0];
    let span = times[times.len() - 1] - t;
    let dir = span.signum();
    if !span.is_finite()
        || times.windows(2).any(|s| (s[1] - s[0]) * dir <= 0.)
        || times.iter().chain(&y).chain(&yp).any(|v| !v.is_finite())
    {
        return Err("Temps monotones et conditions initiales finies attendus".into());
    }
    let mut budget = 150000usize;
    let mut residual = |t: f64, y: &[f64], d: &[f64]| {
        budget = budget.checked_sub(1).ok_or("Budget ode15i dépassé")?;
        let r = f(t, y, d)?;
        if r.len() != n || r.iter().any(|v| !v.is_finite()) {
            return Err("Résidu non fini ou de taille incorrecte".into());
        }
        Ok(r)
    };
    if residual(t, &y, &yp)?.iter().any(|v| v.abs() > 1e-7) {
        return Err("Conditions initiales incohérentes pour ode15i".into());
    }
    let mut h = span / 20.;
    let mut ts = vec![t];
    let mut ys = y.clone();
    for &goal in &times[1..] {
        while dir * (goal - t) > 0. {
            let end = if h.abs() >= (goal - t).abs() {
                goal
            } else {
                t + h
            };
            let mid = t + (end - t) * 0.5;
            if mid == t || mid == end {
                return Err("Pas ode15i trop petit".into());
            }
            h = (end - t) * 0.25;
            let Some(full) = step(&mut residual, &y, t, end)? else {
                continue;
            };
            let Some(half) = step(&mut residual, &y, t, mid)? else {
                continue;
            };
            let Some(fine) = step(&mut residual, &half, mid, end)? else {
                continue;
            };
            let ratio = full
                .iter()
                .zip(&fine)
                .zip(&y)
                .map(|((a, b), c)| (a - b).abs() / (1e-7 + 1e-5 * b.abs().max(c.abs())))
                .fold(0., f64::max);
            h = (end - t) * (0.9 * ratio.powf(-0.5)).clamp(0.2, 4.);
            if ratio <= 1. {
                for ((u, a), b) in y.iter_mut().zip(full).zip(fine) {
                    *u = b + (b - a)
                }
                t = end;
                if times.len() == 2 || t == goal {
                    if ys.len() + n > MAX {
                        return Err("Solution trop grande".into());
                    }
                    ys.extend_from_slice(&y);
                    ts.push(t);
                }
            }
        }
    }
    Ok(vec![
        Data::Num(Matrix::new(ts.len(), 1, |i, _| ts[i])?),
        Data::Num(Matrix::new(ts.len(), n, |i, j| ys[i * n + j])?),
    ])
}
