//! Regularized integrals. Evaluate the smaller tail directly and keep the
//! gamma scale separate so a rounded zero is never multiplied by infinity.
use super::{Data, Matrix, Result, Z};
use std::f64::consts::PI;

fn nz(x: f64) -> f64 {
    if x.abs() < 1e-290 {
        1e-290_f64.copysign(x)
    } else {
        x
    }
}
const EPS: f64 = 4.0 * f64::EPSILON;
fn beta(x: f64, a: f64, b: f64, upper: bool) -> Result<f64> {
    if x.is_nan() || a.is_nan() || b.is_nan() {
        return Ok(f64::NAN);
    }
    if !(0.0..=1.0).contains(&x) || a <= 0.0 || b <= 0.0 || !(a + b).is_finite() {
        return Err("betainc attend 0 ≤ x ≤ 1 et deux paramètres positifs finis".into());
    }
    if x == 0.0 || x == 1.0 {
        return Ok(if upper { 1.0 - x } else { x });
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
fn gamma(x: f64, a: f64, upper: bool, scaled: bool) -> Result<f64> {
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
fn psi(mut x: f64, k: i32) -> Result<f64> {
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
    if n < 0.0 {
        return Err("Ordre fractionnaire négatif non pris en charge".into());
    }
    if z.norm_sqr() == 0.0 {
        return Ok(f64::from(n == 0.0).into());
    }
    if z.im == 0.0 && z.re < 0.0 {
        let y = cyl(n, -z, modified, scaled)? * sign;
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
pub(super) fn evaluate(name: &str, mut args: Vec<Data>) -> Result<Data> {
    let arity = if name == "betainc" {
        3
    } else if name == "psi" {
        1
    } else {
        2
    };
    let mut k = 0;
    let (mut upper, mut scaled) = (false, false);
    if args.len() == arity + 1 {
        if name == "psi" {
            let order = args.remove(0).number()?;
            if order.fract() != 0.0 || !(0.0..=16.0).contains(&order) {
                return Err("Ordre de psi entier de 0 à 16 attendu".into());
            }
            k = order as i32;
        } else if matches!(name, "besseli" | "besselj") {
            scaled = match args.pop().unwrap().number()? {
                0.0 => false,
                1.0 => true,
                _ => return Err("Échelle de Bessel 0 ou 1 attendue".into()),
            };
        } else {
            (upper, scaled) = match args.pop().unwrap().text()?.to_ascii_lowercase().as_str() {
                "lower" => (false, false),
                "upper" => (true, false),
                "scaledlower" if name == "gammainc" => (false, true),
                "scaledupper" if name == "gammainc" => (true, true),
                _ => return Err("Queue ou échelle inconnue".into()),
            }
        }
    }
    if args.len() != arity {
        return Err(format!(
            "{name} attend {arity} arguments et une option éventuelle"
        ));
    }
    let mut dims = vec![1, 1];
    let mut shape = (1, 1);
    let mut inputs = Vec::new();
    for (i, arg) in args.into_iter().enumerate() {
        let dim = arg.dims();
        if dim != [1, 1] {
            if dims != [1, 1] && dims != dim {
                return Err("Même forme ou expansion scalaire attendue".into());
            }
            dims = dim;
        }
        let m = match arg {
            Data::Empty => {
                shape = (0, 0);
                continue;
            }
            Data::Num(m) | Data::Tensor(_, m) if !m.logical => m,
            _ => return Err("Tableau dense attendu".into()),
        };
        if m.complex() && !(i == 1 && matches!(name, "besseli" | "besselj")) {
            return Err("Argument réel attendu".into());
        }
        if m.data.len() != 1 {
            shape = (m.rows, m.cols)
        }
        inputs.push(m);
    }
    if shape == (0, 0) {
        return Ok(Data::Empty);
    }
    let mut out = Matrix::new(shape.0, shape.1, |_, _| 0.0)?;
    for (i, y) in out.data.iter_mut().enumerate() {
        let get = |j: usize| {
            let v = &inputs[j].data;
            v[if v.len() == 1 { 0 } else { i }]
        };
        let x = get(0).re;
        *y = match name {
            "betainc" => beta(x, get(1).re, get(2).re, upper)?.into(),
            "gammainc" => gamma(x, get(1).re, upper, scaled)?.into(),
            "psi" => psi(x, k)?.into(),
            _ => cyl(x, get(1), name == "besseli", scaled)?,
        }
    }
    Data::shaped(dims, out)
}
