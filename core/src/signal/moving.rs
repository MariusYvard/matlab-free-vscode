//! Linear-time sliding reductions on any dense column-major axis.
use super::{count, Result, M, MAX, V, Z};
use std::collections::VecDeque;

// A compensated sum avoids repeatedly losing small samples as a large
// observation enters and leaves a window. Nonfinite samples expire too.
#[derive(Default)]
struct Rolling {
    sum: f64,
    correction: f64,
    pos: i32,
    neg: i32,
}
impl Rolling {
    fn update(&mut self, value: f64, sign: i32) {
        if value == f64::INFINITY {
            self.pos += sign;
            return;
        }
        if value == f64::NEG_INFINITY {
            self.neg += sign;
            return;
        }
        let x = value * f64::from(sign);
        let y = self.sum + x;
        self.correction += if self.sum.abs() >= x.abs() {
            (self.sum - y) + x
        } else {
            (x - y) + self.sum
        };
        self.sum = y;
    }
    fn value(&self) -> f64 {
        match (self.pos > 0, self.neg > 0) {
            (true, true) => f64::NAN,
            (true, false) => f64::INFINITY,
            (false, true) => f64::NEG_INFINITY,
            _ => self.sum + self.correction,
        }
    }
}

pub(super) fn evaluate(name: &str, mut args: Vec<V>) -> Result<V> {
    let source = args.remove(0);
    let mut dims = source.dims();
    let a = match source {
        V::Num(m) | V::Tensor(_, m) => m,
        _ => return Err(format!("{name} attend un tableau numérique dense")),
    };
    let mean = name == "movmean";
    let extrema = matches!(name, "movmin" | "movmax");
    let win = args.remove(0).matrix()?;
    let mut grid = None;
    let axis = if matches!(args.first(), Some(V::Num(_))) {
        count(args.remove(0).number()?)? - 1
    } else {
        dims.iter().position(|&n| n > 1).unwrap_or(0)
    };
    let len = *dims.get(axis).ok_or("Dimension absente")?;
    let stride: usize = dims[..axis].iter().product();
    let lanes = a.data.len() / len;
    let mut omit = extrema;
    let mut discard = false;
    let mut pad: Option<Z> = None;
    let mut endpoints = false;
    while !args.is_empty() {
        match args.remove(0).text()?.to_ascii_lowercase().as_str() {
            "omitnan" | "omitmissing" => omit = true,
            "includenan" | "includemissing" => omit = false,
            "samplepoints" if grid.is_none() && !args.is_empty() => {
                let points = args.remove(0).matrix()?;
                super::vector(&points)?;
                let xs = points.real_data()?;
                if xs.len() != len
                    || xs.iter().any(|x| !x.is_finite())
                    || xs.windows(2).any(|w| w[0] >= w[1])
                {
                    return Err("SamplePoints doit fournir une abscisse finie strictement croissante par échantillon".into());
                }
                grid = Some(xs);
            }
            "endpoints" if !endpoints && !args.is_empty() => {
                endpoints = true;
                match args.remove(0) {
                    V::Num(m) if m.data.len() == 1 => {
                        let z = m.data[0];
                        if a.logical && extrema && (z.im != 0. || !(z.re == 0. || z.re == 1.)) {
                            return Err("Bord logique attendu".into());
                        }
                        pad = Some(z);
                    }
                    value => match value.text()?.to_ascii_lowercase().as_str() {
                        "shrink" => {}
                        "discard" => discard = true,
                        "fill" => {
                            pad = Some(Z::from(match name {
                                "movmin" if a.logical => 1.,
                                "movmax" if a.logical => 0.,
                                "movmin" => f64::INFINITY,
                                "movmax" => f64::NEG_INFINITY,
                                _ => f64::NAN,
                            }))
                        }
                        _ => return Err("Bord scalaire, shrink, discard ou fill attendu".into()),
                    },
                }
            }
            _ => return Err("Option de fenêtre non prise en charge".into()),
        }
    }
    let sampled = if let Some(xs) = grid {
        if discard || pad.is_some() {
            return Err("SamplePoints requiert ici Endpoints shrink".into());
        }
        Some(sampled_bounds(&xs, &win.real_data()?)?)
    } else {
        None
    };
    let (left, right) = if sampled.is_some() {
        (0, 0)
    } else {
        match win.real_data()?.as_slice() {
            [k] => {
                let k = count(*k)?;
                (k / 2, (k - 1) / 2)
            }
            [l, r]
                if *l >= 0.
                    && *r >= 0.
                    && l.fract() == 0.
                    && r.fract() == 0.
                    && *l <= MAX as f64
                    && *r <= MAX as f64 =>
            {
                (*l as usize, *r as usize)
            }
            _ => return Err("Fenêtre positive ou [avant après] attendue".into()),
        }
    };
    let bounds = |j: usize| {
        if let Some(intervals) = &sampled {
            return intervals[j];
        }
        let at = if discard { j + left } else { j };
        (at.saturating_sub(left), (at + right + 1).min(len))
    };
    let width = if discard {
        len.saturating_sub(left + right)
    } else {
        len
    };
    if width == 0 {
        if dims.len() > 2 {
            return Err("Fenêtre vide multidimensionnelle non représentable".into());
        }
        dims[axis] = 0;
        let kind = if extrema && a.logical {
            "logical"
        } else if a.single {
            "single"
        } else {
            "double"
        };
        return V::vacant(dims[0], dims[1], kind);
    }
    // Compare complex samples by absolute value, then phase, retaining
    // the first sample on ties. The queue only stores original indices.
    let complex = extrema && (a.complex() || pad.is_some_and(|p| p.im != 0.));
    let better = |candidate: Z, current: Z| {
        let ord = if complex {
            candidate
                .norm()
                .partial_cmp(&current.norm())
                .and_then(|cmp| {
                    if cmp.is_eq() {
                        candidate.arg().partial_cmp(&current.arg())
                    } else {
                        Some(cmp)
                    }
                })
        } else {
            candidate.re.partial_cmp(&current.re)
        };
        ord.is_some_and(|o| {
            if name == "movmin" {
                o.is_lt()
            } else {
                o.is_gt()
            }
        })
    };
    let mut result = vec![Z::default(); width * lanes];
    let mut deque = VecDeque::<usize>::new();
    for lane in 0..lanes {
        let page = lane / stride * stride;
        let base = page * len + lane % stride;
        let dest = page * width + lane % stride;
        let sample = |i: usize| a.data[base + i * stride];
        let (mut re, mut im) = (Rolling::default(), Rolling::default());
        let (mut start, mut end, mut missing) = (0, 0, 0i32);
        if extrema {
            // Monotone queue. Each index enters and leaves at most once.
            deque.clear();
            let mut last_nan = None;

            for j in 0..width {
                let (begin, limit) = bounds(j);
                while deque.front().is_some_and(|&i| i < begin) {
                    deque.pop_front();
                }
                while end < limit {
                    let value = sample(end);
                    if value.is_nan() {
                        last_nan = Some(end);
                    } else {
                        while deque.back().is_some_and(|&i| better(value, sample(i))) {
                            deque.pop_back();
                        }
                        deque.push_back(end);
                    }
                    end += 1;
                }
                let mut best = deque.front().map(|&i| sample(i));
                let mut missing = last_nan.is_some_and(|i| i >= begin);
                if let Some(p) = pad.filter(|_| end - begin < left + right + 1) {
                    if p.is_nan() {
                        missing = true
                    } else if best.is_none_or(|v| better(p, v)) {
                        best = Some(p)
                    }
                }
                result[dest + j * stride] = if missing && !omit {
                    Z::from(f64::NAN)
                } else {
                    best.unwrap_or(Z::from(f64::NAN))
                };
            }
            continue;
        }
        for j in 0..width {
            let (begin, limit) = bounds(j);
            let mut update = |idx: usize, sign: i32| {
                let z = sample(idx);
                if z.is_nan() {
                    missing += sign;
                } else {
                    re.update(z.re, sign);
                    im.update(z.im, sign);
                }
            };
            while start < begin {
                update(start, -1);
                start += 1;
            }
            while end < limit {
                update(end, 1);
                end += 1;
            }
            let mut n = end - start - missing as usize;
            let mut sum = Z::new(re.value(), im.value());
            let mut has_missing = missing != 0;
            // Do not materialise a wide padded window or maintain its
            // artificial samples in the rolling sum across positions.
            let outside = (left + right + 1).saturating_sub(end - start);
            if let Some(p) = pad.filter(|_| outside != 0) {
                if p.is_nan() {
                    has_missing = true
                } else {
                    sum += p * (outside as f64);
                    n += outside;
                }
            }
            result[dest + j * stride] = if (!omit && has_missing) || (mean && n == 0) {
                Z::from(f64::NAN)
            } else if mean {
                sum / n as f64
            } else {
                sum
            };
        }
    }
    dims[axis] = width;
    V::shaped(
        dims,
        M {
            rows: width,
            cols: lanes,
            single: false,
            logical: extrema && a.logical,
            data: result.into(),
        },
    )
}

// A scalar span is centered and half-open. A pair of distances includes
// both boundaries. Move both cursors only forward, shared across channels.
fn sampled_bounds(times: &[f64], window: &[f64]) -> Result<Vec<(usize, usize)>> {
    let (back, ahead, closed) = match window {
        [k] if k.is_finite() && *k > 0. => (k / 2., k / 2., false),
        [a, b] if a.is_finite() && b.is_finite() && *a >= 0. && *b >= 0. => (*a, *b, true),
        _ => return Err("Durée positive ou paire de distances non négatives attendue".into()),
    };
    let (mut begin, mut end) = (0, 0);
    let mut bounds = Vec::with_capacity(times.len());
    for (i, &center) in times.iter().enumerate() {
        while begin < i && center - times[begin] > back {
            begin += 1
        }
        end = end.max(i + 1);
        while end < times.len() {
            let offset = times[end] - center;
            if offset > ahead || (!closed && offset == ahead) {
                break;
            }
            end += 1;
        }
        bounds.push((begin, end));
    }
    Ok(bounds)
}
