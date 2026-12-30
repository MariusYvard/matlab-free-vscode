//! Dense tensor lanes, shrinking or padded windows and phase unwrapping.
use super::{construct::vector, Data as V, Matrix as M, Result, Z};
use crate::matrix::count;
use std::f64::consts::{PI, TAU};

fn statistic(name: &str, v: &mut [Z], population: bool, complex: bool) -> Z {
    if name == "movprod" {
        return if complex {
            v.iter().copied().product()
        } else {
            Z::from(v.iter().map(|z| z.re).product::<f64>())
        };
    }
    if v.is_empty() || v.iter().any(|z| z.is_nan()) {
        return Z::from(f64::NAN);
    }
    if matches!(name, "medfilt1" | "movmedian") {
        let cmp = |a: &Z, b: &Z| {
            if complex {
                a.norm()
                    .total_cmp(&b.norm())
                    .then_with(|| a.arg().total_cmp(&b.arg()))
            } else {
                a.re.total_cmp(&b.re)
            }
        };
        let n = v.len();
        let (lo, m, _) = v.select_nth_unstable_by(n / 2, cmp);
        return if n.is_multiple_of(2) {
            lo.iter().copied().max_by(cmp).unwrap() * 0.5 + *m * 0.5
        } else {
            *m
        };
    }
    let mean = v.iter().sum::<Z>() / v.len() as f64;
    let norm = v
        .iter()
        .fold(0.0_f64, |norm, x| norm.hypot((*x - mean).norm()));
    let sd = norm / ((v.len() - usize::from(!population)).max(1) as f64).sqrt();
    Z::from(if name == "movvar" { sd * sd } else { sd })
}
pub(super) fn evaluate(name: &str, args: &[V]) -> Result<V> {
    let mut dims = args[0].dims();
    let mut tail = &args[1..];
    let mut tol = PI;
    let mut omit = false;
    let mut pad = name == "medfilt1";
    let mut discard = false;
    let mut pop = false;
    let mut span = (1, 1);
    if name == "unwrap" {
        if let Some(t) = tail.first() {
            if !matches!(t, V::Empty) {
                let v = t.clone().number()?;
                if !v.is_finite() || v < 0. {
                    return Err("Tolérance invalide".into());
                }
                tol = v.max(PI)
            }
            tail = &tail[1..];
        }
    } else {
        if let Some(w) = tail.first() {
            let param = vector(w)?.real_data()?;
            span = match param.as_slice() {
                [width] => {
                    let n = count(*width)?;
                    (n / 2, (n - 1) / 2)
                }
                [a, b] if name != "medfilt1" => (count(*a + 1.)? - 1, count(*b + 1.)? - 1),
                _ => return Err("Largeur scalaire ou paire arrière/avant attendue".into()),
            };
            tail = &tail[1..];
        }
        if matches!(name, "movvar" | "movstd") && matches!(tail.first(), Some(V::Num(_) | V::Empty))
        {
            pop = match &tail[0] {
                V::Empty => false,
                v => match v.clone().number()? {
                    0. => false,
                    1. => true,
                    _ => return Err("Indicateur 0 ou 1 attendu".into()),
                },
            };
            tail = &tail[1..]
        }
        if name == "medfilt1" && matches!(tail.first(), Some(V::Empty)) {
            tail = &tail[1..]
        }
    }
    let axis = if matches!(tail.first(), Some(V::Num(_))) {
        let i = count(tail[0].clone().number()?)? - 1;
        tail = &tail[1..];
        i
    } else {
        dims.iter().position(|&n| n > 1).unwrap_or(0)
    };
    while !tail.is_empty() {
        let opt = tail[0].text()?.to_ascii_lowercase();
        tail = &tail[1..];
        match opt.as_str() {
            "omitnan" | "omitmissing" => omit = true,
            "includenan" | "includemissing" => omit = false,
            "truncate" if name == "medfilt1" => pad = false,
            "zeropad" if name == "medfilt1" => pad = true,
            "endpoints" if !tail.is_empty() && name != "medfilt1" => {
                discard = match tail[0].text()?.to_ascii_lowercase().as_str() {
                    "discard" => true,
                    "shrink" => false,
                    _ => return Err("Gestion des bords inconnue".into()),
                };
                tail = &tail[1..]
            }
            _ => return Err("Option inconnue".into()),
        }
    }
    let x = match &args[0] {
        V::Empty if axis < 2 && !discard => return Ok(V::Empty),
        V::Num(m) | V::Tensor(_, m) if name == "unwrap" && m.logical && axis < dims.len() => {
            return Ok(args[0].clone())
        }
        V::Num(m) | V::Tensor(_, m)
            if name.starts_with("mov") || name == "unwrap" || !m.logical && !m.complex() =>
        {
            m
        }
        _ => return Err("Échantillons denses incompatibles".into()),
    };
    let complex = x.complex();
    let n = *dims.get(axis).ok_or("Dimension absente")?;
    let stride = dims[..axis].iter().product::<usize>();
    let (left, right) = span;
    if x.data.len() > 32_000_000 / (left + right + 1) {
        return Err("Trop de termes dans les fenêtres".into());
    }
    let width = if discard {
        n.checked_sub(left + right)
            .filter(|v| *v > 0)
            .ok_or("Aucune fenêtre complète")?
    } else {
        n
    };
    let mut out = M::new(x.data.len() / n * width, 1, |_, _| 0.)?;
    let mut work = Vec::with_capacity(left + right + 1);
    for lane in 0..x.data.len() / n {
        let at = lane / stride * stride * n + lane % stride;
        let base = lane / stride * stride * width + lane % stride;
        let val = |k: usize| x.data[at + k * stride];
        // Constant imaginary offsets cancel in each first difference.
        // A genuinely complex phase jump has no specified wrap direction.
        if name == "unwrap" && complex && (1..n).any(|k| val(k).im != val(0).im) {
            return Err("unwrap attend des écarts de phase réels".into());
        }
        let mut correction = 0.;
        let mut previous = f64::NAN;
        for i in 0..width {
            let result = if name == "unwrap" {
                let value = val(i).re;
                if value.is_finite() {
                    let dx = value - previous;
                    if dx.abs() > tol {
                        let jump = (dx + PI).rem_euclid(TAU) - PI;
                        correction += if jump == -PI && dx > 0. { PI } else { jump } - dx;
                    }
                    previous = value;
                }
                Z::new(value + correction, val(i).im)
            } else {
                let center = if discard { i + left } else { i };
                let start = center.saturating_sub(left);
                let end = (center + right + 1).min(n);
                work.clear();
                work.extend((start..end).map(val).filter(|x| !omit || !x.is_nan()));
                if pad {
                    work.resize(work.len() + left + right + 1 - (end - start), Z::default())
                }
                statistic(name, &mut work, pop, complex)
            };
            out.data[base + i * stride] = result
        }
    }
    dims[axis] = width;
    V::shaped(dims, out)
}

// Reduction and moving windows share the same order statistics. Store one
// lane at a time even for non-contiguous axes of a dense tensor.
pub(super) fn median(args: &[V]) -> Result<V> {
    let mut dims = args[0].dims();
    let mut axis = dims.iter().position(|&n| n > 1).unwrap_or(0);
    let mut omit = false;
    let mut all = false;
    for (i, opt) in args[1..].iter().enumerate() {
        match opt {
            V::Num(m) if i == 0 => axis = count(m.number()?)? - 1,
            v if i == 0 && v.text().is_ok_and(|s| s.eq_ignore_ascii_case("all")) => all = true,
            v if i + 2 == args.len() => {
                omit = match v.text()?.to_ascii_lowercase().as_str() {
                    "omitnan" | "omitmissing" => true,
                    "includenan" | "includemissing" => false,
                    _ => return Err("Option median inconnue".into()),
                }
            }
            _ => return Err("Arguments median invalides".into()),
        }
    }
    let input = match &args[0] {
        V::Num(m) | V::Tensor(_, m) => m,
        V::Empty if args.len() == 1 || all => return Ok(V::scalar(f64::NAN)),
        _ => return Err("median attend un tableau numérique dense".into()),
    };
    if all {
        axis = 0;
        dims = vec![input.data.len(), 1]
    }
    if axis >= dims.len() {
        return Ok(args[0].clone());
    }
    let inner: usize = dims[..axis].iter().product();
    let n = dims[axis];
    dims[axis] = 1;
    let complex = input.complex();
    let mut lane = Vec::with_capacity(n);
    let out = M::new(dims[0], input.data.len() / n / dims[0], |i, j| {
        let k = i + dims[0] * j;
        let start = (k / inner) * inner * n + k % inner;
        lane.clear();
        lane.extend(
            (0..n)
                .map(|p| input.data[start + p * inner])
                .filter(|v| !omit || !v.is_nan()),
        );
        if input.logical {
            return Z::from((lane.iter().filter(|v| v.re != 0.).count() * 2 >= n) as u8 as f64);
        }
        statistic("movmedian", &mut lane, false, complex)
    })?;
    V::shaped(dims, out.typed(input.logical).precision(input.single))
}
