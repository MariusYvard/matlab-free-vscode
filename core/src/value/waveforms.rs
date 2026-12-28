//! Waveforms, filters, spectral windows and circular convolution.
use super::{Data, Matrix, Result, Z};
use std::f64::consts::{LN_10, PI, TAU};
fn scalar(v: &Data) -> Result<f64> {
    let x = v.clone().number()?;
    if x.is_finite() {
        Ok(x)
    } else {
        Err("Paramètre fini attendu".into())
    }
}
fn vector(v: &Data) -> Result<&Matrix> {
    match v {
        Data::Num(m) if !m.logical && (m.rows == 1 || m.cols == 1) => Ok(m),
        _ => Err("Vecteur numérique attendu".into()),
    }
}
fn cconv(args: &[Data]) -> Result<Data> {
    let (a, b) = (vector(&args[0])?, vector(&args[1])?);
    let len = if args.len() == 3 {
        crate::matrix::count(scalar(&args[2])?)?
    } else {
        a.data.len() + b.data.len() - 1
    };
    if len > 262144 {
        return Err("Convolution circulaire limitée à 262144 points".into());
    }
    let mut fft = rustfft::FftPlanner::<f64>::new();
    let forward = fft.plan_fft_forward(len);
    let transform = |m: &Matrix| {
        let mut y = vec![Z::default(); len];
        for (i, &z) in m.data.iter().enumerate() {
            y[i % len] += z;
        }
        forward.process(&mut y);
        y
    };
    let mut left = transform(a);
    for (l, r) in left.iter_mut().zip(transform(b)) {
        *l *= r;
    }
    fft.plan_fft_inverse(len).process(&mut left);
    let real = !a.complex() && !b.complex();
    for z in &mut left {
        *z /= len as f64;
        if real {
            z.im = 0.;
        }
    }
    let (rows, cols) = if a.rows == 1 && b.rows == 1 {
        (1, len)
    } else {
        (len, 1)
    };
    Ok(Data::Num(Matrix::new(rows, cols, |r, c| left[r + c])?))
}
fn chebwin(n: usize, r: f64) -> Result<Data> {
    if n == 1 {
        return Ok(Data::scalar(1.));
    }
    if n > 262144 || !(0.0..=600.0).contains(&r) {
        return Err("Fenêtre limitée à 262144 points et 600 dB".into());
    }
    // T_(n-1)(beta cos(pi*k/n)) times the linear phase of the
    // centred window. One inverse transform handles both parities.
    let degree = (n - 1) as f64;
    let beta = (10.0_f64.powf(r / 20.).acosh() / degree).cosh();
    let mut spectrum = Vec::with_capacity(n);
    for k in 0..n {
        let theta = PI * (k as f64 / n as f64);
        let x = beta * theta.cos();
        let value = if x.abs() <= 1. {
            (degree * x.acos()).cos()
        } else {
            let sign = if x < 0. && n.is_multiple_of(2) {
                -1.
            } else {
                1.
            };
            sign * (degree * x.abs().acosh()).cosh()
        };
        spectrum.push(Z::from_polar(value, -theta * degree));
    }
    rustfft::FftPlanner::<f64>::new()
        .plan_fft_inverse(n)
        .process(&mut spectrum);
    let amp = |i: usize| 0.5 * (spectrum[i].re + spectrum[n - 1 - i].re);
    let peak = (0..n).map(amp).fold(0., f64::max);
    Ok(Data::Num(Matrix::new(n, 1, |i, _| amp(i) / peak)?))
}
fn wave(name: &str, args: &[Data]) -> Result<Data> {
    let dims = args[0].dims();
    let mut m = match &args[0] {
        Data::Num(m) | Data::Tensor(_, m) if !m.logical && !m.complex() => Some(m.clone()),
        Data::Empty => None,
        v if name == "gauspuls" && v.text() == Ok("cutoff") => None,
        _ => return Err("Temps réels attendus".into()),
    };
    if name == "diric" {
        let n = crate::matrix::count(scalar(&args[1])?)?;
        if let Some(ref mut data) = m {
            for z in data.data.iter_mut() {
                let x = z.re * 0.5;
                let turn = (x / PI).round();
                let t = x - turn * PI;
                let sign = if n.is_multiple_of(2) && turn % 2. != 0. {
                    -1.
                } else {
                    1.
                };
                *z = Z::from(if t == 0. {
                    sign
                } else {
                    sign * (n as f64 * t).sin() / (n as f64 * t.sin())
                })
            }
        }
    } else {
        let get = |i: usize, default| {
            args.get(i)
                .map(scalar)
                .transpose()
                .map(|x| x.unwrap_or(default))
        };
        let (fc, bw, bwr) = (get(1, 1000.)?, get(2, 0.5)?, get(3, -6.)?);
        if fc <= 0. || bw <= 0. || bwr >= 0. {
            return Err("Fréquence et largeur positives, niveau en dB négatif attendus".into());
        }
        let a = -(PI * fc * bw).powi(2) / (4. * bwr * LN_10 / 20.);
        if args[0].text() == Ok("cutoff") {
            let tpe = get(4, -60.)?;
            if tpe >= 0. {
                return Err("Seuil en dB négatif attendu".into());
            }
            return Ok(Data::scalar((-tpe * LN_10 / (20. * a)).sqrt()));
        }
        if args.len() > 4 {
            return Err("Trop d’arguments pour gauspuls".into());
        }
        if let Some(ref mut data) = m {
            for z in data.data.iter_mut() {
                let t = z.re;
                *z = Z::from((-a * t * t).exp() * (TAU * fc * t).cos());
            }
        }
    }
    match m {
        Some(data) => Data::shaped(dims, data),
        None => Ok(Data::Empty),
    }
}
fn savitzky(args: &[Data]) -> Result<Data> {
    let dims = args[0].dims();
    let m = match &args[0] {
        Data::Num(m) | Data::Tensor(_, m) if !m.logical => m,
        _ => return Err("Signal dense attendu".into()),
    };
    let order = scalar(&args[1])?;
    let frame = crate::matrix::count(scalar(&args[2])?)?;
    let axis = if let Some(dim) = args.get(4) {
        crate::matrix::count(scalar(dim)?)? - 1
    } else {
        dims.iter().position(|&n| n > 1).unwrap_or(0)
    };
    let width = *dims.get(axis).ok_or("Dimension absente")?;
    if order.fract() != 0.
        || !(0.0..=10.).contains(&order)
        || frame.is_multiple_of(2)
        || frame > width
        || frame > 511
        || order >= frame as f64
        || m.data.len() > 32_000_000 / frame
    {
        return Err("Ordre 0..10 inférieur à la fenêtre impaire (511 maximum), 32 millions de termes au plus".into());
    }
    let weights = match args.get(3) {
        None | Some(Data::Empty) => vec![1.; frame],
        Some(w) => {
            let v = vector(w)?.real_data()?;
            if v.len() != frame || v.iter().any(|&a| a <= 0. || !a.is_finite()) {
                return Err("Un poids positif par échantillon attendu".into());
            }
            v.into_iter().map(f64::sqrt).collect()
        }
    };
    // Project in weighted coordinates. Obtain boundary filters by
    // evaluating the same fitted polynomial at each endpoint position.
    let half = frame / 2;
    let design = nalgebra::DMatrix::from_fn(frame, order as usize + 1, |i, k| {
        weights[i] * ((i as f64 - half as f64) / half.max(1) as f64).powi(k as i32)
    });
    let q = design.qr().q();
    let mut projection = &q * q.transpose();
    for (i, column) in projection.column_iter_mut().enumerate() {
        for (j, v) in column.into_iter().enumerate() {
            *v *= weights[i] / weights[j]
        }
    }
    let stride = dims[..axis].iter().product::<usize>();
    let out = Matrix::new(m.data.len(), 1, |idx, _| {
        let i = (idx / stride) % width;
        let start = i.saturating_sub(half).min(width - frame);
        let offset = i - start;
        (0..frame)
            .map(|k| m.data[idx - offset * stride + k * stride] * projection[(offset, k)])
            .sum::<Z>()
    })?;
    Data::shaped(dims, out)
}
pub(super) fn evaluate(name: &str, args: Vec<Data>) -> Result<Data> {
    match name {
        "chebwin" => chebwin(
            crate::matrix::count(scalar(&args[0])?)?,
            args.get(1).map(scalar).transpose()?.unwrap_or(100.),
        ),
        "cconv" => cconv(&args),
        "sgolayfilt" => savitzky(&args),
        "enbw" => {
            let m = vector(&args[0])?;
            let rate = args
                .get(1)
                .map(scalar)
                .transpose()?
                .unwrap_or(m.data.len() as f64);
            if rate <= 0. || m.complex() {
                return Err("Fréquence positive et fenêtre réelle attendues".into());
            }
            let power = m.data.iter().map(|v| v.norm_sqr()).sum::<f64>();
            let sum = m.data.iter().map(|v| v.re).sum::<f64>();
            Ok(Data::scalar(rate * power / (sum * sum)))
        }
        _ => wave(name, &args),
    }
}
