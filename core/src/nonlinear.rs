//! Damped Newton iteration for small real square systems.
use crate::{matrix::Matrix, value::Data, Result};
use nalgebra::{DMatrix, DVector};

pub fn solve(
    initial: Matrix,
    nout: usize,
    mut eval: impl FnMut(Matrix) -> Result<Matrix>,
) -> Result<Vec<Data>> {
    let n = initial.data.len();
    if initial.rows.min(initial.cols) != 1 || n > 32 || !(1..=4).contains(&nout) {
        return Err("fsolve attend un vecteur réel de 1 à 32 éléments et 1 à 4 sorties".into());
    }
    let mut x = DVector::from_vec(initial.real_data()?);
    if !x.iter().all(|v| v.is_finite()) {
        return Err("Point initial non fini".into());
    }
    let shape = |v: &DVector<f64>, r, c| Matrix::new(r, c, |i, j| v[i + j * r]);
    let input = |v: &DVector<f64>| shape(v, initial.rows, initial.cols);
    let mut calls = 0usize;
    let mut layout = None;
    let mut f = |v: &DVector<f64>| -> Result<DVector<f64>> {
        calls += 1;
        let y = eval(input(v)?)?;
        let dims = (y.rows, y.cols);
        if y.data.len() != n || y.rows.min(y.cols) != 1 || *layout.get_or_insert(dims) != dims {
            return Err("Le résidu doit conserver la taille du vecteur initial".into());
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
        let mut jac = DMatrix::zeros(n, n);
        for k in 0..n {
            let h = eps * x[k].abs().max(1.);
            let mut probe = x.clone();
            probe[k] += h;
            let plus = f(&probe)?;
            probe[k] = x[k] - h;
            let minus = f(&probe)?;
            jac.set_column(k, &((plus - minus) / (2. * h)));
        }
        let mut direction = jac.clone().lu().solve(&(-&y));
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
                let trial = &x + dx * step;
                if trial.iter().all(|v| v.is_finite()) {
                    let residual = f(&trial)?;
                    if residual.norm() < y.norm() * (1. - 1e-4 * step) {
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
    if nout == 4 {
        out.push(Data::Record(
            [
                ("iterations".into(), Data::scalar(iterations as f64)),
                ("funcCount".into(), Data::scalar(calls as f64)),
                ("algorithm".into(), Data::Text("damped Newton".into())),
            ]
            .into_iter()
            .collect(),
        ));
    }
    out.truncate(nout);
    Ok(out)
}
