//! Dense vectors and first non-singleton matrix dimension.
pub(crate) mod calculus;
pub(crate) mod cumulative;
pub(crate) mod interpolation;
pub(crate) mod library;
mod windows;
use crate::{
    matrix::{count, Matrix as M, MAX, Z},
    value::Data as V,
    Result,
};
/// The three estimators share the same window and overlap validation.
/// Only spectrogram keeps individual complex frames and accepts complex input.
pub fn spectrum(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let frames = name == "spectrogram";
    let segmented = name != "periodogram";
    let range = if frames && args.len() == 6 {
        Some(args.pop().unwrap())
    } else {
        None
    };
    if args.len() != 4 + usize::from(segmented) || !(1..=if frames { 4 } else { 2 }).contains(&nout)
    {
        return Err(
            "Indiquez signal, fenêtre, recouvrement (sauf periodogram), nfft et fréquence d’échantillonnage"
                .into(),
        );
    }
    let fs = args.pop().unwrap().number()?;
    let n = count(args.pop().unwrap().number()?)?;
    let overlap = if segmented {
        args.pop().unwrap().number()?
    } else {
        0.
    };
    let x = args.remove(0).matrix()?;
    vector(&x)?;
    let samples = x.data.len();
    let w = match args.pop().unwrap() {
        V::Empty if !segmented => vec![1.; samples],
        V::Num(m) if segmented && m.data.len() == 1 => {
            let len = count(m.number()?)?;
            if len > n {
                return Err("Fenêtre supérieure à nfft".into());
            }
            call("hamming", vec![V::Num(m)])?.matrix()?.real_data()?
        }
        V::Num(m) => {
            vector(&m)?;
            m.real_data()?
        }
        _ => return Err("Fenêtre réelle attendue".into()),
    };
    let len = w.len();
    let norm = fs * w.iter().map(|a| a * a).sum::<f64>();
    if len == 0
        || len > samples
        || !segmented && len != samples
        || overlap.fract() != 0.
        || !(0. ..len as f64).contains(&overlap)
        || n < len
        || n > 65536
        || !norm.is_finite()
        || norm <= 0.
        || x.data.iter().any(|a| !a.is_finite())
    {
        return Err("Taille, fenêtre, recouvrement ou fréquence invalide".into());
    }
    let stride = len - overlap as usize;
    let segments = 1 + (samples - len) / stride;
    if frames {
        let complex = x.complex();
        let mode = range
            .as_ref()
            .map(V::text)
            .transpose()?
            .unwrap_or(if complex { "twosided" } else { "onesided" });
        let (bins, negative) = match mode {
            "onesided" if !complex => (n / 2 + 1, 0),
            "twosided" => (n, 0),
            "centered" => (n, (n - 1) / 2),
            _ => return Err("Plage spectrale invalide pour ce signal".into()),
        };
        if segments > MAX / n {
            return Err("Budget du spectrogramme dépassé".into());
        }
        // Pack frame columns directly, including zero padding. One batched
        // transform also handles a single-sample window (explicit axis).
        let data = M::new(n, segments, |i, j| {
            if i < len {
                x.data[j * stride + i] * w[i]
            } else {
                Z::default()
            }
        })?;
        let mut s = crate::fourier::transform("fft", vec![V::Num(data), V::Empty, V::scalar(1.)])?
            .matrix()?;
        if s.data.iter().any(|z| !z.is_finite()) {
            return Err("Spectre non fini".into());
        }
        if negative > 0 {
            // MATLAB keeps the positive Nyquist bin for even lengths.
            for column in s.data.chunks_exact_mut(n) {
                column.rotate_right(negative);
            }
        } else if bins < n {
            for j in 1..segments {
                s.data.copy_within(j * n..j * n + bins, j * bins);
            }
            s.data.truncate(bins * segments);
            s.rows = bins;
        }
        let mut out = vec![V::Num(s.clone())];
        if nout >= 2 {
            out.push(V::Num(M::new(bins, 1, |i, _| {
                (i as f64 - negative as f64) / n as f64 * fs
            })?));
        }
        if nout >= 3 {
            out.push(V::Num(M::new(1, segments, |_, j| {
                (j as f64 * stride as f64 + len as f64 / 2.) / fs
            })?));
        }
        if nout == 4 {
            let p = M::new(bins, segments, |i, j| {
                let double = mode == "onesided" && i != 0 && 2 * i != n;
                s.get(i, j).norm_sqr() / norm * if double { 2. } else { 1. }
            })?;
            if p.data.iter().any(|z| !z.is_finite()) {
                return Err("Puissance non finie".into());
            }
            out.push(V::Num(p));
        }
        return Ok(out);
    }
    let x = x.real_data()?;
    if segments > 4_000_000 / n {
        return Err("Budget spectral dépassé".into());
    }
    let power = crate::fourier::power_spectrum(&x, &w, stride, n);
    if power.iter().any(|a| !a.is_finite()) {
        return Err("Puissance non finie".into());
    }
    let mut out = vec![V::Num(M::new(power.len(), 1, |i, _| {
        let weight = if i == 0 || 2 * i == n { 1. } else { 2. };
        power[i] / norm / segments as f64 * weight
    })?)];
    if nout == 2 {
        out.push(V::Num(M::new(power.len(), 1, |i, _| {
            i as f64 / n as f64 * fs
        })?))
    }
    Ok(out)
}

fn vector(m: &M) -> Result<()> {
    if m.rows.min(m.cols) != 1 {
        return Err("Vecteur attendu".into());
    }
    Ok(())
}
pub fn call(name: &str, mut args: Vec<V>) -> Result<V> {
    let mut a = args.remove(0).matrix()?;
    a.logical = false;
    let n = a.data.len();
    if matches!(name, "movsum" | "movmean" | "movmin" | "movmax") {
        return moving(a, args, name);
    }
    if name == "diff" && !args.is_empty() {
        let order = match args.remove(0) {
            V::Empty => 1,
            v => count(v.number()?)?,
        };
        let dim = if let Some(v) = args.pop() {
            count(v.number()?)?
        } else if a.rows == 1 {
            2
        } else {
            1
        };
        if dim > 2 {
            return Err("Dimension 1 ou 2 attendue".into());
        }
        if order >= if dim == 1 { a.rows } else { a.cols } {
            return Ok(V::Empty);
        }
        if order > 50_000_000 / n {
            return Err("Ordre de différence trop élevé".into());
        }
        for _ in 0..order {
            a = if dim == 1 {
                M::new(a.rows - 1, a.cols, |i, j| a.get(i + 1, j) - a.get(i, j))?
            } else {
                M::new(a.rows, a.cols - 1, |i, j| a.get(i, j + 1) - a.get(i, j))?
            };
        }
        return Ok(V::Num(a));
    }
    let m = match name {
        "kaiser" => windows::kaiser(
            count(a.number()?)?,
            args.pop().map(V::number).transpose()?.unwrap_or(0.5),
        )?,
        "tukeywin" | "gausswin" => {
            let size = count(a.number()?)?;
            let gaussian = name == "gausswin";
            let param = args
                .pop()
                .map(V::number)
                .transpose()?
                .unwrap_or(if gaussian { 2.5 } else { 0.5 });
            if !param.is_finite() || gaussian && param <= 0. {
                return Err("Paramètre de fenêtre invalide".into());
            }
            M::new(size, 1, |i, _| {
                if size == 1 {
                    return 1.;
                }
                let x = (2. * i as f64 / (size - 1) as f64 - 1.).abs();
                if gaussian {
                    (-0.5 * (param * x).powi(2)).exp()
                } else if x <= 1. - param.min(1.) {
                    1.
                } else {
                    0.5 - 0.5 * (std::f64::consts::PI * (1. - x) / param.min(1.)).cos()
                }
            })?
        }
        "hann" | "hamming" | "rectwin" | "blackman" | "bartlett" | "blackmanharris"
        | "flattopwin" | "nuttallwin" | "barthannwin" | "bohmanwin" | "parzenwin" | "triang" => {
            let size = count(a.number()?)?;
            let periodic = match args
                .first()
                .map(V::text)
                .transpose()?
                .unwrap_or("symmetric")
            {
                "periodic" => true,
                "symmetric" => false,
                _ => return Err("Fenêtre symmetric ou periodic attendue".into()),
            };
            let alpha = if name == "hann" { 0.5 } else { 0.54 };
            M::new(size, 1, |i, _| {
                if size == 1 || name == "rectwin" {
                    1.
                } else {
                    let x = i as f64 / (size - usize::from(!periodic)) as f64;
                    let phi = std::f64::consts::TAU * x;
                    match name {
                        "blackman" => 0.42 - 0.5 * phi.cos() + 0.08 * (2. * phi).cos(),
                        "blackmanharris" => {
                            0.35875 - 0.48829 * phi.cos() + 0.14128 * (2. * phi).cos()
                                - 0.01168 * (3. * phi).cos()
                        }
                        "bartlett" => 1. - (2. * x - 1.).abs(),
                        "flattopwin" => {
                            0.21557895 - 0.41663158 * phi.cos() + 0.277263158 * (2. * phi).cos()
                                - 0.083578947 * (3. * phi).cos()
                                + 0.006947368 * (4. * phi).cos()
                        }
                        "nuttallwin" => {
                            0.3635819 - 0.4891775 * phi.cos() + 0.1365995 * (2. * phi).cos()
                                - 0.0106411 * (3. * phi).cos()
                        }
                        "barthannwin" => 0.62 - 0.48 * (x - 0.5).abs() - 0.38 * phi.cos(),
                        "bohmanwin" => {
                            let u = (2. * x - 1.).abs();
                            let theta = std::f64::consts::PI * u;
                            if u == 1. {
                                0.
                            } else {
                                (1. - u) * theta.cos() + theta.sin() / std::f64::consts::PI
                            }
                        }
                        "parzenwin" => {
                            let u = (2 * i + 1).abs_diff(size) as f64 / size as f64;
                            if u <= 0.5 {
                                1. - 6. * u * u * (1. - u)
                            } else {
                                2. * (1. - u).powi(3)
                            }
                        }
                        "triang" => {
                            1. - (2 * i + 1).abs_diff(size) as f64 / (size + size % 2) as f64
                        }
                        _ => alpha - (1. - alpha) * phi.cos(),
                    }
                }
            })?
        }
        "conv" | "xcorr" => {
            vector(&a)?;
            let mut b = if args.is_empty() {
                a.clone()
            } else {
                args.remove(0).matrix()?
            };
            vector(&b)?;
            let shape = args.first().map(V::text).transpose()?.unwrap_or("full");
            if name == "xcorr" {
                let len = n.max(b.data.len());
                a.data.resize(len, Z::default());
                b.data.resize(len, Z::default());
                b.data.reverse();
                b.data.iter_mut().for_each(|x| *x = x.conj());
            }
            let (len, k) = (a.data.len(), b.data.len());
            if len > 16_000_000 / k || len + k > MAX + 1 {
                return Err("Convolution trop grande".into());
            }
            let (start, size) = match shape {
                "full" => (0, len + k - 1),
                "same" => (k / 2, len),
                "valid" if len >= k => (k - 1, len - k + 1),
                "valid" => return Ok(V::Empty),
                _ => return Err("Forme de convolution inconnue".into()),
            };
            let value = |i: usize| {
                let j = i + start;
                (j.saturating_sub(k - 1)..=j.min(len - 1))
                    .map(|l| a.data[l] * b.data[j - l])
                    .sum::<Z>()
            };
            if a.rows == 1 && (name == "xcorr" || shape != "full" || b.rows == 1) {
                M::new(1, size, |_, j| value(j))?
            } else {
                M::new(size, 1, |i, _| value(i))?
            }
        }
        "polyval" => {
            vector(&a)?;
            let mut x = args.remove(0).matrix()?;
            if x.data.len() > 16_000_000 / n {
                return Err("Polynôme trop grand".into());
            }
            x.logical = false;
            for v in &mut x.data {
                *v = a.data.iter().fold(Z::default(), |r, c| r * *v + c)
            }
            x
        }
        _ => {
            let grid = if !args.is_empty() && matches!(name, "trapz" | "cumtrapz") {
                let y = args.remove(0).matrix()?;
                vector(&a)?;
                Some(std::mem::replace(&mut a, y).real_data()?)
            } else {
                None
            };
            let dim = if let Some(v) = args.pop() {
                count(v.number()?)?
            } else if a.rows == 1 {
                2
            } else {
                1
            };
            if dim > 2 {
                return Err("Dimension 1 ou 2 attendue".into());
            }
            let (len, lines) = if dim == 1 {
                (a.rows, a.cols)
            } else {
                (a.cols, a.rows)
            };
            if grid
                .as_ref()
                .is_some_and(|x| x.len() != 1 && x.len() != len)
            {
                return Err("Dimension de grille incompatible".into());
            }
            let size = match name {
                "rms" | "trapz" => 1,
                "diff" => len - 1,
                _ => len,
            };
            if size == 0 {
                return Ok(V::Empty);
            }
            let mut out = if dim == 1 {
                M::new(size, lines, |_, _| 0.)?
            } else {
                M::new(lines, size, |_, _| 0.)?
            };
            for line in 0..lines {
                let idx = |j: usize, l: usize| {
                    if dim == 1 {
                        line * l + j
                    } else {
                        line + lines * j
                    }
                };
                let mut acc = Z::default();
                for j in 0..len {
                    let v = a.data[idx(j, len)];
                    let prev = if j == 0 {
                        Z::default()
                    } else {
                        a.data[idx(j - 1, len)]
                    };
                    match name {
                        "rms" => acc.re += v.norm_sqr(),
                        "diff" => {
                            if j > 0 {
                                out.data[idx(j - 1, size)] = v - prev
                            }
                            continue;
                        }
                        _ if j > 0 => {
                            let dx = grid.as_ref().map_or(1., |x| {
                                if x.len() == 1 {
                                    x[0]
                                } else {
                                    x[j] - x[j - 1]
                                }
                            });
                            acc += (prev + v) * (dx / 2.);
                        }
                        _ => {}
                    }
                    if matches!(name, "trapz" | "rms") {
                        if j == len - 1 {
                            out.data[idx(0, size)] = if name == "rms" {
                                Z::from((acc.re / len as f64).sqrt())
                            } else {
                                acc
                            }
                        }
                    } else {
                        out.data[idx(j, size)] = acc
                    }
                }
            }
            out
        }
    };
    Ok(V::Num(m))
}

// Direct 2-D convolution in MATLAB column order. Construct the separable
// kernel without conjugating the row, including when its samples are complex.
pub fn conv2(mut args: Vec<V>) -> Result<V> {
    let shape = if matches!(args.last(), Some(V::Text(_))) {
        args.pop().unwrap().text()?.to_ascii_lowercase()
    } else {
        "full".to_owned()
    };
    let (a, b) = match args.len() {
        2 => (args.remove(0).matrix()?, args.remove(0).matrix()?),
        3 => {
            let u = args.remove(0).matrix()?;
            let v = args.remove(0).matrix()?;
            vector(&u)?;
            vector(&v)?;
            let kernel = M::new(u.data.len(), v.data.len(), |i, j| u.data[i] * v.data[j])?;
            (args.remove(0).matrix()?, kernel)
        }
        _ => return Err("conv2 attend deux matrices ou deux vecteurs et une matrice".into()),
    };
    let extent = |n: usize, k: usize| match shape.as_str() {
        "full" => Ok((n + k - 1, 0)),
        "same" => Ok((n, k / 2)),
        "valid" => Ok(((n + 1).saturating_sub(k), k - 1)),
        _ => Err("Forme conv2 attendue · full, same ou valid"),
    };
    let (rows, dr) = extent(a.rows, b.rows)?;
    let (cols, dc) = extent(a.cols, b.cols)?;
    if rows == 0 || cols == 0 {
        return Ok(V::Empty);
    }
    if a.data.len() > 50_000_000 / b.data.len() {
        return Err("Convolution 2D trop grande".into());
    }
    Ok(V::Num(M::new(rows, cols, |r, c| {
        let i = r + dr;
        let j = c + dc;
        let mut sum = Z::default();
        for y in (j + 1).saturating_sub(a.cols)..b.cols.min(j + 1) {
            for x in (i + 1).saturating_sub(a.rows)..b.rows.min(i + 1) {
                sum += a.get(i - x, j - y) * b.get(x, y);
            }
        }
        sum
    })?))
}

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

fn moving(a: M, mut args: Vec<V>, name: &str) -> Result<V> {
    let mean = name == "movmean";
    let extrema = matches!(name, "movmin" | "movmax");
    if extrema && a.complex() {
        return Err("Extrema glissants sur données réelles uniquement".into());
    }
    let win = args.remove(0).matrix()?;
    let (left, right) = match win.real_data()?.as_slice() {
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
    };
    let dim = if matches!(args.first(), Some(V::Num(_))) {
        count(args.remove(0).number()?)?
    } else if a.rows == 1 {
        2
    } else {
        1
    };
    let (len, lanes, stride) = match dim {
        1 => (a.rows, a.cols, 1),
        2 => (a.cols, a.rows, a.rows),
        _ => return Err("Dimension 1 ou 2 attendue".into()),
    };
    let mut omit = extrema;
    let mut discard = false;
    while !args.is_empty() {
        match args.remove(0).text()?.to_ascii_lowercase().as_str() {
            "omitnan" | "omitmissing" => omit = true,
            "includenan" | "includemissing" => omit = false,
            "endpoints" if !args.is_empty() => {
                discard = match args.remove(0).text()?.to_ascii_lowercase().as_str() {
                    "shrink" => false,
                    "discard" => true,
                    _ => return Err("Bords shrink ou discard attendus".into()),
                }
            }
            _ => return Err("Option de fenêtre non prise en charge".into()),
        }
    }
    let width = if discard {
        len.saturating_sub(left + right)
    } else {
        len
    };
    if width == 0 {
        return Ok(V::Empty);
    }
    let mut result = vec![Z::default(); width * lanes];
    let mut deque = std::collections::VecDeque::<(usize, f64)>::new();
    for lane in 0..lanes {
        let base = if dim == 1 { lane * len } else { lane };
        let dest = if dim == 1 { lane * width } else { lane };
        let (mut re, mut im) = (Rolling::default(), Rolling::default());
        let (mut start, mut end, mut missing) = (0, 0, 0i32);
        if extrema {
            // Monotone queue. Each index enters and leaves at most once.
            deque.clear();
            let mut last_nan = None;
            let minimum = name == "movmin";
            for j in 0..width {
                let at = if discard { j + left } else { j };
                let begin = at.saturating_sub(left);
                while deque.front().is_some_and(|&(i, _)| i < begin) {
                    deque.pop_front();
                }
                while end < (at + right + 1).min(len) {
                    let value = a.data[base + end * stride].re;
                    if value.is_nan() {
                        last_nan = Some(end);
                    } else {
                        while deque
                            .back()
                            .is_some_and(|&(_, v)| if minimum { v > value } else { v < value })
                        {
                            deque.pop_back();
                        }
                        deque.push_back((end, value));
                    }
                    end += 1;
                }
                let missing = !omit && last_nan.is_some_and(|i| i >= begin);
                result[dest + j * stride] = Z::from(if missing {
                    f64::NAN
                } else {
                    deque.front().map_or(f64::NAN, |&(_, v)| v)
                });
            }
            continue;
        }
        for j in 0..width {
            let at = if discard { j + left } else { j };
            let mut update = |idx: usize, sign: i32| {
                let z = a.data[base + idx * stride];
                if z.is_nan() {
                    missing += sign;
                } else {
                    re.update(z.re, sign);
                    im.update(z.im, sign);
                }
            };
            while start < at.saturating_sub(left) {
                update(start, -1);
                start += 1;
            }
            while end < (at + right + 1).min(len) {
                update(end, 1);
                end += 1;
            }
            let n = end - start - missing as usize;
            result[dest + j * stride] = if (!omit && missing != 0) || (mean && n == 0) {
                Z::from(f64::NAN)
            } else {
                Z::new(re.value(), im.value()) / if mean { n as f64 } else { 1. }
            };
        }
    }
    let (rows, cols) = if dim == 1 {
        (width, lanes)
    } else {
        (lanes, width)
    };
    Ok(V::Num(M {
        rows,
        cols,
        single: false,
        logical: false,
        data: result.into(),
    }))
}

/// Prewarp both edges. Substitute (s²+w0²)/(B*s) or its reciprocal
/// into each normalized low-pass pole, then map the two roots to the unit disk.
fn band_filter(order: usize, edges: &[f64], stop: bool, nout: usize) -> Result<Vec<V>> {
    if order > 6 || !(0. < edges[0] && edges[0] < edges[1] && edges[1] < 1.) {
        return Err("Deux coupures croissantes entre 0 et 1 et ordre de 1 à 6 attendus".into());
    }
    let warp = |f: f64| (std::f64::consts::FRAC_PI_2 * f).tan();
    let (lo, hi) = (warp(edges[0]), warp(edges[1]));
    let width = hi - lo;
    let center = lo * hi;
    let mut a = vec![Z::from(1.)];
    let mut b = vec![Z::from(1.)];
    let expand = |p: &mut Vec<Z>, root: Z| {
        p.push(Z::default());
        for i in (1..p.len()).rev() {
            let prev = p[i - 1];
            p[i] -= root * prev
        }
    };
    let map = |s: Z| (1. + s) / (1. - s);
    let mid = map(Z::new(0., center.sqrt()));
    let anchor = if stop { Z::from(1.) } else { mid };
    let mut gain = 1.;
    for k in 0..order {
        let angle = std::f64::consts::PI * (2 * k + 1) as f64 / (2 * order) as f64;
        let pole = Z::new(-angle.sin(), angle.cos());
        let half = if stop { pole.conj() } else { pole } * (width * 0.5);
        let delta = (half * half - center).sqrt();
        let first = if (half + delta).norm() > (half - delta).norm() {
            half + delta
        } else {
            half - delta
        };
        let zeros = if stop {
            [mid, mid.conj()]
        } else {
            [Z::from(1.), Z::from(-1.)]
        };
        for (root, zero) in [map(first), map(center / first)].into_iter().zip(zeros) {
            gain *= (anchor - root).norm() / (anchor - zero).norm();
            expand(&mut a, root);
            expand(&mut b, zero);
        }
    }
    if !gain.is_finite() || gain == 0. || a.iter().chain(&b).any(|z| !z.is_finite()) {
        return Err("Coupures numériquement instables".into());
    }
    for z in &mut b {
        *z *= gain
    }
    [b, a]
        .iter()
        .take(nout)
        .map(|p| M::new(1, p.len(), |_, j| p[j].re).map(V::Num))
        .collect()
}

/// Bilinear transform of the left half-plane Butterworth poles. Represent
/// each conjugate pair by one real quadratic before expanding the coefficients.
pub(crate) fn butter(args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if !(2..=3).contains(&args.len()) || !(1..=2).contains(&nout) {
        return Err("[b,a] = butter(n,Wn,'low' ou 'high')".into());
    }
    let order = count(args[0].clone().number()?)?;
    let cut = args[1].clone().matrix()?;
    if cut.data.len() == 2 {
        let mode = args
            .get(2)
            .map(V::text)
            .transpose()?
            .unwrap_or("bandpass")
            .to_ascii_lowercase();
        let stop = match mode.as_str() {
            "stop" => true,
            "bandpass" => false,
            _ => return Err("Mode bandpass ou stop attendu".into()),
        };
        return band_filter(order, &cut.real_data()?, stop, nout);
    }
    let w = cut.number()?;
    if order > 12 || !(w > 0. && w < 1.) {
        return Err("Ordre de 1 à 12 et fréquence normalisée entre 0 et 1 attendus".into());
    }
    let high = match args
        .get(2)
        .map(V::text)
        .transpose()?
        .unwrap_or("low")
        .to_ascii_lowercase()
        .as_str()
    {
        "high" => true,
        "low" => false,
        _ => return Err("Filtre passe-bas ou passe-haut attendu".into()),
    };
    let (sn, cs) = (std::f64::consts::FRAC_PI_2 * w).sin_cos();
    let mut den = vec![1.];
    let mut num = vec![1.];
    let expand = |poly: &mut Vec<f64>, term: &[f64]| {
        let mut out = vec![0.; poly.len() + term.len() - 1];
        for (i, &v) in poly.iter().enumerate() {
            for (j, &z) in term.iter().enumerate() {
                out[i + j] += v * z
            }
        }
        *poly = out;
    };
    let sign = if high { -1. } else { 1. };
    let pass = if high { cs } else { sn };
    for k in 0..order / 2 {
        let damp = (std::f64::consts::PI * (2 * k + 1) as f64 / (2 * order) as f64).sin();
        let cross = 2. * damp * sn * cs;
        let a0 = 1. + cross;
        expand(
            &mut den,
            &[1., 2. * (sn * sn - cs * cs) / a0, (1. - cross) / a0],
        );
        let gain = pass * pass / a0;
        expand(&mut num, &[gain, 2. * sign * gain, gain]);
    }
    if order % 2 == 1 {
        expand(&mut den, &[1., (sn - cs) / (sn + cs)]);
        let gain = pass / (sn + cs);
        expand(&mut num, &[gain, sign * gain]);
    }
    [num, den]
        .iter()
        .take(nout)
        .map(|p| M::new(1, p.len(), |_, j| p[j]).map(V::Num))
        .collect()
}

#[cfg(test)]
mod rolling_tests {
    use super::*;
    #[test]
    fn moving_extrema_ignore_missing_by_default_and_expire_nan() {
        let x = [f64::NAN, 4., 1., 5., -2.];
        let a = V::Num(M::new(1, x.len(), |_, i| x[i]).unwrap());
        for (name, expected) in [("movmin", [4., 1., 1., -2.]), ("movmax", [4., 4., 5., 5.])] {
            let y = call(name, vec![a.clone(), V::scalar(2.)])
                .unwrap()
                .matrix()
                .unwrap();
            assert!(y.data[0].re.is_nan());
            for (v, want) in y.data[1..].iter().zip(expected) {
                assert_eq!(v.re, want);
            }
        }
        let y = call(
            "movmax",
            vec![a, V::scalar(2.), V::Text("includenan".into())],
        )
        .unwrap()
        .matrix()
        .unwrap();
        assert!(y.data[1].re.is_nan());
        assert_eq!(y.data[2].re, 4.);
    }
}
