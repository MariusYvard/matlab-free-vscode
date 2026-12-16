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
pub(crate) struct LastSpectrum(Option<(M, M)>);
impl LastSpectrum {
    fn values(&mut self, m: M) -> Result<M> {
        let (r, c) = (m.rows, m.cols);
        let p = r.min(c);
        if let Some((old, result)) = &self.0 {
            if (old.rows, old.cols, old.logical) == (r, c, m.logical)
                && (std::ptr::eq(old.data.as_slice(), m.data.as_slice())
                    || old.data.iter().zip(&m.data).all(|(a, b)| {
                        a.re.to_bits() == b.re.to_bits() && a.im.to_bits() == b.im.to_bits()
                    }))
            {
                return Ok(result.clone());
            }
        }
        if m.data.iter().any(|z| !z.is_finite()) {
            return Err("Matrice finie attendue".into());
        }
        // A diagonal matrix needs neither the dense copy nor a bidiagonal
        // reduction. Reject a dense input as soon as the first off-diagonal
        // nonzero is encountered, without any tolerance-based approximation.
        let mut values = if m.data.chunks_exact(r).enumerate().all(|(j, col)| {
            col.iter()
                .enumerate()
                .all(|(i, z)| i == j || *z == Z::default())
        }) {
            (0..p).map(|i| m.get(i, i).norm()).collect::<Vec<_>>()
        } else if m.complex() {
            SVD::try_new_unordered(
                Dense::from_column_slice(r, c, &m.data),
                false,
                false,
                4. * f64::EPSILON,
                10_000,
            )
            .ok_or("SVD non convergente")?
            .singular_values
            .data
            .into()
        } else {
            // Collect the contiguous real column data without per-entry
            // indexing. Do not construct or permute complex singular vectors.
            SVD::try_new_unordered(real_matrix(&m), false, false, 4. * f64::EPSILON, 10_000)
                .ok_or("SVD non convergente")?
                .singular_values
                .data
                .into()
        };
        if values.iter().any(|v| !v.is_finite()) {
            return Err("Valeurs singulières non finies".into());
        }
        values.sort_unstable_by(|a, b| b.total_cmp(a));
        let s = M::new(p, 1, |i, _| values[i])?;
        if p >= 8 {
            self.0 = Some((m, s.clone()));
        }
        Ok(s)
    }

    pub fn compute(&mut self, name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        if args.is_empty() || args.len() > if name == "svd" { 3 } else { 2 } {
            return Err("Matrice attendue".into());
        }
        let m = args.remove(0).matrix()?;
        let (r, c) = (m.rows, m.cols);
        let p = r.min(c);
        let n = r.max(c);
        if n > 256 {
            return Err("Matrice de 256 × 256 maximum attendue".into());
        }
        let mut vector = nout == 1;
        let mut econ = false;
        if name == "svd" {
            if let Some(V::Text(form)) = args.last() {
                if matches!(form.as_str(), "vector" | "matrix") {
                    vector = form == "vector";
                    args.pop();
                }
            }
            econ = match args.as_slice() {
                [] => false,
                [V::Text(s)] if s == "econ" => true,
                [V::Num(z)] if z.number()? == 0. => r > c,
                _ => return Err("Option svd attendue · econ ou 0 puis vector ou matrix".into()),
            };
        }
        if nout == 1 && matches!(name, "svd" | "rank" | "cond") {
            if name == "cond" && !args.is_empty() && args.remove(0).number()? != 2. {
                return Err("Seule la norme 2 est disponible pour cond".into());
            }
            let s = self.values(m)?;
            let first = s.data[0].re;
            let result = match name {
                "rank" => {
                    let tol = tolerance(args, n, first)?;
                    V::scalar(s.data.partition_point(|z| z.re > tol) as f64)
                }
                "cond" => {
                    let last = s.data[p - 1].re;
                    V::scalar(if last == 0. {
                        f64::INFINITY
                    } else {
                        first / last
                    })
                }
                _ if vector => V::Num(s),
                _ => V::Num(diagonal(r, c, econ, |i| s.data[i].re)?),
            };
            return Ok(vec![result]);
        }
        factors(name, m, args, nout, econ, vector)
    }
}

fn real_matrix(m: &M) -> DMatrix<f64> {
    DMatrix::from_vec(m.rows, m.cols, m.data.iter().map(|z| z.re).collect())
}

fn tolerance(mut args: Vec<V>, n: usize, first: f64) -> Result<f64> {
    // MATLAB uses max(size(A))*eps(norm(A)). At the largest finite value
    // the next larger double is infinite, so use the equal spacing below.
    let tol = if let Some(t) = args.pop() {
        t.number()?
    } else if first == f64::MAX {
        n as f64 * (first - first.next_down())
    } else {
        n as f64 * (first.next_up() - first)
    };
    if !tol.is_finite() || tol < 0. {
        return Err("Tolérance invalide".into());
    }
    Ok(tol)
}

fn diagonal(r: usize, c: usize, econ: bool, at: impl Fn(usize) -> f64) -> Result<M> {
    let p = r.min(c);
    M::new(
        if econ { p } else { r },
        if econ { p } else { c },
        |i, j| if i == j { at(i) } else { 0. },
    )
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

fn factors(
    name: &str,
    m: M,
    args: Vec<V>,
    nout: usize,
    econ: bool,
    vector: bool,
) -> Result<Vec<V>> {
    let (r, c) = (m.rows, m.cols);
    let n = r.max(c);
    let p = r.min(c);
    if m.data.iter().any(|z| !z.is_finite()) {
        return Err("Matrice finie de 256 × 256 maximum attendue".into());
    }
    let dense = || Dense::from_column_slice(r, c, &m.data);
    match name {
        "det" if r == c && args.is_empty() && nout == 1 => {
            Ok(vec![V::scalar(dense().lu().determinant())])
        }
        "eig" if r == c && args.is_empty() && (1..=2).contains(&nout) => eig(dense(), nout),
        "pinv" | "svd"
            if (name == "pinv" && nout == 1) || (name == "svd" && (2..=3).contains(&nout)) =>
        {
            let right = name == "pinv" || nout == 3;
            // The final rotation of a nearly singular bidiagonal pair can
            // lose precision when vectors are requested. Check the Frobenius
            // invariant and retry with earlier deflation if needed.
            let decompose = |eps| {
                if m.complex() {
                    SVD::try_new(dense(), true, right, eps, 10_000)
                } else {
                    SVD::try_new(real_matrix(&m), true, right, eps, 10_000).map(|d| SVD {
                        singular_values: d.singular_values,
                        u: d.u.map(|u| u.map(Z::from)),
                        v_t: d.v_t.map(|v| v.map(Z::from)),
                    })
                }
            };
            let mut svd = decompose(4. * f64::EPSILON).ok_or("SVD non convergente")?;
            {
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
            if name == "pinv" {
                let tol = tolerance(args, n, s[0])?;
                return Ok(vec![value(svd.pseudo_inverse(tol)?)]);
            }
            let u = svd.u.ok_or("U absent")?;
            let diag = if vector {
                M::new(p, 1, |i, _| s[i])?
            } else {
                diagonal(r, c, econ, |i| s[i])?
            };
            let mut out = vec![value(if econ { u } else { complete(u)? }), V::Num(diag)];
            if nout == 3 {
                let v = svd.v_t.ok_or("V absent")?.adjoint();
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
    fn call(name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        LastSpectrum::default().compute(name, args, nout)
    }
    #[test]
    fn rank_spacing_at_finite_extremes() {
        assert_eq!(tolerance(vec![], 1, 0.).unwrap(), f64::from_bits(1));
        assert_eq!(tolerance(vec![], 1, f64::MAX).unwrap(), 2f64.powi(971));
    }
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
