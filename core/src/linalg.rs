use crate::{
    matrix::{Matrix as M, Z},
    value::Data as V,
    Result,
};
use nalgebra::{
    linalg::{Schur, SymmetricEigen, SVD},
    DMatrix,
};

type Dense = DMatrix<Z>;
fn value(a: Dense) -> V {
    V::Num(M {
        rows: a.nrows(),
        cols: a.ncols(),
        data: a.as_slice().to_vec().into(),
        logical: false,
    })
}

// Extend thin singular vectors with an orthonormal complement for full SVD.
fn complete(q: Dense) -> Result<Dense> {
    if q.is_square() {
        return Ok(q);
    }
    let n = q.nrows();
    let mut out = Dense::zeros(n, n);
    let mut k = q.ncols();
    out.columns_mut(0, k).copy_from(&q);
    for j in 0..n {
        let mut v = nalgebra::DVector::<Z>::zeros(n);
        v[j] = Z::from(1.);
        for _ in 0..2 {
            for col in out.columns(0, k).column_iter() {
                v.axpy(-col.dotc(&v), &col, Z::from(1.));
            }
        }
        let norm = v.norm();
        if norm > 1e-8 {
            out.set_column(k, &v.unscale(norm));
            k += 1
        }
        if k == n {
            return Ok(out);
        }
    }
    Err("Impossible de compléter la base orthogonale".into())
}

pub fn call(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if args.is_empty() || args.len() > 2 {
        return Err("Matrice attendue".into());
    }
    let m = args.remove(0).matrix()?;
    let (r, c) = (m.rows, m.cols);
    let n = r.max(c);
    let p = r.min(c);
    if n > 256 || m.data.iter().any(|z| !z.is_finite()) {
        return Err("Matrice finie de 256 × 256 maximum attendue".into());
    }
    let a = Dense::from_column_slice(r, c, &m.data);
    match name {
        "det" if r == c && args.is_empty() && nout == 1 => {
            Ok(vec![V::scalar(a.lu().determinant())])
        }
        "eig" if r == c && args.is_empty() && (1..=2).contains(&nout) => eig(a, nout),
        "rank" | "pinv" | "svd" if nout == 1 || name == "svd" && (2..=3).contains(&nout) => {
            let econ = name == "svd" && !args.is_empty();
            if econ && args[0].text()? != "econ" {
                return Err("Option econ attendue".into());
            }
            let vectors = nout > 1 || name == "pinv";
            let svd = SVD::try_new(a, vectors, vectors, 4. * f64::EPSILON, 10_000)
                .ok_or("SVD non convergente")?;
            let s = &svd.singular_values;
            let tol = if econ || args.is_empty() {
                n as f64 * f64::EPSILON * s[0]
            } else {
                args.remove(0).number()?
            };
            if !tol.is_finite() || tol < 0. {
                return Err("Tolérance invalide".into());
            }
            if name == "rank" {
                return Ok(vec![V::scalar(
                    s.iter().filter(|x| **x > tol).count() as f64
                )]);
            }
            if name == "pinv" {
                return Ok(vec![value(svd.pseudo_inverse(tol)?)]);
            }
            if nout == 1 {
                return Ok(vec![V::Num(M::new(p, 1, |i, _| s[i])?)]);
            }
            let u = svd.u.ok_or("U absent")?;
            let v = svd.v_t.ok_or("V absent")?.adjoint();
            let diag = M::new(
                if econ { p } else { r },
                if econ { p } else { c },
                |i, j| if i == j { s[i] } else { 0. },
            )?;
            let mut out = vec![value(if econ { u } else { complete(u)? }), V::Num(diag)];
            if nout == 3 {
                out.push(value(if econ { v } else { complete(v)? }))
            }
            Ok(out)
        }
        _ => Err(format!("Dimensions ou signature invalides pour {name}")),
    }
}
fn eig(a: Dense, nout: usize) -> Result<Vec<V>> {
    let n = a.ncols();
    let (vectors, lambda) = if a == a.adjoint() {
        let e = SymmetricEigen::try_new(a, f64::EPSILON, 10000)
            .ok_or("Diagonalisation non convergente")?;
        (e.eigenvectors, e.eigenvalues.map(Z::from))
    } else {
        let (q, t) = Schur::try_new(a, f64::EPSILON, 10000)
            .ok_or("Décomposition de Schur non convergente")?
            .unpack();
        let lambda = t.diagonal();
        let mut v = Dense::identity(n, n);
        if nout == 2 {
            // Solve the triangular eigenproblem by back substitution.
            let tol = 32. * f64::EPSILON * t.norm();
            for j in 0..n {
                for i in (0..j).rev() {
                    let d = lambda[j] - lambda[i];
                    let rhs = (i + 1..=j).map(|k| t[(i, k)] * v[(k, j)]).sum::<Z>();
                    if d.norm() > tol {
                        v[(i, j)] = rhs / d
                    } else if rhs.norm() > tol {
                        return Err("Base propre dégénérée".into());
                    }
                }
                let norm = v.column(j).norm();
                if !norm.is_finite() {
                    return Err("Vecteurs propres mal conditionnés".into());
                }
                v.column_mut(j).unscale_mut(norm)
            }
        }
        (q * v, lambda)
    };
    if nout == 1 {
        return Ok(vec![V::Num(M::new(n, 1, |i, _| lambda[i])?)]);
    }
    Ok(vec![value(vectors), value(Dense::from_diagonal(&lambda))])
}
