//! Sparse Gaussian elimination with partial pivoting, plus conjugate gradients.
use super::{count, Matrix, Result, Sparse, MAX, V, Z};
use std::collections::{BTreeMap, BTreeSet};

const WORK: usize = 50_000_000;
const LIMIT: &str = "Budget de résolution creuse dépassé";
fn divide(x: Z, y: Z) -> Z {
    // Normalize the pivot before complex division to avoid squaring its scale.
    let scale = y.re.abs().max(y.im.abs());
    (x / scale) / (y / scale)
}

pub(super) fn direct(a: &Sparse, b: &Matrix) -> Result<V> {
    let n = a.rows;
    if n == 0 || n != a.cols || b.rows != n || a.logical || b.logical {
        return Err(
            "Résolution creuse : matrice carrée et second membre numérique attendus".into(),
        );
    }
    if n > 100_000 || a.val.len() > MAX / 2 {
        return Err(LIMIT.into());
    }
    if a.val.iter().chain(&b.data).any(|x| !x.is_finite()) {
        return Err("Coefficients non finis".into());
    }
    // Rows stay at their physical indices. Active column sets avoid scanning all
    // remaining rows for every pivot, even when the diagonal is initially empty.
    let mut rows = vec![BTreeMap::new(); n];
    let mut active = vec![BTreeSet::new(); n];
    for (i, j, z) in a.entries() {
        rows[i].insert(j, z);
        active[j].insert(i);
    }
    let mut rhs = b.data.to_vec();
    let mut pivots = Vec::with_capacity(n);
    let mut budget = WORK;
    let mut fill = a.val.len();
    for k in 0..n {
        let candidates = std::mem::take(&mut active[k]);
        let &p = candidates
            .iter()
            .max_by(|&&i, &&j| rows[i][&k].norm().total_cmp(&rows[j][&k].norm()))
            .ok_or("Matrice creuse singulière")?;
        pivots.push(p);
        let pivot = rows[p][&k];
        let tail: Vec<_> = rows[p].range(k + 1..).map(|(&j, &v)| (j, v)).collect();
        for &(j, _) in &tail {
            active[j].remove(&p);
        }
        for i in candidates {
            if i == p {
                continue;
            }
            budget = budget.checked_sub(tail.len() + b.cols).ok_or(LIMIT)?;
            let m = divide(rows[i].remove(&k).unwrap(), pivot);
            fill -= 1;
            for &(j, z) in &tail {
                let next = rows[i].get(&j).copied().unwrap_or_default() - m * z;
                if !next.is_finite() {
                    return Err("Élimination non finie".into());
                }
                if next == Z::default() {
                    if rows[i].remove(&j).is_some() {
                        active[j].remove(&i);
                        fill -= 1;
                    }
                } else if rows[i].insert(j, next).is_none() {
                    fill += 1;
                    if fill > MAX / 2 {
                        return Err(LIMIT.into());
                    }
                    active[j].insert(i);
                }
            }
            for column in rhs.chunks_exact_mut(n) {
                let v = column[p];
                column[i] -= m * v;
            }
        }
    }
    if fill > budget / b.cols {
        return Err(LIMIT.into());
    }
    let mut x = Matrix::new(n, b.cols, |_, _| 0.)?;
    for (dst, src) in x.data.chunks_exact_mut(n).zip(rhs.chunks_exact(n)) {
        for (k, &p) in pivots.iter().enumerate().rev() {
            let mut y = src[p];
            for (&j, &v) in rows[p].range(k + 1..) {
                y -= v * dst[j];
            }
            dst[k] = divide(y, rows[p][&k]);
            if !dst[k].is_finite() {
                return Err("Solution non finie".into());
            }
        }
    }
    Ok(V::Num(x))
}

fn dot(x: &[Z], y: &[Z]) -> Z {
    x.iter().zip(y).map(|(a, b)| a.conj() * b).sum()
}
fn norm(x: &[Z]) -> f64 {
    x.iter().fold(0.0, |s, v| s.hypot(v.norm()))
}

pub(crate) fn pcg(args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if !(2..=5).contains(&args.len()) || !(1..=5).contains(&nout) {
        return Err("pcg(A,b[,tol,maxit,M])".into());
    }
    let (n, c) = args[0].shape();
    let V::Num(b) = &args[1] else {
        return Err("Vecteur dense attendu".into());
    };
    if n == 0 || n != c || b.rows != n || b.cols != 1 || b.data.iter().any(|z| !z.is_finite()) {
        return Err("pcg attend A carrée et b colonne finie".into());
    }
    let a = match &args[0] {
        V::Num(_) => super::make("sparse", vec![args[0].clone()])?,
        v @ V::Sparse(_) => v.clone(),
        _ => return Err("Matrice numérique attendue".into()),
    };
    let V::Sparse(a) = a else { unreachable!() };
    if a.val.iter().any(|z| !z.is_finite()) {
        return Err("Matrice non finie".into());
    }
    let option = |i: usize, default: f64| match args.get(i) {
        None | Some(V::Empty) => Ok(default),
        Some(v) => v.clone().number(),
    };
    let tol = option(2, 1e-6)?;
    let maxit = count(option(3, n.min(20) as f64)?)?;
    if !(tol > 0. && tol < 1.) || maxit >= MAX {
        return Err("Tolérance ou nombre d’itérations incorrect".into());
    }
    let mut diag = vec![1.; n];
    if let Some(m) = args.get(4).filter(|m| !matches!(m, V::Empty)) {
        if m.shape() != (n, n) {
            return Err("Taille du préconditionneur incorrecte".into());
        }
        let mut set = |i: usize, j: usize, z: Z| -> Result<()> {
            if i != j && z != Z::default() {
                return Err("Seul un préconditionneur diagonal est pris en charge".into());
            }
            if i == j {
                if z.im != 0. || z.re <= 0. || !z.is_finite() {
                    return Err("Diagonale positive attendue".into());
                }
                diag[i] = z.re
            }
            Ok(())
        };
        match m {
            V::Sparse(s) if s.val.len() == n => {
                for (i, j, z) in s.entries() {
                    set(i, j, z)?
                }
            }
            V::Num(m) => {
                for (k, &z) in m.data.iter().enumerate() {
                    set(k % n, k / n, z)?
                }
            }
            _ => return Err("Préconditionneur diagonal inversible attendu".into()),
        }
    }
    let apply = |x: &[Z], out: &mut [Z]| {
        out.fill(Z::default());
        for (i, j, v) in a.entries() {
            out[i] += v * x[j]
        }
    };
    let mut x = vec![Z::default(); n];
    let mut r = b.data.to_vec();
    let mut p = x.clone();
    let mut q = x.clone();
    let mut z = x.clone();
    let mut rho = 0.;
    let base = norm(&r);
    let mut history = vec![base];
    let mut flag = if base == 0. { 0 } else { 1 };
    let mut budget = WORK;
    let mut best = x.clone();
    let mut best_iter = 0;
    for it in 1..=maxit {
        if flag == 0 {
            break;
        }
        budget = budget.checked_sub(n + a.val.len()).ok_or(LIMIT)?;
        for ((z, r), &d) in z.iter_mut().zip(&r).zip(&diag) {
            *z = *r / d
        }
        let next = dot(&r, &z).re;
        let beta = if it == 1 { 0. } else { next / rho };
        for (pi, zi) in p.iter_mut().zip(&z) {
            *pi = *zi + *pi * beta
        }
        rho = next;
        apply(&p, &mut q);
        let curvature = dot(&p, &q);
        if curvature.re <= 0.
            || curvature.im.abs() > 1e-10 * curvature.re
            || !curvature.is_finite()
            || !rho.is_finite()
        {
            flag = 4;
            break;
        }
        let alpha = rho / curvature.re;
        for i in 0..n {
            x[i] += p[i] * alpha;
            r[i] -= q[i] * alpha
        }
        let mut res = norm(&r);
        if res <= tol * base {
            apply(&x, &mut q);
            for i in 0..n {
                r[i] = b.data[i] - q[i]
            }
            res = norm(&r);
            if res <= tol * base {
                flag = 0
            }
        }
        if !res.is_finite() {
            return Err("Résidu non fini".into());
        }
        history.push(res);
        if res < history[best_iter] {
            best.copy_from_slice(&x);
            best_iter = it;
        }
    }
    apply(&best, &mut q);
    for (y, rhs) in q.iter_mut().zip(&b.data) {
        *y -= *rhs
    }
    let rel = if base == 0. { 0. } else { norm(&q) / base };
    let mut out = vec![
        V::Num(Matrix::new(n, 1, |i, _| best[i])?),
        V::scalar(flag as f64),
        V::scalar(rel),
        V::scalar(best_iter as f64),
    ];
    if nout == 5 {
        out.push(V::Num(Matrix::new(history.len(), 1, |i, _| history[i])?))
    }
    out.truncate(nout);
    Ok(out)
}
