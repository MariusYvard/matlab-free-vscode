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
    if name == "geomean" && x.iter().any(|&v| v < 0.) {
        return Err("Échantillon positif attendu".into());
    }
    if matches!(
        name,
        "range" | "peak2peak" | "mad" | "skewness" | "kurtosis" | "iqr"
    ) {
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
// Use a real scale even for complex moments, so the phase of each
// difference survives normalization. NaNs are missing in range and moments.
fn complex_statistic(name: &str, samples: &mut Vec<Z>, flag: i32) -> Result<Z> {
    let nan = Z::from(f64::NAN);
    if matches!(name, "range" | "skewness" | "kurtosis") {
        samples.retain(|v| !v.is_nan());
    }
    if samples.is_empty() || samples.iter().any(|v| v.is_nan()) {
        return Ok(nan);
    }
    let n = samples.len() as f64;
    if matches!(name, "range" | "peak2peak") {
        let rank = |z: Z| (z.norm(), z.arg());
        let (mut lo, mut hi) = (samples[0], samples[0]);
        for &v in &samples[1..] {
            if rank(v) < rank(lo) {
                lo = v;
            }
            if rank(v) > rank(hi) {
                hi = v;
            }
        }
        return Ok(hi - lo);
    }
    if name == "harmmean" {
        if samples.contains(&Z::default()) {
            return Ok(Z::default());
        }
        let sum = samples.iter().copied().map(Z::finv).sum::<Z>();
        return Ok(Z::finv(sum) * n);
    }
    let center = samples.iter().sum::<Z>() / n;
    let scale = samples
        .iter()
        .map(|z| (*z - center).norm())
        .fold(0., f64::max);
    if scale == 0. || !scale.is_finite() {
        return Ok(nan);
    }
    let moment = |k| {
        samples
            .iter()
            .map(|z| ((*z - center) / scale).powi(k))
            .sum::<Z>()
            / n
    };
    let v = moment(2);
    if v == Z::default() {
        return Ok(nan);
    }
    if name == "skewness" {
        let g = moment(3) / (v * v.sqrt());
        Ok(if flag == 1 {
            g
        } else if n <= 2. {
            nan
        } else {
            g * ((n * (n - 1.)).sqrt() / (n - 2.))
        })
    } else {
        let g = moment(4) / (v * v);
        Ok(if flag == 1 {
            g
        } else if n <= 3. {
            nan
        } else {
            3. + (n - 1.) * ((n + 1.) * g - 3. * (n - 1.)) / ((n - 2.) * (n - 3.))
        })
    }
}

pub(super) fn evaluate(name: &str, mut args: Vec<Data>) -> Result<Data> {
    let input = args.remove(0);
    let mut dims = input.dims();
    let extends_complex = matches!(
        name,
        "range" | "peak2peak" | "skewness" | "kurtosis" | "harmmean" | "zscore"
    );
    let m = match input {
        Data::Num(m) | Data::Tensor(_, m) if !m.logical || extends_complex || name == "iqr" => m,
        _ => return Err("Échantillons numériques denses non vides attendus".into()),
    };
    let magnitude = matches!(name, "rssq" | "peak2rms");
    let complex = m.complex();
    if !magnitude && !extends_complex && complex {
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
    let mut x = Vec::new();
    let mut z = Vec::new();
    for lane in 0..lanes {
        let at = lane / stride * stride * width + lane % stride;
        let values = m.data[at..].iter().step_by(stride).take(width);
        if magnitude {
            let mut norm = 0.0_f64;
            let mut peak = 0.0_f64;
            for z in values {
                if z.is_nan() {
                    norm = f64::NAN;
                    break;
                }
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
        if normalize {
            let mean = values.clone().sum::<Z>() / width as f64;
            let sd = values
                .clone()
                .fold(0.0_f64, |norm, v| norm.hypot((*v - mean).norm()))
                / ((width + flag as usize - 1).max(1) as f64).sqrt();
            for (i, &v) in values.enumerate() {
                result.data[at + i * stride] = if sd == 0. {
                    Z::default()
                } else if !complex {
                    Z::from((v.re - mean.re) / sd)
                } else {
                    (v - mean) / sd
                };
            }
        } else if complex {
            z.clear();
            z.extend(values.copied());
            result.data[lane] = complex_statistic(name, &mut z, flag)?;
        } else {
            x.clear();
            x.extend(values.map(|v| v.re));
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

// Integer n produces a binomial coefficient. Other numeric vectors produce
// rows of combinations in source-index order, including repeated values.
pub(super) fn choose(mut args: Vec<Data>) -> Result<Data> {
    use crate::matrix::MAX;
    let k = args.pop().unwrap().number()?;
    if k.fract() != 0. || !(0. ..=MAX as f64).contains(&k) {
        return Err("Ordre entier entre 0 et un million attendu".into());
    }
    let k = k as usize;
    let m = args.remove(0).matrix()?;
    if m.rows.min(m.cols) != 1 {
        return Err("Vecteur ou entier attendu".into());
    }
    let n = m.data.len();
    let first = m.data[0];
    if n == 1 && !m.logical && first.im == 0. && first.re >= 0. && first.re.fract() == 0. {
        let order = first.re;
        if order < k as f64 {
            return Ok(Data::scalar(0.));
        }
        // Preserve exact integer arithmetic whenever the result fits
        // in a double's significand. Once exceeded the terms can only
        // grow, so a rounded recurrence is sufficient for the rest.
        let mut coefficient = 1.0_f64;
        const EXACT: f64 = (1_u64 << 53) as f64;
        for j in 1..=k.min((order - k as f64) as usize) {
            let factor = order - (j - 1) as f64;
            if order <= EXACT && coefficient <= EXACT {
                coefficient = ((coefficient as u128 * factor as u128) / j as u128) as f64;
            } else {
                coefficient *= factor / (j as f64);
            }
            if !coefficient.is_finite() {
                break;
            }
        }
        return Ok(Data::scalar(coefficient));
    }
    if k == 0 || k > n {
        let kind = if m.logical {
            "logical"
        } else if m.single {
            "single"
        } else {
            "double"
        };
        return Data::vacant(usize::from(k == 0), k, kind);
    }
    // C(n,j) increases up to floor(n/2), so stop before any allocation
    // when the final matrix cannot fit the engine's element budget.
    let mut count = 1_u64;
    for j in 1..=k.min(n - k) {
        count = count * (n + 1 - j) as u64 / j as u64;
        if count > (MAX / k) as u64 {
            return Err("Trop de combinaisons".into());
        }
    }
    let rows = count as usize;
    let mut out = Matrix::new(rows, k, |_, _| 0.)?;
    let mut ids: Vec<_> = (0..k).collect();
    for row in 0..rows {
        for (c, &id) in ids.iter().enumerate() {
            out.data[row + c * rows] = m.data[id];
        }
        if let Some(j) = (0..k).rev().find(|&j| ids[j] < n - k + j) {
            ids[j] += 1;
            for h in j + 1..k {
                ids[h] = ids[h - 1] + 1;
            }
        }
    }
    Ok(Data::Num(out.typed(m.logical).precision(m.single)))
}
