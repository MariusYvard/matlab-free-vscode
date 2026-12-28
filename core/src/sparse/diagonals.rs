//! MATLAB spdiags aligns tall matrices on the column and wide ones on the row.
//! Read CSC directly, including when a dense expansion would exceed MAX.
use super::{dim, Matrix, Result, Sparse, MAX, V, Z};
use std::collections::BTreeSet;

fn offsets(d: &V) -> Result<Vec<isize>> {
    let V::Num(m) = d else {
        return Err("Vecteur de diagonales attendu".into());
    };
    if m.rows.min(m.cols) != 1 || m.complex() {
        return Err("Diagonales réelles attendues".into());
    }
    m.data
        .iter()
        .map(|z| {
            if z.re.fract() != 0. || z.re.abs() > MAX as f64 {
                Err("Indice de diagonale invalide".into())
            } else {
                Ok(z.re as isize)
            }
        })
        .collect()
}

fn location(r: usize, c: usize, k: usize, d: isize) -> Option<(usize, usize)> {
    let (i, j) = if r >= c {
        (k.checked_add_signed(-d)?, k)
    } else {
        (k, k.checked_add_signed(d)?)
    };
    (i < r && j < c).then_some((i, j))
}

pub(crate) fn diagonals(args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if args.is_empty() || args.len() > 4 || nout > if args.len() == 1 { 2 } else { 1 } {
        return Err("Signature spdiags invalide".into());
    }
    if args.len() <= 2 {
        let a = &args[0];
        let (r, c) = a.shape();
        let get = |i: usize, j: usize| match a {
            V::Num(m) => m.get(i, j),
            V::Sparse(s) => s.get(i + j * r),
            _ => unreachable!(),
        };
        let mut active = BTreeSet::new();
        match a {
            V::Sparse(s) => {
                if args.len() == 1 {
                    for (i, j, _) in s.entries() {
                        active.insert(j as isize - i as isize);
                    }
                }
            }
            V::Num(m) if !m.single && !m.logical => {
                if args.len() == 1 {
                    for j in 0..c {
                        for i in 0..r {
                            if get(i, j) != Z::default() {
                                active.insert(j as isize - i as isize);
                            }
                        }
                    }
                }
            }
            _ => return Err("Matrice double attendue".into()),
        }
        let d = if args.len() == 1 {
            active.into_iter().collect()
        } else {
            offsets(&args[1])?
        };
        if d.is_empty() || r.min(c) == 0 {
            return Err("Extraction de diagonales vides non disponible".into());
        }
        let mut out = vec![V::Num(Matrix::new(r.min(c), d.len(), |k, col| {
            location(r, c, k, d[col]).map_or_else(Z::default, |(i, j)| get(i, j))
        })?)];
        if nout == 2 {
            out.push(V::Num(Matrix::new(d.len(), 1, |i, _| d[i] as f64)?));
        }
        return Ok(out);
    }
    let V::Num(b) = &args[0] else {
        return Err("Colonnes denses attendues".into());
    };
    let d = offsets(&args[1])?;
    let (r, c) = if args.len() == 4 {
        (dim(&args[2])?, dim(&args[3])?)
    } else {
        args[2].shape()
    };
    let len = r.min(c);
    let scalar = b.data.len() == 1;
    let unique = d.iter().copied().collect::<BTreeSet<_>>();
    if len == 0
        || d.is_empty()
        || b.logical
        || b.single
        || unique.len() != d.len()
        || len > MAX / d.len()
        || (!scalar && (b.rows != len || (b.cols != 1 && b.cols != d.len())))
    {
        return Err("Colonnes ou diagonales spdiags incompatibles".into());
    }
    let mut entries = Vec::new();
    if args.len() == 3 {
        let mut keep = |i: usize, j: usize, z: Z| {
            if z != Z::default() && !unique.contains(&(j as isize - i as isize)) {
                entries.push((j, i, z));
            }
        };
        match &args[2] {
            V::Sparse(s) if !s.logical => {
                for (i, j, z) in s.entries() {
                    keep(i, j, z);
                }
            }
            V::Num(m) if !m.logical && !m.single => {
                for j in 0..c {
                    for i in 0..r {
                        keep(i, j, m.get(i, j));
                    }
                }
            }
            _ => return Err("Matrice double attendue".into()),
        }
    }
    for (col, &offset) in d.iter().enumerate() {
        for k in 0..len {
            if let Some((i, j)) = location(r, c, k, offset) {
                let z = if scalar {
                    b.data[0]
                } else {
                    b.get(k, col % b.cols)
                };
                if z != Z::default() {
                    entries.push((j, i, z));
                }
            }
        }
    }
    entries.sort_unstable_by_key(|&(j, i, _)| (j, i));
    let mut out = Sparse::empty(r, c, false)?;
    for (j, i, z) in entries {
        out.push(i, z)?;
        out.ptr[j + 1] += 1;
    }
    for j in 0..c {
        out.ptr[j + 1] += out.ptr[j];
    }
    Ok(vec![out.finish()])
}
