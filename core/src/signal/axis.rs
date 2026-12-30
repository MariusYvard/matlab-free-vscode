//! Adjacent differences, trapezoids and RMS along one dense array dimension.
use super::{count, vector, Result, M, V, Z};

pub(super) fn evaluate(name: &str, mut args: Vec<V>) -> Result<V> {
    let integrate = matches!(name, "trapz" | "cumtrapz");
    // MATLAB resolves trapz(Y,dim) by the scalar last argument. With an
    // explicit third argument the second input is always the signal.
    let grid = if integrate && (args.len() == 3 || (args.len() == 2 && args[1].shape() != (1, 1))) {
        let x = args.remove(0).matrix()?;
        vector(&x)?;
        if x.complex() {
            return Err("Abscisses réelles attendues".into());
        }
        Some(x)
    } else {
        None
    };
    let input = args.remove(0);
    let order = if name == "diff" && !args.is_empty() {
        match args.remove(0) {
            V::Empty => 1,
            v => count(v.number()?)?,
        }
    } else {
        1
    };
    let mut dims = input.dims();
    let explicit = !args.is_empty();
    let axis = match args.pop() {
        Some(dim) => count(dim.number()?)? - 1,
        None => dims.iter().position(|&n| n != 1).unwrap_or(0),
    };
    let len = dims.get(axis).copied().unwrap_or(1);
    if grid
        .as_ref()
        .is_some_and(|x| x.data.len() != 1 && x.data.len() != len)
    {
        return Err("Dimension de grille incompatible".into());
    }
    let mut a = match input {
        V::Num(m) | V::Tensor(_, m) => m,
        V::Empty | V::EmptyRow => {
            return match name {
                "cumtrapz" | "diff" => Ok(input),
                "trapz" if !explicit => Ok(V::scalar(0.)),
                "trapz" if axis == 0 => Ok(V::EmptyRow),
                "rms" if !explicit => Ok(V::scalar(f64::NAN)),
                _ => Err("Forme vide non prise en charge".into()),
            }
        }
        _ => return Err(format!("{name} attend un tableau numérique dense")),
    };
    let stride: usize = dims[..axis.min(dims.len())].iter().product();
    let page = stride * len;
    if name == "diff" {
        if order >= len {
            // The differentiated axis alone becomes zero. An explicit
            // singleton dimension can also lie beyond the stored rank.
            if axis >= 16 {
                return Err("Dimension de différence supérieure à 16".into());
            }
            if !explicit && dims == [1, 1] {
                dims.fill(0);
            } else {
                dims.resize(dims.len().max(axis + 1), 1);
                dims[axis] = 0;
            }
            let kind = if a.single { "single" } else { "double" };
            return V::vacant_nd(dims, kind);
        }
        if order > 50_000_000 / a.data.len() {
            return Err("Ordre de différence trop élevé".into());
        }
        for width in (len - order..len).rev() {
            let block = width * stride;
            let mut out = M::new(a.data.len() / (width + 1) * width, 1, |_, _| 0.)?;
            for (src, dst) in a
                .data
                .chunks_exact(block + stride)
                .zip(out.data.chunks_exact_mut(block))
            {
                for (i, v) in dst.iter_mut().enumerate() {
                    *v = src[i + stride] - src[i];
                }
            }
            a = out;
        }
        dims[axis] -= order;
        return V::shaped(dims, a);
    }

    let cumulative = name == "cumtrapz";
    if !cumulative && axis < dims.len() {
        dims[axis] = 1;
    }
    let output_page = if cumulative { page } else { stride };
    let mut out = M::new(a.data.len() / page * output_page, 1, |_, _| 0.)?;
    for (src, dst) in a
        .data
        .chunks_exact(page)
        .zip(out.data.chunks_exact_mut(output_page))
    {
        for lane in 0..stride {
            if name == "rms" {
                let sum: f64 = src[lane..]
                    .iter()
                    .step_by(stride)
                    .map(|z| z.norm_sqr())
                    .sum();
                dst[lane] = Z::from((sum / len as f64).sqrt());
                continue;
            }
            let mut total = Z::default();
            for j in 1..len {
                let i = lane + stride * j;
                let dx = grid.as_ref().map_or(1., |x| {
                    if x.data.len() == 1 {
                        x.data[0].re
                    } else {
                        x.data[j].re - x.data[j - 1].re
                    }
                });
                total += (src[i - stride] + src[i]) * (dx / 2.);
                if cumulative {
                    dst[i] = total;
                }
            }
            if !cumulative {
                dst[lane] = total;
            }
        }
    }
    V::shaped(dims, out)
}
