//! Stable sorts over dense arrays. Ties retain their source order even
//! for descending sorts, including repeated NaNs and signed zeros.
use super::{matrix, Result, M, V};
use std::cmp::Ordering;

fn compare(a: f64, b: f64, descending: bool, missing_first: Option<bool>) -> Ordering {
    if let Some(ord) = a.partial_cmp(&b) {
        return if descending { ord.reverse() } else { ord };
    }
    let order = a.is_nan().cmp(&b.is_nan());
    if missing_first.unwrap_or(descending) {
        order.reverse()
    } else {
        order
    }
}

fn direction(s: &str) -> Result<bool> {
    if s.eq_ignore_ascii_case("descend") {
        Ok(true)
    } else if s.eq_ignore_ascii_case("ascend") {
        Ok(false)
    } else {
        Err("Ordre ascend ou descend attendu".into())
    }
}

pub(super) fn call(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if !(1..=2).contains(&nout) || args.is_empty() {
        return Err(format!("{name} attend un tableau et une ou deux sorties"));
    }
    let input = args.remove(0);
    let mut missing = None;
    if let [.., V::Text(key), V::Text(placement)] = args.as_slice() {
        if key.eq_ignore_ascii_case("MissingPlacement") {
            missing = match placement.to_ascii_lowercase().as_str() {
                "first" => Some(true),
                "last" => Some(false),
                "auto" => None,
                _ => return Err("MissingPlacement attend first, last ou auto".into()),
            };
            args.truncate(args.len() - 2);
        }
    }
    let descending = if let Some(V::Text(s)) = args.last() {
        let desc = direction(s)?;
        args.pop();
        Some(desc)
    } else {
        None
    };
    let param = match args.as_slice() {
        [] => None,
        [V::Num(m)] if !m.logical => Some(m),
        _ => return Err(format!("Paramètres non pris en charge pour {name}")),
    };
    if matches!(input, V::Empty) {
        if let Some(m) = param {
            if name == "sortrows" {
                return Err("Colonne de tri inexistante".into());
            }
            matrix::count(m.number()?)?;
        }
        return Ok(vec![V::Empty; nout]);
    }
    let dims = input.dims();
    let m = match input {
        V::Num(m) => m,
        V::Tensor(_, m) if name == "sort" => m,
        _ => return Err(format!("Tableau numérique dense attendu pour {name}")),
    };
    let complex = m.complex();
    if complex && name == "sortrows" {
        return Err("Tri complexe non pris en charge".into());
    }
    if name == "sortrows" {
        return rows(m, param, descending, missing, nout);
    }
    let axis = match param {
        Some(p) => matrix::count(p.number()?)? - 1,
        None => dims.iter().position(|&n| n > 1).unwrap_or(0),
    };
    let width = dims.get(axis).copied().unwrap_or(1);
    let stride: usize = dims.iter().take(axis).product();
    let mut out = m.clone();
    let mut indices = if nout == 2 {
        Some(M::new(m.rows, m.cols, |_, _| 1.)?)
    } else {
        None
    };
    if width > 1 {
        let dst = out.data.as_mut_slice();
        let mut ix = indices.as_mut().map(|idx| idx.data.as_mut_slice());
        let mut order = Vec::with_capacity(width);
        for base in (0..m.data.len()).step_by(width * stride) {
            for offset in 0..stride {
                let at = |i: usize| base + offset + i * stride;
                order.clear();
                order.extend(0..width);
                order.sort_by(|&a, &b| {
                    let (x, y) = (m.data[at(a)], m.data[at(b)]);
                    let desc = descending.unwrap_or(false);
                    if complex {
                        compare(x.norm(), y.norm(), desc, missing)
                            .then_with(|| compare(x.arg(), y.arg(), desc, missing))
                    } else {
                        compare(x.re, y.re, desc, missing)
                    }
                });
                for (i, &j) in order.iter().enumerate() {
                    dst[at(i)] = m.data[at(j)];
                    if let Some(idx) = &mut ix {
                        idx[at(i)].re = (j + 1) as f64;
                    }
                }
            }
        }
    }
    let mut result = vec![V::shaped(dims.clone(), out)?];
    if let Some(idx) = indices {
        result.push(V::shaped(dims, idx)?);
    }
    Ok(result)
}

fn rows(
    m: M,
    param: Option<&M>,
    desc: Option<bool>,
    missing: Option<bool>,
    nout: usize,
) -> Result<Vec<V>> {
    let mut columns = Vec::new();
    if let Some(p) = param {
        if p.rows.min(p.cols) != 1 || p.data.len() > m.cols {
            return Err("Vecteur de colonnes distinctes attendu".into());
        }
        let mut used = vec![false; m.cols];
        for value in p.real_data()? {
            let col = matrix::count(value.abs())? - 1;
            if col >= m.cols || used[col] || (value < 0. && desc.is_some()) {
                return Err("Colonne invalide, répétée ou sens de tri ambigu".into());
            }
            used[col] = true;
            columns.push((col, desc.unwrap_or(value < 0.)));
        }
    } else {
        columns.extend((0..m.cols).map(|i| (i, desc.unwrap_or(false))));
    }
    let mut order = (0..m.rows).collect::<Vec<_>>();
    order.sort_by(|&a, &b| {
        for &(col, descending) in &columns {
            let ord = compare(m.get(a, col).re, m.get(b, col).re, descending, missing);
            if ord != Ordering::Equal {
                return ord;
            }
        }
        Ordering::Equal
    });
    let mut result = vec![V::Num(
        M::new(m.rows, m.cols, |r, c| m.get(order[r], c))?.typed(m.logical),
    )];
    if nout == 2 {
        result.push(V::Num(M::new(m.rows, 1, |r, _| (order[r] + 1) as f64)?));
    }
    Ok(result)
}
