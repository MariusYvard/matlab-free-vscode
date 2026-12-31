//! Scalar density, probability and quantile kernels. Distribution CDFs
//! call the requested tail directly, even for small survival probabilities.
use super::integrals::{beta, gamma, inverse};
use super::{Data, Result};
use std::f64::consts::{SQRT_2, TAU};

pub(super) fn options(name: &str, args: &mut Vec<Data>, upper: &mut bool) -> Result<usize> {
    if name.ends_with("cdf") && args.last().is_some_and(|x| x.text().is_ok()) {
        if !args.pop().unwrap().text()?.eq_ignore_ascii_case("upper") {
            return Err("Option upper attendue".into());
        }
        *upper = true;
    }
    if let Some(n) = super::distributions::arity(name) {
        if matches!(name, "wblpdf" | "wblcdf") && (1..=2).contains(&args.len()) {
            args.resize_with(3, || Data::scalar(1.));
        }
        if matches!(
            name,
            "evpdf" | "evcdf" | "evinv" | "unifpdf" | "unifcdf" | "unifinv"
        ) && args.len() == 1
        {
            args.push(Data::scalar(0.));
            args.push(Data::scalar(1.));
        }
        return Ok(n);
    }
    let arity = match name {
        "erfinv" | "erfcinv" => 1,
        "exppdf" | "expcdf" | "expinv" => {
            if args.len() == 1 {
                args.push(Data::scalar(1.))
            }
            2
        }
        "normpdf" | "normcdf" | "norminv" | "lognpdf" | "logncdf" | "logninv" => {
            if args.len() == 1 {
                args.push(Data::scalar(0.))
            }
            if args.len() == 2 {
                args.push(Data::scalar(1.))
            }
            3
        }
        "chi2pdf" | "chi2cdf" | "chi2inv" | "tpdf" | "tcdf" | "tinv" => 2,
        _ => 3,
    };
    Ok(arity)
}
fn erfc_inv(p: f64) -> Result<f64> {
    if !(0.0..=2.0).contains(&p) {
        return Ok(f64::NAN);
    }
    if p == 1. {
        return Ok(0.);
    }
    if p > 1. {
        return Ok(-erfc_inv(2. - p)?);
    }
    inverse(p, true, f64::INFINITY, |x, upper| {
        Ok(if upper { libm::erfc(x) } else { libm::erf(x) })
    })
}
fn normal(p: f64) -> Result<f64> {
    if !(0.0..=1.0).contains(&p) {
        return Ok(f64::NAN);
    }
    Ok(-SQRT_2 * erfc_inv(2. * p)?)
}
fn gamma_pdf(x: f64, a: f64, b: f64) -> f64 {
    if x < 0. || x.is_infinite() {
        return 0.;
    }
    if a == 1. {
        return (-x / b).exp() / b;
    }
    let z = x / b;
    if z.is_infinite() {
        return 0.;
    }
    ((a - 1.) * z.ln() - z - libm::lgamma(a) - b.ln()).exp()
}
pub(super) fn evaluate(name: &str, x: f64, a: f64, b: f64, upper: bool) -> Result<f64> {
    if super::distributions::arity(name).is_some() {
        return super::distributions::evaluate(name, x, a, b, upper);
    }
    if x.is_nan() || a.is_nan() || b.is_nan() {
        return Ok(f64::NAN);
    }
    if name == "erfcinv" {
        return erfc_inv(x);
    }
    if name == "erfinv" {
        if x.abs() > 1. {
            return Ok(f64::NAN);
        }
        return Ok(inverse(x.abs(), false, f64::INFINITY, |v, u| {
            Ok(if u { libm::erfc(v) } else { libm::erf(v) })
        })?
        .copysign(x));
    }
    if matches!(name, "gammaincinv" | "betaincinv") {
        if a <= 0. || !a.is_finite() || name == "betaincinv" && (b <= 0. || !b.is_finite()) {
            return Err("Paramètres strictement positifs finis attendus".into());
        }
        return if name == "gammaincinv" {
            inverse(x, upper, f64::INFINITY, |t, u| gamma(t, a, u, false))
        } else {
            inverse(x, upper, 1., |t, u| beta(t, a, b, u))
        };
    }
    if name.ends_with("inv") && !(0.0..=1.0).contains(&x) {
        return Ok(f64::NAN);
    }
    if !a.is_finite() || !b.is_finite() {
        return Ok(f64::NAN);
    }
    if name.starts_with("norm") || name.starts_with("logn") {
        if b <= 0. {
            return Ok(f64::NAN);
        }
        let log = name.starts_with("logn");
        if name.ends_with("inv") {
            let z = a + b * normal(x)?;
            return Ok(if log { z.exp() } else { z });
        }
        if log && x <= 0. {
            return Ok(f64::from(upper));
        }
        let z = (if log { x.ln() } else { x } - a) / b;
        return Ok(if name.ends_with("pdf") {
            (-0.5 * z * z).exp() / TAU.sqrt() / b / if log { x } else { 1. }
        } else {
            0.5 * libm::erfc(if upper { z } else { -z } / SQRT_2)
        });
    }
    if a <= 0. {
        return Ok(f64::NAN);
    }
    let t = x.max(0.);
    match name {
        "exppdf" => Ok(if x < 0. { 0. } else { (-x / a).exp() / a }),
        "expcdf" => Ok(if upper {
            (-t / a).exp()
        } else {
            -(-t / a).exp_m1()
        }),
        "expinv" => Ok(-a * (-x).ln_1p()),
        "chi2pdf" => Ok(gamma_pdf(x, 0.5 * a, 2.)),
        "chi2cdf" => gamma(t / 2., a / 2., upper, false),
        "chi2inv" => Ok(2. * inverse(x, false, f64::INFINITY, |t, u| gamma(t, a / 2., u, false))?),
        "tpdf" => Ok((-super::special::betaln(0.5, a / 2.)?
            - 0.5 * a.ln()
            - (a + 1.) / 2. * (x * x / a).ln_1p())
        .exp()),
        "tcdf" => {
            if x * x < a {
                // In the centre a/(a+x²) can round to 1 before the CDF
                // reaches 1/2. Evaluate the complementary coordinate.
                let mass = beta(x * x / (a + x * x), 0.5, a / 2., false)?;
                return Ok(0.5 + 0.5 * mass.copysign(if upper { -x } else { x }));
            }
            let p = 0.5 * beta(a / (a + x * x), a / 2., 0.5, false)?;
            Ok(if (x >= 0.) == upper { p } else { 1. - p })
        }
        "tinv" => {
            if (0.25..=0.75).contains(&x) {
                let v = inverse((2. * x - 1.).abs(), false, 1., |t, u| {
                    beta(t, 0.5, a / 2., u)
                })?;
                return Ok((a * v / (1. - v)).sqrt().copysign(x - 0.5));
            }
            let y = inverse(2. * x.min(1. - x), false, 1., |t, u| {
                beta(t, a / 2., 0.5, u)
            })?;
            Ok((a * (1. - y) / y).sqrt().copysign(x - 0.5))
        }
        _ if b <= 0. => Ok(f64::NAN),
        "gampdf" => Ok(gamma_pdf(x, a, b)),
        "gamcdf" => gamma(t / b, a, upper, false),
        "gaminv" => Ok(b * inverse(x, false, f64::INFINITY, |t, u| gamma(t, a, u, false))?),
        "betapdf" => {
            if !(0.0..=1.0).contains(&x) {
                return Ok(0.);
            }
            let l = if a == 1. { 0. } else { (a - 1.) * x.ln() };
            let r = if b == 1. { 0. } else { (b - 1.) * (-x).ln_1p() };
            Ok((l + r - super::special::betaln(a, b)?).exp())
        }
        "betacdf" => beta(t.min(1.), a, b, upper),
        "betainv" => inverse(x, false, 1., |t, u| beta(t, a, b, u)),
        _ => Err("Loi inconnue".into()),
    }
}

// Analytic continuation for scale distributions. Support follows the
// real part of x, while the density and survival use complex arithmetic.
pub(super) fn complex_scale(
    name: &str,
    x: super::Z,
    scale: super::Z,
    k: f64,
    upper: bool,
    single: bool,
) -> Result<super::Z> {
    use super::Z;
    if !x.is_finite() || !scale.is_finite() || !k.is_finite() {
        return Err("Arguments complexes finis attendus".into());
    }
    if scale.re <= 0. || k <= 0. {
        return Ok(f64::NAN.into());
    }
    if x.re < 0. {
        return Ok(Z::from(if upper { 1. } else { 0. }));
    }
    let z = x / scale;
    let (power, rate) = if name == "raylcdf" {
        // Evaluate x²/(2*b²) before expm1. Squaring the quotient first
        // loses the imaginary remainder of the complex division.
        let num = x * x;
        let den = scale * scale;
        let safe = |v: Z| {
            let peak = v.re.abs().max(v.im.abs());
            if single {
                (f32::MIN_POSITIVE as f64..f32::MAX as f64 / 2.).contains(&peak)
            } else {
                (f64::MIN_POSITIVE..f64::MAX / 2.).contains(&peak)
            }
        };
        let power = if safe(num) && safe(den) {
            crate::matrix::scaled_divide(num, den, single) * 0.5
        } else {
            let ratio = crate::matrix::scaled_divide(x, scale, false);
            ratio * ratio * 0.5
        };
        (power, Z::default())
    } else if name.starts_with("rayl") {
        (z * z * 0.5, z / scale)
    } else if k == 1. {
        (z, Z::from(1.) / scale)
    } else if x == Z::default() {
        return Ok(if name.ends_with("cdf") {
            Z::from(if upper { 1. } else { 0. })
        } else if k < 1. {
            Z::from(f64::INFINITY)
        } else {
            Z::default()
        });
    } else {
        (z.powf(k), k * z.powf(k - 1.) / scale)
    };
    let tail = (-power).exp();
    Ok(if name.ends_with("pdf") {
        rate * tail
    } else if upper {
        tail
    } else {
        // 1 - exp(-power) without cancellation near the origin.
        let (s, c) = power.im.sin_cos();
        Z::new(
            -(-power.re).exp_m1() * c + 2. * (power.im / 2.).sin().powi(2),
            (-power.re).exp() * s,
        )
    })
}

// Densities extend analytically in the observation, except for the
// discrete support of the Poisson law. A non-real quantile is deliberately
// not forwarded to a real inverse solver.
pub(super) fn complex_observation(
    name: &str,
    x: super::Z,
    a: super::Z,
    upper: bool,
) -> Result<super::Z> {
    use super::Z;
    if x.im == 0. && a.im == 0. {
        return evaluate(name, x.re, a.re, 0., upper).map(Z::from);
    }
    let nan = Z::from(f64::NAN);
    if x.is_nan() || !a.is_finite() {
        return Ok(nan);
    }
    match name {
        "poisspdf" => {
            if !(0. ..=1e7).contains(&a.re) {
                return Ok(nan);
            }
            if x.im != 0. || x.re < 0. || x.re.fract() != 0. {
                return Ok(Z::default());
            }
            if x.re > 1e7 {
                return Err("Indice discret au-delà de dix millions".into());
            }
            Ok((a.ln() * x.re - a - libm::lgamma(x.re + 1.)).exp())
        }
        "poisscdf" => {
            if a.im != 0. || x.im.floor() != 0. {
                return Err("Poisson exige un paramètre et un seuil arrondi réels".into());
            }
            evaluate(name, x.re.floor(), a.re, 0., upper).map(Z::from)
        }
        "expinv" => {
            if a.re <= 0. || !(0. ..=1.).contains(&x.re) {
                return Ok(if a.im == 0. {
                    nan
                } else {
                    Z::new(f64::NAN, f64::NAN)
                });
            }
            // MATLAB uses strict real-part inequalities for the interior
            // and equality of the full complex value at the upper endpoint.
            if x.re == 0. || (x.re == 1. && x.im != 0.) {
                return Ok(Z::default());
            }
            if x.im == 0. {
                return Ok(-a * (-x.re).ln_1p());
            }
            let power = x.re * (x.re - 2.) + x.im * x.im;
            let magnitude = if power.abs() < 0.5 {
                0.5 * power.ln_1p()
            } else {
                (1. - x.re).hypot(x.im).ln()
            };
            Ok(-a * Z::new(magnitude, (-x.im).atan2(1. - x.re)))
        }
        "tinv" | "chi2inv" => {
            if x.re <= 0. || x.re >= 1. || a.re <= 0. {
                Ok(nan)
            } else {
                Err("Probabilité et degrés de liberté réels attendus".into())
            }
        }
        _ if a.im != 0. => Err("Degrés de liberté réels attendus".into()),
        _ if a.re <= 0. => Ok(nan),
        "tpdf" => {
            let v = a.re;
            let normalizer = -super::special::betaln(0.5, v / 2.)? - 0.5 * v.ln();
            Ok((normalizer - (v + 1.) / 2. * (1. + x * x / v).ln()).exp())
        }
        "chi2pdf" => {
            if x.re < 0. {
                return Ok(Z::default());
            }
            let k = a.re / 2.;
            let z = x / 2.;
            Ok(((k - 1.) * z.ln() - z - libm::lgamma(k) - std::f64::consts::LN_2).exp())
        }
        _ => Err("Densité complexe non prise en charge".into()),
    }
}
