//! Cylindrical functions. No external runtime required.
use super::{Result, Z};
use std::f64::consts::PI;

const EPS: f64 = 4. * f64::EPSILON;
fn cyl(n: f64, z: Z, modified: bool, scaled: bool) -> Result<Z> {
    if !z.is_finite() || !n.is_finite() || n.abs() > 1024.0 {
        return Err("Ordre fini de module ≤ 1024 et argument fini attendus".into());
    }
    let integer = n.fract() == 0.0;
    if !modified && integer && z.im == 0.0 {
        return Ok(libm::jn(n as i32, z.re).into());
    }
    let sign = if integer && !modified && n < 0.0 && n % 2.0 != 0.0 {
        -1.0
    } else {
        1.0
    };
    let n = if integer { n.abs() } else { n };
    if n < -16.0 || n < 0.0 && (z.norm_sqr() == 0.0 || (n - n.round()).abs() < 1e-7) {
        return Err("Ordre fractionnaire négatif hors de la plage de précision".into());
    }
    let sign = if n < -1.0 && (n.floor() as i32) % 2 == 0 {
        -sign
    } else {
        sign
    };
    if z.norm_sqr() == 0.0 {
        return Ok(f64::from(n == 0.0).into());
    }
    if z.im == 0.0 && z.re < 0.0 {
        let y = cyl(n, -z, modified, scaled)?;
        return Ok(if integer {
            if n % 2.0 == 0.0 {
                y
            } else {
                -y
            }
        } else {
            Z::from_polar(1.0, PI * n) * y
        });
    }
    if modified && z.im == 0.0 && z.re > 40.0 && n * n < z.re {
        let mut sum = 1.0;
        let mut t = 1.0;
        for k in 1..=40 {
            t *= (((2 * k - 1) as f64).powi(2) - 4.0 * n * n) / (8.0 * k as f64 * z.re);
            sum += t;
            if t.abs() < EPS * sum {
                break;
            }
        }
        let y = sum / (2.0 * PI).sqrt() / z.re.sqrt();
        return Ok(if scaled { y } else { (z.re + y.ln()).exp() }.into());
    }
    let (growth, cancel) = if modified {
        (z.re.abs(), z.im.abs())
    } else {
        (z.im.abs(), z.re.abs())
    };
    if cancel > 10.0 || growth > 512.0 {
        return Err("Argument hors de la plage de précision des séries de Bessel".into());
    }
    let mut term = Z::from(1.0);
    let mut sum = term;
    let ratio = z * z * if modified { 0.25 } else { -0.25 };
    for k in 1..=1024 {
        let j = k as f64;
        term *= ratio / (j * (n + j));
        sum += term;
        if term.norm() <= EPS * sum.norm() {
            let log = n * (z.norm().ln() - std::f64::consts::LN_2)
                - libm::lgamma(n + 1.0)
                - if scaled { growth } else { 0.0 };
            return Ok(sum * Z::from_polar(sign * log.exp(), n * z.arg()));
        }
    }
    Err("Série de Bessel non convergente".into())
}

// Integral on t>=0 of exp(-x cosh(t)) cosh(n t). For x>=1
// contract the mesh to resolve the peak near zero. Evaluate the even
// extension by the trapezoidal rule with a posteriori step refinement.
fn k_scaled(n: f64, x: f64) -> Result<f64> {
    if x == 0. {
        return Ok(f64::INFINITY);
    }
    if !(1e-12..=1e12).contains(&x) || n.abs() > 32. {
        return Err("besselk attend 1e-12 ≤ x ≤ 1e12 et |nu| ≤ 32".into());
    }
    let mut last = 0.;
    let mut h = 0.25 / x.sqrt().max(1.);
    for _ in 0..6 {
        let mut sum = 0.5;
        let mut finished = false;
        for i in 1..8192 {
            let t = i as f64 * h;
            let u = n.abs() * t;
            let log = -2. * x * (t * 0.5).sinh().powi(2) + u;
            if log > 709. {
                return Err("Débordement de besselk".into());
            }
            let term = 0.5 * log.exp() * (1. + (-2. * u).exp());
            sum += term;
            if term < f64::EPSILON * sum && x * t.sinh() > n.abs() {
                finished = true;
                break;
            }
        }
        let y = sum * h;
        if finished && (y - last).abs() <= 3e-14 * y {
            return Ok(y);
        }
        last = y;
        h *= 0.5;
    }
    Err("Quadrature de besselk non convergente".into())
}
fn second(n: f64, x: f64) -> Result<Z> {
    if n.fract() == 0. {
        let y = libm::yn(n as i32, x.abs());
        if x < 0. {
            let parity = if n % 2. == 0. { 1. } else { -1. };
            return Ok(Z::new(y, 2. * libm::jn(n as i32, -x)) * parity);
        }
        return Ok(y.into());
    }
    if x <= 0. || x > 8. || n.abs() > 16. || (n - n.round()).abs() < 1e-4 {
        return Err("bessely fractionnaire hors du domaine de précision".into());
    }
    let j = cyl(n, x.into(), false, false)?.re;
    let jr = cyl(-n, x.into(), false, false)?.re;
    Ok(((j * (n * PI).cos() - jr) / (n * PI).sin()).into())
}
pub(super) fn evaluate(name: &str, n: f64, z: Z, kind: u8, scaled: bool) -> Result<Z> {
    if n.is_nan() || z.is_nan() {
        return Ok(f64::NAN.into());
    }
    if !z.is_finite() || !n.is_finite() || n.abs() > 1024. {
        return Err("Ordre ou argument de Bessel hors plage".into());
    }
    if matches!(name, "besselj" | "besseli") {
        return cyl(n, z, name == "besseli", scaled);
    }
    if z.im != 0. {
        return Err("Argument réel attendu pour Y, H ou K".into());
    }
    let x = z.re;
    if name == "besselk" {
        let y = k_scaled(n, x)?;
        return Ok(if scaled { y } else { y * (-x).exp() }.into());
    }
    let y = second(n, x)?;
    if name == "bessely" {
        return Ok(y);
    }
    if x <= 0. {
        return Err("Argument strictement positif attendu pour Hankel".into());
    }
    let sign = if kind == 1 { 1. } else { -1. };
    let value = Z::new(cyl(n, z, false, false)?.re, sign * y.re);
    Ok(if scaled {
        value * Z::from_polar(1., -sign * x)
    } else {
        value
    })
}
