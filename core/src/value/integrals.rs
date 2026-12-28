//! Regularized integrals. Evaluate the smaller tail directly and keep the
//! gamma scale separate so a rounded zero is never multiplied by infinity.
use super::{Result, Z};
use std::f64::consts::PI;

fn nz(x: f64) -> f64 {
    if x.abs() < 1e-290 {
        1e-290_f64.copysign(x)
    } else {
        x
    }
}
const EPS: f64 = 4.0 * f64::EPSILON;
pub(super) fn beta(x: f64, a: f64, b: f64, upper: bool) -> Result<f64> {
    if x.is_nan() || a.is_nan() || b.is_nan() {
        return Ok(f64::NAN);
    }
    if !(0.0..=1.0).contains(&x) || a < 0.0 || b < 0.0 || a + b == 0.0 || !(a + b).is_finite() {
        return Err("betainc attend 0 ≤ x ≤ 1 et deux paramètres positifs finis".into());
    }
    if x == 0.0 || x == 1.0 {
        return Ok(if upper { 1.0 - x } else { x });
    }
    if a == 0.0 || b == 0.0 {
        return Ok(f64::from((a == 0.0) != upper));
    }
    let flip = x > (a + 1.0) / (a + b + 2.0);
    let log_pref = a * x.ln() + b * (-x).ln_1p() - super::special::betaln(a, b)?;
    let (a, b, x) = if flip { (b, a, 1.0 - x) } else { (a, b, x) };
    let mut c = 1.0;
    let mut d = 1.0 / nz(1.0 - x * (a + b) / (a + 1.0));
    let mut h = d;
    for m in 1..=4096 {
        let t = m as f64;
        let u = a + 2.0 * t;
        let mut delta = 1.0;
        for q in [
            x * t * (b - t) / ((u - 1.0) * u),
            -x * (a + t) * (a + b + t) / (u * (u + 1.0)),
        ] {
            d = 1.0 / nz(1.0 + q * d);
            c = nz(1.0 + q / c);
            delta *= d * c;
        }
        h *= delta;
        if (delta - 1.0).abs() < EPS && h > 0.0 {
            let log_tail = (log_pref + h.ln() - a.ln()).min(0.0);
            return Ok(if upper == flip {
                log_tail.exp()
            } else {
                -log_tail.exp_m1()
            });
        }
    }
    Err("betainc ne converge pas".into())
}
pub(super) fn gamma(x: f64, a: f64, upper: bool, scaled: bool) -> Result<f64> {
    if x.is_nan() || a.is_nan() {
        return Ok(f64::NAN);
    }
    if x < 0.0 || a < 0.0 || !a.is_finite() {
        return Err("gammainc attend x ≥ 0 et a ≥ 0 fini".into());
    }
    if a == 0.0 || x.is_infinite() {
        return Ok(if upper {
            0.0
        } else if scaled {
            x.exp()
        } else {
            1.0
        });
    }
    if x == 0.0 {
        return Ok(match (scaled, upper) {
            (true, true) => f64::INFINITY,
            (true, false) | (_, true) => 1.0,
            _ => 0.0,
        });
    }
    let large = x >= a + 1.0;
    let log_pref = a * x.ln() - x - libm::lgamma(a + 1.0);
    let finish = |s: f64| {
        if scaled && upper == large {
            return s;
        }
        let log_tail = (log_pref + s.ln()).min(0.0);
        if large == upper {
            log_tail.exp()
        } else if scaled {
            (-log_pref).exp() - s
        } else {
            -log_tail.exp_m1()
        }
    };
    if !large {
        let (mut term, mut sum) = (1.0, 1.0);
        for i in 1..=16384 {
            term *= x / (a + i as f64);
            sum += term;
            if term <= EPS * sum {
                return Ok(finish(sum));
            }
        }
    } else {
        let mut b = x - a + 1.0;
        let mut d = 1.0 / b;
        let mut c = 1e290;
        let mut h = a * d;
        for i in 1..=4096 {
            let k = i as f64;
            let f = k * (a - k);
            b += 2.0;
            d = 1.0 / nz(b + f * d);
            c = nz(b + f / c);
            h *= d * c;
            if (d * c - 1.0).abs() < EPS {
                return Ok(finish(h));
            }
        }
    }
    Err("gammainc ne converge pas".into())
}
// Recurrence to a positive asymptotic region, then differentiate the
// Bernoulli expansion term by term. k=0 uses the log term directly.
pub(super) fn psi(mut x: f64, k: i32) -> Result<f64> {
    if x < 0.0 {
        return Err("psi attend un argument réel positif ou nul".into());
    }
    if x.is_nan() {
        return Ok(x);
    }
    let sign = if k % 2 == 0 { -1.0 } else { 1.0 };
    let fact = (1..=k).fold(1.0, |v, n| v * n as f64);
    if x == 0.0 {
        return Ok(sign * f64::INFINITY);
    }
    let mut acc = 0.0;
    while x < 20.0 {
        acc += sign * fact / x.powi(k + 1);
        x += 1.0
    }
    let mut f = fact / x.powi(k);
    acc += if k == 0 { x.ln() } else { sign * f / k as f64 };
    acc += sign * f / (2.0 * x);
    for (i, b) in [
        1.0 / 6.0,
        -1.0 / 30.0,
        1.0 / 42.0,
        -1.0 / 30.0,
        5.0 / 66.0,
        -691.0 / 2730.0,
        7.0 / 6.0,
        -3617.0 / 510.0,
    ]
    .iter()
    .enumerate()
    {
        let n = (2 * i + 2) as f64;
        if i > 0 {
            f *= (k as f64 + n - 2.0) / (n - 1.0)
        }
        f *= (k as f64 + n - 1.0) / n / (x * x);
        acc += sign * b * f;
    }
    Ok(acc)
}
// For x<0 integrate the positive series of exp(-x*t) on [0,1].
// The principal phase belongs to x^a only. Integer orders stay exactly real.
pub(super) fn negative_gamma(x: f64, a: f64, upper: bool, scaled: bool) -> Result<Z> {
    if a.is_nan() {
        return Ok(f64::NAN.into());
    }
    if !(0.0..=1e6).contains(&a) || x < -256.0 {
        return Err("gammainc négatif hors du domaine de la série".into());
    }
    if a == 0.0 {
        return Ok(if upper {
            0.0
        } else if scaled {
            x.exp()
        } else {
            1.0
        }
        .into());
    }
    let mut term = 1.;
    let mut sum = 1.;
    for i in 1..=1024 {
        let k = i as f64;
        term *= -x / k;
        let delta = term * a / (a + k);
        sum += delta;
        if delta < EPS * sum && k > -x {
            let phase = if a.fract() == 0. {
                Z::from(if a % 2. == 0. { 1. } else { -1. })
            } else {
                Z::from_polar(1., PI * (a % 2.))
            };
            let log = a * (-x).ln() - libm::lgamma(a + 1.);
            return Ok(if scaled {
                let p = x.exp() * sum;
                if upper {
                    phase.conj() * (x - log).exp() - p
                } else {
                    p.into()
                }
            } else {
                let p = phase * (log + sum.ln()).exp();
                if upper {
                    1. - p
                } else {
                    p
                }
            });
        }
    }
    Err("Série gammainc non convergente".into())
}

// Search the ordered bit patterns of nonnegative doubles. At most 63
// evaluations even for subnormals. Keep the smaller tail for conditioning.
pub(super) fn inverse(
    p: f64,
    upper: bool,
    end: f64,
    f: impl Fn(f64, bool) -> Result<f64>,
) -> Result<f64> {
    if p.is_nan() {
        return Ok(p);
    }
    if !(0.0..=1.0).contains(&p) {
        return Err("Probabilité entre 0 et 1 attendue".into());
    }
    if p == 0. || p == 1. {
        return Ok(if upper == (p == 0.) { end } else { 0. });
    }
    let (p, upper) = if p > 0.5 {
        (1. - p, !upper)
    } else {
        (p, upper)
    };
    let (mut lo, mut hi) = (0, end.to_bits());
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        let y = f(f64::from_bits(mid), upper)?;
        if y.is_nan() {
            return Err("Quantile non défini".into());
        }
        if (y < p) != upper {
            lo = mid
        } else {
            hi = mid
        }
    }
    Ok(f64::from_bits(hi))
}
