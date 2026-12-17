//! TR-BDF2 with a numerical or exact Jacobian. Both implicit stages use the same
//! diagonal coefficient for gamma = 2 - sqrt(2). No state is committed on failure.
use crate::Result;
use nalgebra::{DMatrix, DVector};
type Rhs<'a> = dyn FnMut(f64, &[f64]) -> Result<Vec<f64>> + 'a;

enum Factors {
    One(f64),
    Two {
        swap: bool,
        first: f64,
        upper: f64,
        ratio: f64,
        last: f64,
    },
    General(nalgebra::LU<f64, nalgebra::Dyn, nalgebra::Dyn>),
}

impl Factors {
    fn new(a: &DMatrix<f64>, alpha: f64) -> Self {
        let n = a.nrows();
        let entry = |i: usize, j: usize| {
            let id = if i == j { 1. } else { 0. };
            id - alpha * a[(i, j)]
        };
        match n {
            1 => Self::One(entry(0, 0)),
            2 => {
                let swap = entry(1, 0).abs() > entry(0, 0).abs();
                let p = usize::from(swap);
                let first = entry(p, 0);
                let upper = entry(p, 1);
                let ratio = if first == 0. {
                    0.
                } else {
                    entry(1 - p, 0) / first
                };
                let last = entry(1 - p, 1) - ratio * upper;
                Self::Two {
                    swap,
                    first,
                    upper,
                    ratio,
                    last,
                }
            }
            _ => Self::General(DMatrix::from_fn(n, n, entry).lu()),
        }
    }

    fn solve_mut(&self, rhs: &mut DVector<f64>) -> bool {
        match *self {
            Self::One(d) => {
                if d == 0. {
                    return false;
                }
                rhs[0] /= d;
            }
            Self::Two {
                swap,
                first,
                upper,
                ratio,
                last,
            } => {
                if first == 0. || last == 0. {
                    return false;
                }
                if swap {
                    rhs.as_mut_slice().swap(0, 1);
                }
                rhs[1] = (rhs[1] - ratio * rhs[0]) / last;
                rhs[0] = (rhs[0] - upper * rhs[1]) / first;
            }
            Self::General(ref lu) => return lu.solve_mut(rhs),
        }
        true
    }
}

/// Per-simulation storage for x' = A x + b(t), with a fixed state matrix.
/// The generic Newton path below is retained for all other systems.
pub(crate) struct Linear {
    a: DMatrix<f64>,
    factors: Vec<(f64, Factors)>,
    base: Vec<f64>,
    guess: Vec<f64>,
    rate: Vec<f64>,
    held_input: bool,
    change: DVector<f64>,
}

impl Linear {
    pub(crate) fn new(a: DMatrix<f64>, held_input: bool) -> Self {
        let n = a.nrows();
        Self {
            a,
            factors: Vec::new(),
            base: vec![0.; n],
            guess: vec![0.; n],
            rate: vec![0.; n],
            held_input,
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
                if self.factors.len() == 16 {
                    self.factors.remove(0);
                }
                self.factors.push((alpha, Factors::new(&self.a, alpha)));
                self.factors.len() - 1
            });
        let lu = &self.factors[pos].1;
        let (base, guess, change) = (&mut self.base, &mut self.guess, &mut self.change);
        let rate = &mut self.rate;
        rhs(t, x, rate)?;
        for i in 0..n {
            base[i] = x[i] + alpha * rate[i];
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
                // The initial guess is exactly the state of the previous
                // evaluation. Retain its derivative only for held inputs.
                // Never reuse a derivative across steps or event boundaries.
                if !self.held_input || attempt != 0 {
                    rhs(at, guess, rate)?;
                }
                let mut converged = true;
                for i in 0..n {
                    change[i] = base[i] + alpha * rate[i] - guess[i];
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

// The block evaluator and thermal networks write directly into the supplied slice.
// Keep the script adapter fallible, including its evaluation budget.
type Derivative<'a> = dyn FnMut(f64, &[f64], &mut [f64]) -> Result<()> + 'a;

fn eval(f: &mut Derivative<'_>, t: f64, y: &[f64], out: &mut [f64]) -> Result<()> {
    out.fill(0.);
    f(t, y, out)?;
    if out.iter().any(|d| !d.is_finite()) {
        return Err("Dérivée réelle finie de taille compatible attendue".into());
    }
    Ok(())
}

// The first two orders occur very frequently in block and Joule networks.
// Avoid constructing dynamic matrices, permutations and solution vectors there.
fn correct(j: &mut [f64], rhs: &mut [f64]) -> Result<()> {
    let n = rhs.len();
    let singular = "Jacobienne singulière dans TR-BDF2";
    match n {
        1 => {
            if j[0] == 0. {
                return Err(singular.into());
            }
            rhs[0] /= j[0];
        }
        2 => {
            if j[1].abs() > j[0].abs() {
                j.swap(0, 1);
                j.swap(2, 3);
                rhs.swap(0, 1);
            }
            if j[0] == 0. {
                return Err(singular.into());
            }
            let ratio = j[1] / j[0];
            let pivot = j[3] - ratio * j[2];
            if pivot == 0. {
                return Err(singular.into());
            }
            rhs[1] = (rhs[1] - ratio * rhs[0]) / pivot;
            rhs[0] = (rhs[0] - j[2] * rhs[1]) / j[0];
        }
        _ => {
            let lu = DMatrix::from_column_slice(n, n, j).lu();
            if !lu.solve_mut(&mut nalgebra::DVectorViewMut::from_slice(rhs, n)) {
                return Err(singular.into());
            }
        }
    }
    Ok(())
}

pub(crate) fn step_into(x: &mut [f64], t: f64, end: f64, f: &mut Derivative<'_>) -> Result<()> {
    match x.len() {
        0 => Ok(()),
        1 => integrate::<1>(x, t, end, f),
        2 => integrate::<2>(x, t, end, f),
        3..=32 => integrate::<32>(x, t, end, f),
        _ => Err("TR-BDF2 limité à 32 états".into()),
    }
}

fn integrate<const N: usize>(
    x: &mut [f64],
    t: f64,
    end: f64,
    f: &mut Derivative<'_>,
) -> Result<()> {
    let n = x.len();
    let g = 2. - std::f64::consts::SQRT_2;
    let h = end - t;
    let alpha = g * h / 2.;
    let base = &mut [0.; N][..n];
    let guess = &mut [0.; N][..n];
    let d = &mut [0.; N][..n];
    let residual = &mut [0.; N][..n];
    let trial = &mut [0.; N][..n];
    let work = &mut [0.; N][..n];
    let mut storage = [[0.; N]; N];
    let jacobian = &mut storage.as_flattened_mut()[..n * n];
    eval(f, t, x, base)?;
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
        eval(f, at, guess, d)?;
        for attempt in 0..10 {
            let mut norm = 0f64;
            let mut converged = true;
            for i in 0..n {
                residual[i] = base[i] + alpha * d[i] - guess[i];
                if !residual[i].is_finite() {
                    return Err("Résidu implicite non fini".into());
                }
                norm = norm.max(residual[i].abs());
                converged &= residual[i].abs() <= 1e-11 * (1. + guess[i].abs());
            }
            if converged {
                break;
            }
            if attempt == 9 {
                return Err("TR-BDF2 ne converge pas. Réduisez le pas.".into());
            }
            for col in 0..n {
                let original = guess[col];
                let delta = f64::EPSILON.sqrt() * original.abs().max(1.);
                guess[col] += delta;
                eval(f, at, guess, work)?;
                guess[col] = original;
                for row in 0..n {
                    let id = if row == col { 1. } else { 0. };
                    jacobian[col * n + row] = id - alpha * (work[row] - d[row]) / delta;
                }
            }
            correct(jacobian, residual)?;
            // Backtrack only if a full Newton step increases the residual.
            // Reuse the accepted derivative on the next iteration.
            let mut scale = 1.;
            for retry in 0..=8 {
                for i in 0..n {
                    trial[i] = guess[i] + scale * residual[i];
                }
                if trial.iter().any(|z| !z.is_finite()) {
                    return Err("État implicite non fini".into());
                }
                eval(f, at, trial, work)?;
                let smaller = (0..n).all(|i| (base[i] + alpha * work[i] - trial[i]).abs() < norm);
                if smaller || retry == 8 {
                    guess.copy_from_slice(trial);
                    d.copy_from_slice(work);
                    break;
                }
                scale *= 0.5;
            }
        }
    }
    x.copy_from_slice(guess);
    Ok(())
}

pub fn step(x: &mut [f64], t: f64, end: f64, f: &mut Rhs<'_>) -> Result<()> {
    step_into(x, t, end, &mut |at, y, out| {
        let v = f(at, y)?;
        if v.len() != out.len() {
            return Err("Dérivée réelle finie de taille compatible attendue".into());
        }
        out.copy_from_slice(&v);
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_rates_reuse_only_the_initial_guess_inside_one_interval() {
        let run = |held| {
            let mut solver = Linear::new(DMatrix::from_element(1, 1, -2.), held);
            let mut x = [1.];
            let mut calls = 0;
            for (t, end, forcing) in [(0., 0.125, 0.), (0.125, 0.25, 4.)] {
                solver
                    .step(&mut x, t, end, |_, y, d| {
                        d[0] = forcing - 2. * y[0];
                        calls += 1;
                        Ok(())
                    })
                    .unwrap();
            }
            assert_eq!(solver.factors.len(), 1);
            (x, calls)
        };
        let (x, calls) = run(true);
        let (reference, all_calls) = run(false);
        assert_eq!(x, reference);
        assert_eq!((calls, all_calls), (6, 10));
    }

    #[test]
    fn cached_factors_pivot_reject_singular_and_solve_larger_systems() {
        for n in 1..=4 {
            let mut a = DMatrix::identity(n, n) * -2.;
            if n > 1 {
                a[(0, 0)] = 1.;
                a[(1, 0)] = -4.;
                a[(0, 1)] = 0.5;
            }
            let x = DVector::from_fn(n, |i, _| (i + 1) as f64);
            let mut b = &x - &a * &x;
            let lu = Factors::new(&a, 1.);
            assert!(lu.solve_mut(&mut b));
            assert_eq!(x, b);
            assert!(!Factors::new(&DMatrix::identity(n, n), 1.).solve_mut(&mut b));
        }
    }

    #[test]
    fn newton_backtracks_on_a_saturating_rate_without_committing_failed_steps() {
        let mut x = [0.5];
        step_into(&mut x, 0., 2., &mut |_, y, d| {
            d[0] = -(10. * y[0]).atan();
            Ok(())
        })
        .unwrap();
        // Independent bisection on each monotone implicit stage.
        let stage = |base: f64| {
            let (mut lo, mut hi) = (-2., 2.);
            for _ in 0..70 {
                let mid: f64 = (lo + hi) / 2.;
                if mid + (2. - std::f64::consts::SQRT_2) * (10. * mid).atan() > base {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            lo
        };
        let g = 2. - std::f64::consts::SQRT_2;
        let mid = stage(0.5 - g * 5f64.atan());
        let expected = stage(0.5 + (mid - 0.5) / (g * (2. - g)));
        assert!((x[0] - expected).abs() < 1e-10);
        let before = x;
        let err = step_into(&mut x, 0., 1., &mut |t, _, d| {
            d[0] = if t == 1. { f64::NAN } else { 1. };
            Ok(())
        });
        assert!(err.is_err());
        assert_eq!(x, before);
    }

    #[test]
    fn two_state_correction_pivots_and_rejects_singular_matrices() {
        let mut rhs = [6., 11.];
        correct(&mut [0., 1., 2., 3.], &mut rhs).unwrap();
        assert_eq!(rhs, [2., 3.]);
        assert!(correct(&mut [1., 2., 2., 4.], &mut rhs).is_err());
    }
}
