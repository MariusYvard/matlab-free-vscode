//! TR-BDF2 with a numerical Jacobian. Both implicit stages use the same
//! diagonal coefficient for gamma = 2 - sqrt(2). No state is committed on failure.
use crate::Result;
use nalgebra::{DMatrix, DVector};
type Rhs<'a> = dyn FnMut(f64, &[f64]) -> Result<Vec<f64>> + 'a;

fn eval(f: &mut Rhs<'_>, t: f64, y: &[f64]) -> Result<Vec<f64>> {
    let v = f(t, y)?;
    if v.len() != y.len() || v.iter().any(|d| !d.is_finite()) {
        return Err("Dérivée réelle finie de taille compatible attendue".into());
    }
    Ok(v)
}
fn stage(base: &[f64], guess: &[f64], t: f64, alpha: f64, f: &mut Rhs<'_>) -> Result<Vec<f64>> {
    let n = base.len();
    let mut x = guess.to_vec();
    for _ in 0..10 {
        let d = eval(f, t, &x)?;
        let r = DVector::from_fn(n, |i, _| base[i] + alpha * d[i] - x[i]);
        if r.iter()
            .zip(&x)
            .all(|(v, s)| v.abs() <= 1e-11 * (1. + s.abs()))
        {
            return Ok(x);
        }
        let mut j = DMatrix::<f64>::identity(n, n);
        for col in 0..n {
            let original = x[col];
            let delta = f64::EPSILON.sqrt() * original.abs().max(1.);
            x[col] += delta;
            let diff = eval(f, t, &x)?;
            x[col] = original;
            for row in 0..n {
                j[(row, col)] -= alpha * (diff[row] - d[row]) / delta
            }
        }
        let change = j
            .lu()
            .solve(&r)
            .ok_or("Jacobienne singulière dans TR-BDF2")?;
        for (v, c) in x.iter_mut().zip(change.iter()) {
            *v += c;
            if !v.is_finite() {
                return Err("État implicite non fini".into());
            }
        }
    }
    Err("TR-BDF2 ne converge pas. Réduisez le pas.".into())
}
pub fn step(x: &mut [f64], t: f64, end: f64, f: &mut Rhs<'_>) -> Result<()> {
    if x.is_empty() {
        return Ok(());
    }
    if x.len() > 32 {
        return Err("TR-BDF2 limité à 32 états".into());
    }
    let g = 2. - std::f64::consts::SQRT_2;
    let h = end - t;
    let alpha = g * h / 2.;
    let d = eval(f, t, x)?;
    let base: Vec<_> = x.iter().zip(d).map(|(v, k)| v + alpha * k).collect();
    let mid = stage(&base, x, t + g * h, alpha, f)?;
    let base: Vec<_> = x
        .iter()
        .zip(&mid)
        .map(|(a, b)| a + (b - a) / (g * (2. - g)))
        .collect();
    x.copy_from_slice(&stage(&base, &mid, end, alpha, f)?);
    Ok(())
}
