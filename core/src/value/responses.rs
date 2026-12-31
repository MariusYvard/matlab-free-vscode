//! Direct time/frequency response for filter coefficients in descending powers
//! of s (analog) or ascending powers of z^-1 (digital).
use super::{
    construct::{dense, vector},
    Data as V, Matrix as M, Result, Z,
};
use crate::matrix::{count, MAX};
use std::f64::consts::{PI, TAU};
fn budget(n: usize, w: usize) -> Result<()> {
    if n > 32_000_000 / w {
        return Err("Budget de calcul du filtre dépassé".into());
    }
    Ok(())
}
fn samples(v: &V) -> Result<&[Z]> {
    Ok(&vector(v)?.data)
}
fn sos(args: &[V]) -> Result<V> {
    let s = super::sections::checked(&args[0])?;
    let d = args[1].dims();
    let axis = args
        .get(2)
        .map(|a| count(a.clone().number()?).map(|i| i - 1))
        .transpose()?
        .unwrap_or_else(|| d.iter().position(|&n| n > 1).unwrap_or(0));
    let n = *d.get(axis).ok_or("Dimension absente")?;
    let mut x = match &args[1] {
        V::Num(m) | V::Tensor(_, m) if !m.logical => m.clone(),
        V::Empty | V::EmptyRow => return Ok(args[1].clone()),
        _ => return Err("Signal dense attendu".into()),
    };
    let stride = d[..axis].iter().product::<usize>();
    budget(x.data.len(), s.rows)?;
    // Keep the state in the requested precision across every sample, not
    // just at the final conversion to the matrix's widened storage.
    if s.single || x.single {
        use rustfft::num_complex::Complex32;
        cascade(
            s,
            x.data.as_mut_slice(),
            n,
            stride,
            |z| Complex32::new(z.re as f32, z.im as f32),
            |z| Z::new(z.re.into(), z.im.into()),
        );
    } else {
        cascade(s, x.data.as_mut_slice(), n, stride, |z| z, |z| z);
    }
    V::shaped(d, x)
}

fn cascade<T>(
    s: &M,
    v: &mut [Z],
    n: usize,
    stride: usize,
    read: impl Fn(Z) -> T,
    write: impl Fn(T) -> Z,
) where
    T: Copy
        + Default
        + std::ops::Add<Output = T>
        + std::ops::Sub<Output = T>
        + std::ops::Mul<Output = T>,
{
    for row in 0..s.rows {
        let [b0, b1, b2, _, a1, a2] = std::array::from_fn(|j| read(s.get(row, j)));
        for page in v.chunks_exact_mut(n * stride) {
            for j in 0..stride {
                let (mut d1, mut d2) = (T::default(), T::default());
                for z in page[j..].iter_mut().step_by(stride) {
                    let x = read(*z);
                    let y = b0 * x + d1;
                    d1 = b1 * x - a1 * y + d2;
                    d2 = b2 * x - a2 * y;
                    *z = write(y)
                }
            }
        }
    }
}
fn response(name: &str, a: &[Z], b: &[Z], args: &[V]) -> Result<V> {
    let mut whole = false;
    let mut scale = None;
    for opt in &args[1..] {
        if opt.text().is_ok_and(|s| s.eq_ignore_ascii_case("whole")) && !whole && scale.is_none() {
            whole = true
        } else if scale.is_none() {
            let fs = opt.clone().number()?;
            if !fs.is_finite() || fs <= 0. {
                return Err("Fréquence d'échantillonnage invalide".into());
            }
            scale = Some(TAU / fs)
        } else {
            return Err("Option de fréquence inconnue".into());
        }
    }
    let grid = vector(&args[0])?;
    let auto = grid.data.len() == 1;
    if auto && name == "freqs" || !auto && whole {
        return Err("Grille de fréquences explicite attendue".into());
    }
    let n = if auto {
        count(grid.clone().number()?)?
    } else {
        grid.data.len()
    };
    budget(n, a.len() + b.len())?;
    if grid.complex() || grid.data.iter().any(|z| !z.is_finite()) {
        return Err("Fréquences réelles finies attendues".into());
    }
    let (rows, cols) = if auto { (n, 1) } else { (grid.rows, grid.cols) };
    let mut out = M::new(rows, cols, |r, c| {
        let k = r + c;
        let w = if auto {
            (if whole { TAU } else { PI }) * k as f64 / n as f64
        } else {
            grid.data[k].re * scale.unwrap_or(1.)
        };
        if name == "freqs" {
            let at = |coeff: &[Z]| {
                coeff
                    .iter()
                    .fold(Z::default(), |s, &x| s * Z::new(0., w) + x)
            };
            return at(b) / at(a);
        }
        let z = Z::from_polar(1., -w);
        // Horner evaluation of P(z) and z P'(z).
        let at = |coeff: &[Z]| {
            coeff
                .iter()
                .rev()
                .fold((Z::default(), Z::default()), |(p, d), &x| {
                    (p * z + x, (d + p) * z)
                })
        };
        let ((den, dy), (num, dx)) = (at(a), at(b));
        if name == "grpdelay" {
            if den.norm() == 0. || num.norm() == 0. {
                return Z::default();
            }
            Z::from((dx / num - dy / den).re)
        } else {
            Z::from((num / den).arg())
        }
    })?;
    if name == "phasez" {
        let mut last = 0.;
        let mut offset = 0.;
        for c in out.data.as_mut_slice() {
            let d = c.re - last;
            last = c.re;
            if d.abs() > PI {
                offset -= d.signum() * TAU
            }
            c.re += offset
        }
    }
    Ok(V::Num(out))
}
fn covariance(name: &str, args: &[V]) -> Result<V> {
    use crate::signal::exact;
    let x = dense(&args[0])?;
    let mut tail = &args[1..];
    let channels = if x.rows == 1 { 1 } else { x.cols };
    let n = x.data.len() / channels;
    let y = if matches!(tail.first(),Some(V::Num(m)) if m.data.len()>1) {
        if channels != 1 {
            return Err("Deux vecteurs attendus".into());
        }
        let y = samples(&tail[0])?;
        tail = &tail[1..];
        Some(y)
    } else {
        None
    };
    let length = n.max(y.map_or(0, <[Z]>::len));
    let lag = if matches!(tail.first(), Some(V::Num(_))) {
        if matches!(&tail[0],V::Num(m) if m.logical) {
            return Err("Retard numérique attendu".into());
        }
        let v = count(tail[0].clone().number()? + 1.)? - 1;
        tail = &tail[1..];
        v
    } else {
        length - 1
    };
    let scale = match tail {
        [] => "none",
        [v] => v.text()?,
        _ => return Err("Option de corrélation inconnue".into()),
    };
    if !matches!(
        scale,
        "none" | "biased" | "unbiased" | "normalized" | "coeff"
    ) || scale != "none" && y.is_some_and(|ys| ys.len() != n)
    {
        return Err("Normalisation incompatible".into());
    }
    let samples = 2 * lag + 1;
    if channels > MAX / channels / samples {
        return Err("Trop de paires de voies".into());
    }
    if name == "xcorr" && channels == 1 && y.is_none() && samples > 32_000_000 / length {
        return crate::signal::autocorrelation(x, lag, scale).map(V::Num);
    }
    budget(samples * channels * channels, length)?;
    let series = |src: &[Z]| {
        let mean = if name == "xcov" {
            src.iter().sum::<Z>() / src.len() as f64
        } else {
            Z::default()
        };
        let mut v = src.iter().map(|&z| z - mean).collect::<Vec<_>>();
        let norm = v.iter().map(|z| z.norm_sqr()).sum::<f64>().sqrt();
        let peak = if name == "xcorr" {
            exact::peak(&v)
        } else {
            None
        };
        v.resize(length, Z::default());
        (v, norm, peak)
    };
    let waves = x.data.chunks_exact(n).map(series).collect::<Vec<_>>();
    let rhs = y.map(series);
    let at = |i: usize, j: usize| {
        let ((a, pa, ma), (b, pb, mb)) = (
            &waves[j / channels],
            rhs.as_ref().unwrap_or(&waves[j % channels]),
        );
        let dt = i.abs_diff(lag);
        if dt >= length {
            return Z::default();
        }
        let (u, v) = if i >= lag {
            (&a[dt..], &b[..])
        } else {
            (&a[..], &b[dt..])
        };
        let sum = if exact::needed(*ma, *mb, u.len().min(v.len())) {
            exact::product(u.iter().zip(v))
        } else {
            u.iter().zip(v).map(|(&s, &t)| s * t.conj()).sum::<Z>()
        };
        match scale {
            "biased" => sum / length as f64,
            "unbiased" => sum / (length - dt) as f64,
            "normalized" | "coeff" => sum / (pa * pb),
            _ => sum,
        }
    };
    Ok(V::Num(if x.rows == 1 && x.cols > 1 {
        M::new(1, samples, |_, i| at(i, 0))?
    } else {
        M::new(samples, channels * channels, at)?
    }))
}
pub(super) fn evaluate(name: &str, args: &[V]) -> Result<V> {
    match name {
        "sosfilt" => return sos(args),
        "xcov" | "xcorr" => return covariance(name, args),
        _ => (),
    }
    let (b, a) = (samples(&args[0])?, samples(&args[1])?);
    if a[0] == Z::default() {
        return Err("Dénominateur mal normalisé".into());
    }
    if name == "filtic" {
        let n = a.len().max(b.len()) - 1;
        if n == 0 {
            return Ok(V::Empty);
        }
        let y = samples(&args[2])?;
        let x = args.get(3).map(samples).transpose()?.unwrap_or(&[]);
        budget(n, n)?;
        // R2025b produces a row for row histories (science066 r84 and r85).
        return Ok(V::Num(M::new(1, n, |_, i| {
            let past = |coeff: &[Z], v: &[Z]| {
                coeff
                    .iter()
                    .skip(i + 1)
                    .zip(v)
                    .map(|(&c, &z)| c * z)
                    .sum::<Z>()
            };
            (past(b, x) - past(a, y)) / a[0]
        })?));
    }
    if name == "stepz" {
        let n = count(args[2].clone().number()?)?;
        budget(n, a.len() + b.len())?;
        let mut out = M::new(n, 1, |_, _| 0.)?;
        let mut sum = Z::default();
        for i in 0..n {
            if i < b.len() {
                sum += b[i]
            }
            let feedback = a
                .iter()
                .skip(1)
                .zip(out.data[..i].iter().rev())
                .map(|(&c, &z)| c * z)
                .sum::<Z>();
            out.data[i] = (sum - feedback) / a[0]
        }
        return Ok(V::Num(out));
    }
    response(name, a, b, &args[2..])
}
