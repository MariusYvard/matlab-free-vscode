//! Column-major arrays. Grayscale filters share one border mapping. Complex
//! correlation uses the same bounded convolution as MATLAB-style conv2.
use crate::{
    matrix::{count, Matrix as M, MAX},
    value::Data as V,
    Result,
};

#[derive(Clone, Copy)]
enum Border {
    Fill(f64),
    Replicate,
    Symmetric,
    Circular,
}
impl Border {
    fn at(self, x: &M, i: isize, j: isize) -> f64 {
        let map = |t: isize, n: usize| {
            let n = n as isize;
            (match self {
                Self::Fill(_) => t,
                Self::Replicate => t.clamp(0, n - 1),
                Self::Circular => t.rem_euclid(n),
                Self::Symmetric => {
                    let v = t.rem_euclid(2 * n);
                    v.min(2 * n - 1 - v)
                }
            }) as usize
        };
        let (r, c) = (map(i, x.rows), map(j, x.cols));
        if let Self::Fill(v) = self {
            if r >= x.rows || c >= x.cols {
                return v;
            }
        }
        x.get(r, c).re
    }
}
fn check(x: &M) -> Result<()> {
    if x.data.iter().any(|z| z.im != 0. || !z.re.is_finite()) {
        return Err("Image ou noyau réel fini attendu".into());
    }
    Ok(())
}
fn budget(pixels: usize, taps: usize) -> Result<()> {
    if pixels > MAX || taps > 32_000_000 / pixels {
        return Err("Image ou voisinage trop grand".into());
    }
    Ok(())
}
fn pair(value: V) -> Result<(usize, usize)> {
    let m = value.matrix()?;
    let v = m.real_data()?;
    let [a, b] = v.as_slice() else {
        return Err("Deux dimensions attendues".into());
    };
    Ok((count(*a)?, count(*b)?))
}
fn otsu(x: &M) -> f64 {
    let mut hist = [0usize; 256];
    for z in &x.data {
        hist[(z.re.clamp(0., 1.) * 255.).round() as usize] += 1;
    }
    let n = x.data.len() as f64;
    let total = hist.iter().enumerate().map(|(i, f)| i * f).sum::<usize>() as f64;
    let (mut left, mut sum, mut best, mut bins, mut ties) = (0., 0., 0., 0., 0.);
    for (i, &freq) in hist.iter().enumerate() {
        left += freq as f64;
        sum += (i * freq) as f64;
        if left == 0. || left == n {
            continue;
        }
        let score = (sum * n - total * left).powi(2) / (left * (n - left));
        if score > best {
            best = score;
            bins = 0.;
            ties = 0.;
        }
        if score == best {
            bins += i as f64;
            ties += 1.;
        }
    }
    if ties > 0. {
        bins / (255. * ties)
    } else {
        0.
    }
}
fn rotate(input: V, turns: f64) -> Result<V> {
    if turns.fract() != 0. {
        return Err("Nombre entier de quarts de tour attendu".into());
    }
    let mut dims = input.dims();
    let mut x = match input {
        V::Num(m) | V::Tensor(_, m) => m,
        V::Empty => return Ok(V::Empty),
        _ => return Err("Tableau numérique attendu".into()),
    };
    let (rows, cols) = (dims[0], dims[1]);
    let k = turns.rem_euclid(4.) as u8;
    match k {
        0 => {}
        2 => {
            for page in x.data.chunks_exact_mut(rows * cols) {
                page.reverse();
            }
        }
        _ => {
            dims.swap(0, 1);
            // A reordering only copies existing values. Keep their precision
            // without a second traversal to round already quantized samples.
            let single = x.single;
            x = M::new(cols, x.data.len() / cols, |i, j| {
                let page = j / rows;
                let col = j % rows;
                if k == 1 {
                    x.get(col, page * cols + cols - 1 - i)
                } else {
                    x.get(rows - 1 - col, page * cols + i)
                }
            })?
            .typed(x.logical);
            x.single = single;
        }
    }
    V::shaped(dims, x)
}

fn correlate(name: &str, input: V, mut args: Vec<V>) -> Result<V> {
    let (x, mut h, shape) = match (name, args.len()) {
        ("filter2", 1 | 2) => {
            let x = args.remove(0).matrix()?;
            let shape = args.pop().unwrap_or_else(|| V::Text("same".into()));
            shape.text()?;
            (x, input.matrix()?, shape)
        }
        ("xcorr2", 0 | 1) => {
            let x = input.matrix()?;
            let h = args
                .pop()
                .map(V::matrix)
                .transpose()?
                .unwrap_or_else(|| x.clone());
            (x, h, V::Text("full".into()))
        }
        _ => return Err(format!("Signature non prise en charge pour {name}")),
    };
    // Reversing a complete column-major buffer rotates the kernel by 180°.
    // Only xcorr2 conjugates the second argument. Aliases detach on write.
    h.data.reverse();
    if name == "xcorr2" {
        for z in &mut h.data {
            z.im = -z.im;
        }
    }
    crate::signal::conv2(vec![V::Num(x), V::Num(h), shape])
}

fn filter(x: &M, h: &M, border: Border, conv: bool, full: bool) -> Result<M> {
    check(h)?;
    // The origin of an even correlation kernel is the first of its two
    // middle samples. Convolution reverses the kernel about this origin.
    let extent = |n: usize, k: usize| {
        let out = if full { n + k - 1 } else { n };
        let first = if full { 0 } else { k / 2 };
        (out, if conv { first } else { k - 1 - first } as isize)
    };
    let (rows, dr) = extent(x.rows, h.rows);
    let (cols, dc) = extent(x.cols, h.cols);
    budget(rows.saturating_mul(cols), h.data.len())?;
    let sign = if conv { -1 } else { 1 };
    M::new(rows, cols, |i, j| {
        let mut y = 0.;
        for c in 0..h.cols {
            for r in 0..h.rows {
                let u = i as isize + sign * (r as isize - dr);
                let v = j as isize + sign * (c as isize - dc);
                y += border.at(x, u, v) * h.get(r, c).re;
            }
        }
        y
    })
}
fn median(x: &M, (r, c): (usize, usize), border: Border) -> Result<M> {
    if r.is_multiple_of(2) || c.is_multiple_of(2) || r > 31 || c > 31 {
        return Err("Fenêtre impaire de 1 à 31 attendue".into());
    }
    budget(x.data.len(), r * c)?;
    let mut window = Vec::with_capacity(r * c);
    M::new(x.rows, x.cols, |i, j| {
        window.clear();
        for b in 0..c {
            for a in 0..r {
                window.push(border.at(
                    x,
                    (i + a) as isize - (r / 2) as isize,
                    (j + b) as isize - (c / 2) as isize,
                ));
            }
        }
        *window.select_nth_unstable_by(r * c / 2, f64::total_cmp).1
    })
}
fn gaussian(x: &M, s: f64) -> Result<M> {
    if !(s > 0. && s <= 128.) {
        return Err("Sigma positif jusqu’à 128 attendu".into());
    }
    let r = (2. * s).ceil() as usize;
    let g = |k: usize| (-0.5 * ((k as f64 - r as f64) / s).powi(2)).exp();
    let norm = (0..=2 * r).map(g).sum::<f64>();
    let h = M::new(1, 2 * r + 1, |_, k| g(k) / norm)?;
    let row = filter(x, &h, Border::Replicate, false, false)?;
    filter(&row, &h.transpose()?, Border::Replicate, false, false)
}
fn resize(x: &M, (rows, cols): (usize, usize), method: &str) -> Result<M> {
    if rows > MAX / cols {
        return Err("Image de sortie trop grande".into());
    }
    let sr = rows as f64 / x.rows as f64;
    let sc = cols as f64 / x.cols as f64;
    let coord = |i: usize, scale: f64| (i as f64 + 0.5) / scale - 0.5;
    if method == "nearest" {
        return M::new(rows, cols, |r, c| {
            Border::Replicate.at(
                x,
                coord(r, sr).round() as isize,
                coord(c, sc).round() as isize,
            )
        })
        .map(|m| m.typed(x.logical));
    }
    if method != "bilinear" || x.logical {
        return Err("Interpolation nearest ou bilinear sur image réelle attendue".into());
    }
    // Widen the triangular support when reducing an axis to limit aliasing.
    let ar = sr.min(1.);
    let ac = sc.min(1.);
    let nr = (1. / ar).ceil() as isize;
    let nc = (1. / ac).ceil() as isize;
    budget(
        rows * cols,
        (2 * nr as usize).saturating_mul(2 * nc as usize),
    )?;
    M::new(rows, cols, |r, c| {
        let (u, v) = (coord(r, sr), coord(c, sc));
        let (i, j) = (u.floor() as isize, v.floor() as isize);
        let (mut y, mut norm) = (0., 0.);
        for a in i - nr + 1..=i + nr {
            let w = (1. - ar * (a as f64 - u).abs()).max(0.);
            for b in j - nc + 1..=j + nc {
                let t = w * (1. - ac * (b as f64 - v).abs()).max(0.);
                y += t * Border::Symmetric.at(x, a, b);
                norm += t;
            }
        }
        y / norm
    })
}
pub fn call(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if nout > 1 || args.is_empty() {
        return Err("Une image et une sortie attendues".into());
    }
    let input = args.remove(0);
    if name == "rot90" && args.len() <= 1 {
        let turns = args.pop().map(V::number).transpose()?.unwrap_or(1.);
        return Ok(vec![rotate(input, turns)?]);
    }
    if matches!(name, "filter2" | "xcorr2") {
        return Ok(vec![correlate(name, input, args)?]);
    }
    if name == "rgb2gray" && args.is_empty() {
        let V::Tensor(d, m) = input else {
            return Err("Image RGB attendue".into());
        };
        if d.len() != 3 || d[2] != 3 {
            return Err("Trois canaux RGB attendus".into());
        }
        check(&m)?;
        return Ok(vec![V::Num(M::new(d[0], d[1], |r, c| {
            0.298936021293775 * m.get(r, c).re
                + 0.587043074451121 * m.get(r, c + d[1]).re
                + 0.114020904255103 * m.get(r, c + 2 * d[1]).re
        })?)]);
    }
    let x = input.matrix()?;
    check(&x)?;
    let y = match (name, args.len()) {
        ("imcomplement", 0) => M::new(x.rows, x.cols, |r, c| 1. - x.get(r, c).re)?.typed(x.logical),
        ("mat2gray", 0 | 1) => {
            let (lo, hi) = if let Some(v) = args.pop() {
                let a = v.matrix()?.real_data()?;
                if a.len() != 2 || !a[0].is_finite() || !a[1].is_finite() || a[0] > a[1] {
                    return Err("Plage d’intensité invalide".into());
                }
                (a[0], a[1])
            } else {
                x.data
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), z| {
                        (lo.min(z.re), hi.max(z.re))
                    })
            };
            M::new(x.rows, x.cols, |r, c| {
                let v = x.get(r, c).re;
                if lo == hi { v } else { (v - lo) / (hi - lo) }.clamp(0., 1.)
            })?
        }
        ("graythresh", 0) => M::scalar(otsu(&x)),
        ("imbinarize", 0 | 1) => {
            let t = match args.pop() {
                None => otsu(&x),
                Some(a) => a.number()?,
            };
            if !(0.0..=1.).contains(&t) {
                return Err("Seuil entre 0 et 1 attendu".into());
            }
            M::new(x.rows, x.cols, |r, c| u8::from(x.get(r, c).re > t) as f64)?.typed(true)
        }
        ("imgaussfilt", 0 | 1) => {
            gaussian(&x, args.pop().map(V::number).transpose()?.unwrap_or(0.5))?
        }
        ("imresize", 2) => {
            let method = args.pop().unwrap();
            resize(&x, pair(args.pop().unwrap())?, method.text()?)?
        }
        ("imfilter", 1..=4) | ("medfilt2", 0..=2) => {
            let med = name == "medfilt2";
            let mut size = (3, 3);
            let mut border = Border::Fill(0.);
            let mut conv = false;
            let mut full = false;
            let h = if med {
                if !args.is_empty() && !matches!(args[0], V::Text(_)) {
                    size = pair(args.remove(0))?;
                }
                None
            } else {
                Some(args.remove(0).matrix()?)
            };
            for a in args {
                match a {
                    V::Text(s) => match s.as_str() {
                        "symmetric" => border = Border::Symmetric,
                        "zeros" if med => border = Border::Fill(0.),
                        "replicate" if !med => border = Border::Replicate,
                        "circular" if !med => border = Border::Circular,
                        "conv" if !med => conv = true,
                        "corr" if !med => conv = false,
                        "same" if !med => full = false,
                        "full" if !med => full = true,
                        _ => return Err("Option de filtrage inconnue".into()),
                    },
                    v if !med => {
                        let fill = v.number()?;
                        if !fill.is_finite() {
                            return Err("Bord fini attendu".into());
                        }
                        border = Border::Fill(fill);
                    }
                    _ => return Err("Option médiane invalide".into()),
                }
            }
            if let Some(h) = h {
                filter(&x, &h, border, conv, full)?
            } else {
                median(&x, size, border)?
            }
        }
        _ => return Err(format!("Signature non prise en charge pour {name}")),
    };
    Ok(vec![V::Num(y)])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threshold_averages_equivalent_bins_and_returns_logicals() {
        let x = M::new(1, 4, |_, i| [0., 0., 1., 1.][i]).unwrap();
        assert_eq!(otsu(&x), 127. / 255.);
        let y = call("imbinarize", vec![V::Num(x), V::scalar(0.)], 1)
            .unwrap()
            .remove(0)
            .matrix()
            .unwrap();
        assert!(y.logical);
        assert_eq!(y.real_data().unwrap(), [0., 0., 1., 1.]);
        assert_eq!(otsu(&M::scalar(0.7)), 0.);
    }
    #[test]
    fn reject_unsupported_windows_and_sizes() {
        let m = M::scalar(1.);
        assert!(median(&m, (2, 3), Border::Replicate).is_err());
        assert!(gaussian(&m, 0.).is_err());
        assert!(resize(&m, (MAX, MAX), "nearest").is_err());
        assert!(call(
            "imfilter",
            vec![V::Num(m.clone()), V::Num(m), V::Text("valid".into())],
            1
        )
        .is_err());
    }
    #[test]
    fn filter_direction_and_borders_are_explicit() {
        let m = M::new(1, 3, |_, i| (i + 1) as f64).unwrap();
        let k = M::new(1, 3, |_, i| u8::from(i == 0) as f64).unwrap();
        assert_eq!(
            filter(&m, &k, Border::Circular, false, false)
                .unwrap()
                .real_data()
                .unwrap(),
            [3., 1., 2.]
        );
        assert_eq!(
            filter(&m, &k, Border::Replicate, true, false)
                .unwrap()
                .real_data()
                .unwrap(),
            [2., 3., 3.]
        );
        assert_eq!(Border::Symmetric.at(&m, -3, 4), 2.);
        assert_eq!(
            median(&m, (3, 3), Border::Symmetric)
                .unwrap()
                .real_data()
                .unwrap(),
            [1., 2., 3.]
        );
    }
}
