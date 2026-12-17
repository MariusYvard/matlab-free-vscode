//! TR-BDF2 with a numerical or exact Jacobian. Both implicit stages use the same
//! diagonal coefficient for gamma = 2 - sqrt(2). No state is committed on failure.
use crate::Result;
use nalgebra::{DMatrix, DVector};
type Factors = nalgebra::LU<f64, nalgebra::Dyn, nalgebra::Dyn>;
type Rhs<'a> = dyn FnMut(f64, &[f64]) -> Result<Vec<f64>> + 'a;

/// Per-simulation storage for x' = A x + b(t), with a fixed state matrix.
/// The generic Newton path below is retained for all other systems.
pub(crate) struct Linear {
    a: DMatrix<f64>,
    factors: Vec<(f64, Factors)>,
    base: Vec<f64>,
    guess: Vec<f64>,
    change: DVector<f64>,
}

impl Linear {
    pub(crate) fn new(a: DMatrix<f64>) -> Self {
        let n = a.nrows();
        Self {
            a,
            factors: Vec::new(),
            base: vec![0.; n],
            guess: vec![0.; n],
            change: DVector::zeros(n),
        }
    }

    pub(crate) fn step(
        &mut self,
        x: &mut [f64],
        t: f64,
        end: f64,
        mut rhs: impl FnMut(f64, &[f64], &mut [f64]) -> Result<()>,
    ) -> Result<()> {
        let h = end - t;
        let n = x.len();
        let g = 2. - std::f64::consts::SQRT_2;
        let alpha = g * h / 2.;
        // Grid subtraction can yield several distinct floating point lengths.
        // Never round a short event interval to the nominal grid spacing.
        let pos = self
            .factors
            .iter()
            .position(|(key, _)| *key == alpha)
            .unwrap_or_else(|| {
                let matrix = DMatrix::from_fn(n, n, |i, j| {
                    let id = if i == j { 1. } else { 0. };
                    id - alpha * self.a[(i, j)]
                });
                if self.factors.len() == 16 {
                    self.factors.remove(0);
                }
                self.factors.push((alpha, matrix.lu()));
                self.factors.len() - 1
            });
        let lu = &self.factors[pos].1;
        let (base, guess, change) = (&mut self.base, &mut self.guess, &mut self.change);
        rhs(t, x, base)?;
        for i in 0..n {
            base[i] = x[i] + alpha * base[i];
        }
        guess.copy_from_slice(x);
        for stage in 0..2 {
            let at = if stage == 0 { t + g * h } else { end };
            if stage == 1 {
                for i in 0..n {
                    base[i] = x[i] + (guess[i] - x[i]) / (g * (2. - g));
                }
            }
            // Use the full graph for the residual, including constant and
            // step inputs. Refine if needed under the original Newton bound.
            for attempt in 0..10 {
                rhs(at, guess, change.as_mut_slice())?;
                let mut converged = true;
                for i in 0..n {
                    change[i] = base[i] + alpha * change[i] - guess[i];
                    if !change[i].is_finite() {
                        return Err("Résidu implicite non fini".into());
                    }
                    converged &= change[i].abs() <= 1e-11 * (1. + guess[i].abs());
                }
                if converged {
                    break;
                }
                if attempt == 9 {
                    return Err("TR-BDF2 ne converge pas. Réduisez le pas.".into());
                }
                if !lu.solve_mut(change) {
                    return Err("Jacobienne singulière dans TR-BDF2".into());
                }
                for i in 0..n {
                    guess[i] += change[i];
                    if !guess[i].is_finite() {
                        return Err("État implicite non fini".into());
                    }
                }
            }
        }
        x.copy_from_slice(guess);
        Ok(())
    }
}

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
