//! Numerical partial derivatives and coefficient-space polynomial calculus.
use super::{vector, M, V, Z};
use crate::{matrix::MAX, Result};

enum Grid<'a> {
    Uniform(f64),
    Points(&'a [Z]),
}

fn grid(arg: Option<&V>, len: usize, shared: bool) -> Result<Grid<'_>> {
    match arg {
        None => Ok(Grid::Uniform(1.)),
        Some(V::Num(m)) if !m.logical && !m.complex() => {
            vector(m)?;
            let x = &m.data;
            if x.len() == 1 && x[0].re.is_finite() && x[0].re != 0. {
                return Ok(Grid::Uniform(x[0].re));
            }
            if !shared && x.len() == len && len > 1 && x.iter().all(|v| v.re.is_finite()) {
                let ascending = x[0].re < x[1].re;
                if x.windows(2).all(|p| {
                    if ascending {
                        p[0].re < p[1].re
                    } else {
                        p[0].re > p[1].re
                    }
                }) {
                    return Ok(Grid::Points(x));
                }
            }
            Err("gradient attend un pas fini non nul ou des coordonnées strictement monotones de la taille de l’axe".into())
        }
        _ => Err("Pas ou coordonnées réelles attendus".into()),
    }
}

pub(crate) fn gradient(mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if args.is_empty() {
        return Err("gradient attend un tableau numérique".into());
    }
    let input = args.remove(0);
    let dims = input.dims();
    let values = match input {
        V::Num(m) | V::Tensor(_, m) if !m.logical => m,
        _ => return Err("gradient attend un tableau numérique dense".into()),
    };
    // Both row and column vectors have just one varying direction.
    // Otherwise MATLAB returns x (columns), y (rows), then higher dimensions.
    let mut axes: Vec<_> = (0..dims.len()).collect();
    if dims.len() == 2 && dims.contains(&1) {
        axes = vec![usize::from(dims[0] == 1)];
    } else {
        axes.swap(0, 1);
    }
    let shared = axes.len() > 1 && args.len() == 1;
    if !(1..=axes.len()).contains(&nout) || (args.len() > 1 && args.len() != axes.len()) {
        return Err(
            "Nombre de pas ou de sorties incompatible avec les dimensions de gradient".into(),
        );
    }
    let mut result = Vec::with_capacity(nout);
    for (i, axis) in axes.into_iter().enumerate() {
        let len = dims[axis];
        let spacing = grid(args.get(if shared { 0 } else { i }), len, shared)?;
        if i >= nout {
            continue;
        }
        let stride: usize = dims[..axis].iter().product();
        let mut data = vec![Z::default(); values.data.len()];
        if len > 1 {
            // Blocks before and after the current coordinate are contiguous
            // in column-major storage. Use one neighbour at each boundary.
            for start in (0..data.len()).step_by(stride * len) {
                for k in 0..len {
                    let lo = k.saturating_sub(1);
                    let hi = (k + 1).min(len - 1);
                    let span = match spacing {
                        Grid::Uniform(h) => (hi - lo) as f64 * h,
                        Grid::Points(x) => x[hi].re - x[lo].re,
                    };
                    let left = start + lo * stride;
                    let right = start + hi * stride;
                    let dest = start + k * stride;
                    for j in 0..stride {
                        data[dest + j] = (values.data[right + j] - values.data[left + j]) / span;
                    }
                }
            }
        }
        result.push(V::shaped(
            dims.clone(),
            M {
                rows: values.rows,
                cols: values.cols,
                single: false,
                logical: false,
                data: data.into(),
            },
        )?);
    }
    Ok(result)
}

pub(crate) fn polynomial(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if !(1..=2).contains(&args.len())
        || !(nout == 1 || (name == "polyder" && args.len() == 2 && nout == 2))
    {
        return Err(format!(
            "Nombre d’arguments ou de sorties invalide pour {name}"
        ));
    }
    let a = args.remove(0).matrix()?;
    vector(&a)?;
    let n = a.data.len();
    if name == "polyint" {
        let c = match args.pop() {
            None => Z::default(),
            Some(V::Num(m)) if m.data.len() == 1 => m.data[0],
            _ => return Err("Constante d’intégration scalaire attendue".into()),
        };
        return Ok(vec![V::Num(M::new(1, n + 1, |_, i| {
            if i == n {
                c
            } else {
                a.data[i] / (n - i) as f64
            }
        })?)]);
    }
    let Some(b) = args.pop() else {
        return Ok(vec![V::Num(M::new(1, (n - 1).max(1), |_, i| {
            a.data[i] * (n - 1 - i) as f64
        })?)]);
    };
    let b = b.matrix()?;
    vector(&b)?;
    let m = b.data.len();
    let quotient = nout == 2;
    if n > 16_000_000 / m || n + m > MAX + 2 || (quotient && m > 16_000_000 / m) {
        return Err("Polynômes trop grands".into());
    }
    if quotient && b.data.iter().all(|z| *z == Z::default()) {
        return Err("Dénominateur polynomial nul".into());
    }
    // Accumulate a' b ± a b' directly. The constant × constant term is zero.
    let mut coefficients = vec![Z::default(); (n + m - 2).max(1)];
    for (i, x) in a.data.iter().enumerate() {
        let p = (n - 1 - i) as f64;
        for (j, y) in b.data.iter().enumerate() {
            let q = (m - 1 - j) as f64;
            let factor = if quotient { p - q } else { p + q };
            if factor != 0. {
                coefficients[i + j] += x * y * factor;
            }
        }
    }
    let first = coefficients
        .iter()
        .position(|v| *v != Z::default())
        .unwrap_or(coefficients.len() - 1);
    coefficients.drain(..first);
    let mut result = vec![V::Num(M {
        rows: 1,
        cols: coefficients.len(),
        single: false,
        logical: false,
        data: coefficients.into(),
    })];
    if quotient {
        let d = M::new(1, m, |_, i| b.data[i])?;
        result.push(super::call("conv", vec![V::Num(d.clone()), V::Num(d)])?);
    }
    Ok(result)
}
