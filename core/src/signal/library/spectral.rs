use super::*;

fn contour(arg: Option<&V>) -> Result<Option<Z>> {
    match arg {
        None | Some(V::Empty) => Ok(None),
        Some(V::Num(m))
            if m.data.len() == 1 && m.data[0].is_finite() && m.data[0] != Z::default() =>
        {
            Ok(Some(m.data[0]))
        }
        _ => Err("Coefficient de contour complexe fini non nul attendu".into()),
    }
}

pub(super) fn transform(args: &[V], czt: bool) -> Result<V> {
    let x = numeric(&args[0])?;
    let mut dims = args[0].dims();
    let dim = if !czt && args.len() == 3 {
        integer(&args[2])? - 1
    } else {
        dims.iter().position(|&n| n > 1).unwrap_or(0)
    };
    if dim >= dims.len() || (czt && dims.len() > 3) {
        return Err("Dimension de transformée non prise en charge".into());
    }
    let n = dims[dim];
    let stride: usize = dims[..dim].iter().product();
    let mut bins = None;
    let (m, w, a) = if czt {
        let m = match args.get(1) {
            None | Some(V::Empty) => n,
            Some(v) => integer(v)?,
        };
        (
            m,
            contour(args.get(2))?,
            contour(args.get(3))?.unwrap_or(Z::from(1.)),
        )
    } else {
        if let Some(v) = args.get(1).filter(|v| !matches!(v, V::Empty)) {
            let indices = v.clone().matrix()?;
            vector(&indices)?;
            let indices = indices.real_data()?;
            if !indices.iter().all(|i| i.is_finite()) {
                return Err("Indice fréquentiel fini attendu".into());
            }
            bins = Some(indices);
        }
        (bins.as_ref().map_or(n, Vec::len), None, Z::from(1.))
    };
    dims[dim] = m;
    let len = volume(&dims)?;
    // The full frequency grid is a DFT. Fold the tail modulo m if
    // m < n, since CZT evaluates all input samples on that grid.
    if bins.is_none() && w.is_none() && a == Z::from(1.) {
        let mut out = if m == n {
            x.clone().typed(false)
        } else {
            let mut out = M::new(len, 1, |_, _| 0.)?;
            for (dst, src) in out
                .data
                .chunks_exact_mut(m * stride)
                .zip(x.data.chunks_exact(n * stride))
            {
                for (i, &sample) in src.iter().enumerate() {
                    dst[i % (m * stride)] += sample;
                }
            }
            out
        };
        axis(&mut out.data, stride, m, false);
        return V::shaped(dims, out);
    }
    check_work(len, n)?;
    // Evaluate the polynomial backwards. Fractional indices use the
    // negative DTFT angle; the first MATLAB frequency index is one.
    let points: Vec<Z> = (0..m)
        .map(|j| {
            if let Some(indices) = &bins {
                Z::from_polar(1., -TAU * ((indices[j] - 1.) % n as f64) / n as f64)
            } else {
                w.map_or_else(
                    || Z::from_polar(1., -TAU * j as f64 / m as f64),
                    |s| s.powu(j as u32),
                ) / a
            }
        })
        .collect();
    let out = M::new(len, 1, |i, _| {
        let base = i / (stride * m) * stride * n + i % stride;
        let z = points[i / stride % m];
        (0..n)
            .rev()
            .fold(Z::default(), |acc, k| acc * z + x.data[base + k * stride])
    })?;
    V::shaped(dims, out)
}
