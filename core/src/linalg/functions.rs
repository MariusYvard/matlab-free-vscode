//! Dense square matrix functions. Each iterative path has a size and work
//! bound. Reject unreliable decompositions rather than returning a partial
//! iterate. No eigenvector inversion, including for repeated eigenvalues.
use super::{Dense, Result, Schur, V, Z};

fn one_norm(a: &Dense) -> f64 {
    a.column_iter()
        .map(|col| col.iter().map(|z| z.norm()).sum::<f64>())
        .fold(0., f64::max)
}
fn finite(a: &Dense) -> bool {
    a.iter().all(|z| z.is_finite())
}

fn cholesky(a: &Dense, lower: bool) -> Result<Dense> {
    let n = a.ncols();
    let mut l = Dense::zeros(n, n);
    for j in 0..n {
        let d = a[(j, j)];
        let pivot = d.re - (0..j).map(|k| l[(j, k)].norm_sqr()).sum::<f64>();
        if d.im != 0. || !pivot.is_finite() || pivot <= 0. {
            return Err(format!(
                "Pivot de Cholesky non positif ou complexe en position {}",
                j + 1
            ));
        }
        let root = pivot.sqrt();
        l[(j, j)] = Z::from(root);
        for i in j + 1..n {
            let x = if lower { a[(i, j)] } else { a[(j, i)].conj() };
            let tail = (0..j).map(|k| l[(i, k)] * l[(j, k)].conj()).sum::<Z>();
            l[(i, j)] = (x - tail) / root;
        }
    }
    Ok(if lower { l } else { l.adjoint() })
}

// Scaling and squaring with diagonal [8/8] Padé approximation.
// c_j / c_(j-1) = (9-j)/(j*(17-j)). At norm <= 1/2, truncation
// lies below double precision. Never solve a singular denominator.
fn exponential(a: &Dense) -> Result<Dense> {
    let n = a.ncols();
    let norm = one_norm(a);
    if norm > 1_048_576. {
        return Err("Norme excessive pour expm".into());
    }
    let s = (norm * 2.).log2().ceil().max(0.) as i32;
    let scaled = a.map(|v| v * 2.0_f64.powi(-s));
    let mut even = Dense::identity(n, n);
    let mut odd = Dense::zeros(n, n);
    let mut term = scaled.clone();
    for j in 1_usize..=8 {
        if j > 1 {
            term = &term * &scaled;
        }
        term.scale_mut((9 - j) as f64 / (j * (17 - j)) as f64);
        if j.is_multiple_of(2) {
            even += &term;
        } else {
            odd += &term;
        }
    }
    let mut x = (&even - &odd)
        .lu()
        .solve(&(even + odd))
        .ok_or("Approximation de Padé singulière")?;
    for _ in 0..s {
        x = &x * &x;
        if !finite(&x) {
            return Err("Résultat de expm hors plage".into());
        }
    }
    Ok(x)
}

fn principal(z: Z) -> Z {
    if z.im == 0. {
        Z::new(z.re, 0.)
    } else {
        z
    }
}

// Upper triangular square root from R² = T, one superdiagonal at a time.
// This is valid for non-diagonalizable matrices too.
fn triangular_root(t: &Dense) -> Result<Dense> {
    let n = t.ncols();
    let mut r = Dense::zeros(n, n);
    for j in 0..n {
        r[(j, j)] = principal(t[(j, j)]).sqrt();
        for i in (0..j).rev() {
            let v = t[(i, j)] - (i + 1..j).map(|k| r[(i, k)] * r[(k, j)]).sum::<Z>();
            let divisor = r[(i, i)] + r[(j, j)];
            if divisor == Z::default() {
                if v != Z::default() {
                    return Err("Racine triangulaire indéterminée".into());
                }
            } else {
                r[(i, j)] = v.fdiv(divisor);
            }
        }
    }
    if !finite(&r) {
        return Err("Racine triangulaire non finie".into());
    }
    Ok(r)
}

// Inverse scaling and squaring. Repeated square roots contract T around
// identity, then log(T)=2 atanh((T-I)/(T+I)). The diagonal is restored
// from the original Schur form to avoid amplifying cancellation.
fn triangular_log(t: &Dense) -> Result<Dense> {
    let n = t.ncols();
    let eye = Dense::identity(n, n);
    let mut x = t.clone();
    let mut s = 0;
    while one_norm(&(&x - &eye)) > 0.25 {
        if s == 24 {
            return Err("Logarithme matriciel non convergent".into());
        }
        x = triangular_root(&x)?;
        s += 1;
    }
    let y = (&x + &eye)
        .solve_upper_triangular(&(&x - &eye))
        .ok_or("Logarithme singulier")?;
    let step = &y * &y;
    let mut sum = y.clone();
    let mut term = y;
    for k in 1..=20 {
        term = &term * &step;
        sum += term.unscale((2 * k + 1) as f64);
        if one_norm(&term) <= f64::EPSILON * one_norm(&sum) {
            break;
        }
    }
    sum.scale_mut(2.0_f64.powi(s + 1));
    for j in 0..n {
        sum[(j, j)] = principal(t[(j, j)]).ln();
    }
    Ok(sum)
}

fn schur_function(a: &Dense, logarithm: bool, real: bool) -> Result<Dense> {
    let n = a.ncols();
    let mag = one_norm(a);
    if !mag.is_finite() {
        return Err("Norme matricielle hors plage".into());
    }
    let tol = 256. * n as f64 * f64::EPSILON;
    let (q, t) = if (0..n).all(|j| (j + 1..n).all(|i| a[(i, j)] == Z::default())) {
        (Dense::identity(n, n), a.clone())
    } else {
        let normalized = a.map(|z| z / mag);
        let (q, mut t) = Schur::try_new(normalized, f64::EPSILON, 10000)
            .ok_or("Décomposition de Schur non convergente")?
            .unpack();
        t.scale_mut(mag);
        (q, t)
    };
    if !finite(&t)
        || !finite(&q)
        || (0..n).any(|j| (j + 1..n).any(|i| t[(i, j)].norm() > tol * mag))
    {
        return Err("Forme de Schur instable".into());
    }
    if logarithm && t.diagonal().iter().any(|z| z.norm() <= tol * mag) {
        return Err("logm exige une matrice numériquement inversible".into());
    }
    let f = if logarithm {
        triangular_log(&t)?
    } else {
        triangular_root(&t)?
    };
    let mut result = &q * f * q.adjoint();
    if !finite(&result) {
        return Err("Fonction matricielle non finie".into());
    }
    let imag_tol = tol * one_norm(&result);
    if real && result.iter().all(|z| z.im.abs() <= imag_tol) {
        for z in result.iter_mut() {
            z.im = 0.;
        }
    }
    let check = if logarithm {
        exponential(&result)?
    } else {
        &result * &result
    };
    if !finite(&check) || one_norm(&(check - a)) > tol * mag {
        return Err("Résidu de la fonction matricielle trop élevé".into());
    }
    Ok(result)
}

pub(crate) fn evaluate(name: &str, mut args: Vec<V>) -> Result<V> {
    let m = args.remove(0).matrix()?;
    let n = m.rows;
    if n == 0 || n != m.cols || n > 128 || m.logical || m.data.iter().any(|z| !z.is_finite()) {
        return Err("Matrice carrée flottante finie d'ordre ≤ 128 attendue".into());
    }
    if name == "rcond" {
        // Use the existing scaled LU path for cond(A,1). This computes the
        // actual inverse one-norm instead of estimating it from a few solves.
        let condition = super::condition_via_inverse(&m, Some(1.))?;
        return Ok(V::scalar(condition.recip().min(1.)));
    }
    let a = Dense::from_column_slice(n, n, &m.data);
    let result = match name {
        "chol" => {
            let lower = match args.first().map(V::text).transpose()?.unwrap_or("upper") {
                flag if flag.eq_ignore_ascii_case("lower") => true,
                flag if flag.eq_ignore_ascii_case("upper") => false,
                _ => return Err("Option lower ou upper attendue".into()),
            };
            cholesky(&a, lower)?
        }
        "expm" => exponential(&a)?,
        "logm" | "sqrtm" => schur_function(&a, name == "logm", !m.complex())?,
        _ => return Err("Fonction matricielle inconnue".into()),
    };
    if !finite(&result)
        || m.single
            && result
                .iter()
                .any(|z| z.re.abs().max(z.im.abs()) > f32::MAX as f64)
    {
        return Err("Résultat matriciel non représentable".into());
    }
    Ok(super::value(result))
}
