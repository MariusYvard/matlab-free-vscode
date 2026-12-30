//! Reductions over dense MATLAB array slices in column-major order.
use super::{matrix, value, Result, M, V, Z};

/// Pack only non-contiguous lanes. Reuse the matrix comparison code for
/// phase ties and NaNs, and retain MATLAB's one-based positions per lane.
pub(super) fn extrema(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let V::Tensor(mut dims, mut m) = args.remove(0) else {
        return Err("Tableau multidimensionnel attendu".into());
    };
    let axis = match args.pop() {
        Some(dim) => matrix::count(dim.number()?)? - 1,
        None => dims.iter().position(|&n| n != 1).unwrap_or(0),
    };
    let width = dims.get(axis).copied().unwrap_or(1);
    let stride: usize = dims.iter().take(axis).product();
    let lanes = m.data.len() / width;
    let (single, logical) = (m.single, m.logical);
    if let Some(size) = dims.get_mut(axis) {
        *size = 1;
    }
    if stride == 1 || width == 1 {
        m.rows = width;
        m.cols = lanes;
    } else {
        m = M::new(width, lanes, |j, lane| {
            let start = lane % stride + lane / stride * width * stride;
            m.data[start + j * stride]
        })?;
    }
    let mut result = matrix::extrema(name, m, 1)?;
    result[0].single = single;
    result[0].logical = logical;
    result
        .into_iter()
        .take(nout)
        .map(|a| V::shaped(dims.clone(), a))
        .collect()
}

fn shape(dims: &[usize], axes: &[V]) -> Result<Vec<usize>> {
    let mut out = dims.to_vec();
    match axes {
        [] if dims == [0, 0] => out.fill(1),
        [] => out[dims.iter().position(|&n| n != 1).unwrap_or(0)] = 1,
        [V::Text(s)] if s.eq_ignore_ascii_case("all") => out.fill(1),
        [V::Num(m)] if m.rows.min(m.cols) == 1 && m.data.len() <= 16 => {
            let mut used = Vec::new();
            for d in m.real_data()? {
                let axis = matrix::count(d)? - 1;
                if used.contains(&axis) {
                    return Err("Dimension répétée dans le vecteur d’axes".into());
                }
                used.push(axis);
                if let Some(size) = out.get_mut(axis) {
                    *size = 1;
                }
            }
        }
        _ => return Err("Dimension, vecteur de 16 axes distincts maximum ou 'all' attendu".into()),
    }
    Ok(out)
}

// Split outer pages until the remaining samples either share a destination
// or all have different destinations. No permutation or temporary array.
// A reduced axis reuses the same output range for each of its pages.
fn visit(
    data: &[Z],
    dims: &[usize],
    shape: &[usize],
    start: usize,
    len: usize,
    push: &mut impl FnMut(usize, Z),
) {
    if len == 1 {
        for &x in data {
            push(start, x);
        }
    } else if len == data.len() {
        for (i, &x) in data.iter().enumerate() {
            push(start + i, x);
        }
    } else {
        let k = dims.len() - 1;
        let width = len / shape[k];
        let stride = if shape[k] == 1 { 0 } else { width };
        for (j, page) in data.chunks_exact(data.len() / dims[k]).enumerate() {
            visit(
                page,
                &dims[..k],
                &shape[..k],
                start + j * stride,
                width,
                push,
            );
        }
    }
}

pub(super) fn call(name: &str, mut args: Vec<V>) -> Result<V> {
    // Keep the existing 2-D kernels for ordinary matrix calls. any differs
    // because a NaN by itself must not make a lane true.
    if name != "any"
        && matches!(args.first(), Some(V::Num(_)))
        && (args.len() == 1
            || matches!(args.as_slice(), [_, V::Num(m)]
            if matches!(m.number(), Ok(1. | 2.))))
    {
        return value::call(name, args);
    }
    if args.is_empty() {
        return Err(format!("Argument manquant pour {name}"));
    }
    let input = args.remove(0);
    let logical = matches!(name, "any" | "all");
    let mut omit = false;
    if !logical {
        if let Some(V::Text(flag)) = args.last() {
            match flag.to_ascii_lowercase().as_str() {
                "omitnan" | "omitmissing" => {
                    omit = true;
                    args.pop();
                }
                "includenan" | "includemissing" => {
                    args.pop();
                }
                _ => {}
            }
        }
    }
    let dims = input.dims();
    let out = shape(&dims, &args)?;
    let mut m = match input {
        V::Num(m) | V::Tensor(_, m) => m,
        V::Empty if out.contains(&0) => return Ok(V::Empty),
        V::Empty => {
            return Ok(match name {
                "mean" => V::scalar(f64::NAN),
                "prod" => V::scalar(1.),
                "any" | "all" => V::boolean(name == "all"),
                _ => V::scalar(0.),
            })
        }
        _ => return Err(format!("{name} attend un tableau numérique dense")),
    };
    if !logical && !omit && out == dims {
        m.logical = false;
        return V::shaped(out, m);
    }
    let len = out.iter().product::<usize>();
    // Global tests stop at the first decisive element, including on volumes.
    if logical && len == 1 {
        return Ok(V::boolean(if name == "any" {
            m.data.iter().any(|&x| !x.is_nan() && x != Z::default())
        } else {
            !m.data.contains(&Z::default())
        }));
    }
    let init = if matches!(name, "prod" | "all") {
        1.
    } else {
        0.
    };
    let mut result = M::new(len, 1, |_, _| init)?.typed(logical);
    let dest = result.data.as_mut_slice();
    let complex = name == "prod" && m.complex();
    let mut counts = if omit && name == "mean" {
        vec![0usize; len]
    } else {
        vec![]
    };
    visit(&m.data, &dims, &out, 0, len, &mut |i, x| {
        if omit && x.is_nan() {
            return;
        }
        let v = &mut dest[i];
        match name {
            "prod" if complex => *v *= x,
            "prod" => v.re *= x.re,
            "any" if !x.is_nan() && x != Z::default() => v.re = 1.,
            "all" if x == Z::default() => v.re = 0.,
            "any" | "all" => {}
            _ => {
                *v += x;
                if !counts.is_empty() {
                    counts[i] += 1;
                }
            }
        }
    });
    if name == "mean" {
        let width = m.data.len() / len;
        for (i, v) in dest.iter_mut().enumerate() {
            let n = counts.get(i).copied().unwrap_or(width);
            if n == 0 {
                *v = Z::from(f64::NAN);
            } else {
                *v /= n as f64;
            }
        }
    }
    V::shaped(out, result.precision(m.single))
}
