//! Dense operations retaining the complete column-major dimensional contract.
use super::{matrix, Data as V, Matrix as M, Result, MAX, Z};

fn dense(x: V) -> Result<M> {
    match x {
        V::Num(m) | V::Tensor(_, m) => Ok(m),
        _ => Err("Tableau dense attendu".into()),
    }
}

// Implicit expansion is checked per dimension. Treating the flattened
// columns as a single dimension would silently mix distinct pages.
pub(super) fn binary(x: V, op: &str, y: V) -> Result<V> {
    let mut a = x.dims();
    let mut b = y.dims();
    let x = dense(x)?;
    let y = dense(y)?;
    if op == "\\" && y.data.len() == 1 {
        return V::shaped(a, x.binary(".\\", y)?);
    }
    if (op == "*" && x.data.len() != 1 && y.data.len() != 1)
        || (op == "/" && y.data.len() != 1)
        || (op == "\\" && x.data.len() != 1)
        || op == "^"
    {
        return Err("Opérateur matriciel incompatible avec un tableau N-D".into());
    }
    if a == b || y.data.len() == 1 {
        return V::shaped(a, x.binary(op, y)?);
    }
    if x.data.len() == 1 {
        return V::shaped(b, x.binary(op, y)?);
    }
    let n = a.len().max(b.len());
    a.resize(n, 1);
    b.resize(n, 1);
    let mut out = Vec::with_capacity(n);
    for (&l, &r) in a.iter().zip(&b) {
        if l != r && l.min(r) != 1 {
            return Err("Dimensions incompatibles".into());
        }
        out.push(l.max(r));
    }
    let count = crate::arrays::volume(&out)?;
    let expand = |m: M, d: &[usize]| -> Result<M> {
        if d == out {
            return Ok(m);
        }
        M::new(out[0], count / out[0], |r, c| {
            let mut j = r + c * out[0];
            let (mut index, mut stride) = (0, 1);
            for (&size, &target) in d.iter().zip(&out) {
                if size != 1 {
                    index += (j % target) * stride;
                }
                stride *= size;
                j /= target;
            }
            m.data[index]
        })
        .map(|q| q.typed(m.logical).precision(m.single))
    };
    let m = expand(x, &a)?.binary(op, expand(y, &b)?)?;
    V::shaped(out, m)
}

pub(super) fn diag(mut args: Vec<V>) -> Result<V> {
    let k = if args.len() == 2 {
        args.pop().unwrap().number()?
    } else {
        0.
    };
    if k.fract() != 0. || k.abs() > MAX as f64 {
        return Err("Décalage entier borné attendu".into());
    }
    let off = k.abs() as usize;
    let (row, col) = if k < 0. { (off, 0) } else { (0, off) };
    if matches!(args[0], V::Empty) {
        return Ok(V::Empty);
    }
    let m = args.remove(0).matrix()?;
    let result = if m.rows.min(m.cols) == 1 {
        let side = m.data.len() + off;
        M::new(side, side, |r, c| {
            if r >= row && c >= col && r - row == c - col {
                m.data[r - row]
            } else {
                Z::default()
            }
        })?
    } else {
        let n = m.rows.saturating_sub(row).min(m.cols.saturating_sub(col));
        if n == 0 {
            return V::vacant(
                0,
                1,
                if m.logical {
                    "logical"
                } else if m.single {
                    "single"
                } else {
                    "double"
                },
            );
        }
        M::new(n, 1, |i, _| m.get(i + row, i + col))?
    };
    Ok(V::Num(result.typed(m.logical)))
}

// Distance to the next representable number for abs(x), including the
// subnormal range. At realmax, take the spacing of its own binade.
fn spacing(x: f64, single: bool) -> f64 {
    if !x.is_finite() {
        return f64::NAN;
    }
    if single {
        let e = (x as f32).to_bits() >> 23;
        f32::from_bits(((e.max(1)) << 23) + 1) as f64 - f32::from_bits(e.max(1) << 23) as f64
    } else {
        let e = x.to_bits() >> 52;
        f64::from_bits((e.max(1) << 52) + 1) - f64::from_bits(e.max(1) << 52)
    }
}
pub(super) fn inspect(name: &str, x: V) -> Result<V> {
    if matches!(x, V::Empty) {
        return Ok(V::Empty);
    }
    let shape = x.dims();
    let m = dense(x)?;
    if name == "eps" {
        if m.logical {
            return Err("Entrée flottante attendue".into());
        }
        return V::shaped(
            shape,
            M::new(m.rows, m.cols, |r, c| spacing(m.get(r, c).norm(), m.single))?,
        );
    }
    let mut values: Vec<_> = m
        .data
        .iter()
        .copied()
        .filter(|z| name == "unique" || *z != Z::default())
        .collect();
    if values.is_empty() {
        return Ok(V::Empty);
    }
    if name == "unique" {
        let complex = m.complex();
        values.sort_by(|x, y| {
            if x.is_nan() || y.is_nan() {
                x.is_nan().cmp(&y.is_nan())
            } else if complex {
                (x.norm(), x.arg())
                    .partial_cmp(&(y.norm(), y.arg()))
                    .unwrap()
            } else {
                x.re.partial_cmp(&y.re).unwrap()
            }
        });
        values.dedup();
    }
    let (r, c) = if name == "unique" && shape.len() == 2 && m.rows == 1 {
        (1, values.len())
    } else {
        (values.len(), 1)
    };
    Ok(V::Num(
        M::new(r, c, |i, j| values[i + j * r])?.typed(m.logical),
    ))
}

pub(super) fn reduce(name: &str, mut args: Vec<V>) -> Result<V> {
    let mut shape = args[0].dims();
    let axis = if args.len() == 3 {
        matrix::count(args.pop().unwrap().number()?)? - 1
    } else {
        shape.iter().position(|&n| n != 1).unwrap_or(0)
    };
    let x = args.remove(0);
    let mut other = None;
    let mut population = false;
    if name == "dot" {
        let y = args.remove(0);
        if matches!((&x, &y), (V::Empty, V::Empty)) {
            return Ok(V::scalar(0.));
        }
        let vectors = shape.len() == 2
            && y.dims().len() == 2
            && x.shape().0.min(x.shape().1) == 1
            && y.shape().0.min(y.shape().1) == 1
            && x.shape().0.max(x.shape().1) == y.shape().0.max(y.shape().1);
        if shape != y.dims() && !vectors {
            return Err("dot attend deux tableaux de même taille".into());
        }
        other = Some(dense(y)?);
    } else {
        if let Some(flag) = args.pop() {
            let w = if matches!(flag, V::Empty) {
                0.
            } else {
                flag.number()?
            };
            if !matches!(w, 0. | 1.) && !(shape == [1, 1] && w.is_finite() && w >= 0.) {
                return Err("Normalisation 0 ou 1 attendue".into());
            }
            population = w == 1.;
        }
        if matches!(x, V::Empty) {
            return Ok(V::scalar(f64::NAN));
        }
    }
    let m = dense(x)?;
    let stride: usize = shape.iter().take(axis).product();
    let width = shape.get(axis).copied().unwrap_or(1);
    if axis < shape.len() {
        shape[axis] = 1;
    }
    let out = M::new(shape[0], (m.data.len() / width) / shape[0], |r, c| {
        let j = r + c * shape[0];
        let base = (j / stride) * stride * width + j % stride;
        let ids = (0..width).map(|i| base + i * stride);
        if let Some(b) = other.as_ref() {
            return ids.map(|i| m.data[i].conj() * b.data[i]).sum::<Z>();
        }
        let mean = ids.clone().map(|i| m.data[i] / width as f64).sum::<Z>();
        let scale = if population {
            width
        } else {
            (width - 1).max(1)
        };
        let dev = ids
            .map(|i| (m.data[i] - mean).norm())
            .fold(0.0_f64, |acc, u| acc.hypot(u))
            / (scale as f64).sqrt();
        Z::from(if name == "std" { dev } else { dev * dev })
    })?;
    V::shaped(shape, out)
}
