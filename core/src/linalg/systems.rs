//! Dense systems with several right-hand sides and explicit structural hints.
use super::{value, Dense, M, V, Z};
use crate::{matrix::MAX, Result};

fn triangular(m: &M, lower: bool) -> bool {
    m.data.chunks_exact(m.rows).enumerate().all(|(j, col)| {
        let excluded = if lower {
            &col[..j.min(m.rows)]
        } else {
            &col[(j + 1).min(m.rows)..]
        };
        excluded.iter().all(|z| *z == Z::default())
    })
}

pub(crate) fn triangle(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let check = name.starts_with("is");
    if nout != 1 || !(args.len() == 1 || (!check && args.len() == 2)) {
        return Err(format!("Signature incorrecte pour {name}"));
    }
    let mut m = args.remove(0).matrix()?;
    let lower = name.ends_with('l');
    if check {
        return Ok(vec![V::boolean(triangular(&m, lower))]);
    }
    let k = args.pop().map(V::number).transpose()?.unwrap_or(0.);
    if k.fract() != 0. {
        return Err("Décalage entier attendu".into());
    }
    let rows = m.rows;
    for (j, col) in m.data.chunks_exact_mut(rows).enumerate() {
        // Keep j-i <= k for tril and j-i >= k for triu.
        let boundary = j as f64 - k;
        if lower {
            col[..boundary.clamp(0., rows as f64) as usize].fill(Z::default());
        } else {
            col[(boundary + 1.).clamp(0., rows as f64) as usize..].fill(Z::default());
        }
    }
    Ok(vec![V::Num(m)])
}

#[derive(Default)]
struct Options {
    lower: bool,
    upper: bool,
    adjoint: bool,
}

fn options(arg: Option<V>) -> Result<Options> {
    let mut opts = Options::default();
    let Some(arg) = arg else { return Ok(opts) };
    let V::Record(fields) = arg else {
        return Err("linsolve attend une structure d’options".into());
    };
    for (key, val) in fields {
        let flag = match val.number()? {
            0. => false,
            1. => true,
            _ => return Err(format!("Option {key} non booléenne")),
        };
        match key.as_str() {
            "LT" => opts.lower = flag,
            "UT" => opts.upper = flag,
            "TRANSA" => opts.adjoint = flag,
            _ => return Err(format!("Option linsolve non prise en charge : {key}")),
        }
    }
    if opts.lower && opts.upper {
        return Err("Options LT et UT incompatibles".into());
    }
    Ok(opts)
}

pub(crate) fn solve(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let minimum = name == "lsqminnorm";
    if !(2..=3).contains(&args.len()) || !(nout == 1 || (!minimum && nout == 2)) {
        return Err(format!("Signature incorrecte pour {name}"));
    }
    let a = args.remove(0).matrix()?;
    let b = args.remove(0).matrix()?;
    let (opts, tol) = if minimum {
        let tol = args.pop().map(V::number).transpose()?;
        if tol.is_some_and(|t| !t.is_finite() || t < 0.) {
            return Err("Tolérance finie positive ou nulle attendue".into());
        }
        (Options::default(), tol)
    } else {
        (options(args.pop())?, None)
    };
    let (m, n) = if opts.adjoint {
        (a.cols, a.rows)
    } else {
        (a.rows, a.cols)
    };
    if b.rows != m || n > MAX / b.cols || m.max(n) > 512 || m * n > 50_000_000 / b.cols {
        return Err("Dimensions incompatibles ou système trop grand".into());
    }
    if a.logical || b.logical || a.data.iter().chain(&b.data).any(|z| !z.is_finite()) {
        return Err("Matrices numériques denses finies attendues".into());
    }
    if nout == 2 && m == n {
        return Err("Seconde sortie de linsolve limitée aux matrices rectangulaires".into());
    }
    if !minimum && m < n {
        return Err(
            "Système sous-déterminé. Utilisez lsqminnorm pour la solution de norme minimale".into(),
        );
    }
    let hinted = opts.lower || opts.upper;
    if hinted && (m != n || !triangular(&a, opts.lower)) {
        return Err("La structure triangulaire déclarée ne correspond pas à la matrice".into());
    }
    // Scale both sides together before real or complex division. The tolerance
    // specified by the caller is in the units of the original coefficient matrix.
    let peak = a
        .data
        .iter()
        .map(|z| z.re.abs().max(z.im.abs()))
        .fold(0., f64::max);
    if peak == 0. {
        return if minimum {
            Ok(vec![V::Num(M::new(n, b.cols, |_, _| 0.)?)])
        } else {
            Err("Matrice de rang nul".into())
        };
    }
    let a = Dense::from_fn(m, n, |i, j| {
        if opts.adjoint {
            a.get(j, i).conj() / peak
        } else {
            a.get(i, j) / peak
        }
    });
    let rhs = Dense::from_fn(b.rows, b.cols, |i, j| b.get(i, j) / peak);
    let solution = if minimum || m != n {
        least_squares(a, rhs, minimum, tol.map(|t| t / peak))?
    } else {
        if hinted {
            if opts.lower ^ opts.adjoint {
                a.solve_lower_triangular(&rhs)
            } else {
                a.solve_upper_triangular(&rhs)
            }
        } else {
            a.lu().solve(&rhs)
        }
        .ok_or("Matrice singulière")?
    };
    if solution.iter().any(|z| !z.is_finite()) {
        return Err("Solution non finie".into());
    }
    let mut outputs = vec![value(solution)];
    if nout == 2 {
        outputs.push(V::scalar(n as f64));
    }
    Ok(outputs)
}

fn least_squares(a: Dense, mut rhs: Dense, minimum: bool, tol: Option<f64>) -> Result<Dense> {
    let (m, n) = a.shape();
    // A P = Q R. Apply the Householder reflections to every RHS at once.
    let qr = a.col_piv_qr();
    let r = qr.r();
    let cutoff = tol.unwrap_or_else(|| m.max(n) as f64 * f64::EPSILON * r[(0, 0)].norm());
    let rank = (0..m.min(n))
        .take_while(|&i| r[(i, i)].norm() > cutoff)
        .count();
    if rank < n && !minimum {
        return Err(
            "Colonnes dépendantes. Utilisez lsqminnorm pour la solution de norme minimale".into(),
        );
    }
    if rank == 0 {
        return Ok(Dense::zeros(n, rhs.ncols()));
    }
    qr.q_tr_mul(&mut rhs);
    let projected = rhs.rows(0, rank);
    let mut x = if rank == n {
        r.solve_upper_triangular(&projected)
            .ok_or("Matrice singulière")?
    } else {
        // Complete the orthogonal decomposition: R(1:k,:)' = Z T.
        // Restrict the solution to the row space to minimise its norm.
        let (z, t) = r.rows(0, rank).adjoint().qr().unpack();
        let y = t
            .adjoint()
            .solve_lower_triangular(&projected)
            .ok_or("Rang numérique ambigu")?;
        z * y
    };
    qr.p().inv_permute_rows(&mut x);
    Ok(x)
}
