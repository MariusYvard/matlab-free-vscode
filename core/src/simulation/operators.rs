use super::{scalar, Result, Value};

// The interval probe chooses the correct side at a discontinuity, including RK4 endpoints.
pub(super) struct Signal {
    pub points: Vec<(f64, f64)>,
    linear: bool,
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
        Ok(Self { points, linear })
    }
    pub fn at(&self, t: f64, probe: f64) -> f64 {
        let i = self.points.partition_point(|p| p.0 <= probe);
        let (a, y) = self.points[i.saturating_sub(1)];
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
pub(super) enum Formula {
    Expr(crate::kernel::Expr),
    Compare(Cmp, Option<f64>),
    Switch(Cmp, f64),
    Abs,
    Sign,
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
            "Abs" => (Self::Abs, 1),
            "Bias" => (Self::Bias(num("Bias")?), 1),
            "Signum" => (Self::Sign, 1),
            "Product" => {
                let pattern = prop("Inputs").unwrap_or("2");
                let div = if pattern.contains(['*', '/']) {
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
                pins()?,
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
            Self::Expr(e) => e.eval([a, 0.]),
            Self::Compare(op, b) => u8::from(op.test(a, b.unwrap_or_else(|| v[inputs[1]]))) as f64,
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
            Self::Abs => a.abs(),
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
