//! One-based indexing with MATLAB column strides and bounded dense outputs.
use super::{value, Result, M, MAX, V, Z};
use crate::arrays::volume;

fn payload(v: &V) -> Result<&[Z]> {
    match v {
        V::Num(m) | V::Tensor(_, m) if !m.logical => Ok(m.data.as_slice()),
        V::Integer(_, x) => payload(x),
        x if x.is_vacant() => Ok(&[]),
        _ => Err("Indices numériques denses attendus".into()),
    }
}

fn positive(z: Z) -> Result<usize> {
    if z.im != 0. || z.re.fract() != 0. || !(1.0..=MAX as f64).contains(&z.re) {
        return Err("Indice entier positif attendu".into());
    }
    Ok(z.re as usize)
}

fn shape(v: &V) -> Result<Vec<usize>> {
    let raw = payload(v)?;
    if v.dims().len() != 2 || v.shape().0 != 1 || !(2..=16).contains(&raw.len()) {
        return Err("Vecteur ligne de 2 à 16 dimensions attendu".into());
    }
    let dims = raw
        .iter()
        .copied()
        .map(positive)
        .collect::<Result<Vec<_>>>()?;
    volume(&dims)?;
    Ok(dims)
}

fn dense(dims: Vec<usize>, values: Vec<Z>) -> Result<V> {
    if values.is_empty() {
        return V::vacant_nd(dims, "double");
    }
    V::shaped(
        dims,
        M {
            rows: 1,
            cols: values.len(),
            data: values.into(),
            single: false,
            logical: false,
        },
    )
}

pub(super) fn convert(name: &str, args: &[V], nout: usize) -> Result<Vec<V>> {
    let dims = shape(args.first().ok_or("Dimensions absentes")?)?;
    let size = volume(&dims)?;
    if name == "ind2sub" {
        if args.len() != 2 || !(1..=16).contains(&nout) {
            return Err("ind2sub attend une taille, les indices et de 1 à 16 sorties".into());
        }
        let input = payload(&args[1])?;
        if input.len() > MAX / nout {
            return Err("Trop de coordonnées demandées".into());
        }
        let mut offsets = input
            .iter()
            .map(|&z| {
                let i = positive(z)?;
                if i > size {
                    return Err("Indice linéaire hors limites".into());
                }
                Ok(i - 1)
            })
            .collect::<Result<Vec<_>>>()?;
        let mut out = Vec::with_capacity(nout);
        for axis in 0..nout {
            let n = if axis + 1 == nout {
                size
            } else {
                dims.get(axis).copied().unwrap_or(1)
            };
            let values = offsets
                .iter_mut()
                .map(|i| {
                    let coord = 1 + *i % n;
                    *i /= n;
                    Z::from(coord as f64)
                })
                .collect();
            out.push(dense(args[1].dims(), values)?);
        }
        return Ok(out);
    }
    if nout != 1 || args.len() != dims.len() + 1 {
        return Err("sub2ind attend un indice par dimension".into());
    }
    let mut target = vec![1, 1];
    for arg in &args[1..] {
        if payload(arg)?.len() != 1 {
            if target != [1, 1] && target != arg.dims() {
                return Err("Dimensions d’indices incompatibles".into());
            }
            target = arg.dims();
        }
    }
    let count = if target.contains(&0) {
        0
    } else {
        volume(&target)?
    };
    let mut linear = vec![Z::from(1.); count];
    let mut stride = 1;
    for (arg, &n) in args[1..].iter().zip(&dims) {
        let coord = payload(arg)?;
        for (k, v) in linear.iter_mut().enumerate() {
            let i = positive(coord[k % coord.len()])?;
            if i > n {
                return Err("Indice de dimension hors limites".into());
            }
            v.re += ((i - 1) * stride) as f64;
        }
        stride *= n;
    }
    Ok(vec![dense(target, linear)?])
}

pub(super) fn accumulate(args: &[V]) -> Result<V> {
    if !(2..=5).contains(&args.len()) {
        return Err("accumarray attend indices, valeurs et options".into());
    }
    let (rows, axes) = args[0].shape();
    if rows == 0 || !(1..=16).contains(&axes) || args[0].dims().len() != 2 {
        return Err("Table de coordonnées non vide attendue".into());
    }
    let coord = payload(&args[0])?;
    let V::Num(values) = &args[1] else {
        return Err("Valeurs numériques denses attendues".into());
    };
    if values.cols != 1
        || values.rows != 1 && values.rows != rows
        || values.single
        || values.logical
        || values.complex()
    {
        return Err("Colonne de valeurs réelles double ou scalaire attendue".into());
    }
    let mut dims = vec![1; axes.max(2)];
    for j in 0..axes {
        for &z in &coord[j * rows..(j + 1) * rows] {
            dims[j] = dims[j].max(positive(z)?);
        }
    }
    if let Some(size) = args.get(2).filter(|v| !v.is_vacant()) {
        let d = shape(size)?;
        if dims.len() != d.len()
            || (axes == 1 && d[1] != 1)
            || dims.iter().zip(&d).any(|(x, y)| x > y)
        {
            return Err("Coordonnées hors dimensions de sortie".into());
        }
        dims = d;
    }
    let n = volume(&dims)?;
    let op = match args.get(3) {
        None | Some(V::Empty) => "sum",
        Some(V::Handle(h)) => match &**h {
            value::Handle::Named(name)
                if matches!(name.as_str(), "sum" | "mean" | "min" | "max") =>
            {
                name.as_str()
            }
            _ => return Err("Réduction accumarray non prise en charge".into()),
        },
        _ => return Err("Fonction de réduction attendue".into()),
    };
    let fill = match args.get(4) {
        None => 0.,
        Some(v) => v.clone().number()?,
    };
    let mut out = vec![Z::from(fill); n];
    let mut counts = vec![0usize; n];
    for i in 0..rows {
        let mut index = 0;
        for j in (0..axes).rev() {
            index = index * dims[j] + positive(coord[j * rows + i])? - 1;
        }
        let x = values.data[i % values.rows].re;
        let y = out[index].re;
        out[index].re = if counts[index] == 0 {
            x
        } else {
            match op {
                "min" => y.min(x),
                "max" => y.max(x),
                _ => y + x,
            }
        };
        counts[index] += 1;
    }
    if op == "mean" {
        for (x, c) in out.iter_mut().zip(counts) {
            if c > 0 {
                x.re /= c as f64;
            }
        }
    }
    dense(dims, out)
}
