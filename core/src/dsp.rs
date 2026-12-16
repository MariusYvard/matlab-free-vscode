//! Windowed FIR design and offline forward-backward filtering.
use crate::{
    matrix::{count, Matrix as M, Z},
    value::Data as V,
    Result,
};
use std::f64::consts::PI;

fn coefficients(v: V) -> Result<Vec<f64>> {
    let m = v.matrix()?;
    if m.rows.min(m.cols) != 1 || m.data.len() > 4096 {
        return Err("Vecteur de 1 à 4096 coefficients attendu".into());
    }
    let data = m.real_data()?;
    if data.iter().any(|v| !v.is_finite()) {
        return Err("Coefficient non fini".into());
    }
    Ok(data)
}

pub fn call(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if nout > 1 {
        return Err("Une seule sortie attendue".into());
    }
    let y = match (name, args.len()) {
        ("fir1", 2 | 3) => {
            let order = count(args.remove(0).number()?)?;
            let edges = coefficients(args.remove(0))?;
            let mode = args
                .first()
                .map(V::text)
                .transpose()?
                .unwrap_or(if edges.len() == 1 { "low" } else { "bandpass" });
            design(order, &edges, &mode.to_ascii_lowercase())?
        }
        ("filtfilt", 3) => {
            let b = coefficients(args.remove(0))?;
            let a = coefficients(args.remove(0))?;
            filter(b, a, args.remove(0).matrix()?)?
        }
        _ => return Err("Signatures prises en charge : fir1(n,Wn[,mode]), filtfilt(b,a,x)".into()),
    };
    Ok(vec![V::Num(y)])
}

fn design(mut n: usize, w: &[f64], mode: &str) -> Result<M> {
    if n > 512 || w.iter().any(|&v| v <= 0. || v >= 1.) || w.windows(2).any(|p| p[0] >= p[1]) {
        return Err("Ordre de 1 à 512, fréquences croissantes entre 0 et 1 attendus".into());
    }
    let (lo, hi, invert, center) = match (w, mode) {
        ([v], "low") => (0., *v, false, 0.),
        ([v], "high") => (0., *v, true, 1.),
        ([l, h], "bandpass") => (*l, *h, false, (h + l) * 0.5),
        ([l, h], "stop") => (*l, *h, true, 0.),
        _ => return Err("Mode de filtre incompatible avec les fréquences".into()),
    };
    // A symmetric odd-order filter always vanishes at Nyquist.
    if invert {
        n += n % 2;
    }
    let mut taps = Vec::with_capacity(n + 1);
    let mut scale = 0.;
    for i in 0..=n {
        let t = PI * (i as f64 - n as f64 / 2.);
        let band = if t == 0. {
            hi - lo
        } else {
            ((hi * t).sin() - (lo * t).sin()) / t
        };
        let h = if invert {
            if t == 0. {
                1. - band
            } else {
                -band
            }
        } else {
            band
        };
        let tap = h * (0.54 - 0.46 * (2. * PI * i as f64 / n as f64).cos());
        taps.push(tap);
        scale += tap * (center * t).cos();
    }
    if scale.abs() < f64::EPSILON {
        return Err("Normalisation du filtre impossible".into());
    }
    M::new(1, n + 1, |_, i| taps[i] / scale)
}

fn filter(mut b: Vec<f64>, mut a: Vec<f64>, x: M) -> Result<M> {
    let order = a.len().max(b.len()) - 1;
    let pad = 3 * order;
    let n = if x.rows == 1 { x.cols } else { x.rows };
    if a[0] == 0. || n <= pad || (order + 1) * x.data.len() > 32_000_000 {
        return Err("Dénominateur nul, signal trop court ou filtre trop coûteux".into());
    }
    let a0 = a[0];
    for c in [&mut a, &mut b] {
        c.resize(order + 1, 0.);
        for v in c.iter_mut() {
            *v /= a0;
        }
    }
    if order == 0 {
        return M::new(x.rows, x.cols, |i, j| x.get(i, j) * b[0] * b[0]);
    }
    let gain = b.iter().sum::<f64>() / a.iter().sum::<f64>();
    if !gain.is_finite() {
        return Err("État stationnaire indéfini".into());
    }
    // Direct form II transposed, initialized at the steady state of each endpoint.
    let mut zi = vec![0.; order + 1];
    for k in (0..order).rev() {
        zi[k] = zi[k + 1] + b[k + 1] - gain * a[k + 1];
    }
    let mut state = vec![Z::default(); order + 1];
    let mut output = Vec::with_capacity(x.data.len());
    let mut y = Vec::with_capacity(n + 2 * pad);
    for start in (0..x.data.len()).step_by(n) {
        let s = |i: usize| x.data[start + i];
        y.clear();
        y.extend((1..=pad).rev().map(|i| 2. * s(0) - s(i)));
        y.extend((0..n).map(s));
        y.extend((1..=pad).map(|i| 2. * s(n - 1) - s(n - 1 - i)));
        for _ in 0..2 {
            for (v, c) in state.iter_mut().zip(&zi) {
                *v = y[0] * c;
            }
            for sample in &mut y {
                let u = *sample;
                *sample = u * b[0] + state[0];
                for k in 0..order {
                    state[k] = state[k + 1] + u * b[k + 1] - *sample * a[k + 1];
                }
            }
            y.reverse();
        }
        output.extend_from_slice(&y[pad..pad + n]);
    }
    M::new(x.rows, x.cols, |i, j| output[i + j * x.rows])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fir_normalization_and_padding() {
        let h = design(7, &[0.3], "high").unwrap();
        assert_eq!(h.cols, 9);
        let v = h.real_data().unwrap();
        assert!(
            (v.iter().step_by(2).sum::<f64>() - v.iter().skip(1).step_by(2).sum::<f64>() - 1.)
                .abs()
                < 1e-12
        );
        assert!(design(9, &[0.6, 0.4], "stop").is_err());
        assert!(filter(vec![1., 1.], vec![1.], M::new(1, 3, |_, _| 1.).unwrap()).is_err());
        assert!(filter(vec![1.], vec![0.], M::scalar(1.)).is_err());
    }
    #[test]
    fn constant_complex_columns_start_in_equilibrium() {
        let x = M::new(18, 2, |_, j| Z::new(1., j as f64)).unwrap();
        let y = filter(vec![2.], vec![2., -1.], x.clone()).unwrap();
        for i in 0..x.data.len() {
            assert_eq!(y.data[i], x.data[i] * 4.);
        }
    }
}
