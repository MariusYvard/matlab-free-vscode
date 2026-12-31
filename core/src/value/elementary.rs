//! Dense elementary operations. Domain checks precede conversion to a real result.
//! Principal complex branches extend the real path on selected domains.
use super::{Data, Matrix, Result, Z};

pub(super) enum Op {
    Unary(fn(Z) -> Result<Z>),
    Real(fn(f64) -> f64),
    Binary(fn(f64, f64) -> Result<f64>),
    Operator(&'static str),
}

fn sine_pi(x: f64) -> f64 {
    let r = x % 2.;
    if r.abs() == 1. {
        return 0.;
    }
    if r.abs() > 0.5 {
        let residual = 1. - r.abs();
        (residual * std::f64::consts::PI).sin() * r.signum()
    } else {
        (r * std::f64::consts::PI).sin()
    }
}

fn remainder(x: f64, y: f64) -> f64 {
    let r = x % y;
    // Recover exact multiples such as 0.3/0.1, without rounding away an
    // integer remainder or a small nonzero dividend.
    if y.fract() != 0. && y.is_finite() {
        let q = x / y;
        if q.abs() >= 0.5
            && q.abs() < 1. / f64::EPSILON
            && (q - q.round()).abs() <= f64::EPSILON * q.abs()
        {
            return 0.;
        }
    }
    r
}

// Keep real inputs on libm for numerical stability. Explicit branch cuts
// agree with MATLAB's convention on the real axis.
fn reciprocal(z: Z) -> Z {
    if z.im == 0. {
        Z::from(1. / z.re)
    } else if z.re.abs() >= z.im.abs() {
        let r = z.im / z.re;
        let f = (1. / (1. + r * r)) / z.re;
        Z::new(f, -r * f)
    } else {
        let r = z.re / z.im;
        let f = (1. / (1. + r * r)) / z.im;
        Z::new(r * f, -f)
    }
}
fn hyperbolic_cos_inverse(z: Z) -> Z {
    if z.im != 0. {
        z.acosh()
    } else if z.re >= 1. {
        Z::from(z.re.acosh())
    } else if z.re < -1. {
        Z::new((-z.re).acosh(), std::f64::consts::PI)
    } else {
        Z::new(0., z.re.acos())
    }
}
fn hyperbolic_tan_inverse(z: Z) -> Z {
    if z.im != 0. {
        z.atanh()
    } else if z.re.abs() > 1. {
        Z::new(
            (1. / z.re).atanh(),
            std::f64::consts::FRAC_PI_2.copysign(z.re),
        )
    } else {
        Z::from(z.re.atanh())
    }
}
fn continuation(name: &str, z: Z) -> Option<Z> {
    use crate::matrix::angles::{inverse_cosine, inverse_sine};
    let d = std::f64::consts::PI / 180.;
    Some(match name {
        "sinh" => z.sinh(),
        "cosh" => z.cosh(),
        "tanh" => z.tanh(),
        "sech" => reciprocal(z.cosh()),
        "csch" => reciprocal(z.sinh()),
        "coth" => reciprocal(z.tanh()),
        "asinh" => z.asinh(),
        "acsch" => reciprocal(z).asinh(),
        "acosh" => hyperbolic_cos_inverse(z),
        "asech" => hyperbolic_cos_inverse(reciprocal(z)),
        "atanh" => hyperbolic_tan_inverse(z),
        "acoth" => hyperbolic_tan_inverse(reciprocal(z)),
        "sec" => reciprocal(z.cos()),
        "csc" => reciprocal(z.sin()),
        "cot" => reciprocal(z.tan()),
        "secd" => reciprocal((z * d).cos()),
        "cscd" => reciprocal((z * d).sin()),
        "cotd" => reciprocal((z * d).tan()),
        "asec" => inverse_cosine(reciprocal(z)),
        "acsc" => inverse_sine(reciprocal(z)),
        "acot" => reciprocal(z).atan(),
        "asecd" => inverse_cosine(reciprocal(z)) / d,
        "acscd" => inverse_sine(reciprocal(z)) / d,
        "acotd" => reciprocal(z).atan() / d,
        "expm1" => Z::new(
            z.re.exp_m1() * z.im.cos() - 2. * (z.im / 2.).sin().powi(2),
            z.re.exp() * z.im.sin(),
        ),
        _ => return None,
    })
}

pub(super) fn operation(name: &str) -> Option<Op> {
    use Op::*;
    Some(match name {
        "plus" => Operator("+"),
        "minus" => Operator("-"),
        "times" => Operator(".*"),
        "mtimes" => Operator("*"),
        "power" => Operator(".^"),
        "mpower" => Operator("^"),
        "rdivide" => Operator("./"),
        "ldivide" => Operator(".\\"),
        "eq" => Operator("=="),
        "ne" => Operator("~="),
        "le" => Operator("<="),
        "ge" => Operator(">="),
        "gt" => Operator(">"),
        "lt" => Operator("<"),
        "uminus" => Unary(|v| Ok(-v)),
        "uplus" => Unary(Ok),
        "sign" => Unary(|v| {
            Ok(if v.im == 0. {
                Z::from(if v.re == 0. { 0. } else { v.re.signum() })
            } else {
                v / v.norm()
            })
        }),
        "fix" => Unary(|v| Ok(Z::new(v.re.trunc(), v.im.trunc()))),
        "factorial" => Unary(|v| {
            if v.im != 0. || v.re < 0. || v.re.fract() != 0. {
                return Err("Entier non négatif attendu".into());
            }
            Ok(Z::from(if v.re > 170. {
                f64::INFINITY
            } else {
                (2..=v.re as usize).fold(1., |p, n| p * n as f64)
            }))
        }),
        "log2" => Unary(|v| {
            Ok(if v.im == 0. && (v.re >= 0. || v.re.is_nan()) {
                Z::from(v.re.log2())
            } else if v.im == 0. {
                Z::new(
                    (-v.re).log2(),
                    std::f64::consts::PI / std::f64::consts::LN_2,
                )
            } else {
                v.ln() / std::f64::consts::LN_2
            })
        }),
        "expm1" => Real(f64::exp_m1),
        "log1p" => Unary(|v| {
            Ok(if v.im == 0. && (v.re >= -1. || v.re.is_nan()) {
                Z::from(v.re.ln_1p())
            } else if v.im == 0. {
                Z::new((-1. - v.re).ln(), std::f64::consts::PI)
            } else {
                (v + 1.).ln()
            })
        }),
        "reallog" | "realsqrt" => Unary(if name == "reallog" {
            |v| {
                if v.im != 0. || v.re < 0. {
                    Err("Réel positif ou nul attendu".into())
                } else {
                    Ok(v.re.ln().into())
                }
            }
        } else {
            |v| {
                if v.im != 0. || v.re < 0. {
                    Err("Réel positif ou nul attendu".into())
                } else {
                    Ok(v.re.sqrt().into())
                }
            }
        }),
        "sinpi" => Real(sine_pi),
        "cospi" => Real(|x| sine_pi(0.5 - x.abs() % 2.)),
        "sinh" => Real(f64::sinh),
        "cosh" => Real(f64::cosh),
        "tanh" => Real(f64::tanh),
        "sech" => Real(|x| 1. / x.cosh()),
        "csch" => Real(|x| 1. / x.sinh()),
        "coth" => Real(|x| 1. / x.tanh()),
        "asinh" => Real(f64::asinh),
        "acsch" => Real(|x| (1. / x).asinh()),
        "acosh" => Real(f64::acosh),
        "asech" => Real(|x| (1. / x).acosh()),
        "atanh" => Real(f64::atanh),
        "acoth" => Real(|x| (1. / x).atanh()),
        "sec" => Real(|x| 1. / crate::matrix::real_cos(x)),
        "csc" => Real(|x| 1. / crate::matrix::real_sin(x)),
        "cot" => Real(|x| 1. / x.tan()),
        "secd" => Real(|x| 1. / sine_pi(0.5 - x.abs() % 360. / 180.)),
        "cscd" => Real(|x| 1. / sine_pi(x % 360. / 180.)),
        "cotd" => Real(|x| sine_pi(0.5 - x.abs() % 360. / 180.) / sine_pi(x % 360. / 180.)),
        "asec" => Real(|x| (1. / x).acos()),
        "acsc" => Real(|x| (1. / x).asin()),
        "acot" => Real(|x| (1. / x).atan()),
        "asecd" => Real(|x| (1. / x).acos().to_degrees()),
        "acscd" => Real(|x| (1. / x).asin().to_degrees()),
        "acotd" => Real(|x| (1. / x).atan().to_degrees()),
        "mod" => Binary(|x, y| {
            if y == 0. {
                return Ok(x);
            }
            let r = remainder(x, y);
            Ok(if r != 0. && r.is_sign_negative() != y.is_sign_negative() {
                r + y
            } else {
                r
            })
        }),
        "rem" => Binary(|x, y| Ok(remainder(x, y))),
        "nthroot" => Binary(|x, y| {
            if y == 0. || (x < 0. && y.abs() % 2. != 1.) {
                return Err("Ordre non nul, entier impair si la base est négative".into());
            }
            let root = x.abs().powf(1. / y);
            Ok(if x < 0. { -root } else { root })
        }),
        "realpow" => Binary(|x, y| {
            if x < 0. && y.fract() != 0. {
                Err("Résultat réel attendu".into())
            } else {
                Ok(x.powf(y))
            }
        }),
        "pow2" => Real(f64::exp2),
        _ => return None,
    })
}

fn dense(v: Data) -> Result<Matrix> {
    match v {
        Data::Num(m) | Data::Tensor(_, m) if !m.logical => Ok(m),
        _ => Err("Tableau dense de doubles attendu".into()),
    }
}

impl Op {
    pub(super) fn apply(self, name: &str, mut args: Vec<Data>) -> Result<Data> {
        let arity = if matches!(self, Self::Operator(_) | Self::Binary(_)) {
            2
        } else {
            1
        };
        if name == "pow2" && arity == 1 && args.len() == 2 {
            return Self::Binary(|f, e| {
                Ok(if f == 0. {
                    f
                } else {
                    if e.is_nan() {
                        f64::NAN
                    } else {
                        libm::ldexp(f, e.trunc() as i32)
                    }
                })
            })
            .apply("pow2", args);
        }
        if args.len() != arity {
            return Err(format!("{name} attend {arity} argument(s)"));
        }
        if !matches!(self, Self::Operator(_)) && args.iter().any(|v| matches!(v, Data::Empty)) {
            if args.iter().all(|v| {
                matches!(v, Data::Empty)
                    || matches!(v,Data::Num(m) if !m.logical && m.data.len()==1)
            }) {
                return Ok(Data::Empty);
            }
            return Err("Même forme ou expansion scalaire attendue".into());
        }
        if matches!(name, "mod" | "rem") {
            for arg in &mut args {
                if let Data::Num(m) | Data::Tensor(_, m) = arg {
                    m.logical = false;
                }
            }
        }
        let first = args.remove(0);
        if let Self::Operator(op) = self {
            return first.binary(op, args.remove(0));
        }
        let mut shape = first.dims();
        let mut a = match first {
            Data::Num(m) | Data::Tensor(_, m)
                if matches!(name, "fix" | "sign" | "uminus" | "uplus") =>
            {
                m.typed(false)
            }
            x => dense(x)?,
        };
        match self {
            Self::Real(f) => {
                for z in a.data.iter_mut() {
                    if name == "gammaln" && z.re < 0. {
                        return Err("gammaln attend des réels positifs ou nuls".into());
                    }
                    let v = f(z.re);
                    if z.im != 0.
                        || (v.is_nan()
                            && !z.re.is_nan()
                            && (z.re.is_finite() || matches!(name, "acosh" | "asech" | "atanh")))
                    {
                        if let Some(result) = continuation(name, *z) {
                            *z = result;
                            continue;
                        }
                        if z.im != 0. || z.re.is_finite() {
                            return Err(format!("Hors domaine réel de {name}"));
                        }
                    }
                    *z = v.into();
                }
            }
            Self::Unary(f) => {
                for z in a.data.iter_mut() {
                    *z = f(*z)?
                }
            }
            Self::Binary(f) => {
                let second = args.remove(0);
                let shape_b = second.dims();
                let b = dense(second)?;
                if a.complex() || b.complex() {
                    return Err(format!("{name} attend des valeurs réelles"));
                }
                if b.data.len() == 1 {
                    for x in a.data.iter_mut() {
                        *x = f(x.re, b.data[0].re)?.into()
                    }
                } else if a.data.len() == 1 {
                    let x = a.data[0].re;
                    shape = shape_b;
                    a = b;
                    for y in a.data.iter_mut() {
                        *y = f(x, y.re)?.into()
                    }
                } else if shape == shape_b {
                    for (x, y) in a.data.iter_mut().zip(b.data.iter()) {
                        *x = f(x.re, y.re)?.into()
                    }
                } else {
                    return Err("Même forme ou expansion scalaire attendue".into());
                }
            }
            Self::Operator(_) => unreachable!(),
        }
        Data::shaped(shape, a)
    }
}
