use crate::{
    matrix::{Matrix as M, Z},
    value::Data as V,
    Result,
};
use nalgebra::{
    linalg::{Schur, SymmetricEigen, SVD},
    DMatrix,
};

pub(crate) mod functions;
mod pair;
pub(crate) mod qr;
mod real;
pub(crate) mod systems;
mod triple;

// Each pair owns a copy-on-write snapshot. Bound both the number of entries
// and the total coefficient storage, including singular values.
const SPECTRA: usize = 32;
const COEFFICIENTS: usize = SPECTRA * (64 * 64 + 64);

#[derive(Default)]
pub(crate) struct SpectrumCache {
    // Move only indices on a hit. Each index occurs exactly once in order,
    // least recently used first.
    entries: Vec<(M, M)>,
    order: Vec<usize>,
    occupied: usize,
    last_difference: usize,
}

impl SpectrumCache {
    #[inline]
    fn lookup(&mut self, input: &M) -> Option<M> {
        let (&latest, older) = self.order.split_last()?;
        let (key, result) = &self.entries[latest];
        if Self::shared(key, input) {
            return Some(result.clone());
        }
        let shared = older
            .iter()
            .rposition(|&slot| Self::shared(&self.entries[slot].0, input));
        let i = shared.or_else(|| self.by_value(input))?;
        let hit = self.order[i];
        self.order[i..].rotate_left(1);
        Some(self.entries[hit].1.clone())
    }

    #[inline]
    fn shared(old: &M, input: &M) -> bool {
        std::ptr::eq(old.data.as_slice(), input.data.as_slice())
            && (old.rows, old.cols, old.logical, old.single)
                == (input.rows, input.cols, input.logical, input.single)
    }

    fn by_value(&mut self, input: &M) -> Option<usize> {
        let entries = &self.entries;
        // Parameter sweeps often edit the same coefficient many times.
        // A mismatch can reject a key, but a match never proves equality.
        let probe = &mut self.last_difference;
        let current = input.data.as_slice();
        self.order.iter().rposition(|&slot| {
            let old = &entries[slot].0;
            if (old.rows, old.cols, old.logical, old.single)
                != (input.rows, input.cols, input.logical, input.single)
            {
                return false;
            }
            let previous = old.data.as_slice();
            let differs = |i: usize| {
                let x = previous[i];
                let y = current[i];
                x.re.to_bits() != y.re.to_bits() || x.im.to_bits() != y.im.to_bits()
            };
            if *probe < previous.len() && differs(*probe) {
                return false;
            }
            // Find the first unequal block with the product cache's exact
            // comparison, then retain the precise rejection probe.
            let (x, tail) = current.as_chunks::<8>();
            let (y, _) = previous.as_chunks::<8>();
            let start = x
                .iter()
                .zip(y)
                .position(|(a, b)| !crate::matrix::same_block(a, b))
                .map_or(current.len() - tail.len(), |i| 8 * i);
            if let Some(i) = (start..previous.len()).find(|&i| differs(i)) {
                *probe = i;
                return false;
            }
            true
        })
    }

    fn remember(&mut self, input: M, s: M) {
        // A truncated vector may still retain a much larger allocation.
        let weight = |(a, b): &(M, M)| a.data.capacity() + b.data.capacity();
        let pair = (input, s);
        let incoming = weight(&pair);
        if incoming > COEFFICIENTS {
            return;
        }
        self.occupied += incoming;
        while self.entries.len() >= SPECTRA || self.occupied > COEFFICIENTS {
            let victim = self.order[0];
            self.occupied -= weight(&self.entries[victim]);
            if self.occupied <= COEFFICIENTS {
                // Reuse the final victim's slot without renumbering any others.
                self.entries[victim] = pair;
                self.order.rotate_left(1);
                return;
            }
            self.order.remove(0);
            self.entries.swap_remove(victim);
            let previous_last = self.entries.len();
            if victim != previous_last {
                // swap_remove moved the old last slot into the vacancy.
                for index in &mut self.order {
                    if *index == previous_last {
                        *index = victim;
                        break;
                    }
                }
            }
        }
        self.order.push(self.entries.len());
        self.entries.push(pair);
    }

    fn values(&mut self, m: M) -> Result<M> {
        let (r, c) = (m.rows, m.cols);
        let p = r.min(c);
        if p >= 8 {
            if let Some(result) = self.lookup(&m) {
                return Ok(result);
            }
        }
        let bounds = amplitudes(&m)?;
        // A diagonal matrix needs neither the dense copy nor a bidiagonal
        // reduction. Reject a dense input as soon as the first off-diagonal
        // nonzero is encountered, without any tolerance-based approximation.
        let mut values = if m.data.chunks_exact(r).enumerate().all(|(j, col)| {
            col.iter()
                .enumerate()
                .all(|(i, z)| i == j || *z == Z::default())
        }) {
            (0..p).map(|i| m.get(i, i).norm()).collect::<Vec<_>>()
        } else {
            match independent_blocks(&m) {
                Some(blocks) => blocks?,
                None => dense_with_bounds(&m, bounds)?,
            }
        };
        if values.iter().any(|v| !v.is_finite()) {
            return Err("Valeurs singulières non finies".into());
        }
        values.sort_unstable_by(|a, b| b.total_cmp(a));
        let s = M::new(p, 1, |i, _| values[i])?;
        if p >= 8 {
            self.remember(m, s.clone());
        }
        Ok(s)
    }

    pub fn compute(&mut self, name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        // Keep decompositions and the spectrum cache in widened precision.
        // Narrow the public results together, including all factor matrices.
        let single = name != "rank" && matches!(args.first(), Some(V::Num(m)) if m.single);
        let results = self.decompose(name, args, nout)?;
        if !single {
            return Ok(results);
        }
        Ok(results
            .into_iter()
            .map(|value| match value {
                V::Num(m) => V::Num(m.precision(true)),
                other => other,
            })
            .collect())
    }

    fn decompose(&mut self, name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        if args.is_empty() || args.len() > if name == "svd" { 3 } else { 2 } {
            return Err("Matrice attendue".into());
        }
        let m = args.remove(0).matrix()?;
        let (r, c) = (m.rows, m.cols);
        let p = r.min(c);
        let n = r.max(c);
        // Keep the size guard for decompositions, including nonfinite inputs.
        if nout == 1
            && (n <= 256 || (name == "norm" && p == 1))
            && args.is_empty()
            && matches!(name, "pinv" | "cond" | "norm")
            && m.data.iter().any(|z| z.is_nan())
        {
            let (rows, cols) = match name {
                "pinv" => (c, r),
                _ => (1, 1),
            };
            return Ok(vec![V::Num(M::new(rows, cols, |_, _| f64::NAN)?)]);
        }
        if name == "norm" && nout == 1 {
            let order = args.pop().map(V::number).transpose()?.unwrap_or(2.);
            if p == 1 || order != 2. {
                return Ok(vec![V::scalar(standard_norm(&m, order)?)]);
            }
        }
        if n > 256 {
            return Err("Matrice de 256 × 256 maximum attendue".into());
        }
        // A full-rank 2-by-2 inverse is the Moore-Penrose inverse. Preserve
        // the spectral tolerance and use the general SVD for rank deficiency.
        if name == "pinv" && nout == 1 && r == 2 && c == 2 && !m.complex() && args.is_empty() {
            if let Some(pair) = pair::reduce(&m) {
                if pair.last > tolerance(Vec::new(), 2, pair.first, m.single)? {
                    if let Some(inv) = pair.inverse {
                        return Ok(vec![V::Num(M::new(2, 2, |i, j| inv[i + 2 * j])?)]);
                    }
                }
            }
        }
        // A real vector needs only one Householder reflector. Construct
        // its first column before dividing by the signed singular value,
        // retaining the LAPACK rounding order at the leading coordinate.
        if name == "pinv"
            && nout == 1
            && p == 1
            && n > 1
            && !m.complex()
            && m.data.iter().all(|v| v.is_finite())
        {
            let head = m.data[0].re;
            let tail = m.data[1..].iter().fold(0.0_f64, |norm, x| norm.hypot(x.re));
            let beta = -head.hypot(tail).copysign(head);
            if beta.is_finite() && (head - beta).is_finite() {
                let tol = tolerance(args, n, beta.abs(), m.single)?;
                if beta.abs() <= tol {
                    return Ok(vec![V::Num(M::new(c, r, |_, _| 0.)?)]);
                }
                // Form the reflector in the input precision before the
                // subtraction from one. A tiny first component can disappear
                // when tau is rounded to single, even for a finite norm.
                let tau = if m.single {
                    f64::from(((beta - head) / beta) as f32)
                } else {
                    (beta - head) / beta
                };
                let column = M::new(c, r, |i, j| {
                    let k = i + j;
                    if k == 0 {
                        (1. - tau) / beta
                    } else {
                        -tau * (m.data[k].re / (head - beta)) / beta
                    }
                })?;
                return Ok(vec![V::Num(column)]);
            }
        }
        let mut vector = nout == 1;
        let mut econ = false;
        if name == "svd" {
            if let Some(V::Text(form)) = args.last() {
                if matches!(form.as_str(), "vector" | "matrix") {
                    vector = form == "vector";
                    args.pop();
                }
            }
            econ = match args.as_slice() {
                [] => false,
                [V::Text(s)] if s == "econ" => true,
                [V::Num(z)] if z.number()? == 0. => r > c,
                _ => return Err("Option svd attendue · econ ou 0 puis vector ou matrix".into()),
            };
            // Since R2021b, a single spectrum from nonfinite input contains
            // NaNs. Validate the options first and leave the finite cache intact.
            if nout == 1 && m.data.iter().any(|z| !z.is_finite()) {
                let values = if vector {
                    M::new(p, 1, |_, _| f64::NAN)?
                } else {
                    diagonal(r, c, econ, |_| f64::NAN)?
                };
                return Ok(vec![V::Num(values)]);
            }
        }
        if nout == 1 && matches!(name, "svd" | "rank" | "cond" | "norm") {
            if name == "cond" && !args.is_empty() {
                let order = match args.remove(0) {
                    V::Text(s) if s == "fro" => None,
                    v => Some(v.number()?),
                };
                if order != Some(2.) {
                    return Ok(vec![V::scalar(condition_via_inverse(&m, order)?)]);
                }
            }
            let single = m.single;
            let s = self.values(m)?;
            let first = s.data[0].re;
            let result = match name {
                "norm" => V::scalar(first),
                "rank" => {
                    let tol = tolerance(args, n, first, single)?;
                    V::scalar(s.data.partition_point(|z| z.re > tol) as f64)
                }
                "cond" => {
                    let last = s.data[p - 1].re;
                    V::scalar(if last == 0. {
                        f64::INFINITY
                    } else {
                        first / last
                    })
                }
                _ if vector => V::Num(s),
                _ => V::Num(diagonal(r, c, econ, |i| s.data[i].re)?),
            };
            return Ok(vec![result]);
        }
        factors(name, m, args, nout, econ, vector)
    }
}

// Non-spectral condition numbers use the norm of the matrix and its
// inverse. Scale both consistently to keep very small input units usable.
fn condition_via_inverse(m: &M, order: Option<f64>) -> Result<f64> {
    if m.rows != m.cols || m.data.iter().any(|z| !z.is_finite()) {
        return Err("Matrice carrée finie attendue pour cette norme".into());
    }
    if order.is_some_and(|p| p != 1. && p != f64::INFINITY) {
        return Err("Norme de conditionnement attendue · 1, 2, Inf ou fro".into());
    }
    let peak = m
        .data
        .iter()
        .map(|z| z.re.abs().max(z.im.abs()))
        .fold(0., f64::max);
    if peak == 0. {
        return Ok(f64::INFINITY);
    }
    let a = M::new(m.rows, m.cols, |i, j| m.get(i, j) / peak)?;
    let norm = |x: &M| match order {
        Some(p) => standard_norm(x, p),
        None => Ok(x.data.iter().fold(0.0_f64, |acc, z| acc.hypot(z.norm()))),
    };
    let Some(inverse) = Dense::from_column_slice(a.rows, a.cols, &a.data)
        .lu()
        .try_inverse()
    else {
        return Ok(f64::INFINITY);
    };
    let entries: Vec<Z> = inverse.data.into();
    if entries.iter().any(|z| !z.is_finite()) {
        return Ok(f64::INFINITY);
    }
    let inverse = M {
        rows: a.rows,
        cols: a.cols,
        single: false,
        logical: false,
        data: entries.into(),
    };
    Ok(norm(&a)? * norm(&inverse)?)
}

// Walk each lane in column-major order, even when reducing a page axis.
// The output is allocated once, with no intermediate row or slice copies.
pub(crate) fn vecnorm(mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if nout != 1 || !(1..=3).contains(&args.len()) {
        return Err("vecnorm attend A, éventuellement p et dim, et une seule sortie".into());
    }
    let input = args.remove(0);
    let mut dims = input.dims();
    let x = match input {
        V::Num(m) | V::Tensor(_, m) if !m.logical => m,
        _ => return Err("Tableau numérique dense attendu".into()),
    };
    let axis = if args.len() == 2 {
        crate::matrix::count(args.pop().unwrap().number()?)? - 1
    } else {
        dims.iter().position(|&n| n != 1).unwrap_or(0)
    };
    let order = args.pop().map(V::number).transpose()?.unwrap_or(2.);
    if order.is_nan() || order <= 0. {
        return Err("vecnorm attend un ordre strictement positif ou Inf".into());
    }
    let stride: usize = dims.iter().take(axis).product();
    let len = dims.get(axis).copied().unwrap_or(1);
    if axis < dims.len() {
        dims[axis] = 1;
    }
    let data = M::new(x.data.len() / len, 1, |i, _| {
        let start = (i / stride) * stride * len + i % stride;
        let slice = (0..len).map(|k| x.data[start + k * stride]);
        if slice.clone().any(|z| z.re.is_nan() || z.im.is_nan()) {
            return f64::NAN;
        }
        vector_length(slice.map(|z| z.norm()), order)
    })?;
    Ok(vec![V::shaped(dims, data.precision(x.single))?])
}

/// Normalize independent vectors in MATLAB storage order. Only allocate the
/// arrays of per-vector parameters if the caller requests them.
pub(crate) fn normalize(mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if args.is_empty() || !(1..=3).contains(&nout) {
        return Err("normalize attend un tableau et une à trois sorties".into());
    }
    let input = args.remove(0);
    let dims = input.dims();
    let x = match input {
        V::Num(m) | V::Tensor(_, m) if !m.logical => m,
        _ => return Err("Tableau numérique dense attendu".into()),
    };
    let axis = if matches!(args.first(), Some(V::Num(_))) {
        crate::matrix::count(args.remove(0).number()?)? - 1
    } else {
        dims.iter().position(|&n| n != 1).unwrap_or(0)
    };
    let stride: usize = dims.iter().take(axis).product();
    let len = dims.get(axis).copied().unwrap_or(1);
    let count = x.data.len() / len;
    let mut reduced = dims.clone();
    if axis < reduced.len() {
        reduced[axis] = 1;
    }
    while reduced.len() > 2 && reduced.last() == Some(&1) {
        reduced.pop();
    }

    enum Method<'a> {
        Zscore,
        Center,
        Scale,
        Norm(f64),
        Range,
        Reuse(&'a M, &'a M),
    }
    fn parameter<'a>(v: &'a V, dims: &[usize]) -> Result<&'a M> {
        match v {
            V::Num(m) | V::Tensor(_, m)
                if !m.logical && (m.data.len() == 1 || v.dims() == dims) =>
            {
                Ok(m)
            }
            _ => Err("normalize attend un scalaire ou un paramètre par vecteur".into()),
        }
    }
    let method = match args.as_slice() {
        [] => Method::Zscore,
        [V::Text(s)] if s == "zscore" => Method::Zscore,
        [V::Text(s), V::Text(t)] if s == "zscore" && t == "std" => Method::Zscore,
        [V::Text(s)] if s == "center" => Method::Center,
        [V::Text(s), V::Text(t)] if s == "center" && t == "mean" => Method::Center,
        [V::Text(s)] if s == "scale" => Method::Scale,
        [V::Text(s), V::Text(t)] if s == "scale" && t == "std" => Method::Scale,
        [V::Text(s)] if s == "norm" => Method::Norm(2.),
        [V::Text(s), V::Num(p)] if s == "norm" && p.number()? > 0. => Method::Norm(p.number()?),
        [V::Text(s)] if s == "range" && !x.complex() => Method::Range,
        [V::Text(c), center, V::Text(s), scale] if c == "center" && s == "scale" => {
            let scale = parameter(scale, &reduced)?;
            if scale.complex() || scale.data.iter().any(|v| v.re == 0.) {
                return Err("Facteurs d’échelle réels non nuls attendus".into());
            }
            Method::Reuse(parameter(center, &reduced)?, scale)
        }
        _ => return Err("Option normalize non prise en charge".into()),
    };
    let mut result = M::new(x.data.len(), 1, |_, _| 0.)?;
    let out = result.data.as_mut_slice();
    let mut centers = Vec::with_capacity(if nout >= 2 { count } else { 0 });
    let mut scales = Vec::with_capacity(if nout == 3 { count } else { 0 });
    for i in 0..count {
        let start = (i / stride) * stride * len + i % stride;
        let positions = (0..len).map(|k| start + k * stride);
        let valid = positions.clone().map(|j| x.data[j]).filter(|z| !z.is_nan());
        let (center, scale) = match method {
            Method::Reuse(c, s) => (c.data[i % c.data.len()], s.data[i % s.data.len()].re),
            Method::Norm(p) => (Z::default(), vector_length(valid.map(|z| z.norm()), p)),
            Method::Range => {
                let min = valid.clone().map(|v| v.re).fold(f64::NAN, f64::min);
                let max = valid.map(|v| v.re).fold(f64::NAN, f64::max);
                (Z::from(min), max - min)
            }
            Method::Zscore | Method::Center | Method::Scale => {
                let (sum, n) = valid
                    .clone()
                    .fold((Z::default(), 0usize), |(sum, n), z| (sum + z, n + 1));
                let mean = if n == 0 {
                    Z::from(f64::NAN)
                } else {
                    sum / n as f64
                };
                let std = if matches!(method, Method::Center) {
                    1.
                } else if n == 0 {
                    f64::NAN
                } else {
                    vector_length(valid.map(|z| (z - mean).norm()), 2.)
                        / ((n - 1).max(1) as f64).sqrt()
                };
                (
                    if matches!(method, Method::Scale) {
                        Z::default()
                    } else {
                        mean
                    },
                    std,
                )
            }
        };
        let scale = if scale == 0. { 1. } else { scale };
        for j in positions {
            out[j] = (x.data[j] - center) / scale;
        }
        if nout >= 2 {
            centers.push(center);
        }
        if nout == 3 {
            scales.push(Z::from(scale));
        }
    }
    let mut outputs = vec![V::shaped(dims, result)?];
    for values in [centers, scales].into_iter().take(nout - 1) {
        let data = M {
            rows: count,
            cols: 1,
            single: false,
            logical: false,
            data: values.into(),
        };
        outputs.push(V::shaped(reduced.clone(), data)?);
    }
    Ok(outputs)
}

fn vector_length(magnitudes: impl Iterator<Item = f64> + Clone, order: f64) -> f64 {
    if order == 2. {
        return magnitudes.fold(0., f64::hypot);
    }
    if order == 1. {
        return magnitudes.sum();
    }
    if order == f64::NEG_INFINITY {
        return magnitudes.fold(f64::INFINITY, f64::min);
    }
    let peak = magnitudes.clone().fold(0., f64::max);
    if peak == 0. || peak.is_infinite() || order == f64::INFINITY {
        return peak;
    }
    let total = magnitudes.map(|x| (x / peak).powf(order)).sum::<f64>();
    let factor = total.powf(1. / order);
    if factor.is_infinite() && peak < 1. {
        (peak.ln() + total.ln() / order).exp()
    } else {
        peak * factor
    }
}

fn standard_norm(m: &M, order: f64) -> Result<f64> {
    if order == 2. {
        return Ok(m.data.iter().fold(0.0_f64, |a, z| a.hypot(z.norm())));
    }
    let vector = m.rows.min(m.cols) == 1;
    if vector && (order.is_nan() || order <= 0. && order != f64::NEG_INFINITY) {
        return Err("Ordre positif, Inf ou -Inf attendu pour un vecteur".into());
    }
    if !vector && order != 1. && order != f64::INFINITY {
        return Err("Norme attendue · 1, 2, Inf ou fro".into());
    }
    if m.data.iter().any(|z| z.re.is_nan() || z.im.is_nan()) {
        return Ok(f64::NAN);
    }
    if vector {
        return Ok(vector_length(m.data.iter().map(|z| z.norm()), order));
    }
    let columns = m.data.chunks_exact(m.rows);
    if order == 1. {
        Ok(columns
            .map(|col| col.iter().map(|z| z.norm()).sum::<f64>())
            .fold(0., f64::max))
    } else {
        let mut rows = vec![0.; m.rows];
        for col in columns {
            for (sum, z) in rows.iter_mut().zip(col) {
                *sum += z.norm();
            }
        }
        Ok(rows.into_iter().fold(0., f64::max))
    }
}

// A simultaneous row/column partition is valid iff no nonzero coefficient
// crosses a cut, in either direction. A single corner usually rules it out.
// Each block is scaled independently, including blocks of very different norms.
fn independent_blocks(m: &M) -> Option<Result<Vec<f64>>> {
    let n = m.rows;
    if n < 16
        || n != m.cols
        || n > 256
        || m.get(n - 1, 0) != Z::default()
        || m.get(0, n - 1) != Z::default()
    {
        return None;
    }
    let mut reach = [0usize; 256];
    for (j, col) in m.data.chunks_exact(n).enumerate() {
        for (i, &v) in col.iter().enumerate() {
            if v != Z::default() {
                let edge = &mut reach[i.min(j)];
                *edge = (*edge).max(i.max(j));
            }
        }
    }
    let mut end = 0;
    let mut start = 0;
    let mut s = Vec::new();
    for (i, &last) in reach[..n].iter().enumerate() {
        end = end.max(last);
        if end > i {
            continue;
        }
        let len = i + 1 - start;
        if len == n {
            return None;
        }
        if len == 1 {
            s.push(m.get(i, i).norm());
        } else {
            let block = M::new(len, len, |r, c| m.get(start + r, start + c));
            match block.and_then(|a| dense_values(&a)) {
                Ok(values) => s.extend(values),
                Err(error) => return Some(Err(error)),
            }
        }
        start = i + 1;
    }
    Some(Ok(s))
}

// Combine finite validation, real/complex classification and the scale
// for the real reduction. Unsigned IEEE magnitude bits sort identically
// to nonnegative finite values. Every infinity or NaN sorts above them.
fn amplitudes(m: &M) -> Result<(f64, f64)> {
    let mut re = [0u64; 4];
    let mut im = [0u64; 4];
    let (blocks, tail) = m.data.as_chunks::<4>();
    for block in blocks {
        for i in 0..4 {
            re[i] = re[i].max(block[i].re.abs().to_bits());
            im[i] = im[i].max(block[i].im.abs().to_bits());
        }
    }
    for z in tail {
        re[0] = re[0].max(z.re.abs().to_bits());
        im[0] = im[0].max(z.im.abs().to_bits());
    }
    let peak = |a: [u64; 4]| f64::from_bits(a[0].max(a[1]).max(a[2].max(a[3])));
    let (real, imag) = (peak(re), peak(im));
    if !real.is_finite() || !imag.is_finite() {
        return Err("Matrice finie attendue".into());
    }
    Ok((real, imag))
}

fn dense_values(m: &M) -> Result<Vec<f64>> {
    dense_with_bounds(m, amplitudes(m)?)
}

fn dense_with_bounds(m: &M, (peak, imag): (f64, f64)) -> Result<Vec<f64>> {
    if imag != 0. {
        return Ok(SVD::try_new_unordered(
            Dense::from_column_slice(m.rows, m.cols, &m.data),
            false,
            false,
            4. * f64::EPSILON,
            10_000,
        )
        .ok_or("SVD non convergente")?
        .singular_values
        .data
        .into());
    }
    if let Some(pair) = pair::reduce(m) {
        return Ok(vec![pair.first, pair.last]);
    }
    if let Some(s) = triple::spectrum(m) {
        return Ok(s);
    }
    if m.rows.min(m.cols) >= 12 {
        if let Some(s) = real::scaled_spectrum(m, peak) {
            return Ok(s);
        }
    }
    Ok(
        SVD::try_new_unordered(real_matrix(m), false, false, 4. * f64::EPSILON, 10_000)
            .ok_or("SVD non convergente")?
            .singular_values
            .data
            .into(),
    )
}

fn real_matrix(m: &M) -> DMatrix<f64> {
    DMatrix::from_vec(m.rows, m.cols, m.data.iter().map(|z| z.re).collect())
}

fn tolerance(mut args: Vec<V>, n: usize, first: f64, single: bool) -> Result<f64> {
    // MATLAB uses max(size(A))*eps(norm(A)). At the largest finite value
    // the next larger double is infinite, so use the equal spacing below.
    let tol = if let Some(t) = args.pop() {
        t.number()?
    } else if single && first <= f64::from(f32::MAX) {
        let v = first as f32;
        let spacing = if v == f32::MAX {
            v - v.next_down()
        } else {
            v.next_up() - v
        };
        f64::from(n as f32 * spacing)
    } else if first == f64::MAX {
        n as f64 * (first - first.next_down())
    } else {
        n as f64 * (first.next_up() - first)
    };
    if !tol.is_finite() || tol < 0. {
        return Err("Tolérance invalide".into());
    }
    Ok(tol)
}

fn diagonal(r: usize, c: usize, econ: bool, at: impl Fn(usize) -> f64) -> Result<M> {
    let p = r.min(c);
    M::new(
        if econ { p } else { r },
        if econ { p } else { c },
        |i, j| if i == j { at(i) } else { 0. },
    )
}

type Dense = DMatrix<Z>;
fn value(a: Dense) -> V {
    V::Num(M {
        rows: a.nrows(),
        cols: a.ncols(),
        data: a.as_slice().to_vec().into(),
        single: false,
        logical: false,
    })
}

// Extend thin singular vectors with an orthonormal complement for full SVD.
fn complete(q: Dense) -> Result<Dense> {
    if q.is_square() {
        return Ok(q);
    }
    let n = q.nrows();
    let mut out = Dense::zeros(n, n);
    let mut k = q.ncols();
    out.columns_mut(0, k).copy_from(&q);
    for j in 0..n {
        let mut v = nalgebra::DVector::<Z>::zeros(n);
        v[j] = Z::from(1.);
        for _ in 0..2 {
            for col in out.columns(0, k).column_iter() {
                v.axpy(-col.dotc(&v), &col, Z::from(1.));
            }
        }
        let norm = v.norm();
        if norm > 1e-8 {
            out.set_column(k, &v.unscale(norm));
            k += 1
        }
        if k == n {
            return Ok(out);
        }
    }
    Err("Impossible de compléter la base orthogonale".into())
}

fn factors(
    name: &str,
    m: M,
    args: Vec<V>,
    nout: usize,
    econ: bool,
    vector: bool,
) -> Result<Vec<V>> {
    let (r, c) = (m.rows, m.cols);
    let n = r.max(c);
    let p = r.min(c);
    if m.data.iter().any(|z| !z.is_finite()) {
        return Err("Matrice finie de 256 × 256 maximum attendue".into());
    }
    let dense = || Dense::from_column_slice(r, c, &m.data);
    match name {
        "det" if r == c && args.is_empty() && nout == 1 => {
            Ok(vec![V::scalar(dense().lu().determinant())])
        }
        "eig" if r == c && args.is_empty() && (1..=2).contains(&nout) => eig(dense(), nout),
        "pinv" | "svd"
            if (name == "pinv" && nout == 1) || (name == "svd" && (2..=3).contains(&nout)) =>
        {
            let right = name == "pinv" || nout == 3;
            // The final rotation of a nearly singular bidiagonal pair can
            // lose precision when vectors are requested. Check the Frobenius
            // invariant and retry with earlier deflation if needed.
            let decompose = |eps| {
                if m.complex() {
                    SVD::try_new(dense(), true, right, eps, 10_000)
                } else {
                    SVD::try_new(real_matrix(&m), true, right, eps, 10_000).map(|d| SVD {
                        singular_values: d.singular_values,
                        u: d.u.map(|u| u.map(Z::from)),
                        v_t: d.v_t.map(|v| v.map(Z::from)),
                    })
                }
            };
            let mut svd = decompose(4. * f64::EPSILON).ok_or("SVD non convergente")?;
            {
                let peak = m.data.iter().map(|z| z.norm()).fold(0., f64::max);
                if peak > 0. {
                    let energy = m.data.iter().map(|z| (*z / peak).norm_sqr()).sum::<f64>();
                    let accurate = |v: &nalgebra::DVector<f64>| {
                        let total = v.iter().map(|x| (x / peak).powi(2)).sum::<f64>();
                        (total - energy).abs() <= 1e-12 * energy
                    };
                    if !accurate(&svd.singular_values) {
                        svd = decompose(64. * f64::EPSILON)
                            .filter(|s| accurate(&s.singular_values))
                            .ok_or("SVD numériquement instable")?;
                    }
                }
            }
            let s = &svd.singular_values;
            if name == "pinv" {
                let tol = tolerance(args, n, s[0], m.single)?;
                return Ok(vec![value(svd.pseudo_inverse(tol)?)]);
            }
            let u = svd.u.ok_or("U absent")?;
            let diag = if vector {
                M::new(p, 1, |i, _| s[i])?
            } else {
                diagonal(r, c, econ, |i| s[i])?
            };
            let mut out = vec![value(if econ { u } else { complete(u)? }), V::Num(diag)];
            if nout == 3 {
                let v = svd.v_t.ok_or("V absent")?.adjoint();
                out.push(value(if econ { v } else { complete(v)? }))
            }
            Ok(out)
        }
        _ => Err(format!("Dimensions ou signature invalides pour {name}")),
    }
}
fn eig(a: Dense, nout: usize) -> Result<Vec<V>> {
    let n = a.ncols();
    let (vectors, lambda) = if a == a.adjoint() {
        let e = SymmetricEigen::try_new(a, f64::EPSILON, 10000)
            .ok_or("Diagonalisation non convergente")?;
        // Preserve the correspondence between ascending Hermitian eigenvalues
        // and eigenvectors. Do not impose this ordering on general matrices.
        let mut order: Vec<_> = (0..n).collect();
        order.sort_by(|&i, &j| e.eigenvalues[i].total_cmp(&e.eigenvalues[j]));
        let lambda = nalgebra::DVector::from_fn(n, |i, _| Z::from(e.eigenvalues[order[i]]));
        let vectors = if nout == 2 {
            e.eigenvectors.select_columns(&order)
        } else {
            e.eigenvectors
        };
        (vectors, lambda)
    } else {
        let (q, t) = Schur::try_new(a, f64::EPSILON, 10000)
            .ok_or("Décomposition de Schur non convergente")?
            .unpack();
        let lambda = t.diagonal();
        let mut v = Dense::identity(n, n);
        if nout == 2 {
            // Solve the triangular eigenproblem by back substitution.
            let tol = 32. * f64::EPSILON * t.norm();
            for j in 0..n {
                for i in (0..j).rev() {
                    let d = lambda[j] - lambda[i];
                    let rhs = (i + 1..=j).map(|k| t[(i, k)] * v[(k, j)]).sum::<Z>();
                    if d.norm() > tol {
                        v[(i, j)] = rhs / d
                    } else if rhs.norm() > tol {
                        return Err("Base propre dégénérée".into());
                    }
                }
                let norm = v.column(j).norm();
                if !norm.is_finite() {
                    return Err("Vecteurs propres mal conditionnés".into());
                }
                v.column_mut(j).unscale_mut(norm)
            }
        }
        (q * v, lambda)
    };
    if nout == 1 {
        return Ok(vec![V::Num(M::new(n, 1, |i, _| lambda[i])?)]);
    }
    Ok(vec![value(vectors), value(Dense::from_diagonal(&lambda))])
}

#[cfg(test)]
mod tests_spectrum {
    use super::*;
    fn diagonal_input(n: usize, level: f64) -> M {
        M::new(n, n, |i, j| if i == j { level } else { 0. }).unwrap()
    }

    #[test]
    fn block_spectrum_tracks_both_coupling_directions_and_complex_changes() {
        let mut cache = SpectrumCache::default();
        let mut m = M::new(32, 32, |i, j| {
            if i / 8 == j / 8 {
                ((i * 17 + j * j) as f64).sin() + if i == j { 3. } else { 0. }
            } else {
                0.
            }
        })
        .unwrap();
        for (i, j, z) in [
            (0, 2, Z::new(1., -2.)),
            (19, 1, Z::from(2.)),
            (14, 26, Z::from(4.)),
        ] {
            m.data[i + 32 * j] = z;
            assert_eq!(independent_blocks(&m).is_some(), j != 26);
            let actual = cache.values(m.clone()).unwrap();
            let mut reference = dense_values(&m).unwrap();
            reference.sort_unstable_by(|a, b| b.total_cmp(a));
            for (a, b) in actual.data.iter().zip(reference) {
                assert!((a.re - b).abs() < 2e-12);
            }
        }
        m.data[0] = Z::from(f64::NAN);
        assert!(cache.values(m).is_err());
    }

    #[test]
    fn blocks_with_distinct_scales_keep_small_values() {
        let mut m = diagonal_input(16, 1.);
        m.data[0] = Z::from(3e150);
        m.data[1] = Z::from(4e150);
        m.data[17] = Z::from(0.);
        m.data[255] = Z::from(1e-150);
        let s = SpectrumCache::default().values(m).unwrap();
        assert!((s.data[0].re / 5e150 - 1.).abs() < 1e-14);
        assert_eq!(s.data[14].re, 1e-150);
        assert_eq!(s.data[15].re, 0.);
    }

    #[test]
    fn spectrum_bounds_cover_odd_tails_signed_zero_and_nonfinite_components() {
        let mut a = M::new(13, 17, |_, _| Z::new(-0., -0.)).unwrap();
        assert_eq!(amplitudes(&a).unwrap(), (0., 0.));
        a.data[220] = Z::new(-3., 4.);
        a.data[7] = Z::new(1., -8.);
        assert_eq!(amplitudes(&a).unwrap(), (3., 8.));
        let mut cache = SpectrumCache::default();
        for (i, z) in [
            (0, Z::new(f64::NAN, 0.)),
            (98, Z::new(0., f64::NEG_INFINITY)),
            (220, Z::new(-1., f64::NAN)),
        ] {
            let mut bad = a.clone();
            bad.data[i] = z;
            assert!(cache.values(bad).is_err());
        }
        let mut diagonal =
            M::new(13, 17, |i, j| if i == j { -(i as f64 + 1.) } else { 0. }).unwrap();
        let baseline = cache.values(diagonal.clone()).unwrap();
        diagonal.data[220].re = 84.;
        let changed = cache.values(diagonal).unwrap();
        assert_eq!(baseline.data[0].re, 13.);
        assert!((changed.data[0].re - 85.).abs() < 1e-12);
    }

    #[test]
    fn alternating_spectra_reuse_exact_keys_and_evict_lru() {
        let mut cache = SpectrumCache::default();
        let matrices = (1..=SPECTRA + 1)
            .map(|k| diagonal_input(8, k as f64))
            .collect::<Vec<_>>();
        let mut s = cache.values(matrices[0].clone()).unwrap();
        for m in &matrices[1..SPECTRA] {
            cache.values(m.clone()).unwrap();
        }
        let hit = cache.values(diagonal_input(8, 1.)).unwrap();
        assert!(std::ptr::eq(s.data.as_slice(), hit.data.as_slice()));
        s.data[0] = Z::from(77.);
        cache.values(matrices[SPECTRA].clone()).unwrap();
        assert_eq!(cache.entries.len(), SPECTRA);
        assert!(cache.lookup(&matrices[1]).is_none());
        assert_eq!(cache.lookup(&matrices[0]).unwrap().data[0].re, 1.);
        for m in &matrices[2..] {
            let hit = cache.lookup(m).unwrap();
            assert_eq!(hit.data[0].re, m.data[0].re);
        }
    }

    #[test]
    fn oversized_backing_store_is_not_retained_or_counted_as_a_small_matrix() {
        let mut cache = SpectrumCache::default();
        let a = diagonal_input(8, 3.);
        cache.values(a.clone()).unwrap();
        let mut b = diagonal_input(8, 4.);
        b.data.reserve(COEFFICIENTS);
        assert_eq!(cache.values(b.clone()).unwrap().data[0].re, 4.);
        assert!(cache.lookup(&b).is_none());
        assert!(cache.lookup(&a).is_some());
    }

    #[test]
    fn mixed_size_evictions_keep_slot_mapping_and_lru_order() {
        let mut cache = SpectrumCache::default();
        for k in 1..=32 {
            cache.values(diagonal_input(64, k as f64)).unwrap();
        }
        assert_eq!(cache.entries.len(), 32);
        assert_eq!(cache.occupied, COEFFICIENTS);
        assert!(cache.lookup(&diagonal_input(64, 1.)).is_some());
        assert!(cache.lookup(&diagonal_input(64, 2.)).is_some());
        cache.values(diagonal_input(256, 41.)).unwrap();
        assert_eq!(cache.entries.len(), 17);
        assert_eq!(
            cache.lookup(&diagonal_input(64, 2.)).unwrap().data[0].re,
            2.
        );
        assert!(cache.lookup(&diagonal_input(64, 18.)).is_none());
        assert!(cache.lookup(&diagonal_input(64, 1.)).is_some());
        for k in 19..=32 {
            assert_eq!(
                cache.lookup(&diagonal_input(64, k as f64)).unwrap().data[0].re,
                k as f64
            );
        }
        assert!(cache.lookup(&diagonal_input(256, 41.)).is_some());
        cache.values(diagonal_input(256, 42.)).unwrap();
        assert_eq!(cache.entries.len(), 2);
        assert_eq!(
            cache.lookup(&diagonal_input(256, 42.)).unwrap().data[0].re,
            42.
        );
    }

    #[test]
    fn signed_zero_alias_edits_and_reshape_cannot_hit_old_spectra() {
        let mut cache = SpectrumCache::default();
        let a = diagonal_input(16, 3.);
        cache.values(a.clone()).unwrap();
        let mut altered = a.clone();
        altered.data[3].im = -0.;
        assert!(cache.lookup(&altered).is_none());
        altered.data[3] = Z::new(0., 2.);
        assert!(cache.lookup(&altered).is_none());
        let mut reshaped = a.clone();
        reshaped.rows = 8;
        reshaped.cols = 32;
        assert!(cache.lookup(&reshaped).is_none());
        assert!(cache.lookup(&a).is_some());
    }

    #[test]
    fn a_matching_probe_still_checks_the_remaining_coefficients() {
        let mut cache = SpectrumCache::default();
        let a = diagonal_input(16, 3.);
        cache.values(a.clone()).unwrap();
        let mut edited = a.clone();
        edited.data[247].im = 2.;
        assert!(cache.lookup(&edited).is_none());
        assert_eq!(cache.last_difference, 247);
        edited.data[247].im = 0.;
        edited.data[254].re = -1.;
        assert!(cache.lookup(&edited).is_none());
        assert_eq!(cache.last_difference, 254);
        cache.values(diagonal_input(8, 2.)).unwrap();
        assert!(cache.lookup(&diagonal_input(8, 2.)).is_some());
        assert!(cache.lookup(&a).is_some());
    }

    #[test]
    fn cycle_of_32_fits_and_repeated_evictions_preserve_capacity_accounting() {
        let mut cache = SpectrumCache::default();
        let inputs = (1..=32)
            .map(|k| diagonal_input(64, k as f64))
            .collect::<Vec<_>>();
        for m in &inputs {
            cache.values(m.clone()).unwrap();
        }
        for m in inputs.iter().cycle().take(128) {
            assert_eq!(cache.lookup(m).unwrap().data[0], m.data[0]);
        }
        for i in 0..160 {
            let mut m = inputs[i % 32].clone();
            m.data[4094].im = (i + 1) as f64;
            assert!(cache.lookup(&m).is_none());
            cache.remember(m.clone(), M::scalar((i + 1) as f64));
            assert_eq!(cache.lookup(&m).unwrap().data[0].re, (i + 1) as f64);
            assert_eq!(
                cache.occupied,
                cache
                    .entries
                    .iter()
                    .map(|(a, b)| a.data.capacity() + b.data.capacity())
                    .sum::<usize>()
            );
            assert!(cache.occupied <= COEFFICIENTS);
        }
    }

    #[test]
    fn max_sized_matrices_obey_coefficient_budget() {
        let mut cache = SpectrumCache::default();
        for level in 1..=3 {
            cache.values(diagonal_input(256, level as f64)).unwrap();
        }
        assert_eq!(cache.entries.len(), 2);
        assert_eq!(
            cache
                .entries
                .iter()
                .map(|(x, s)| x.data.len() + s.data.len())
                .sum::<usize>(),
            2 * (256 * 256 + 256)
        );
        assert!(cache.lookup(&diagonal_input(256, 1.)).is_none());
    }
    #[test]
    fn implicit_qr_matches_general_svd_on_changing_real_matrices() {
        for (r, c) in [(12, 12), (40, 40), (23, 56), (67, 32), (128, 96)] {
            for pass in 1..=4 {
                let m = M::new(r, c, |i, j| {
                    let k = (1 + i + j * r) as f64;
                    (k * k + pass as f64 / 16.).sin()
                })
                .unwrap();
                let mut fast = real::spectrum(&m).expect("well conditioned spectrum");
                fast.sort_unstable_by(|a, b| b.total_cmp(a));
                let general =
                    SVD::try_new(real_matrix(&m), false, false, 4. * f64::EPSILON, 10_000).unwrap();
                for (&a, &b) in fast.iter().zip(general.singular_values.iter()) {
                    assert!(
                        (a - b).abs() <= 1e-12 * b.max(1.),
                        "{r}x{c} pass {pass} {a} versus {b}"
                    );
                }
            }
        }
    }

    #[test]
    fn almost_singular_inputs_keep_general_svd_and_rank_tolerance() {
        let m = M::new(16, 16, |i, j| match (i, j) {
            (15, 15) => 1e-13,
            (1, 0) => 0.1,
            _ if i == j => 1.,
            _ => 0.,
        })
        .unwrap();
        assert!(real::spectrum(&m).is_none());
        let args = vec![V::Num(m.clone())];
        assert_eq!(
            call("rank", args, 1).unwrap().remove(0).number().unwrap(),
            16.
        );
        let args = vec![V::Num(m), V::scalar(1e-12)];
        assert_eq!(
            call("rank", args, 1).unwrap().remove(0).number().unwrap(),
            15.
        );
    }

    #[test]
    fn matrix_norms_and_complex_vector_norms() {
        let m = M::new(2, 2, |i, j| [[3., -4.], [0., 0.]][i][j]).unwrap();
        assert_eq!(standard_norm(&m, 1.).unwrap(), 4.);
        assert_eq!(standard_norm(&m, f64::INFINITY).unwrap(), 7.);
        let spectral = call("norm", vec![V::Num(m.clone())], 1)
            .unwrap()
            .remove(0)
            .number()
            .unwrap();
        assert!((spectral - 5.).abs() < 1e-12);
        assert!(call("norm", vec![V::Num(m), V::scalar(3.)], 1).is_err());
        let v = M::new(
            1,
            300,
            |_, i| if i == 0 { Z::new(3., 4.) } else { Z::from(0.) },
        )
        .unwrap();
        for p in [1., 2., f64::INFINITY] {
            assert_eq!(
                call("norm", vec![V::Num(v.clone()), V::scalar(p)], 1)
                    .unwrap()
                    .remove(0)
                    .number()
                    .unwrap(),
                5.
            );
        }
    }
    fn call(name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        SpectrumCache::default().compute(name, args, nout)
    }
    #[test]
    fn rank_spacing_at_finite_extremes() {
        assert_eq!(
            tolerance(vec![], 3, 1., true).unwrap(),
            3. * f64::from(f32::EPSILON)
        );
        assert_eq!(
            tolerance(vec![], 1, 0., true).unwrap(),
            f64::from(f32::from_bits(1))
        );
        assert_eq!(tolerance(vec![], 1, 0., false).unwrap(), f64::from_bits(1));
        assert_eq!(
            tolerance(vec![], 1, f64::MAX, false).unwrap(),
            2f64.powi(971)
        );
    }
    #[test]
    fn real_spectrum_agrees_with_vectors_and_frobenius_norm() {
        for (r, c) in [(7, 4), (4, 7), (40, 40), (1, 5), (2, 2)] {
            let v = V::Num(M::new(r, c, |i, j| ((i + j * 7) as f64).sin()).unwrap());
            let s = call("svd", vec![v.clone()], 1)
                .unwrap()
                .remove(0)
                .matrix()
                .unwrap();
            let d = call("svd", vec![v], 2).unwrap().remove(1).matrix().unwrap();
            let energy: f64 = (0..c)
                .flat_map(|j| (0..r).map(move |i| ((i + j * 7) as f64).sin().powi(2)))
                .sum();
            assert!((s.data.iter().map(|z| z.norm_sqr()).sum::<f64>() - energy).abs() < 1e-9);
            if (r, c) == (4, 7) {
                assert!((s.get(0, 0).re - 2.8775096572862653).abs() < 1e-12);
            }
            for k in 0..r.min(c) {
                assert!(
                    (s.get(k, 0) - d.get(k, k)).norm() < 1e-11,
                    "{r}x{c} bin {k} {} vs {}",
                    s.get(k, 0),
                    d.get(k, k)
                );
            }
        }
    }
}
