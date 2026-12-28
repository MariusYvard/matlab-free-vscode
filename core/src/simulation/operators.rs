use super::{scalar, Result, Value};

// The interval probe chooses the correct side at a discontinuity, including RK4 endpoints.
pub(super) struct Signal {
    pub points: Vec<(f64, f64)>,
    linear: bool,
    after: String,
}
impl Signal {
    pub fn parse(raw: &str, linear: bool) -> Result<Self> {
        if raw.len() > 16384 {
            return Err("Série trop longue".into());
        }
        let mut points = Vec::new();
        for pair in raw.split_whitespace() {
            let (time, value) = pair
                .split_once(':')
                .ok_or("Paires temps:valeur attendues")?;
            let time = super::number(time)?;
            if points.len() >= 1024
                || time < 0.
                || points.last().is_some_and(|&(prev, _)| time < prev)
            {
                return Err(
                    "1024 points maximum, temps positifs ou nuls en ordre croissant".into(),
                );
            }
            points.push((time, super::number(value)?));
        }
        if points.first().is_none_or(|p| p.0 != 0.) {
            return Err("Commencez le signal au temps zéro".into());
        }
        Ok(Self {
            points,
            linear,
            after: "Holding final value".into(),
        })
    }
    pub fn workspace(raw: &str, linear: bool, after: &str) -> Result<Self> {
        let mut s = Self::parse(raw, linear)?;
        if !matches!(
            after,
            "Holding final value" | "Setting to zero" | "Extrapolation"
        ) {
            return Err("Traitement après la fin du signal non pris en charge".into());
        }
        if after == "Extrapolation"
            && (!linear
                || s.points.len() < 2
                || s.points[s.points.len() - 2].0 == s.points.last().unwrap().0)
        {
            return Err("Extrapolation impossible, fournissez deux instants finaux distincts et activez l’interpolation".into());
        }
        s.after = after.to_owned();
        Ok(s)
    }
    pub fn at(&self, t: f64, probe: f64) -> f64 {
        let i = self.points.partition_point(|p| p.0 <= probe);
        let (a, y) = self.points[i.saturating_sub(1)];
        if i == self.points.len() && probe > a {
            if self.after == "Setting to zero" {
                return 0.;
            }
            if self.after == "Extrapolation" {
                let (b, z) = self.points[i - 2];
                return y + (y - z) * (t - a) / (a - b);
            }
        }
        if self.linear && i < self.points.len() {
            let (b, z) = self.points[i];
            y + (z - y) * ((t - a) / (b - a)).clamp(0., 1.)
        } else {
            y
        }
    }
}
pub(super) enum Cmp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
impl Cmp {
    pub(super) fn parse(op: &str) -> Result<Self> {
        Ok(match op.trim() {
            "==" => Self::Eq,
            "~=" => Self::Ne,
            "<" => Self::Lt,
            "<=" => Self::Le,
            ">" => Self::Gt,
            ">=" => Self::Ge,
            _ => return Err(format!("Comparaison inconnue · {op}")),
        })
    }
    pub(super) fn test(&self, a: f64, b: f64) -> bool {
        match self {
            Self::Eq => a == b,
            Self::Ne => a != b,
            Self::Lt => a < b,
            Self::Le => a <= b,
            Self::Gt => a > b,
            Self::Ge => a >= b,
        }
    }
}
// Rust's % follows the dividend. For mod the nonzero remainder follows the divisor.
fn modulo(a: f64, b: f64) -> f64 {
    if b == 0. {
        return a;
    }
    let r = a % b;
    if r == 0. {
        0.
    } else if r.is_sign_negative() == b.is_sign_negative() {
        r
    } else {
        r + b
    }
}

pub(super) enum Formula {
    Expr(crate::kernel::Expr),
    Math(fn(f64, f64) -> f64, usize),
    Compare(Cmp, Option<f64>),
    Switch(Cmp, f64),
    DynamicLimits(bool),
    Interval(Option<(f64, f64)>, bool, bool),
    Wrap(f64),
    Friction(f64, f64),
    Polynomial(Vec<f64>),
    Abs,
    Sign,
    Quantizer(f64),
    Lookup(Box<super::lookup::Lookup>),
    Bias(f64),
    Product(Vec<bool>),
    MinMax(bool),
    Logic(String),
}
impl Formula {
    pub fn parse(kind: &str, p: &Value, bindings: &Value) -> Result<(Self, usize)> {
        let prop = |k: &str| p[k].as_str();
        let num = |k: &str| scalar(prop(k).unwrap_or("0"), bindings);
        let pins = || {
            prop("Inputs")
                .unwrap_or("2")
                .parse::<usize>()
                .ok()
                .filter(|n| (2..=32).contains(n))
                .ok_or("2 à 32 entrées attendues")
        };
        Ok(match kind {
            "Lookup_n-D" => {
                let (table, dims) = super::lookup::Lookup::parse(p, bindings)?;
                (Self::Lookup(Box::new(table)), dims)
            }
            "Quantizer" => {
                let q = scalar(prop("QuantizationInterval").unwrap_or("0.5"), bindings)?;
                if !q.is_finite() || q <= 0. {
                    return Err("Pas de quantification strictement positif requis".into());
                }
                (Self::Quantizer(q), 1)
            }
            "Math" | "Sqrt" | "Trigonometry" | "Rounding" => {
                if matches!(kind, "Math" | "Sqrt")
                    && (prop("AlgorithmType").unwrap_or("Exact") != "Exact"
                        || !matches!(prop("OutputSignalType"), None | Some("auto" | "real")))
                {
                    return Err("Fonction mathématique réelle en mode Exact requise".into());
                }
                if kind == "Trigonometry"
                    && (prop("ApproximationMethod").unwrap_or("None") != "None"
                        || prop("AngleUnit").unwrap_or("radian") != "radian"
                        || !matches!(prop("OutputSignalType"), None | Some("auto" | "real")))
                {
                    return Err("Trigonométrie réelle en radians sans approximation requise".into());
                }
                let default = match kind {
                    "Math" => "exp",
                    "Sqrt" => "sqrt",
                    "Rounding" => "floor",
                    _ => "sin",
                };
                let (fun, n): (fn(f64, f64) -> f64, usize) =
                    match (kind, prop("Operator").unwrap_or(default)) {
                        ("Rounding", "floor") => (|x, _| x.floor(), 1),
                        ("Rounding", "ceil") => (|x, _| x.ceil(), 1),
                        ("Rounding", "fix") => (|x, _| x.trunc(), 1),
                        ("Rounding", "round") => (|x, _| x.round(), 1),
                        ("Math", "square") => (|x, _| x * x, 1),
                        ("Math", "reciprocal") => (|x, _| x.recip(), 1),
                        ("Math", "exp") => (|x, _| x.exp(), 1),
                        ("Math", "2^u") => (|x, _| x.exp2(), 1),
                        ("Math", "10^u") => (|x, _| 10f64.powf(x), 1),
                        ("Math", "conj" | "transpose" | "hermitian") => (|x, _| x, 1),
                        ("Math", "rem") => (|x, y| x % y, 2),
                        ("Math", "mod") => (modulo, 2),
                        ("Math", "log") => (|x, _| x.ln(), 1),
                        ("Math", "log10") => (|x, _| x.log10(), 1),
                        ("Math", "pow") => match prop("SignedPower") {
                            Some("on") => (|x, y| x.abs().powf(y).copysign(x), 2),
                            None | Some("off") => (f64::powf, 2),
                            _ => return Err("SignedPower attend on ou off".into()),
                        },
                        ("Math", "hypot") => (f64::hypot, 2),
                        ("Math", "magnitude^2") => (|x, _| x * x, 1),
                        ("Sqrt", "sqrt") => (|x, _| x.sqrt(), 1),
                        ("Sqrt", "signedSqrt") => (|x, _| x.abs().sqrt().copysign(x), 1),
                        ("Sqrt", "rSqrt") => (|x, _| x.sqrt().recip(), 1),
                        ("Trigonometry", "cos") => (|x, _| x.cos(), 1),
                        ("Trigonometry", "sin") => (|x, _| x.sin(), 1),
                        ("Trigonometry", "tan") => (|x, _| x.tan(), 1),
                        ("Trigonometry", "acos") => (|x, _| x.acos(), 1),
                        ("Trigonometry", "asin") => (|x, _| x.asin(), 1),
                        ("Trigonometry", "atan") => (|x, _| x.atan(), 1),
                        ("Trigonometry", "atan2") => (f64::atan2, 2),
                        ("Trigonometry", "sinh") => (|x, _| x.sinh(), 1),
                        ("Trigonometry", "cosh") => (|x, _| x.cosh(), 1),
                        ("Trigonometry", "tanh") => (|x, _| x.tanh(), 1),
                        ("Trigonometry", "asinh") => (|x, _| x.asinh(), 1),
                        ("Trigonometry", "acosh") => (|x, _| x.acosh(), 1),
                        ("Trigonometry", "atanh") => (|x, _| x.atanh(), 1),
                        _ => return Err("Opérateur mathématique inconnu".into()),
                    };
                (Self::Math(fun, n), n)
            }
            "Fcn" => (
                Self::Expr(crate::kernel::Expr::fcn(
                    prop("Expr").ok_or("Expression Fcn absente")?,
                )?),
                1,
            ),
            "Switch" => {
                let (op, limit) = match prop("Criteria").unwrap_or("u2 > Threshold") {
                    "u2 > Threshold" => (Cmp::Gt, num("Threshold")?),
                    "u2 >= Threshold" => (Cmp::Ge, num("Threshold")?),
                    "u2 ~= 0" => (Cmp::Ne, 0.),
                    _ => return Err("Critère du commutateur incorrect".into()),
                };
                (Self::Switch(op, limit), 3)
            }
            "CompareToZero" => (
                Self::Compare(Cmp::parse(prop("relop").unwrap_or("<="))?, Some(0.)),
                1,
            ),
            "IntervalTest" | "IntervalTestDynamic" => {
                let closed = |key| match prop(key) {
                    None | Some("on") => Ok(true),
                    Some("off") => Ok(false),
                    _ => Err("Bornes de l’intervalle attendues sur on ou off"),
                };
                let bounds = if kind == "IntervalTest" {
                    Some((
                        scalar(prop("lowlimit").unwrap_or("-0.5"), bindings)?,
                        scalar(prop("uplimit").unwrap_or("0.5"), bindings)?,
                    ))
                } else {
                    None
                };
                (
                    Self::Interval(
                        bounds,
                        closed("IntervalClosedLeft")?,
                        closed("IntervalClosedRight")?,
                    ),
                    if bounds.is_some() { 1 } else { 3 },
                )
            }
            "WrapToZero" => (
                Self::Wrap(scalar(prop("Threshold").unwrap_or("255"), bindings)?),
                1,
            ),
            "CoulombFriction" => (
                Self::Friction(
                    scalar(prop("gain").unwrap_or("1"), bindings)?,
                    scalar(
                        prop("offset").ok_or("Frottement scalaire explicite requis")?,
                        bindings,
                    )?,
                ),
                1,
            ),
            "Polynomial" | "Polyval" => {
                let c = super::coefficients(
                    prop("coefs")
                        .or_else(|| prop("Coefs"))
                        .ok_or("Coefficients explicites requis")?,
                    bindings,
                )?;
                if c.is_empty() || c.len() > 65 {
                    return Err("Polynôme de degré 0 à 64 attendu".into());
                }
                (Self::Polynomial(c), 1)
            }
            "CompareToConstant" => (
                Self::Compare(
                    Cmp::parse(prop("relop").unwrap_or("<="))?,
                    Some(num("const")?),
                ),
                1,
            ),
            "RelationalOperator" => (
                Self::Compare(Cmp::parse(prop("Operator").unwrap_or("<="))?, None),
                2,
            ),
            "SaturationDynamic" | "DeadZoneDynamic" => {
                (Self::DynamicLimits(kind == "DeadZoneDynamic"), 3)
            }
            "Abs" => (Self::Abs, 1),
            "Bias" => (Self::Bias(num("Bias")?), 1),
            "Signum" => (Self::Sign, 1),
            "Product" => {
                let pattern = prop("Inputs").unwrap_or("2");
                let div = if pattern == "1" {
                    vec![false]
                } else if pattern.contains(['*', '/']) {
                    if pattern.len() > 32 || !pattern.chars().all(|c| matches!(c, '*' | '/')) {
                        return Err("Produit incorrect".into());
                    }
                    pattern.chars().map(|c| c == '/').collect()
                } else {
                    vec![false; pins()?]
                };
                let count = div.len();
                (Self::Product(div), count)
            }
            "MinMax" => (
                Self::MinMax(match prop("Function").unwrap_or("min") {
                    "min" => true,
                    "max" => false,
                    _ => return Err("Minimum ou maximum attendu".into()),
                }),
                if prop("Inputs") == Some("1") {
                    1
                } else {
                    pins()?
                },
            ),
            "Logic" => {
                let op = prop("Operator").unwrap_or("AND");
                let n = match op {
                    "NOT" => 1,
                    "AND" | "OR" | "NAND" | "NOR" | "XOR" | "NXOR" => pins()?,
                    _ => return Err("Opérateur logique incorrect".into()),
                };
                (Self::Logic(op.into()), n)
            }
            _ => return Err("Calcul inconnu".into()),
        })
    }
    pub fn apply(&self, inputs: &[usize], v: &[f64]) -> f64 {
        let a = v[inputs[0]];
        let mut values = inputs.iter().map(|i| v[*i]);
        match self {
            Self::Math(fun, n) => fun(a, if *n == 2 { v[inputs[1]] } else { 0. }),
            Self::Expr(e) => e.eval([a, 0.]),
            Self::Compare(op, b) => u8::from(op.test(a, b.unwrap_or_else(|| v[inputs[1]]))) as f64,
            Self::Interval(bounds, left, right) => {
                let (lo, x, hi) = if let Some((lo, hi)) = bounds {
                    (*lo, a, *hi)
                } else {
                    (v[inputs[2]], v[inputs[1]], a)
                };
                u8::from((lo < x || *left && lo == x) && (x < hi || *right && x == hi)) as f64
            }
            Self::Wrap(t) => {
                if a > *t {
                    0.
                } else {
                    a
                }
            }
            Self::Friction(gain, offset) => {
                if a == 0. {
                    0.
                } else {
                    a.signum() * (gain * a.abs() + offset)
                }
            }
            Self::Polynomial(c) => c.iter().fold(0., |acc, k| acc * a + k),
            Self::Switch(op, threshold) => {
                if op.test(v[inputs[1]], *threshold) {
                    a
                } else {
                    v[inputs[2]]
                }
            }
            Self::Product(div) => values
                .zip(div)
                .fold(1., |r, (x, d)| if *d { r / x } else { r * x }),
            Self::DynamicLimits(dead_zone) => {
                let x = v[inputs[1]];
                let low = v[inputs[2]];
                let limited = if x > a {
                    a
                } else if x < low {
                    low
                } else {
                    x
                };
                if *dead_zone {
                    x - limited
                } else {
                    limited
                }
            }
            Self::Abs => a.abs(),
            Self::Quantizer(q) => (a / q).round() * q,
            Self::Lookup(table) => table.evaluate(a, inputs.get(1).map_or(0., |&i| v[i])),
            Self::Sign => {
                if a == 0. {
                    0.
                } else {
                    a.signum()
                }
            }
            Self::Bias(x) => a + x,
            Self::MinMax(min) => values.fold(a, if *min { f64::min } else { f64::max }),
            Self::Logic(op) => u8::from(match op.as_str() {
                "NOT" => a == 0.,
                "AND" => values.all(|x| x != 0.),
                "OR" => values.any(|x| x != 0.),
                "NAND" => !values.all(|x| x != 0.),
                "NOR" => !values.any(|x| x != 0.),
                _ => values.fold(op == "NXOR", |b, x| b ^ (x != 0.)),
            }) as f64,
        }
    }
}

// Parallel sampled PI, forward Euler. Reset and saturation affect the output
// before the simultaneous latch updates the integrator for the next sample.
pub(super) struct LimitedPi {
    pub start: usize,
    pub initial: f64,
    pub lower: f64,
    pub upper: f64,
    pub period: f64,
    pub stride: usize,
    pub held: f64,
    pub kp: f64,
    pub ki: f64,
    pub feedback: Option<f64>,
}
impl LimitedPi {
    fn reset(inputs: &[usize], v: &[f64]) -> bool {
        inputs.len() == 2 && v[inputs[1]] != 0.
    }
    pub fn output(&self, inputs: &[usize], v: &[f64], x: &[f64], tick: Option<usize>) -> f64 {
        if !tick.is_some_and(|k| k % self.stride == 0) {
            return self.held;
        }
        let state = if Self::reset(inputs, v) {
            self.initial
        } else {
            x[self.start]
        };
        (self.kp * v[inputs[0]] + state).clamp(self.lower, self.upper)
    }
    pub fn update(&mut self, inputs: &[usize], v: &[f64], x: &mut [f64], output: f64) {
        self.held = output;
        if Self::reset(inputs, v) {
            x[self.start] = self.initial;
            return;
        }
        let error = v[inputs[0]];
        let raw = self.kp * error + x[self.start];
        let rate = self.ki * error;
        let delta = match self.feedback {
            Some(k) => rate + k * (output - raw),
            None if (raw > self.upper && rate > 0.) || (raw < self.lower && rate < 0.) => 0.,
            None => rate,
        };
        x[self.start] += self.period * delta;
    }
}
