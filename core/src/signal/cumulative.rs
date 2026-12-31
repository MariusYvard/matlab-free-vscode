//! Inclusive, shape-preserving scans over dense column-major arrays.
use super::{count, Result, V, Z};

// An extreme is selected from the input, never reconstructed from its norm.
// In particular, comparing a real lane of a complex array uses magnitude too.
fn extreme(a: Z, b: Z, maximum: bool, complex: bool, omit: bool) -> Z {
    if b.is_nan() {
        return if omit { a } else { b };
    }
    if a.is_nan() {
        return if omit { b } else { a };
    }
    let order = if complex {
        let x = a.norm();
        let y = b.norm();
        if x == y {
            a.arg().partial_cmp(&b.arg())
        } else {
            x.partial_cmp(&y)
        }
    } else {
        a.re.partial_cmp(&b.re)
    };
    if order.is_some_and(|o| if maximum { o.is_lt() } else { o.is_gt() }) {
        b
    } else {
        a
    }
}

pub(crate) fn call(name: &str, args: Vec<V>) -> Result<V> {
    scan(name, args, None)
}

pub(crate) fn scan(
    name: &str,
    mut args: Vec<V>,
    integer: Option<crate::value::IntegerKind>,
) -> Result<V> {
    let input = args.remove(0);
    let dims = input.dims();
    let axis = if matches!(args.first(), Some(V::Num(_))) {
        count(args.remove(0).number()?)? - 1
    } else {
        dims.iter().position(|&n| n != 1).unwrap_or(0)
    };
    let direction = args.first().map(V::text).transpose()?.unwrap_or_default();
    let reverse = direction.eq_ignore_ascii_case("reverse");
    if reverse || direction.eq_ignore_ascii_case("forward") {
        args.remove(0);
    }
    let extrema = matches!(name, "cummax" | "cummin");
    let omit = match args.as_slice() {
        [] => extrema,
        [v] => match v.text()?.to_ascii_lowercase().as_str() {
            "omitnan" | "omitmissing" => true,
            "includenan" | "includemissing" => false,
            _ => return Err(format!("Option inconnue pour {name}")),
        },
        _ => return Err(format!("Ordre ou nombre d’arguments incorrect pour {name}")),
    };
    let mut m = match input {
        V::Empty => return Ok(V::Empty),
        V::Num(m) | V::Tensor(_, m) => m,
        _ => return Err(format!("{name} attend un tableau numérique dense")),
    };
    m.logical &= extrema;
    let len = dims.get(axis).copied().unwrap_or(1);
    if len == 1 && (extrema || !omit) {
        return V::shaped(dims, m);
    }
    let complex = name != "cumsum" && m.complex();
    let stride: usize = dims[..axis.min(dims.len())].iter().product();
    let data = m.data.as_mut_slice();
    // Missing samples contribute the neutral element for sum/product.
    // Replace only input NaNs. Never discard a NaN created by arithmetic.
    if !extrema && omit {
        let neutral = Z::from(if name == "cumprod" { 1. } else { 0. });
        for value in &mut *data {
            if value.is_nan() {
                *value = neutral;
            }
        }
    }
    let combine = |a: Z, b: Z| {
        let z = match name {
            "cumsum" => a + b,
            "cumprod" if complex => a * b,
            "cumprod" => Z::from(a.re * b.re),
            _ => extreme(a, b, name == "cummax", complex, omit),
        };
        // Integer scans saturate at every step. A later negative increment
        // must use the previously saturated value, not a floating prefix sum.
        match integer {
            Some(k) => Z::new(k.component(z.re), k.component(z.im)),
            None => z,
        }
    };
    // Scan adjacent slabs in memory order. The previous slab already holds
    // the partial results, so no additional lane accumulators are needed.
    for slab in data.chunks_exact_mut(len * stride) {
        if reverse {
            for i in (0..slab.len() - stride).rev() {
                slab[i] = combine(slab[i + stride], slab[i]);
            }
        } else {
            for i in stride..slab.len() {
                slab[i] = combine(slab[i - stride], slab[i]);
            }
        }
    }
    V::shaped(dims, m)
}
