use crate::{
    matrix::{count, Matrix as M, MAX},
    value::{Data as V, MAX_CELLS},
    Result, Workspace,
};

impl V {
    pub fn dims(&self) -> Vec<usize> {
        if let V::Vacant(_, _, _, Some(dims)) = self {
            return dims.to_vec();
        }
        if let V::Integer(_, v) = self {
            return v.dims();
        }
        if let V::Tensor(d, _) = self {
            return d.clone();
        }
        let (r, c) = self.shape();
        vec![r, c]
    }
    pub fn shaped(mut dims: Vec<usize>, mut m: M) -> Result<Self> {
        if volume(&dims)? != m.data.len() {
            return Err("Nombre d’éléments incompatible".into());
        }
        while dims.len() > 2 && dims.last() == Some(&1) {
            dims.pop();
        }
        m.rows = dims[0];
        m.cols = m.data.len() / m.rows;
        if dims.len() > 2 {
            Ok(V::Tensor(dims, m))
        } else {
            Ok(V::Num(m))
        }
    }
}

pub fn volume(dims: &[usize]) -> Result<usize> {
    if !(2..=16).contains(&dims.len()) {
        return Err("Entre 2 et 16 dimensions attendues".into());
    }
    dims.iter().try_fold(1usize, |n, &d| {
        if d == 0 || d > MAX / n {
            Err("Dimensions vides ou trop grandes".into())
        } else {
            Ok(n * d)
        }
    })
}

pub fn shape_call(name: &str, mut args: Vec<V>) -> Result<V> {
    let source = if name == "reshape" {
        Some(match args.remove(0) {
            V::Num(m) | V::Tensor(_, m) => m,
            _ => return Err("Tableau numérique attendu".into()),
        })
    } else {
        None
    };
    let mut dims = if args.len() == 1 {
        args.remove(0)
            .matrix()?
            .real_data()?
            .into_iter()
            .map(count)
            .collect::<Result<Vec<_>>>()?
    } else {
        let mut inferred = None;
        let mut dims = vec![];
        for (i, arg) in args.into_iter().enumerate() {
            if matches!(arg, V::Empty) && source.is_some() && inferred.is_none() {
                inferred = Some(i);
                dims.push(1)
            } else {
                dims.push(count(arg.number()?)?)
            }
        }
        if let (Some(i), Some(m)) = (inferred, &source) {
            dims[i] = m.data.len() / volume(&dims)?
        }
        dims
    };
    if dims.len() == 1 && source.is_none() {
        dims.push(dims[0])
    }
    let n = volume(&dims)?;
    let m = if let Some(m) = source {
        m
    } else {
        M::new(n, 1, |_, _| matches!(name, "true" | "ones") as u8 as f64)?
            .typed(matches!(name, "true" | "false"))
    };
    V::shaped(dims, m)
}

// Concatenate entire contiguous slabs in MATLAB column order. Pad missing
// dimensions with ones, never flatten nested pages into the second axis.
pub fn stack(mut args: Vec<V>) -> Result<V> {
    let dim = count(args.remove(0).number()?)?;
    if dim > 16 || args.is_empty() {
        return Err("cat attend une dimension entre 1 et 16 et un tableau".into());
    }
    let axis = dim - 1;
    let rank = args.iter().map(|x| x.dims().len()).max().unwrap().max(dim);
    let mut dst = args[0].dims();
    dst.resize(rank, 1);
    dst[axis] = 0;
    let mut parts = Vec::new();
    let mut logical = true;
    let mut single = false;
    for arg in args {
        let mut shape = arg.dims();
        shape.resize(rank, 1);
        let m = match arg {
            V::Num(m) | V::Tensor(_, m) => m,
            _ => return Err("cat attend des tableaux numériques denses".into()),
        };
        if shape
            .iter()
            .enumerate()
            .any(|(i, &n)| i != axis && n != dst[i])
        {
            return Err("Dimensions incompatibles pour cat".into());
        }
        dst[axis] = dst[axis]
            .checked_add(shape[axis])
            .ok_or("Tableau trop grand")?;
        logical &= m.logical;
        single |= m.single;
        let width = shape[..=axis].iter().product::<usize>();
        parts.push((m, width));
    }
    let mut data = Vec::with_capacity(volume(&dst)?);
    for slab in 0..dst[dim..].iter().product::<usize>() {
        for (m, width) in &parts {
            data.extend_from_slice(&m.data[slab * width..(slab + 1) * width]);
        }
    }
    V::shaped(
        dst,
        M {
            rows: data.len(),
            cols: 1,
            data: data.into(),
            logical,
            single: false,
        }
        .precision(single),
    )
}

pub fn records(args: Vec<V>) -> Result<V> {
    let mut dims = None;
    let mut pairs = vec![];
    let mut it = args.into_iter();
    while let Some(k) = it.next() {
        let key = k.text()?.to_owned();
        if !crate::script::valid_name(&key) || pairs.iter().any(|(s, _)| s == &key) {
            return Err("Champ invalide ou en double".into());
        }
        let mut v = it.next().ok_or("Valeur de champ absente")?;
        if let V::Cells(r, c, ref mut cells) = v {
            if cells.len() == 1 {
                v = cells.remove(0)
            } else {
                if cells.is_empty() || dims.is_some_and(|d| d != (r, c)) {
                    return Err("Dimensions des champs incompatibles".into());
                }
                dims = Some((r, c));
                pairs.push((key, std::mem::take(cells)));
                continue;
            }
        }
        pairs.push((key, vec![v]));
    }
    let (r, c) = dims.unwrap_or((1, 1));
    let n = r * c;
    if n > MAX_CELLS {
        return Err("Trop de structures".into());
    }
    let mut cost = n;
    let mut items = vec![Workspace::new(); n];
    for (name, values) in pairs {
        for (i, m) in items.iter_mut().enumerate() {
            let v = &values[i % values.len()];
            cost += v.weight(0)? + 8;
            if cost > 2 * MAX {
                return Err("Trop de valeurs".into());
            }
            m.insert(name.clone(), v.clone());
        }
    }
    Ok(if n == 1 {
        V::Record(items.remove(0))
    } else {
        V::Records(r, c, items)
    })
}

pub fn assign(m: &mut M, ids: Vec<usize>, rhs: V) -> Result<()> {
    let values = match rhs {
        V::Num(a) | V::Tensor(_, a) => {
            if m.single && !a.single {
                a.precision(true).data
            } else {
                a.data
            }
        }
        _ => return Err("Valeurs numériques attendues".into()),
    };
    if values.len() != 1 && values.len() != ids.len() {
        return Err("Taille de la sélection incompatible".into());
    }
    m.data.assign(&ids, &values, m.logical);
    Ok(())
}
