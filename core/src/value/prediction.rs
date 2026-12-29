//! Forward and inverse recursions for linear prediction on vector or column signals.
use super::{
    construct::{dense, vector},
    Data as V, Matrix as M, Result, Z,
};
use crate::matrix::count;

fn budget(order: usize, n: usize) -> Result<()> {
    if order == 0 || order > 2048 || n > 32_000_000 / order {
        return Err("Ordre de prédiction ou coût de calcul excessif".into());
    }
    Ok(())
}
fn stable(k: Z) -> Result<f64> {
    let d = 1. - k.norm_sqr();
    if d > 0. {
        Ok(d)
    } else {
        Err("Système singulier ou coefficient de réflexion instable".into())
    }
}
fn positive(v: f64) -> Result<f64> {
    if v > 0. && v.is_finite() {
        Ok(v)
    } else {
        Err("Énergie de prédiction non positive ou non finie".into())
    }
}
// Step up one order in place. Both terms must use the previous polynomial.
fn advance(a: &mut Vec<Z>, k: Z) {
    let n = a.len();
    for i in 1..=n / 2 {
        let (x, y) = (a[i], a[n - i]);
        a[i] = x + k * y.conj();
        a[n - i] = y + k * x.conj();
    }
    a.push(k);
}
fn residual(a: &[Z], r: &[Z]) -> Z {
    a.iter()
        .skip(1)
        .zip(r[1..].iter().rev())
        .map(|(&x, &y)| x * y)
        .sum()
}
fn levinson(r: &[Z], rc: bool) -> Result<Vec<Z>> {
    if r[0].im != 0. {
        return Err("Énergie réelle attendue".into());
    }
    let mut error = positive(r[0].re)?;
    let mut a = vec![Z::from(1.)];
    let mut k = Vec::new();
    for i in 1..r.len() {
        let z = -(r[i] + residual(&a, &r[..i])) / error;
        error = positive(error * stable(z)?)?;
        advance(&mut a, z);
        k.push(z)
    }
    Ok(if rc { k } else { a })
}
fn reflection(a: &[Z]) -> Result<(Vec<Z>, f64)> {
    if a[0] != Z::from(1.) {
        return Err("Polynôme normalisé attendu".into());
    }
    let mut a = a.to_vec();
    let mut scale = 1.;
    let mut k = Vec::new();
    while a.len() > 1 {
        let z = a.pop().unwrap();
        k.push(z);
        let d = stable(z)?;
        scale *= d;
        let n = a.len();
        for i in 1..=n / 2 {
            let (x, y) = (a[i], a[n - i]);
            a[i] = (x - z * y.conj()) / d;
            a[n - i] = (y - z * x.conj()) / d;
        }
    }
    k.reverse();
    Ok((k, positive(scale)?))
}
fn inverse(name: &str, args: &[V]) -> Result<V> {
    let x = &vector(&args[0])?.data;
    budget(x.len(), x.len())?;
    let (rc, scale) = if name.starts_with("poly") {
        reflection(x)?
    } else {
        (x.to_vec(), 1.)
    };
    let column = |x: Vec<Z>| Ok(V::Num(M::new(x.len(), 1, |i, _| x[i])?));
    if name == "poly2rc" {
        return column(rc);
    }
    let mut a = vec![Z::from(1.)];
    let mut err = if name == "rc2poly" {
        1.
    } else {
        positive(args[1].clone().number()? / scale)?
    };
    let mut r = vec![Z::from(err)];
    for k in rc {
        r.push(-k * err - residual(&a, &r));
        err = positive(err * stable(k)?)?;
        advance(&mut a, k)
    }
    if name == "rc2poly" {
        Ok(V::Num(M::new(1, a.len(), |_, i| a[i])?))
    } else {
        column(r)
    }
}
fn burg(x: &[Z], p: usize) -> Result<Vec<Z>> {
    let (mut f, mut b) = (x.to_vec(), x.to_vec());
    let mut a = vec![Z::from(1.)];
    for lag in 1..=p {
        let mut num = Z::default();
        let mut den = 0.;
        for j in lag..x.len() {
            num += f[j] * b[j - 1].conj();
            den += f[j].norm_sqr() + b[j - 1].norm_sqr()
        }
        let k = -2. * num / positive(den)?;
        stable(k)?;
        advance(&mut a, k);
        // Reverse traversal preserves the previous backward error at j-1.
        for j in (lag..x.len()).rev() {
            let (u, v) = (f[j], b[j - 1]);
            f[j] = u + k * v;
            b[j] = v + k.conj() * u;
        }
    }
    Ok(a)
}
pub(super) fn evaluate(name: &str, args: &[V]) -> Result<V> {
    if matches!(name, "rc2poly" | "poly2rc" | "poly2ac" | "rc2ac") {
        return inverse(name, args);
    }
    let m = dense(&args[0])?;
    let n = if m.rows == 1 { m.cols } else { m.rows };
    let order = args
        .get(1)
        .map(|p| count(p.clone().number()?))
        .transpose()?
        .unwrap_or(n - 1);
    budget(order, m.data.len())?;
    if order >= n {
        return Err("L'ordre doit être inférieur à la longueur du signal".into());
    }
    let channels = m.data.len() / n;
    let rc = name == "ac2rc";
    let mut out = if rc {
        M::new(order, channels, |_, _| 0.)?
    } else {
        M::new(channels, order + 1, |_, _| 0.)?
    };
    let dst = out.data.as_mut_slice();
    for (channel, x) in m.data.chunks_exact(n).enumerate() {
        let a = match name {
            "arburg" => burg(x, order)?,
            "aryule" | "lpc" => {
                let r = (0..=order)
                    .map(|k| {
                        x[k..].iter().zip(x).map(|(&a, &b)| a * b.conj()).sum::<Z>() / n as f64
                    })
                    .collect::<Vec<_>>();
                levinson(&r, false)?
            }
            _ => levinson(&x[..=order], rc)?,
        };
        for (i, c) in a.into_iter().enumerate() {
            dst[if rc {
                channel * order + i
            } else {
                i * channels + channel
            }] = c
        }
    }
    Ok(V::Num(out))
}
