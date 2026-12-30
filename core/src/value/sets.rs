//! Dense set algebra. Sort source indices once, then compact equal runs
//! in place. A precedes B, so the first index also gives stable order.
use super::{Data as V, Matrix as M, Result, MAX, Z};
use std::cmp::Ordering;

fn data(v: &V) -> Result<&[Z]> {
    match v {
        V::Num(m) | V::Tensor(_, m) => Ok(&m.data),
        V::Empty | V::EmptyRow | V::Vacant(..) => Ok(&[]),
        _ => Err("Ensembles numériques denses attendus".into()),
    }
}
fn compare(a: Z, b: Z, complex: bool) -> Ordering {
    if a.is_nan() || b.is_nan() {
        return a.is_nan().cmp(&b.is_nan());
    }
    // Normalize signed zeros before computing phase on the negative axis.
    let a = Z::new(a.re + 0., a.im + 0.);
    let b = Z::new(b.re + 0., b.im + 0.);
    if !complex {
        return a.re.total_cmp(&b.re);
    }
    a.norm()
        .total_cmp(&b.norm())
        .then_with(|| a.arg().total_cmp(&b.arg()))
        // Distinct values can share a rounded magnitude and phase.
        .then_with(|| a.re.total_cmp(&b.re))
        .then_with(|| a.im.total_cmp(&b.im))
}

pub(super) fn evaluate(name: &str, args: &[V]) -> Result<V> {
    let (a, b) = (&args[0], &args[1]);
    let (mut rows, mut stable) = (false, None);
    for opt in &args[2..] {
        match opt.text()?.to_ascii_lowercase().as_str() {
            "rows" if !rows => rows = true,
            "stable" if stable.is_none() => stable = Some(true),
            "sorted" if stable.is_none() => stable = Some(false),
            _ => return Err("Option d'ensemble inconnue ou dupliquée".into()),
        }
    }
    let (x, y) = (data(a)?, data(b)?);
    let (na, nb, width) = if rows {
        if a.dims().len() != 2
            || b.dims().len() != 2
            || a.shape().1 != b.shape().1
            || a.shape().1 == 0
        {
            return Err("Deux matrices de même nombre de colonnes non nul attendues".into());
        }
        (a.shape().0, b.shape().0, a.shape().1)
    } else {
        (x.len(), y.len(), 1)
    };
    let row = |v: &V| v.shape().0 == 1 && v.dims().len() == 2;
    let horizontal = !rows && row(a) && (name == "setdiff" || row(b));
    let (left_kind, right_kind) = (a.kind(), b.kind());
    let is_logical = left_kind == "logical" && (name == "setdiff" || right_kind == "logical");
    let is_single =
        left_kind.ends_with("single") || (name != "setdiff" && right_kind.ends_with("single"));
    let is_complex = (!x.is_empty() && left_kind.starts_with("complex"))
        || (!y.is_empty() && right_kind.starts_with("complex"));
    let at = |i: usize, j: usize| {
        if i < na {
            x[i + j * na]
        } else {
            y[i - na + j * nb]
        }
    };
    let mut order: Vec<usize> = (0..na + nb).collect();
    order.sort_unstable_by(|&i, &j| {
        for col in 0..width {
            let cmp = compare(at(i, col), at(j, col), is_complex);
            if !cmp.is_eq() {
                return cmp;
            }
        }
        i.cmp(&j)
    });
    let (mut start, mut used) = (0, 0);
    while start < order.len() {
        let first = order[start];
        let mut end = start + 1;
        // Exact IEEE equality intentionally keeps every NaN distinct.
        while end < order.len() && (0..width).all(|j| at(first, j) == at(order[end], j)) {
            end += 1
        }
        let (left, right) = (first < na, order[end - 1] >= na);
        let keep = match name {
            "union" => true,
            "intersect" => left && right,
            "setdiff" => left && !right,
            "setxor" => left != right,
            _ => unreachable!(),
        };
        if keep {
            if used >= MAX / width {
                return Err("Résultat d'ensemble trop grand".into());
            }
            order[used] = first;
            used += 1
        }
        start = end;
    }
    if used == 0 {
        // Even an empty result retains direction and, in rows mode, the
        // width of the records. There is no imaginary component to preserve.
        let kind = if is_logical {
            "logical"
        } else if is_single {
            "single"
        } else {
            "double"
        };
        return if horizontal {
            V::vacant(1, 0, kind)
        } else {
            V::vacant(0, width, kind)
        };
    }
    order.truncate(used);
    if stable.unwrap_or(false) {
        order.sort_unstable()
    }
    let result = if horizontal {
        M::new(1, used, |_, j| at(order[j], 0))?
    } else {
        M::new(used, width, |i, j| at(order[i], j))?
    };
    // Non-empty single arguments are already handled by value::call.
    // Here a typed empty can be the sole source of single precision.
    let empty_single = (x.is_empty() && left_kind.ends_with("single"))
        || (name != "setdiff" && y.is_empty() && right_kind.ends_with("single"));
    Ok(V::Num(result.typed(is_logical).precision(empty_single)))
}
