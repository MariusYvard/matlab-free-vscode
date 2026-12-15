use crate::{
    matrix::{Matrix as M, Z},
    value::Data as V,
    Result,
};
use nalgebra::{
    linalg::{Schur, SymmetricEigen, SVD},
    DMatrix,
};

// Retain one finite dense spectrum per workspace. Both the input and result
// are copy-on-write. A reshape or indexed write cannot give a stale hit.
#[derive(Default)]
pub(crate) struct LastSpectrum(Option<(M, V)>);
impl LastSpectrum {
    pub fn compute(&mut self, name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        if name == "svd" && nout == 1 {
            if let [V::Num(m)] = args.as_slice() {
                if m.rows.min(m.cols) >= 8 && m.rows.max(m.cols) <= 256 {
                    if let Some((old, result)) = &self.0 {
                        if (old.rows, old.cols) == (m.rows, m.cols)
                            && old.data.as_slice() == m.data.as_slice()
                        {
                            return Ok(vec![result.clone()]);
                        }
                    }
                    let snapshot = m.clone();
                    let out = call(name, args, nout)?;
                    self.0 = Some((snapshot, out[0].clone()));
                    return Ok(out);
                }
            }
        }
        call(name, args, nout)
    }
}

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
    let dense = || Dense::from_column_slice(r, c, &m.data);
    match name {
        "det" if r == c && args.is_empty() && nout == 1 => {
            Ok(vec![V::scalar(dense().lu().determinant())])
        }
        "eig" if r == c && args.is_empty() && (1..=2).contains(&nout) => eig(dense(), nout),
        "rank" | "pinv" | "svd" if nout == 1 || name == "svd" && (2..=3).contains(&nout) => {
            let econ = name == "svd" && !args.is_empty();
            if econ && args[0].text()? != "econ" {
                return Err("Option econ attendue".into());
            }
            let vectors = nout > 1 || name == "pinv";
            // The final rotation of a nearly singular bidiagonal pair can
            // lose precision when vectors are requested. Check the Frobenius
            // invariant and retry with earlier deflation if needed.
            let decompose = |eps| {
                if m.complex() {
                    SVD::try_new(dense(), vectors, vectors, eps, 10_000)
                } else {
                    let real = DMatrix::from_iterator(r, c, m.data.iter().map(|z| z.re));
                    if !vectors {
                        // Only the values need sorting, no permutation of U or V.
                        return SVD::try_new_unordered(real, false, false, eps, 10_000).map(
                            |mut d| {
                                d.singular_values
                                    .as_mut_slice()
                                    .sort_unstable_by(|a, b| b.total_cmp(a));
                                SVD {
                                    singular_values: d.singular_values,
                                    u: None,
                                    v_t: None,
                                }
                            },
                        );
                    }
                    SVD::try_new(real, vectors, vectors, eps, 10_000).map(|d| SVD {
                        singular_values: d.singular_values,
                        u: d.u.map(|u| u.map(Z::from)),
                        v_t: d.v_t.map(|v| v.map(Z::from)),
                    })
                }
            };
            let mut svd = decompose(4. * f64::EPSILON).ok_or("SVD non convergente")?;
            if vectors {
                let peak = m.data.iter().map(|z| z.norm()).fold(0., f64::max);
                if peak > 0. {
                    let energy = m.data.iter().map(|z| (*z / peak).norm_sqr()).sum::<f64>();
                    let accurate = |v: &nalgebra::DVector<f64>| {
                        let total = v.iter().map(|x| (x / peak).powi(2)).sum::<f64>();
                        (total - energy).abs() <= 1e-12 * energy
                    };
                    if !accurate(&svd.singular_values) {
                        svd = decompose(64. * f64::EPSILON)
                            .filter(|s| accurate(&s.singular_values))
                            .ok_or("SVD numériquement instable")?;
                    }
                }
            }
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

#[cfg(test)]
mod tests_spectrum {
    use super::*;
    #[test]
    fn real_spectrum_agrees_with_vectors_and_frobenius_norm() {
        for (r, c) in [(7, 4), (4, 7), (40, 40), (1, 5), (2, 2)] {
            let v = V::Num(M::new(r, c, |i, j| ((i + j * 7) as f64).sin()).unwrap());
            let s = call("svd", vec![v.clone()], 1)
                .unwrap()
                .remove(0)
                .matrix()
                .unwrap();
            let d = call("svd", vec![v], 2).unwrap().remove(1).matrix().unwrap();
            let energy: f64 = (0..c)
                .flat_map(|j| (0..r).map(move |i| ((i + j * 7) as f64).sin().powi(2)))
                .sum();
            assert!((s.data.iter().map(|z| z.norm_sqr()).sum::<f64>() - energy).abs() < 1e-9);
            if (r, c) == (4, 7) {
                assert!((s.get(0, 0).re - 2.8775096572862653).abs() < 1e-12);
            }
            for k in 0..r.min(c) {
                assert!(
                    (s.get(k, 0) - d.get(k, k)).norm() < 1e-11,
                    "{r}x{c} bin {k} {} vs {}",
                    s.get(k, 0),
                    d.get(k, k)
                );
            }
        }
    }
}
