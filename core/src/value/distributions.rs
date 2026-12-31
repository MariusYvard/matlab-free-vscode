//! Additional Statistics Toolbox distributions, parameterized as in MATLAB.
//! Evaluate survival probabilities directly rather than subtracting a CDF.
use super::{
    integrals::{beta, gamma, inverse},
    special::betaln,
    Result,
};

fn family(name: &str) -> Option<&str> {
    name.strip_suffix("pdf")
        .or_else(|| name.strip_suffix("cdf"))
        .or_else(|| name.strip_suffix("inv"))
}
pub(super) fn arity(name: &str) -> Option<usize> {
    match family(name)? {
        "poiss" | "geo" | "unid" | "rayl" => Some(2),
        "bino" | "nbin" | "wbl" | "ev" | "unif" | "f" => Some(3),
        _ => None,
    }
}
const MAX_COUNT: f64 = 1e7;
fn integer(x: f64) -> bool {
    x.fract() == 0. && (0.0..=MAX_COUNT).contains(&x)
}
fn probability(x: f64) -> bool {
    (0.0..=1.0).contains(&x)
}
fn exponent(y: f64, upper: bool) -> f64 {
    if upper {
        (-y).exp()
    } else {
        -(-y).exp_m1()
    }
}
// Integer quantiles use the leftmost support point satisfying F(k)>=p.
// Expand geometrically to avoid evaluating a large shape near the mode.
fn quantile(p: f64, limit: Option<f64>, cdf: impl Fn(f64, bool) -> Result<f64>) -> Result<f64> {
    if p == 0. {
        return Ok(0.);
    }
    if p == 1. {
        return Ok(limit.unwrap_or(f64::INFINITY));
    }
    let upper = p > 0.5;
    let goal = if upper { 1. - p } else { p };
    let reached = |k: f64| -> Result<bool> {
        let y = cdf(k, upper)?;
        Ok(if upper { y <= goal } else { y >= goal })
    };
    let bound = limit.unwrap_or(MAX_COUNT);
    let mut lo = 0.;
    let mut hi = 1.0_f64.min(bound);
    while !reached(hi)? {
        if hi >= bound {
            return Err("Quantile discret au-delà de dix millions".into());
        }
        lo = hi + 1.;
        hi = (hi * 2.).min(bound);
    }
    while lo < hi {
        let middle = ((lo + hi) * 0.5).floor();
        if reached(middle)? {
            hi = middle
        } else {
            lo = middle + 1.
        }
    }
    Ok(lo)
}
fn discrete(f: &str, name: &str, x: f64, a: f64, b: f64, upper: bool) -> Result<f64> {
    let valid = match f {
        "poiss" => (0.0..=MAX_COUNT).contains(&a),
        "unid" => integer(a) && a > 0.,
        "geo" => probability(a) && a > 0.,
        "bino" => integer(a) && probability(b),
        _ => a > 0. && a <= MAX_COUNT && probability(b) && b > 0.,
    };
    if !valid {
        return Ok(f64::NAN);
    }
    let point = match f {
        "poiss" if a == 0. => Some(0.),
        "bino" if b == 0. || a == 0. => Some(0.),
        "bino" if b == 1. => Some(a),
        "geo" if a == 1. => Some(0.),
        "nbin" if b == 1. => Some(0.),
        _ => None,
    };
    if let Some(v) = point {
        return Ok(if name.ends_with("inv") {
            v
        } else if name.ends_with("pdf") {
            f64::from(x == v)
        } else {
            f64::from((x >= v) != upper)
        });
    }
    let cdf = |k: f64, u: bool| -> Result<f64> {
        if k < 0. {
            return Ok(f64::from(u));
        }
        if k == f64::INFINITY || matches!(f, "bino" | "unid") && k >= a {
            return Ok(f64::from(!u));
        }
        match f {
            "geo" => Ok(exponent(-(k + 1.) * (-a).ln_1p(), u)),
            "unid" => Ok(if u { a - k } else { k } / a),
            "bino" => beta(b, k + 1., a - k, !u),
            // Above the discrete work limit, a far Poisson upper tail can
            // already be smaller than the least positive f64. The Chernoff
            // bound for k >= 2a is at most exp(-(ln 2 - 1/2) * k).
            "poiss" if k > MAX_COUNT && k >= 2. * a => Ok(f64::from(!u)),
            _ if k > MAX_COUNT => Err("Indice discret au-delà de dix millions".into()),
            "poiss" => gamma(a, k + 1., !u, false),
            _ => beta(b, a, k + 1., u),
        }
    };
    if name.ends_with("cdf") {
        return cdf(x.floor(), upper);
    }
    if name.ends_with("inv") {
        if f == "unid" {
            return Ok((x * a).ceil().max(1.));
        }
        if f == "geo" {
            return Ok(((-x).ln_1p() / (-a).ln_1p()).ceil().max(1.) - 1.);
        }
        return quantile(x, if f == "bino" { Some(a) } else { None }, cdf);
    }
    if x < 0. || x.fract() != 0. {
        return Ok(0.);
    }
    if f == "unid" {
        return Ok(if x >= 1. && x <= a { 1. / a } else { 0. });
    }
    if f == "bino" && x > a {
        return Ok(0.);
    }
    if f == "poiss" && x > MAX_COUNT && x >= 2. * a {
        return Ok(0.);
    }
    if x > MAX_COUNT && f != "geo" {
        return Err("Indice discret au-delà de dix millions".into());
    }
    Ok(match f {
        "poiss" => x * a.ln() - a - libm::lgamma(x + 1.),
        "geo" => a.ln() + x * (-a).ln_1p(),
        "bino" => {
            -(a + 1.).ln() - betaln(x + 1., a - x + 1.)? + x * b.ln() + (a - x) * (-b).ln_1p()
        }
        _ => -(a + x).ln() - betaln(a, x + 1.)? + a * b.ln() + x * (-b).ln_1p(),
    }
    .exp())
}
pub(super) fn evaluate(name: &str, x: f64, a: f64, b: f64, u: bool) -> Result<f64> {
    let f = family(name).ok_or("Loi inconnue")?;
    let inv = name.ends_with("inv");
    let pdf = name.ends_with("pdf");
    if x.is_nan() || !a.is_finite() || !b.is_finite() || inv && !probability(x) {
        return Ok(f64::NAN);
    }
    if matches!(f, "poiss" | "geo" | "unid" | "bino" | "nbin") {
        return discrete(f, name, x, a, b, u);
    }
    if f == "unif" {
        return Ok(if b <= a {
            f64::NAN
        } else if inv {
            a * (1. - x) + b * x
        } else if pdf {
            f64::from(x >= a && x <= b) / (b - a)
        } else {
            (if u { b - x } else { x - a } / (b - a)).clamp(0., 1.)
        });
    }
    if f == "ev" {
        if b <= 0. {
            return Ok(f64::NAN);
        }
        if inv {
            return Ok(a + b * (-(-x).ln_1p()).ln());
        }
        let z = (x - a) / b;
        return Ok(if !pdf {
            exponent(z.exp(), u)
        } else if z.is_infinite() {
            0.
        } else {
            (z - z.exp()).exp() / b
        });
    }
    if a <= 0. || f != "rayl" && b <= 0. {
        return Ok(f64::NAN);
    }
    if !inv && x < 0. {
        return Ok(f64::from(u));
    }
    if !inv && x.is_infinite() {
        return Ok(f64::from(!u && !pdf));
    }
    match f {
        "wbl" | "rayl" => {
            let (scale, shape) = if f == "wbl" {
                (a, b)
            } else {
                (a * std::f64::consts::SQRT_2, 2.)
            };
            if inv {
                return Ok(scale * (-(-x).ln_1p()).powf(1. / shape));
            }
            let z = x / scale;
            let y = z.powf(shape);
            Ok(if !pdf {
                exponent(y, u)
            } else if y.is_infinite() {
                0.
            } else if shape == 1. {
                (-y).exp() / scale
            } else {
                ((shape - 1.) * z.ln() - y).exp() * shape / scale
            })
        }
        "f" => {
            if inv {
                if x > 0.5 {
                    let z = inverse(1. - x, false, 1., |t, q| beta(t, b / 2., a / 2., q))?;
                    return Ok(b / a * (1. - z) / z);
                }
                let z = inverse(x, false, 1., |t, q| beta(t, a / 2., b / 2., q))?;
                return Ok(b / a * z / (1. - z));
            }
            let t = x * (a / b);
            if pdf {
                if x == 0. {
                    return Ok(if a < 2. {
                        f64::INFINITY
                    } else {
                        f64::from(a == 2.)
                    });
                }
                return Ok(((a / 2.) * t.ln()
                    - x.ln()
                    - ((a + b) / 2.) * t.ln_1p()
                    - betaln(a / 2., b / 2.)?)
                .exp());
            }
            if t <= 1. {
                beta(t / (1. + t), a / 2., b / 2., u)
            } else {
                beta(1. / (1. + t), b / 2., a / 2., !u)
            }
        }
        _ => Err("Loi inconnue".into()),
    }
}
