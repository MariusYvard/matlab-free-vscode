//! Dense unpivoted QR. Store each reflector below the diagonal of R and
//! form only the requested columns of Q, in reverse reflector order.
use super::{Result, M, V, Z};

pub(crate) fn decompose(mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let econ = match args.as_slice() {
        [_] => false,
        [_, V::Text(s)] if s == "econ" => true,
        [_, V::Num(x)] if !x.logical && x.number()? == 0. => true,
        _ => return Err("qr attend A et éventuellement 'econ' ou 0".into()),
    };
    if !(1..=2).contains(&nout) {
        return Err("qr attend une ou deux sorties".into());
    }
    let a = args.remove(0);
    let single = a.kind() == "single" || a.kind() == "complex single";
    let shape = a.dims();
    if shape.len() != 2
        || shape[0].max(shape[1]) > 256
        || !matches!(
            a.kind(),
            "double" | "complex double" | "single" | "complex single"
        )
    {
        return Err("qr attend une matrice flottante de 256 × 256 au plus".into());
    }
    let (m, n) = (shape[0], shape[1]);
    let p = m.min(n);
    let k = if econ { p } else { m };
    let mut result = Vec::with_capacity(nout);
    if p == 0 {
        let kind = if single { "single" } else { "double" };
        if nout == 2 {
            result.push(if k == 0 {
                V::vacant(m, k, kind)?
            } else {
                V::Num(M::new(m, k, |i, j| f64::from(i == j))?.precision(single))
            });
        }
        result.push(V::vacant(k, n, kind)?);
        return Ok(result);
    }
    let a = a.matrix()?;
    if a.data.iter().any(|z| !z.is_finite()) {
        return Err("Matrice finie attendue pour qr".into());
    }
    let mut h = a.data.to_vec();
    let mut taus = vec![Z::default(); p];
    for (j, tau) in taus.iter_mut().enumerate() {
        let (prefix, rest) = h.split_at_mut((j + 1) * m);
        let v = &mut prefix[j * m + j..];
        let x = v[0];
        let tail = v[1..].iter().fold(0.0_f64, |s, z| s.hypot(z.norm()));
        if tail == 0. && x.im == 0. {
            continue;
        }
        let beta = -x.norm().hypot(tail).copysign(x.re);
        if !beta.is_finite() {
            return Err("Norme non représentable dans qr".into());
        }
        let scaled = x / beta;
        *tau = Z::from(1.) - scaled;
        v[0] = Z::from(beta);
        for z in &mut v[1..] {
            *z = (*z / beta) / (scaled - 1.);
        }
        for col in rest.chunks_exact_mut(m) {
            reflect(v, &mut col[j..], tau.conj());
        }
    }
    if nout == 2 {
        let mut q = M::new(m, k, |i, j| f64::from(i == j))?;
        for (j, &tau) in taus.iter().enumerate().rev() {
            let v = &h[j * m + j..(j + 1) * m];
            for col in q.data.chunks_exact_mut(m).skip(j) {
                reflect(v, &mut col[j..], tau);
            }
        }
        result.push(V::Num(q.precision(single)));
    }
    result.push(V::Num(
        M::new(k, n, |i, j| if i > j { Z::default() } else { h[i + j * m] })?.precision(single),
    ));
    Ok(result)
}

fn reflect(v: &[Z], col: &mut [Z], tau: Z) {
    if tau == Z::default() {
        return;
    }
    let dot = col[0]
        + v[1..]
            .iter()
            .zip(&col[1..])
            .map(|(x, y)| x.conj() * y)
            .sum::<Z>();
    let scale = tau * dot;
    col[0] -= scale;
    for (z, &x) in col[1..].iter_mut().zip(&v[1..]) {
        *z -= scale * x;
    }
}
