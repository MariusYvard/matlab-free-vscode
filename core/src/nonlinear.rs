//! Damped Newton iteration for small real square systems.
use crate::{matrix::Matrix, value::Data, Result};
use nalgebra::{DMatrix, DVector};

pub fn solve(
    initial: Matrix,
    nout: usize,
    bounds: Option<(Data, Data)>,
    mut eval: impl FnMut(Matrix) -> Result<Matrix>,
) -> Result<Vec<Data>> {
    let n = initial.data.len();
    let least = bounds.is_some();
    let outputs = if least { 5 } else { 4 };
    if initial.rows.min(initial.cols) != 1 || n > 32 || !(1..=outputs).contains(&nout) {
        return Err(format!(
            "Vecteur réel de 1 à 32 éléments et 1 à {outputs} sorties attendus"
        ));
    }
    let mut x = DVector::from_vec(initial.real_data()?);
    if !x.iter().all(|v| v.is_finite()) {
        return Err("Point initial non fini".into());
    }
    let limit = |v: Data, default: f64| -> Result<Vec<f64>> {
        if matches!(v, Data::Empty) {
            return Ok(vec![default; n]);
        }
        let a = v.matrix()?;
        if a.rows.min(a.cols) != 1 || a.data.len() != n {
            return Err("Une borne par inconnue attendue".into());
        }
        a.real_data()
    };
    let (lo, hi) = bounds.unwrap_or((Data::Empty, Data::Empty));
    let lo = limit(lo, f64::NEG_INFINITY)?;
    let hi = limit(hi, f64::INFINITY)?;
    for i in 0..n {
        if lo[i].is_nan()
            || hi[i].is_nan()
            || lo[i] > hi[i]
            || lo[i] == f64::INFINITY
            || hi[i] == f64::NEG_INFINITY
        {
            return Err("Bornes de lsqnonlin invalides".into());
        }
        x[i] = x[i].clamp(lo[i], hi[i]);
    }
    let shape = |v: &DVector<f64>, r, c| Matrix::new(r, c, |i, j| v[i + j * r]);
    let input = |v: &DVector<f64>| shape(v, initial.rows, initial.cols);
    let mut calls = 0usize;
    let mut layout = None;
    let mut f = |v: &DVector<f64>| -> Result<DVector<f64>> {
        calls += 1;
        let y = eval(input(v)?)?;
        let dims = (y.rows, y.cols);
        if (!least && y.data.len() != n)
            || y.data.len() > 4096
            || y.rows.min(y.cols) != 1
            || *layout.get_or_insert(dims) != dims
        {
            return Err("Résidu de taille constante attendu, au plus 4 096 valeurs, autant que les inconnues pour fsolve".into());
        }
        let y = DVector::from_vec(y.real_data()?);
        if !y.iter().all(|v| v.is_finite()) {
            return Err("Résidu non fini".into());
        }
        Ok(y)
    };
    let mut y = f(&x)?;
    let mut iterations = 0;
    let mut flag = 0.;
    let eps = f64::EPSILON.cbrt();
    for _ in 0..64 {
        if y.amax() <= 1e-10 {
            break;
        }
        let mut jac = DMatrix::zeros(y.len(), n);
        for k in 0..n {
            let h = eps * x[k].abs().max(1.);
            let mut probe = x.clone();
            let right = (x[k] + h).min(hi[k]);
            let left = (x[k] - h).max(lo[k]);
            if left == right {
                continue;
            }
            probe[k] = right;
            let plus = if right == x[k] { y.clone() } else { f(&probe)? };
            probe[k] = left;
            let minus = if left == x[k] { y.clone() } else { f(&probe)? };
            jac.set_column(k, &((plus - minus) / (right - left)));
        }
        if least {
            // Keep active variables fixed when descent points outside the box.
            let grad = jac.transpose() * &y;
            let mut projected = 0f64;
            for k in 0..n {
                if (x[k] <= lo[k] && grad[k] >= 0.) || (x[k] >= hi[k] && grad[k] <= 0.) {
                    jac.column_mut(k).fill(0.);
                } else {
                    projected = projected.max(grad[k].abs());
                }
            }
            if !grad.iter().all(|v| v.is_finite()) {
                return Err("Gradient non fini".into());
            }
            if projected <= 1e-9 {
                flag = 1.;
                break;
            }
        }
        let mut direction = if least {
            None
        } else {
            jac.clone().lu().solve(&(-&y))
        };
        let mut accepted = false;
        // A regularized least-squares direction can escape a singular Jacobian.
        for damping in [0., 1e-8, 1e-4, 1.] {
            if damping > 0. {
                let mut normal = jac.transpose() * &jac;
                let scale = normal.amax().max(1.);
                for k in 0..n {
                    normal[(k, k)] += damping * scale;
                }
                direction = normal.lu().solve(&(-jac.transpose() * &y));
            }
            let Some(dx) = &direction else { continue };
            let mut step = 1.;
            for _ in 0..16 {
                let mut trial = &x + dx * step;
                if least {
                    for i in 0..n {
                        trial[i] = trial[i].clamp(lo[i], hi[i]);
                    }
                }
                if trial.iter().all(|v| v.is_finite()) {
                    let residual = f(&trial)?;
                    if (least && residual.norm() < y.norm())
                        || (!least && residual.norm() < y.norm() * (1. - 1e-4 * step))
                    {
                        x = trial;
                        y = residual;
                        iterations += 1;
                        accepted = true;
                        break;
                    }
                }
                step *= 0.5;
            }
            if accepted {
                break;
            }
        }
        if !accepted {
            flag = -2.;
            break;
        }
    }
    if y.amax() <= 1e-10 {
        flag = 1.
    }
    let (r, c) = layout.unwrap();
    let mut out = vec![
        Data::Num(input(&x)?),
        Data::Num(shape(&y, r, c)?),
        Data::scalar(flag),
    ];
    if least {
        out.insert(1, Data::scalar(y.norm_squared()));
    }
    if nout == outputs {
        out.push(Data::Record(
            [
                ("iterations".into(), Data::scalar(iterations as f64)),
                ("funcCount".into(), Data::scalar(calls as f64)),
                (
                    "algorithm".into(),
                    Data::Text(
                        if least {
                            "projected damped least squares"
                        } else {
                            "damped Newton"
                        }
                        .into(),
                    ),
                ),
            ]
            .into_iter()
            .collect(),
        ));
    }
    out.truncate(nout);
    Ok(out)
}
