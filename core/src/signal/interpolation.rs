//! interp1, sharing the grid and interval search across all value columns.
use super::{vector, M, V, Z};
use crate::Result;

#[derive(Clone, Copy, PartialEq)]
enum Method {
    Linear,
    Nearest,
    Previous,
    Next,
    Pchip,
    Spline,
    Makima,
}

fn endpoint(d0: f64, d1: f64, fraction: f64) -> f64 {
    let slope = d0 + fraction * (d0 - d1);
    if d0 == 0. || slope.is_sign_positive() != d0.is_sign_positive() {
        0.
    } else if d0.is_sign_positive() != d1.is_sign_positive() && slope.abs() > 3. * d0.abs() {
        3. * d0
    } else {
        slope
    }
}

// Weighted harmonic mean. Scaling by the smaller magnitude avoids the
// product of two very small slopes underflowing to zero.
fn harmonic(a: f64, b: f64, weight: f64) -> f64 {
    if a == 0. || b == 0. || a.is_sign_positive() != b.is_sign_positive() {
        return 0.;
    }
    let scale = a.abs().min(b.abs());
    scale / (weight * (scale / a) + (1. - weight) * (scale / b))
}

fn pchip(h: &[f64], d: &[Z], slopes: &mut [Z]) {
    let last = d.len() - 1;
    for (i, j, k) in [(0, 0, 1), (last + 1, last, last - 1)] {
        let fraction = h[j] / (h[j] + h[k]);
        slopes[i] = Z::new(
            endpoint(d[j].re, d[k].re, fraction),
            endpoint(d[j].im, d[k].im, fraction),
        );
    }
    for i in 1..=last {
        let weight = (1. + h[i] / (h[i - 1] + h[i])) / 3.;
        let (a, b) = (d[i - 1], d[i]);
        slopes[i] = Z::new(harmonic(a.re, b.re, weight), harmonic(a.im, b.im, weight));
    }
}

fn akima_weighted(a: f64, b: f64, c: f64, d: f64) -> f64 {
    let w1 = (d - c).abs() + 0.5 * (d + c).abs();
    let w2 = (b - a).abs() + 0.5 * (b + a).abs();
    if w1 == 0. && w2 == 0. {
        return 0.;
    }
    let ratio = w1 / (w1 + w2);
    ratio * b + (1. - ratio) * c
}

fn makima(d: &[Z], slopes: &mut [Z]) {
    let last = d.len() - 1;
    // Continue the secants linearly for two extra intervals at either end.
    let mut b = d[0] * 2. - d[1];
    let mut a = b * 2. - d[0];
    let mut c = d[0];
    for (i, slope) in slopes.iter_mut().enumerate() {
        let next = d
            .get(i + 1)
            .copied()
            .unwrap_or_else(|| d[last] + (d[last] - d[last - 1]) * (i + 1 - last) as f64);
        *slope = Z::new(
            akima_weighted(a.re, b.re, c.re, next.re),
            akima_weighted(a.im, b.im, c.im, next.im),
        );
        (a, b, c) = (b, c, next);
    }
}

// Normalized tridiagonal system for the first derivatives. Eliminate the
// second neighbour in each not-a-knot equation using the adjacent interior
// equation. Three samples uniquely determine a quadratic instead.
fn spline(h: &[f64], d: &[Z], s: &mut [Z], upper: &mut [f64]) {
    let n = s.len();
    if n == 3 {
        let t = h[0] / (h[0] + h[1]);
        s[1] = d[0] * (1. - t) + d[1] * t;
        s[0] = d[0] * 2. - s[1];
        s[2] = d[1] * 2. - s[1];
        return;
    }
    let boundary = |j: usize, k: usize| {
        let t = h[j] / (h[j] + h[k]);
        let u = h[k] / (h[j] + h[k]);
        (u, d[j] * (u * (2. + t)) + d[k] * (t * t))
    };
    let (diag, rhs) = boundary(0, 1);
    upper[0] = 1. / diag;
    s[0] = rhs / diag;
    for i in 1..n - 1 {
        let span = h[i - 1] + h[i];
        let (lo, hi) = (h[i] / span, h[i - 1] / span);
        let pivot = 2. - lo * upper[i - 1];
        upper[i] = hi / pivot;
        let rhs = (d[i - 1] * lo + d[i] * hi) * 3.;
        s[i] = (rhs - s[i - 1] * lo) / pivot;
    }
    let (diag, rhs) = boundary(n - 2, n - 3);
    s[n - 1] = (rhs - s[n - 2]) / (diag - upper[n - 2]);
    for i in (0..n - 1).rev() {
        let next = s[i + 1];
        s[i] -= next * upper[i];
    }
}

fn numeric(value: V) -> Result<M> {
    match value {
        V::Num(m) | V::Tensor(_, m) => Ok(m),
        _ => Err("interp1 attend un tableau numérique dense".into()),
    }
}

pub(crate) fn call(mut args: Vec<V>) -> Result<V> {
    use Method::*;
    // interp1(v,xq[,method[,extrapolation]]) uses the sample numbers.
    let implicit = args.len() == 2 || args[2].text().is_ok();
    let grid = if implicit {
        None
    } else {
        let x = args.remove(0).matrix()?;
        vector(&x)?;
        Some(x.real_data()?)
    };
    let dims = args[0].dims();
    let samples = numeric(args.remove(0))?;
    let mut shape = args[0].dims();
    let query = numeric(args.remove(0))?;
    if query.complex() {
        return Err("Requête réelle attendue".into());
    }
    let method = match args
        .first()
        .map(V::text)
        .transpose()?
        .unwrap_or("linear")
        .to_ascii_lowercase()
        .as_str()
    {
        "linear" => Linear,
        "nearest" => Nearest,
        "previous" => Previous,
        "next" => Next,
        "pchip" => Pchip,
        "spline" => Spline,
        "makima" => Makima,
        _ => return Err("Méthode interp1 inconnue".into()),
    };
    let cubic = matches!(method, Pchip | Spline | Makima);
    let fill = match args.as_slice() {
        [] | [_] => (!cubic).then_some(f64::NAN),
        [_, V::Num(m)] => Some(m.number()?),
        [_, mode] if mode.text()?.eq_ignore_ascii_case("extrap") => None,
        _ => return Err("Indiquez 'extrap' ou un scalaire réel".into()),
    };
    let single = dims.len() == 2 && dims.contains(&1);
    let n = if single { samples.data.len() } else { dims[0] };
    if n < 2 || grid.as_ref().is_some_and(|x| x.len() != n) {
        return Err("Grille et échantillons incompatibles ou trop courts".into());
    }
    if method == Pchip && n < 4 {
        return Err("interp1 pchip attend au moins quatre échantillons".into());
    }
    if cubic && samples.data.iter().any(|z| !z.is_finite()) {
        return Err("Échantillons finis attendus pour une interpolation cubique".into());
    }
    let nq = query.data.len();
    if !single {
        if shape.len() == 2 && shape.contains(&1) {
            shape = vec![nq];
        }
        shape.extend_from_slice(&dims[1..]);
    }
    let size = crate::arrays::volume(&shape)?;
    let mut grid = grid.unwrap_or_else(|| (1..=n).map(|i| i as f64).collect());
    if grid.iter().any(|v| !v.is_finite()) {
        return Err("Abscisses finies attendues".into());
    }
    let mut order = Vec::new();
    if !grid.is_sorted() {
        order.extend(0..n);
        order.sort_unstable_by(|&a, &b| grid[a].total_cmp(&grid[b]));
        grid = order.iter().map(|&i| grid[i]).collect();
    }
    if grid.windows(2).any(|p| p[0] == p[1]) || !(grid[n - 1] - grid[0]).is_finite() {
        return Err("Abscisses distinctes d’étendue finie attendues".into());
    }
    // Dense resampling on an increasing grid takes a single forward pass.
    // Keep binary search for sparse or unordered query points.
    let ordered = nq >= n / 4 && query.data.windows(2).all(|p| p[0].re <= p[1].re);
    let mut cursor = 0;
    let intervals: Vec<_> = query
        .data
        .iter()
        .map(|q| {
            if ordered {
                while cursor + 2 < n && grid[cursor + 1] <= q.re {
                    cursor += 1;
                }
                cursor
            } else {
                grid.partition_point(|&x| x <= q.re).clamp(1, n - 1) - 1
            }
        })
        .collect();
    let h: Vec<_> = grid.windows(2).map(|p| p[1] - p[0]).collect();
    let mut reordered = Vec::with_capacity(order.len());
    let mut d = Vec::new();
    let mut slopes = vec![Z::default(); if cubic { n } else { 0 }];
    let mut upper = vec![0.; if method == Spline { n - 1 } else { 0 }];
    let mut out = Vec::with_capacity(size);
    for column in samples.data.chunks_exact(n) {
        let y = if order.is_empty() {
            column
        } else {
            reordered.clear();
            reordered.extend(order.iter().map(|&i| column[i]));
            &reordered
        };
        if cubic {
            d.clear();
            d.extend(y.windows(2).zip(&h).map(|(p, &step)| (p[1] - p[0]) / step));
            match method {
                _ if n == 2 => slopes.fill(d[0]),
                Spline => spline(&h, &d, &mut slopes, &mut upper),
                Pchip => pchip(&h, &d, &mut slopes),
                Makima => makima(&d, &mut slopes),
                _ => unreachable!(),
            }
            if slopes.iter().any(|s| !s.is_finite()) {
                return Err("Pente d’interpolation non finie".into());
            }
        }
        for (q, &i) in query.data.iter().zip(&intervals) {
            let x = q.re;
            if x.is_nan() {
                out.push(Z::from(f64::NAN));
                continue;
            }
            if x < grid[0] || x > grid[n - 1] {
                if let Some(value) = fill {
                    out.push(Z::from(value));
                    continue;
                }
            }
            let (a, b) = (y[i], y[i + 1]);
            let t = (x - grid[i]) / h[i];
            out.push(if x == grid[i] {
                a
            } else if x == grid[i + 1] {
                b
            } else {
                match method {
                    Nearest => {
                        if t < 0.5 {
                            a
                        } else {
                            b
                        }
                    }
                    Previous => {
                        if x > grid[n - 1] {
                            b
                        } else {
                            a
                        }
                    }
                    Next => {
                        if x < grid[0] {
                            a
                        } else {
                            b
                        }
                    }
                    Linear => a * (1. - t) + b * t,
                    _ => {
                        let delta = b - a;
                        let left = slopes[i] * h[i];
                        let right = slopes[i + 1] * h[i];
                        let quadratic = delta * 3. - left * 2. - right;
                        let cubic = left + right - delta * 2.;
                        a + (left + (quadratic + cubic * t) * t) * t
                    }
                }
            });
        }
    }
    V::shaped(
        shape,
        M {
            rows: nq,
            cols: size / nq,
            single: false,
            logical: false,
            data: out.into(),
        },
    )
}
