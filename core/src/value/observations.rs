//! Statistics on observation rows. Real-valued dense columns.
use super::{
    construct::{dense, vector},
    Data as V, Matrix as M, Result, Z,
};
use crate::matrix::MAX;
fn real(v: &V) -> Result<&M> {
    let m = dense(v)?;
    if m.complex() {
        return Err("Matrice réelle attendue".into());
    }
    Ok(m)
}
fn squareform(v: &V) -> Result<V> {
    let x = real(v)?;
    if x.rows == x.cols {
        if x.rows == 1 {
            return Ok(V::EmptyRow);
        }
        let mut out = Vec::new();
        for i in 0..x.rows {
            if x.get(i, i).re != 0. {
                return Err("Diagonale nulle attendue".into());
            }
            for j in i + 1..x.rows {
                let z = x.get(i, j);
                if z != x.get(j, i) {
                    return Err("Matrice symétrique attendue".into());
                }
                out.push(z)
            }
        }
        Ok(V::Num(M::new(1, out.len(), |_, i| out[i])?))
    } else {
        let d = &vector(v)?.data;
        let n = (0.5 + (0.25 + 2. * d.len() as f64).sqrt()) as usize;
        if n * (n - 1) / 2 != d.len() {
            return Err("Longueur triangulaire attendue".into());
        }
        Ok(V::Num(M::new(n, n, |r, c| {
            let (i, j) = (r.min(c), r.max(c));
            if i == j {
                Z::default()
            } else {
                d[i * (2 * n - i - 1) / 2 + j - i - 1]
            }
        })?))
    }
}
fn distances(args: &[V], cross: bool) -> Result<V> {
    let a = real(&args[0])?;
    let b = if cross { real(&args[1])? } else { a };
    let pos = 1 + usize::from(cross);
    let metric = args
        .get(pos)
        .map(V::text)
        .transpose()?
        .unwrap_or("euclidean")
        .to_ascii_lowercase();
    let metric = metric.as_str();
    if !matches!(
        metric,
        "euclidean"
            | "squaredeuclidean"
            | "cosine"
            | "cityblock"
            | "minkowski"
            | "chebychev"
            | "hamming"
            | "jaccard"
            | "correlation"
    ) || args.len() > pos + 1 && metric != "minkowski"
    {
        return Err("Distance ou paramètre non pris en charge".into());
    }
    let power = args
        .get(pos + 1)
        .map(|p| p.clone().number())
        .transpose()?
        .unwrap_or(2.);
    if !power.is_finite()
        || power <= 0.
        || a.cols != b.cols
        || a.rows > 32_000_000 / b.rows / a.cols
    {
        return Err("Dimensions ou exposant incompatibles, ou trop de paires".into());
    }
    let dist = |i: usize, j: usize| {
        let (mut u, mut v) = (0., 0.);
        if metric == "correlation" {
            for k in 0..a.cols {
                u += a.get(i, k).re;
                v += b.get(j, k).re
            }
            u /= a.cols as f64;
            v /= a.cols as f64
        }
        let (mut acc, mut p, mut q) = (0.0_f64, 0., 0.);
        for k in 0..a.cols {
            let (x, y) = (a.get(i, k).re - u, b.get(j, k).re - v);
            if x.is_nan() || y.is_nan() {
                return f64::NAN;
            }
            let d = (x - y).abs();
            match metric {
                "cosine" | "correlation" => {
                    acc += x * y;
                    p += x * x;
                    q += y * y
                }
                "cityblock" => acc += d,
                "chebychev" => acc = acc.max(d),
                "minkowski" => acc += d.powf(power),
                "hamming" => acc += f64::from(x != y),
                "jaccard" => {
                    acc += f64::from(x != y);
                    p += f64::from(x != 0. || y != 0.)
                }
                _ => acc += d * d,
            }
        }
        match metric {
            "cosine" | "correlation" => 1. - acc / (p.sqrt() * q.sqrt()),
            "hamming" => acc / a.cols as f64,
            "jaccard" => acc / p,
            "minkowski" => acc.powf(power.recip()),
            "euclidean" => acc.sqrt(),
            _ => acc,
        }
    };
    if cross {
        return Ok(V::Num(M::new(a.rows, b.rows, dist)?));
    }
    let n = a.rows * (a.rows - 1) / 2;
    if n == 0 {
        return Ok(V::EmptyRow);
    }
    if n > MAX {
        return Err("Trop de distances".into());
    }
    let mut m = M::new(1, n, |_, _| 0.)?;
    let mut index = 0;
    for i in 0..a.rows {
        for j in i + 1..a.rows {
            m.data[index] = Z::from(dist(i, j));
            index += 1
        }
    }
    Ok(V::Num(m))
}
fn ranks(x: &[Z], complex: bool) -> Vec<f64> {
    let mut ids: Vec<_> = (0..x.len()).filter(|&i| !x[i].is_nan()).collect();
    ids.sort_unstable_by(|&i, &j| {
        if complex {
            x[i].norm()
                .total_cmp(&x[j].norm())
                .then_with(|| x[i].arg().total_cmp(&x[j].arg()))
        } else {
            x[i].re.total_cmp(&x[j].re)
        }
    });
    let mut out = vec![f64::NAN; x.len()];
    let mut start = 0;
    while start < ids.len() {
        let mut end = start + 1;
        while end < ids.len() && x[ids[start]] == x[ids[end]] {
            end += 1
        }
        for &i in &ids[start..end] {
            out[i] = (start + 1 + end) as f64 / 2.
        }
        start = end;
    }
    out
}
fn quantiles(name: &str, args: &[V]) -> Result<V> {
    let params = vector(&args[1])?;
    let mut p = params.real_data()?;
    let mut shape = (params.rows, params.cols);
    if name == "prctile" {
        for t in &mut p {
            *t /= 100.
        }
    } else if p.len() == 1 && p[0] > 1. && p[0].fract() == 0. {
        let n = crate::matrix::count(p[0])?;
        shape = (1, n);
        p = (1..=n).map(|i| i as f64 / (n + 1) as f64).collect()
    }
    if p.iter().any(|t| !(0.0..=1.0).contains(t)) {
        return Err("Probabilité incorrecte".into());
    }
    if matches!(args[0], V::Empty) && args.len() == 2 {
        return Ok(V::Num(M::new(shape.0, shape.1, |_, _| f64::NAN)?));
    }
    let x = match &args[0] {
        V::Num(m) | V::Tensor(_, m) if !m.complex() => m,
        _ => return Err("Tableau réel attendu".into()),
    };
    let mut dims = args[0].dims();
    let axis = args
        .get(2)
        .map(|d| crate::matrix::count(d.clone().number()?).map(|i| i - 1))
        .transpose()?
        .unwrap_or_else(|| dims.iter().position(|&n| n > 1).unwrap_or(0));
    let n = *dims.get(axis).ok_or("Dimension absente")?;
    let stride = dims[..axis].iter().product::<usize>();
    let lanes = x.data.len() / n;
    let mut values = Vec::with_capacity(n);
    let mut out = M::new(p.len(), lanes, |_, _| 0.)?;
    let data = out.data.as_mut_slice();
    for j in 0..lanes {
        let at = j / stride * stride * n + j % stride;
        let dst = j / stride * stride * p.len() + j % stride;
        values.clear();
        values.extend(
            (0..n)
                .map(|i| x.data[at + i * stride].re)
                .filter(|v| !v.is_nan()),
        );
        values.sort_unstable_by(f64::total_cmp);
        for (k, &prob) in p.iter().enumerate() {
            let v = if values.is_empty() {
                f64::NAN
            } else {
                let t = (prob * values.len() as f64 - 0.5).clamp(0., (values.len() - 1) as f64);
                let i = t as usize;
                if t.fract() == 0. {
                    values[i]
                } else {
                    values[i] * (1. - t.fract()) + values[i + 1] * t.fract()
                }
            };
            data[dst + k * stride] = Z::from(v)
        }
    }
    if args.len() == 2 && dims.len() == 2 && lanes == 1 {
        dims = vec![shape.0, shape.1]
    } else {
        dims[axis] = p.len()
    }
    V::shaped(dims, out)
}
fn correlation(name: &str, args: &[V]) -> Result<V> {
    if matches!(name, "corrcoef" | "cov") {
        match args {
            [V::Empty] => return Ok(V::scalar(f64::NAN)),
            [V::Empty, V::Empty] => return Ok(V::Num(M::new(2, 2, |_, _| f64::NAN)?)),
            _ => (),
        }
    }
    // corrcoef(X,Y) compares the linearized samples, including across
    // different page layouts. The single-argument form still uses columns.
    let pair = name == "corrcoef" && args.len() == 2;
    let input = |i: usize| match &args[i] {
        V::Tensor(_, m) if pair => Ok(m),
        v => dense(v),
    };
    let x = input(0)?;
    let cov = name == "cov";
    let mut tail = &args[1..];
    let other = if pair
        || matches!(tail.first(),Some(V::Num(m)) if !cov || m.data.len()!=1 || (x.data.len()==1 && (m.complex() || !matches!(m.data[0].re,0.|1.))))
    {
        let y = input(1)?;
        if name == "corrcoef" {
            if x.logical && y.logical {
                return Err("Deux tableaux logiques incompatibles avec corrcoef".into());
            }
            if x.data.len() == 1 && y.data.len() == 1 {
                let (u, v) = (x.data[0], y.data[0]);
                return Ok(V::scalar(if u == v || !u.is_finite() || !v.is_finite() {
                    f64::NAN
                } else {
                    1.
                }));
            }
        }
        tail = &tail[1..];
        Some(y)
    } else {
        None
    };
    let flatten = name != "corr" && (other.is_some() || x.rows == 1);
    let population = if cov && !tail.is_empty() {
        let t = tail[0].clone().number()?;
        tail = &tail[1..];
        if !matches!(t, 0. | 1.) {
            return Err("Normalisation 0 ou 1 attendue".into());
        }
        t == 1.
    } else {
        false
    };
    let spearman = match tail {
        [] => false,
        [k, v] if name == "corr" && k.text()?.eq_ignore_ascii_case("type") => {
            match v.text()?.to_ascii_lowercase().as_str() {
                "pearson" => false,
                "spearman" => true,
                _ => return Err("Corrélation inconnue".into()),
            }
        }
        _ => return Err("Option de covariance ou corrélation inconnue".into()),
    };
    let cols = |m: &M| if flatten { 1 } else { m.cols };
    let rows = |m: &M| if flatten { m.data.len() } else { m.rows };
    let samples = rows(x);
    let (na, nb) = if let Some(y) = other {
        if rows(y) != samples {
            return Err("Observations incompatibles".into());
        }
        if flatten {
            (2, 2)
        } else {
            (x.cols, y.cols)
        }
    } else {
        (cols(x), cols(x))
    };
    if na > MAX / nb || na > 32_000_000 / nb / samples {
        return Err("Matrice de corrélation trop grande".into());
    }
    if spearman && (x.complex() || other.is_some_and(M::complex)) {
        return Err("Rangs réels attendus".into());
    }
    let columns = |m: &M| {
        m.data
            .chunks_exact(samples)
            .map(|c| {
                let mut v = if spearman {
                    ranks(c, false).into_iter().map(Z::from).collect()
                } else {
                    c.to_vec()
                };
                let mu = v.iter().sum::<Z>() / samples as f64;
                for z in &mut v {
                    *z -= mu;
                }
                let norm = v.iter().map(|z| z.norm_sqr()).sum::<f64>().sqrt();
                (v, norm)
            })
            .collect::<Vec<_>>()
    };
    let mut a = columns(x);
    let mut b = other.map(columns);
    if flatten {
        if let Some(more) = b.take() {
            a.extend(more)
        }
    }
    let b = b.as_ref().unwrap_or(&a);
    let real = !x.complex() && !other.is_some_and(M::complex);
    Ok(V::Num(M::new(na, nb, |i, j| {
        let dot = a[i]
            .0
            .iter()
            .zip(&b[j].0)
            .map(|(x, y)| {
                if real {
                    Z::from(x.re * y.re)
                } else {
                    x.conj() * y
                }
            })
            .sum::<Z>();
        if cov {
            dot / (if population {
                samples
            } else {
                (samples - 1).max(1)
            }) as f64
        } else {
            let d = a[i].1 * b[j].1;
            if d == 0. || d.is_nan() && real {
                Z::from(f64::NAN)
            } else {
                let z = dot / d;
                if z.im == 0. {
                    Z::from(z.re.clamp(-1., 1.))
                } else {
                    z
                }
            }
        }
    })?))
}
pub(super) fn evaluate(name: &str, args: &[V]) -> Result<V> {
    match name {
        "pdist" | "pdist2" => distances(args, name == "pdist2"),
        "squareform" => squareform(&args[0]),
        "tiedrank" => {
            let m = match &args[0] {
                V::Num(m) | V::Tensor(_, m) => m,
                V::Empty => return Ok(V::Empty),
                _ => return Err("Tableau numérique attendu".into()),
            };
            let dims = args[0].dims();
            // Only a row vector is ranked across columns. A multidimensional
            // array retains independent columns, including singleton rows.
            let n = if dims.len() == 2 && dims[0] == 1 {
                dims[1]
            } else {
                dims[0]
            };
            let mut out = M::new(m.rows, m.cols, |_, _| 0.)?;
            let logical = m.logical && n != m.data.len();
            let complex = m.complex();
            for (dst, src) in out
                .data
                .as_mut_slice()
                .chunks_exact_mut(n)
                .zip(m.data.chunks_exact(n))
            {
                for (y, r) in dst.iter_mut().zip(ranks(src, complex)) {
                    *y = Z::from(if logical { f64::from(r != 0.) } else { r });
                }
            }
            V::shaped(dims, out.typed(logical))
        }
        "quantile" | "prctile" => quantiles(name, args),
        _ => correlation(name, args),
    }
}
