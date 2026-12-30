//! Numeric comparisons. Equality tests the full shape, while membership
//! searches the right operand in linear MATLAB order, preserving the left shape.
use super::{Result, M, V, Z};
use std::collections::HashMap;

pub(super) fn call(name: &str, args: &[V], nout: usize) -> Result<Vec<V>> {
    if !args.iter().all(|v| {
        matches!(
            v,
            V::Num(_) | V::Tensor(..) | V::Sparse(_) | V::Empty | V::EmptyRow | V::Vacant(..)
        )
    }) {
        return Err(format!(
            "{name} attend ici des tableaux numériques ou logiques"
        ));
    }
    match (name, args, nout) {
        ("isequaln", [a, others @ ..], 1) if !others.is_empty() => {
            let shape = a.dims();
            let equal = others
                .iter()
                .all(|b| b.dims() == shape && equal_values(a, b));
            Ok(vec![V::boolean(equal)])
        }
        ("ismember", [a, b], 1 | 2) => membership(a, b, nout),
        _ => Err(format!(
            "Nombre d’arguments ou de sorties invalide pour {name}"
        )),
    }
}

fn equal_values(a: &V, b: &V) -> bool {
    let eq = |x: f64, y: f64| x == y || (x.is_nan() && y.is_nan());
    let same = |x: Z, y: Z| eq(x.re, y.re) && eq(x.im, y.im);
    match (a, b) {
        (V::Sparse(x), V::Sparse(y)) => {
            x.ptr == y.ptr && x.row == y.row && x.val.iter().zip(&y.val).all(|(&u, &v)| same(u, v))
        }
        (V::Num(m), V::Sparse(s)) | (V::Sparse(s), V::Num(m)) => {
            m.data.iter().enumerate().all(|(i, &z)| same(z, s.get(i)))
        }
        (V::Num(x) | V::Tensor(_, x), V::Num(y) | V::Tensor(_, y)) => {
            x.data.iter().zip(y.data.iter()).all(|(&u, &v)| same(u, v))
        }
        (V::Empty | V::EmptyRow | V::Vacant(..), _)
        | (_, V::Empty | V::EmptyRow | V::Vacant(..)) => true,
        _ => false,
    }
}

// IEEE equality unifies both signs of zero and never matches a NaN.
fn key(z: Z) -> Option<(u64, u64)> {
    let bits = |x: f64| if x == 0. { 0 } else { x.to_bits() };
    (!z.re.is_nan() && !z.im.is_nan()).then(|| (bits(z.re), bits(z.im)))
}

fn first_positions(b: &V) -> HashMap<(u64, u64), usize> {
    let mut positions = HashMap::new();
    let mut add = |i, z| {
        if let Some(k) = key(z) {
            positions.entry(k).or_insert(i + 1);
        }
    };
    match b {
        V::Num(m) | V::Tensor(_, m) => {
            for (i, &z) in m.data.iter().enumerate() {
                add(i, z);
            }
        }
        V::Sparse(s) => {
            // Find the first implicit zero without scanning a dense copy.
            let mut gap = 0;
            for (r, c, z) in s.entries() {
                let i = r + c * s.rows;
                if i == gap {
                    gap += 1;
                }
                add(i, z);
            }
            if gap < s.rows * s.cols {
                add(gap, Z::default());
            }
        }
        _ => {}
    }
    positions
}

fn membership(a: &V, b: &V, nout: usize) -> Result<Vec<V>> {
    let shape = a.dims();
    if shape.contains(&0) {
        let empty = |kind: &str| V::vacant_nd(shape.clone(), kind);
        let mut result = vec![empty("logical")?];
        if nout == 2 {
            result.push(empty("double")?);
        }
        return Ok(result);
    }
    let rows = shape[0];
    let cols = crate::arrays::volume(&shape)? / rows;
    let mut locations = (nout == 2).then(|| Vec::with_capacity(rows * cols));
    let positions = first_positions(b);
    let flags = M::new(rows, cols, |r, c| {
        let i = r + c * rows;
        let z = match a {
            V::Num(m) | V::Tensor(_, m) => m.data[i],
            V::Sparse(s) => s.get(i),
            _ => unreachable!(),
        };
        let index = key(z).and_then(|k| positions.get(&k)).copied().unwrap_or(0);
        if let Some(loc) = &mut locations {
            loc.push(Z::from(index as f64));
        }
        if index == 0 {
            0.
        } else {
            1.
        }
    })?
    .typed(true);
    let mut result = vec![V::shaped(shape.clone(), flags)?];
    if let Some(data) = locations {
        result.push(V::shaped(
            shape,
            M {
                rows,
                cols,
                data: data.into(),
                logical: false,
                single: false,
            },
        )?);
    }
    Ok(result)
}
