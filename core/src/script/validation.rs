//! Shared declarations for class properties and function arguments.
use super::*;

#[derive(Clone)]
enum Validator {
    Local,
    Members(Vec<f64>),
    Labels(Vec<String>),
    Finite,
    Real,
    Nonempty,
    Nonzero,
    Integer,
    Positive,
    Negative,
    Nonpositive,
    Nonnegative,
    NonNan,
    Numeric,
    Vector,
    ScalarOrEmpty,
    Range {
        lower: f64,
        upper: f64,
        open_left: bool,
        open_right: bool,
    },
}
impl Validator {
    fn parse(name: &str) -> Result<Self> {
        Ok(match name {
            "mustBeFinite" => Self::Finite,
            "mustBeReal" => Self::Real,
            "mustBeNonempty" => Self::Nonempty,
            "mustBeNonzero" => Self::Nonzero,
            "mustBeInteger" => Self::Integer,
            "mustBePositive" => Self::Positive,
            "mustBeNegative" => Self::Negative,
            "mustBeNonpositive" => Self::Nonpositive,
            "mustBeNonnegative" => Self::Nonnegative,
            "mustBeNonNan" => Self::NonNan,
            "mustBeNumeric" => Self::Numeric,
            "mustBeVector" => Self::Vector,
            "mustBeScalarOrEmpty" => Self::ScalarOrEmpty,
            _ => {
                return Err(format!(
                    "Validateur de propriété non pris en charge · {name}"
                ))
            }
        })
    }
    fn accepts(&self, v: &V) -> bool {
        let (r, c) = v.shape();
        match self {
            Self::Local => return false,
            Self::Labels(labels) => {
                let accepts = |v: &V| {
                    v.text()
                        .is_ok_and(|s| labels.iter().any(|label| label == s))
                };
                return match v {
                    V::Cells(_, _, values) | V::Strings(_, _, values) => values.iter().all(accepts),
                    _ => accepts(v),
                };
            }
            Self::Nonempty => return r * c != 0,
            Self::ScalarOrEmpty => return r * c <= 1,
            Self::Vector => return !matches!(v, V::Tensor(..)) && (r == 1 || c == 1),
            _ => {}
        }
        let m = match v {
            V::Empty | V::EmptyRow => return true,
            V::Num(m) | V::Tensor(_, m) => m,
            _ => return false,
        };
        m.data.iter().all(|z| match self {
            Self::Members(values) => z.im == 0. && values.contains(&z.re),
            Self::Range {
                lower,
                upper,
                open_left,
                open_right,
            } => {
                z.im == 0.
                    && (if *open_left {
                        z.re > *lower
                    } else {
                        z.re >= *lower
                    })
                    && (if *open_right {
                        z.re < *upper
                    } else {
                        z.re <= *upper
                    })
            }
            Self::Finite => z.is_finite(),
            Self::NonNan => !z.is_nan(),
            Self::Real => z.im == 0.,
            Self::Nonzero => z.re != 0. || z.im != 0.,
            Self::Integer => z.im == 0. && z.re.fract() == 0.,
            Self::Positive => z.im == 0. && z.re > 0.,
            Self::Negative => z.im == 0. && z.re < 0.,
            Self::Nonnegative => z.im == 0. && z.re >= 0.,
            Self::Nonpositive => z.im == 0. && z.re <= 0.,
            Self::Numeric => !m.logical,
            _ => unreachable!(),
        })
    }
}

#[derive(Clone, Default)]
pub(super) struct Contract {
    dimensions: Option<[Option<usize>; 2]>,
    validators: Vec<(String, Validator)>,
    kind: Option<String>,
}

impl<'a> Parser<'a> {
    // Class registration never evaluates a bound or looks up a workspace variable.
    fn validator_bound(&mut self) -> Result<f64> {
        let negative = self.take("-");
        if !negative {
            self.take("+");
        }
        let bound = self
            .next()
            .parse::<f64>()
            .ok()
            .filter(|x| !x.is_nan())
            .ok_or("Borne numérique littérale attendue")?;
        Ok(if negative { -bound } else { bound })
    }

    fn property_validator(
        &mut self,
        owner: Option<&str>,
        key: &str,
        name: &str,
    ) -> Result<Validator> {
        if !self.take("(") {
            return Validator::parse(name);
        }
        if let Some(prefix) = owner {
            if self.ident()? != prefix {
                return Err("Nom de structure incorrect".into());
            }
            self.expect(".")?;
        }
        if self.ident()? != key {
            return Err(format!("Premier argument du validateur attendu · {key}"));
        }
        self.expect(",")?;
        if name == "mustBeMember" {
            let close = if self.take("{") {
                "}"
            } else {
                self.expect("[")?;
                "]"
            };
            let mut labels = vec![];
            let mut numbers = vec![];
            loop {
                if labels.len() + numbers.len() >= 1024 {
                    return Err("Liste de validation trop grande".into());
                }
                if self.peek().starts_with(['\'', '"']) && numbers.is_empty() {
                    labels.push(V::quoted(self.next()).text()?.to_owned());
                } else if labels.is_empty() && close == "]" {
                    numbers.push(self.validator_bound()?);
                } else {
                    return Err("Liste homogène de littéraux attendue".into());
                }
                if self.take(close) {
                    break;
                }
                if !self.take(",") {
                    self.take(";");
                }
            }
            self.expect(")")?;
            return Ok(if labels.is_empty() {
                Validator::Members(numbers)
            } else {
                Validator::Labels(labels)
            });
        }
        let limit = self.validator_bound()?;
        let (lower, upper, open_left, open_right) = match name {
            "mustBeGreaterThan" => (limit, f64::INFINITY, true, false),
            "mustBeGreaterThanOrEqual" => (limit, f64::INFINITY, false, false),
            "mustBeLessThan" => (f64::NEG_INFINITY, limit, false, true),
            "mustBeLessThanOrEqual" => (f64::NEG_INFINITY, limit, false, false),
            "mustBeInRange" => {
                self.expect(",")?;
                let upper = self.validator_bound()?;
                let (mut left, mut right) = (false, false);
                while self.take(",") {
                    let flag = self.next();
                    match flag {
                        "'exclude-lower'" | "\"exclude-lower\"" if !left => left = true,
                        "'exclude-upper'" | "\"exclude-upper\"" if !right => right = true,
                        _ => return Err(format!("Option de borne incorrecte · {flag}")),
                    }
                }
                (limit, upper, left, right)
            }
            _ => return Err(format!("Validateur paramétré non pris en charge · {name}")),
        };
        self.expect(")")?;
        Ok(Validator::Range {
            lower,
            upper,
            open_left,
            open_right,
        })
    }

    pub(super) fn contract(&mut self, key: &str) -> Result<Contract> {
        self.field_contract(None, key, false)
    }
    pub(super) fn field_contract(
        &mut self,
        owner: Option<&str>,
        key: &str,
        local: bool,
    ) -> Result<Contract> {
        let dimensions = if self.take("(") {
            let mut shape = [None; 2];
            for (i, d) in shape.iter_mut().enumerate() {
                if i == 1 {
                    self.expect(",")?
                }
                if !self.take(":") {
                    *d = Some(
                        self.next()
                            .parse::<usize>()
                            .ok()
                            .filter(|n| *n > 0 && *n <= MAX)
                            .ok_or("Dimension de déclaration incorrecte")?,
                    );
                }
            }
            self.expect(")")?;
            Some(shape)
        } else {
            None
        };
        let kind = if valid_name(self.peek()) {
            Some(self.next().to_owned())
        } else {
            None
        };
        let mut validators = vec![];
        if self.take("{") {
            loop {
                let name = self.ident()?;
                let test = if local && self.peek() != "(" && Validator::parse(name).is_err() {
                    Validator::Local
                } else {
                    self.property_validator(owner, key, name)?
                };
                validators.push((name.to_owned(), test));
                if self.take("}") {
                    break;
                }
                self.expect(",")?;
            }
        }
        Ok(Contract {
            dimensions,
            validators,
            kind,
        })
    }
}

impl Contract {
    pub(super) fn local_names(&self) -> impl Iterator<Item = &str> {
        self.validators
            .iter()
            .filter_map(|(name, test)| matches!(test, Validator::Local).then_some(name.as_str()))
    }
    pub(super) fn initial(&self) -> V {
        if self.dimensions == Some([Some(1), Some(1)])
            && matches!(self.kind.as_deref(), Some("double" | "logical" | "single"))
        {
            V::scalar(0.)
        } else {
            V::Empty
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.dimensions.is_none() && self.validators.is_empty() && self.kind.is_none()
    }
    pub(super) fn coerce(&self, value: V, key: &str, argument: bool) -> Result<V> {
        self.checked(value, key, argument, None)
    }
    pub(super) fn check_argument(&self, parser: &mut Parser<'_>, value: V, key: &str) -> Result<V> {
        self.checked(value, key, true, Some(parser))
    }
    fn checked(
        &self,
        mut value: V,
        key: &str,
        argument: bool,
        mut parser: Option<&mut Parser<'_>>,
    ) -> Result<V> {
        let incompatible = || format!("Valeur incompatible avec la déclaration de {key}");
        if let Some(kind) = self.kind.as_deref() {
            let same = match (&value, kind) {
                (V::Num(m) | V::Tensor(_, m), "single") => m.single,
                (V::Num(m) | V::Tensor(_, m), "double") => !m.single && !m.logical,
                _ => value.kind().trim_start_matches("complex ") == kind,
            };
            if !same {
                value = match kind {
                    "double" | "single" => {
                        value::call(kind, vec![value]).map_err(|_| incompatible())?
                    }
                    "logical" => {
                        let V::Num(m) = value else {
                            return Err(incompatible());
                        };
                        if m.data.iter().any(|z| z.im != 0. || z.re.is_nan()) {
                            return Err(incompatible());
                        }
                        V::Num(
                            M::new(m.rows, m.cols, |r, c| {
                                f64::from(m.data[r + m.rows * c].re != 0.)
                            })?
                            .typed(true),
                        )
                    }
                    "string" if matches!(value, V::Text(_)) => value::call("string", vec![value])?,
                    _ => return Err(incompatible()),
                }
            }
        }
        if let Some([rows, cols]) = self.dimensions {
            let fits = |r, c| rows.is_none_or(|x| r == x) && cols.is_none_or(|x| c == x);
            let (r, c) = value.shape();
            if matches!(value, V::Tensor(..)) {
                return Err(incompatible());
            }
            if !fits(r, c) {
                if !argument {
                    return Err(incompatible());
                }
                let V::Num(m) = &mut value else {
                    return Err(incompatible());
                };
                if (r == 1 || c == 1) && fits(c, r) {
                    std::mem::swap(&mut m.rows, &mut m.cols);
                } else if r == 1 && c == 1 {
                    *m = M::new(rows.unwrap_or(1), cols.unwrap_or(1), |_, _| m.data[0])?
                        .typed(m.logical)
                        .precision(m.single);
                } else {
                    return Err(incompatible());
                }
            }
        }
        for (name, test) in &self.validators {
            if matches!(test, Validator::Local) {
                let p = parser
                    .as_deref_mut()
                    .ok_or("Validateur local hors contexte")?;
                let f = p
                    .functions
                    .get(name.as_str())
                    .cloned()
                    .ok_or_else(|| format!("Validateur inconnu · {name}"))?;
                if f.inputs.len() != 1 || !f.outputs.is_empty() {
                    return Err(format!("Signature du validateur invalide · {name}"));
                }
                p.execute_function(name, f, vec![value.clone()], 0, None)
                    .map_err(|e| format!("{key} · {name} · {e}"))?;
            } else if !test.accepts(&value) {
                return Err(format!("Valeur de {key} refusée par {name}"));
            }
        }
        Ok(value)
    }
}
