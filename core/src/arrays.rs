use crate::{
    matrix::{count, Matrix as M, MAX, Z},
    value::{Data as V, MAX_CELLS},
    Result, Workspace,
};

impl V {
    pub fn dims(&self) -> Vec<usize> {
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

pub fn stack(mut args: Vec<V>) -> Result<V> {
    if args.remove(0).number()? != 3. {
        return Err("cat attend la dimension 3".into());
    }
    let (r, c) = args[0].shape();
    let dims = vec![r, c, args.len()];
    let mut data = Vec::with_capacity(volume(&dims)?);
    let mut logical = true;
    for arg in args {
        let m = arg.matrix()?;
        if (m.rows, m.cols) != (r, c) {
            return Err("Pages incompatibles".into());
        }
        logical &= m.logical;
        data.extend(m.data)
    }
    V::shaped(
        dims,
        M {
            rows: r,
            cols: c,
            data: data.into(),
            logical,
        },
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
        V::Num(m) | V::Tensor(_, m) => m.data,
        _ => return Err("Valeurs numériques attendues".into()),
    };
    if values.len() != 1 && values.len() != ids.len() {
        return Err("Taille de la sélection incompatible".into());
    }
    for (i, k) in ids.into_iter().enumerate() {
        let v = values[i % values.len()];
        m.data[k] = if m.logical {
            Z::from((v != Z::default()) as u8 as f64)
        } else {
            v
        }
    }
    Ok(())
}
