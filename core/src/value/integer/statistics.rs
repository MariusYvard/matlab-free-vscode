//! Integer expressions round and saturate each intermediate operation.
//! A final cast alone loses the effects of clipped sums and products.
use super::{IntegerKind, Matrix, Result, V};
use std::f64::consts::TAU;

pub(super) fn evaluate(name: &str, kind: IntegerKind, x: V) -> Result<V> {
    if x.is_vacant() {
        if matches!(name, "poly" | "compan") {
            return Err("Vecteur entier non vide attendu".into());
        }
        let out = super::super::call(name, vec![x])?;
        return if name == "harmmean" {
            Ok(out)
        } else {
            kind.wrap(out)
        };
    }
    let mut shape = x.dims();
    let m = match x {
        V::Num(m) | V::Tensor(_, m) if !m.complex() => m,
        _ => return Err("Tableau entier réel attendu".into()),
    };
    let sat = |x| kind.component(x);
    if matches!(name, "poly" | "compan") {
        if shape.len() != 2 || m.rows.min(m.cols) != 1 {
            return Err("Vecteur entier attendu".into());
        }
        let x = &m.data;
        if name == "compan" {
            let degree = x.len() - 1;
            if degree == 0 {
                return kind.wrap(V::Empty);
            }
            // Unary negation and division both have integer semantics.
            let c = Matrix::new(degree, degree, |i, j| {
                if i == 0 {
                    sat(sat(-x[j + 1].re) / x[0].re)
                } else {
                    f64::from(i == j + 1)
                }
            })?;
            return kind.wrap(V::Num(c));
        }
        if !(2..=2048).contains(&x.len()) {
            return Err("Vecteur de 2 à 2048 racines entières attendu".into());
        }
        let mut coeff = vec![1.];
        for root in x.iter() {
            coeff.push(0.);
            for j in (1..coeff.len()).rev() {
                coeff[j] = sat(coeff[j] - sat(root.re * coeff[j - 1]));
            }
        }
        return kind.wrap(V::Num(Matrix::new(1, coeff.len(), |_, j| coeff[j])?));
    }
    // The first nonsingleton axis is contiguous in column-major order.
    let axis = shape.iter().position(|&n| n > 1).unwrap_or(0);
    let n = shape[axis];
    let scan = matches!(name, "cumtrapz" | "unwrap");
    let len = if scan {
        n
    } else {
        shape[axis] = 1;
        1
    };
    let mut out = Matrix::new(m.data.len() / n * len, 1, |_, _| 0.)?;
    let mut samples = Vec::new();
    for (col, dst) in m.data.chunks_exact(n).zip(out.data.chunks_exact_mut(len)) {
        match name {
            "iqr" => {
                samples.clear();
                samples.extend(col.iter().map(|z| z.re));
                samples.sort_unstable_by(f64::total_cmp);
                let q = |fraction: f64| {
                    let t = (fraction * n as f64 - 0.5).clamp(0., (n - 1) as f64);
                    let j = t as usize;
                    sat(samples[j] * (1. - t.fract()) + samples[(j + 1).min(n - 1)] * t.fract())
                };
                dst[0].re = sat(q(0.75) - q(0.25));
            }
            "harmmean" => {
                let sum = col.iter().map(|z| sat(1. / z.re)).sum::<f64>();
                dst[0].re = n as f64 / sum;
            }
            "unwrap" => {
                let mut cycles = 0.;
                dst[0] = col[0];
                for (j, pair) in col.windows(2).enumerate() {
                    cycles += (sat(pair[1].re - pair[0].re) / TAU).round();
                    dst[j + 1].re = sat(pair[1].re - sat(cycles * TAU));
                }
            }
            _ => {
                let mut total = 0.;
                for (j, pair) in col.windows(2).enumerate() {
                    total += sat(pair[0].re + pair[1].re);
                    if scan {
                        total = sat(total);
                        dst[j + 1].re = sat(total * 0.5);
                    }
                }
                if !scan {
                    dst[0].re = total * 0.5;
                }
            }
        }
    }
    let out = V::shaped(shape, out)?;
    if matches!(name, "harmmean" | "trapz") {
        Ok(out)
    } else {
        kind.wrap(out)
    }
}
