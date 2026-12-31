//! Real special functions. Prefer scaled formulas when separate factors overflow.
use super::elementary::Op;
use super::{Data, Matrix, Result};

fn erfcx(x: f64) -> f64 {
    if x < -26.7 {
        return f64::INFINITY;
    }
    if x < 20.0 {
        return (x * x).exp() * libm::erfc(x);
    }
    // erfcx(x) ~ 1/(sqrt(pi)*x) * (1 - 1/(2x²) + 3/(4x⁴) - ...)
    let r = 0.5 / x / x;
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..=12 {
        term *= -(2 * k - 1) as f64 * r;
        sum += term;
        if term.abs() <= f64::EPSILON {
            break;
        }
    }
    (sum / std::f64::consts::PI.sqrt()) / x
}
fn stirling(x: f64) -> f64 {
    let t = 1.0 / (x * x);
    (1.0 / 12.0
        + t * (-1.0 / 360.0
            + t * (1.0 / 1260.0 + t * (-1.0 / 1680.0 + t * (1.0 / 1188.0 - t * 691.0 / 360360.0)))))
        / x
}
pub(super) fn betaln(x: f64, y: f64) -> Result<f64> {
    if x.is_nan() || y.is_nan() {
        return Ok(f64::NAN);
    }
    if x <= 0.0 || y <= 0.0 {
        return Err("beta attend deux paramètres positifs".into());
    }
    if x.is_infinite() || y.is_infinite() {
        return Ok(f64::NEG_INFINITY);
    }
    let (a, b) = (x.min(y), x.max(y));
    if b < 10.0 {
        return Ok(libm::lgamma(a) + libm::lgamma(b) - libm::lgamma(a + b));
    }
    let l = (a / b).ln_1p();
    let correction = stirling(b) - stirling(a + b);
    if a < 10.0 {
        return Ok(libm::lgamma(a) - a * b.ln() - (b - 0.5) * l - a * l + a + correction);
    }
    Ok(
        0.5 * (std::f64::consts::TAU / a).ln() + a * ((a / b).ln() - l) - (b - 0.5) * l
            + stirling(a)
            + correction,
    )
}
pub(super) fn operation(name: &str) -> Option<Op> {
    use Op::*;
    Some(match name {
        "gamma" => Real(|x| {
            if x == f64::NEG_INFINITY || (x <= 0. && x.fract() == 0.) {
                f64::INFINITY
            } else {
                libm::tgamma(x)
            }
        }),
        "gammaln" => Real(|x| if x < 0.0 { f64::NAN } else { libm::lgamma(x) }),
        "erf" => Real(libm::erf),
        "erfc" => Real(libm::erfc),
        "erfcx" => Real(erfcx),
        "beta" => Binary(|x, y| Ok(betaln(x, y)?.exp())),
        "betaln" => Binary(betaln),
        _ => return None,
    })
}

pub(super) fn pascal(mut args: Vec<Data>) -> Result<Data> {
    let order = args[0].clone().number()?;
    let single = if args.last().unwrap().text().is_ok() {
        match args.pop().unwrap().text()? {
            "single" => true,
            "double" => false,
            _ => return Err("Type single ou double attendu".into()),
        }
    } else {
        false
    };
    let form = match args.len() {
        1 => 0.,
        2 => args[1].clone().number()?,
        _ => return Err("Arguments pascal invalides".into()),
    };
    if args.len() == 2 && !matches!(form, 1.0 | 2.0) {
        return Err("Variante 1 ou 2 attendue".into());
    }
    let triangular = form != 0.;
    if single && order == 0. {
        return Err("Tableau single vide non pris en charge".into());
    }
    if order == 0.0 {
        // MATLAB R2025b stores pascal(0,2) as a 1-by-0 row.
        return Ok(if form == 2. {
            Data::EmptyRow
        } else {
            Data::Empty
        });
    }
    let n = crate::matrix::count(order)?;
    let mut m = Matrix::new(n, n, |_, _| 0.0)?;
    for j in 0..n {
        for i in 0..n {
            let value = if j == 0 {
                1.0
            } else if triangular {
                if i < j {
                    0.0
                } else {
                    m.get(i - 1, j).re - m.get(i - 1, j - 1).re
                }
            } else if i == 0 {
                1.0
            } else {
                m.get(i - 1, j).re + m.get(i, j - 1).re
            };
            m.data[j * n + i] = if single { value as f32 as f64 } else { value }.into();
        }
    }
    if form == 2. {
        // The signed polynomial basis reverses columns after transposition.
        // Degree n-1 determines the sign needed for P^3 = I.
        let sign = if n.is_multiple_of(2) { -1.0 } else { 1.0 };
        m = Matrix::new(n, n, |i, j| sign * m.get(n - 1 - j, i).re)?;
    }
    m.single = single;
    Ok(Data::Num(m))
}
