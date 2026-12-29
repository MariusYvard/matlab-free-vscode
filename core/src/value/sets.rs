//! Dense set algebra. Sort source indices once, then compact equal runs
//! in place. A precedes B, so the first index also gives stable order.
use super::{Data as V, Matrix as M, Result, MAX, Z};
use std::cmp::Ordering;

fn data(v: &V) -> Result<&[Z]> {
    match v {
        V::Num(m) | V::Tensor(_, m) => Ok(&m.data),
        V::Empty | V::EmptyRow => Ok(&[]),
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
    let row = |v: &V| matches!(v,V::Num(m) if m.rows==1) || matches!(v, V::EmptyRow);
    let horizontal = !rows && row(a) && (name == "setdiff" || row(b));
    let logical = |v: &V| matches!(v,V::Num(m)|V::Tensor(_,m) if m.logical);
    let is_logical = logical(a) && (name == "setdiff" || logical(b));
    let complex = |v: &V| matches!(v,V::Num(m)|V::Tensor(_,m) if m.complex());
    let is_complex = complex(a) || complex(b);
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
        // Empty columns and empty typed blocks are not yet representable.
        return Ok(if horizontal { V::EmptyRow } else { V::Empty });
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
    Ok(V::Num(result.typed(is_logical)))
}
