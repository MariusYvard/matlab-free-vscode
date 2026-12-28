//! Descriptive statistics and signal measurements with a shared column-major
//! lane traversal. No tensor transposition or per-lane buffer allocation.
use super::{Data, Matrix, Result, Z};

fn median(x: &mut [f64]) -> f64 {
    if x.is_empty() {
        return f64::NAN;
    }
    let n = x.len();
    let (a, b, _) = x.select_nth_unstable_by(n / 2, f64::total_cmp);
    if n.is_multiple_of(2) {
        a.iter().copied().fold(f64::NEG_INFINITY, f64::max) * 0.5 + *b * 0.5
    } else {
        *b
    }
}
fn statistic(name: &str, x: &mut Vec<f64>, flag: i32) -> Result<f64> {
    if matches!(name, "range" | "mad" | "skewness" | "kurtosis" | "iqr") {
        x.retain(|v| !v.is_nan());
    }
    if x.is_empty() || x.iter().any(|v| v.is_nan()) {
        return Ok(f64::NAN);
    }
    let n = x.len() as f64;
    let mean = || x.iter().sum::<f64>() / n;
    Ok(match name {
        "peak2peak" | "range" => {
            x.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                - x.iter().copied().fold(f64::INFINITY, f64::min)
        }
        "geomean" | "harmmean" => {
            if x.iter().any(|&v| v < 0.) {
                return Err("Échantillon positif attendu".into());
            }
            if name == "geomean" {
                (x.iter().map(|v| v.ln()).sum::<f64>() / n).exp()
            } else {
                n / x.iter().map(|v| v.recip()).sum::<f64>()
            }
        }
        "mad" if flag == 0 => {
            let m = mean();
            x.iter().map(|v| (v - m).abs()).sum::<f64>() / n
        }
        "mad" => {
            let m = median(x);
            for v in x.iter_mut() {
                *v = (*v - m).abs()
            }
            median(x)
        }
        "iqr" => {
            x.sort_unstable_by(f64::total_cmp);
            let q = |p: f64| {
                let t = (p * n - 0.5).clamp(0., n - 1.);
                let i = t as usize;
                if t.fract() == 0. {
                    x[i]
                } else {
                    x[i] * (1. - t.fract()) + x[i + 1] * t.fract()
                }
            };
            q(0.75) - q(0.25)
        }
        "moment" => {
            let m = mean();
            x.iter().map(|v| (v - m).powi(flag)).sum::<f64>() / n
        }
        _ => {
            let m = mean();
            let scale = x.iter().map(|v| (v - m).abs()).fold(0., f64::max);
            if scale == 0. {
                return Ok(f64::NAN);
            }
            let mom = |k| x.iter().map(|v| ((v - m) / scale).powi(k)).sum::<f64>() / n;
            let v = mom(2);
            if name == "skewness" {
                let g = mom(3) / (v * v.sqrt());
                if flag == 1 {
                    g
                } else if n <= 2. {
                    f64::NAN
                } else {
                    g * (n * (n - 1.)).sqrt() / (n - 2.)
                }
            } else {
                let g = mom(4) / (v * v);
                if flag == 1 {
                    g
                } else if n <= 3. {
                    f64::NAN
                } else {
                    3. + (n - 1.) * ((n + 1.) * g - 3. * (n - 1.)) / ((n - 2.) * (n - 3.))
                }
            }
        }
    })
}
pub(super) fn evaluate(name: &str, mut args: Vec<Data>) -> Result<Data> {
    let input = args.remove(0);
    let mut dims = input.dims();
    let m = match input {
        Data::Num(m) | Data::Tensor(_, m) if !m.logical => m,
        _ => return Err("Échantillons numériques denses non vides attendus".into()),
    };
    let complex = matches!(name, "rssq" | "peak2rms");
    if !complex && m.complex() {
        return Err("Échantillons réels attendus".into());
    }
    let flag = match name {
        "moment" => {
            let k = args.remove(0).number()?;
            if !(0.0..=64.0).contains(&k) || k.fract() != 0. {
                return Err("Ordre de moment entier de 0 à 64 attendu".into());
            }
            k as i32
        }
        "skewness" | "kurtosis" | "mad" | "zscore" => {
            let default = i32::from(matches!(name, "skewness" | "kurtosis"));
            if args.is_empty() {
                default
            } else {
                match args.remove(0) {
                    Data::Empty => default,
                    arg => match arg.number()? {
                        0. => 0,
                        1. => 1,
                        _ => return Err("Indicateur 0 ou 1 attendu".into()),
                    },
                }
            }
        }
        _ => 0,
    };
    let all = args.first().is_some_and(|v| v.text() == Ok("all"));
    let axis = if all {
        0
    } else if let Some(v) = args.pop() {
        crate::matrix::count(v.number()?)? - 1
    } else {
        dims.iter().position(|&n| n > 1).unwrap_or(0)
    };
    if axis >= 16 {
        return Err("Dimension supérieure à 16".into());
    }
    let width = if all {
        m.data.len()
    } else {
        dims.get(axis).copied().unwrap_or(1)
    };
    let stride = dims[..axis.min(dims.len())].iter().product::<usize>();
    let lanes = m.data.len() / width;
    let normalize = name == "zscore";
    let len = if normalize { m.data.len() } else { lanes };
    let mut result = Matrix::new(len, 1, |_, _| 0.)?;
    let mut x = Vec::with_capacity(width);
    for lane in 0..lanes {
        let at = lane / stride * stride * width + lane % stride;
        let values = m.data[at..].iter().step_by(stride).take(width);
        if complex {
            let mut norm = 0.0_f64;
            let mut peak = 0.0_f64;
            for z in values {
                let v = z.norm();
                norm = norm.hypot(v);
                peak = peak.max(v);
            }
            result.data[lane] = Z::from(if name == "rssq" {
                norm
            } else {
                peak / norm * (width as f64).sqrt()
            });
            continue;
        }
        x.clear();
        x.extend(values.map(|v| v.re));
        if normalize {
            let mu = x.iter().sum::<f64>() / width as f64;
            let sd = x.iter().fold(0.0_f64, |acc, v| acc.hypot(*v - mu))
                / ((width + flag as usize - 1).max(1) as f64).sqrt();
            for (i, &v) in x.iter().enumerate() {
                result.data[at + i * stride] = Z::from(if sd == 0. { 0. } else { (v - mu) / sd });
            }
        } else {
            result.data[lane] = Z::from(statistic(name, &mut x, flag)?);
        }
    }
    if !normalize {
        if all {
            dims = vec![1, 1]
        } else if axis < dims.len() {
            dims[axis] = 1;
        }
    }
    Data::shaped(dims, result)
}
