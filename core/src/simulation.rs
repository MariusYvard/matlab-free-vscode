//! Continuous scalar signal graphs. No source evaluation or external dependencies.
use crate::{
    linear::{self, State},
    matrix::Matrix,
    Result,
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, VecDeque};

pub(crate) struct Transfer {
    pub direct: f64,
    pub a: Vec<f64>,
    pub c: Vec<f64>,
}
impl Transfer {
    pub fn new(mut num: Vec<f64>, den: Vec<f64>) -> Result<Self> {
        if num.is_empty()
            || den.is_empty()
            || den.len() > 17
            || den[0] == 0.
            || num.len() > den.len()
            || !num.iter().chain(&den).all(|n| n.is_finite())
        {
            return Err("Fonction de transfert propre attendue, ordre 0 à 16 et premier coefficient du dénominateur non nul".into());
        }
        // Controllable companion realization, coefficients supplied in descending powers.
        num.reverse();
        num.resize(den.len(), 0.);
        let direct = num.pop().unwrap() / den[0];
        let a: Vec<_> = den[1..].iter().rev().map(|d| d / den[0]).collect();
        let c = num
            .iter()
            .zip(&a)
            .map(|(b, k)| b / den[0] - direct * k)
            .collect();
        Ok(Self { direct, a, c })
    }
    pub fn order(&self) -> usize {
        self.a.len()
    }
}

pub(crate) fn advance(
    x: &mut [f64],
    h: f64,
    mut rhs: impl FnMut(f64, &[f64], &mut [f64]),
) -> Result<()> {
    // Keep the three RK4 work vectors off the heap for small systems.
    // k must start at zero for any discrete state not written by rhs.
    let mut local = [0.; 3 * 16];
    let mut large;
    let n = 3 * x.len();
    let scratch = if n <= local.len() {
        &mut local[..n]
    } else {
        large = vec![0.; n];
        &mut large[..]
    };
    let (tmp, tail) = scratch.split_at_mut(x.len());
    let (k, sum) = tail.split_at_mut(x.len());
    tmp.copy_from_slice(x);
    for (t, weight, next) in [(0., 1., 0.5), (0.5, 2., 0.5), (0.5, 2., 1.), (1., 1., 0.)] {
        rhs(t, tmp, k);
        for i in 0..x.len() {
            sum[i] += weight * k[i];
            tmp[i] = x[i] + h * next * k[i];
        }
    }
    for (v, &s) in x.iter_mut().zip(sum.iter()) {
        *v += s * h / 6.;
        if !v.is_finite() {
            return Err("État non fini. Réduisez le pas ou vérifiez le modèle.".into());
        }
    }
    Ok(())
}

mod lookup;
mod machine;
mod operators;
mod relay;
mod routes;
use operators::{Formula, LimitedPi};

enum Op {
    Bounded {
        start: usize,
        low: f64,
        high: f64,
    },
    ContinuousPi {
        start: usize,
        kp: f64,
        ki: f64,
        low: f64,
        high: f64,
        feedback: Option<f64>,
        state_low: f64,
        state_high: f64,
    },
    LinearHold {
        previous: Option<(f64, f64)>,
        initial: f64,
        slope: f64,
        stride: usize,
    },
    Transport {
        delay: f64,
        initial: f64,
        history: VecDeque<(f64, f64)>,
    },
    Backlash {
        half: f64,
        last: f64,
    },
    SampledSource(operators::Signal, usize, f64),
    Relay {
        locate: bool,
        on: f64,
        off: f64,
        high: f64,
        low: f64,
        active: bool,
    },
    Slew {
        rising: f64,
        falling: f64,
        previous: Option<(f64, f64)>,
    },
    Machine(machine::Machine),
    Formula(Formula),
    Signal(operators::Signal),
    Vector(Vec<f64>),
    Select(usize, usize),
    DigitalClock(usize, f64),
    Delay(VecDeque<f64>),
    Limited(LimitedPi),
    Stop,
    Constant(f64),
    Clock,
    Step(f64, f64, f64),
    Ramp(f64, f64, f64),
    Pulse(Pulse),
    Sine(f64, f64, f64, f64),
    Square(f64, f64),
    Gain(f64),
    Converter(f64, f64),
    Pwm(drives::Pwm),
    Motor(drives::Motor),
    Saturate(f64, f64),
    DeadZone(f64, f64),
    Sum(Vec<f64>),
    Dynamic {
        sys: State,
        start: usize,
        stride: usize,
        held: f64,
        // Optional second input (resisting torque) on the mechanical state.
        load: Option<f64>,
    },
    Sink,
}
struct Block {
    log_stride: usize,
    op: Op,
    inputs: Vec<usize>,
    name: String,
}
impl Block {
    fn feedthrough(&self) -> bool {
        match &self.op {
            Op::Dynamic { sys, .. } => sys.direct != 0.,
            Op::ContinuousPi { .. }
            | Op::Backlash { .. }
            | Op::Relay { .. }
            | Op::Slew { .. }
            | Op::Pwm(_)
            | Op::Converter(..)
            | Op::Gain(_)
            | Op::Sum(_)
            | Op::Saturate(..)
            | Op::DeadZone(..)
            | Op::Formula(_)
            | Op::Limited(_)
            | Op::Machine(_) => true,
            Op::Delay(q) => q.is_empty(),
            _ => false,
        }
    }
}
// Restricted syntax only. Never interpret MATLAB code in a model parameter.
fn signal_name(b: &Value) -> &str {
    b["params"]["VariableName"]
        .as_str()
        .unwrap_or_else(|| b["name"].as_str().unwrap_or("signal"))
}
fn terms(s: &str) -> impl Iterator<Item = &str> {
    s.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .filter(|v| !v.is_empty())
}
fn coefficients(text: &str, bindings: &Value) -> Result<Vec<f64>> {
    let s = text.trim();
    if crate::script::valid_name(s) && s != "pi" {
        let key = format!("Coeffs:{s}");
        if let Some(raw) = bindings[&key].as_str() {
            return vector(raw);
        }
        if let Some(x) = bindings[s].as_f64() {
            return Ok(vec![x]);
        }
        return Err(format!("Fournissez les coefficients de {s}"));
    }
    if s.len() > 1024 || s.contains(';') || s.starts_with('[') != s.ends_with(']') {
        return Err("Vecteur ligne attendu".into());
    }
    terms(s).map(|v| scalar(v, bindings)).collect()
}

// A row of real roots represents one SISO transfer. In particular a matrix
// of zeros and multiple gains must not be flattened into a scalar system.
fn zero_pole(z: &str, p: &str, gain: &str, bindings: &Value) -> Result<Transfer> {
    let roots = |raw: &str| {
        let s = raw.trim();
        let row = s
            .strip_prefix('[')
            .and_then(|v| v.strip_suffix(']'))
            .unwrap_or(s);
        if s.is_empty()
            || row.contains(['[', ']', ';'])
            || (row.contains(',') && row.split(',').any(|v| v.trim().is_empty()))
        {
            return Err("Zero-Pole attend des vecteurs lignes réels".into());
        }
        coefficients(s, bindings)
    };
    let zeros = roots(z)?;
    let poles = roots(p)?;
    if zeros.len() > poles.len() || poles.len() > 16 {
        return Err(
            "Zero-Pole attend au moins autant de pôles que de zéros et 16 pôles maximum".into(),
        );
    }
    let gain = gain.trim();
    let k = scalar(
        gain.strip_prefix('[')
            .and_then(|v| v.strip_suffix(']'))
            .unwrap_or(gain),
        bindings,
    )?;
    let polynomial = |initial, roots: Vec<f64>| {
        roots
            .into_iter()
            .fold(vec![initial], |c, r| crate::control::product(&c, &[1., -r]))
    };
    Transfer::new(polynomial(k, zeros), polynomial(1., poles))
}

fn transfer_names(raw: &str) -> Result<Vec<&str>> {
    let names: Vec<_> = raw.split(['*', '/']).map(str::trim).collect();
    if names.len() > 2 || !names.iter().all(|n| crate::script::valid_name(n)) {
        return Err("Nom ou paire de systèmes LTI attendus".into());
    }
    Ok(names)
}
fn transfer_expression(raw: &str, bindings: &Value) -> Result<Transfer> {
    let names = transfer_names(raw)?;
    let mut num = vec![1.];
    let mut den = vec![1.];
    for (i, key) in names.into_iter().enumerate() {
        let (a, b) = bindings[format!("LTI:{key}")]
            .as_str()
            .and_then(|v| v.split_once(';'))
            .ok_or_else(|| format!("Fournissez numérateur ; dénominateur pour {key}"))?;
        let (mut n, mut d) = (vector(a)?, vector(b)?);
        if n.is_empty() || n.len() > 17 || d.is_empty() || d.len() > 17 || d[0] == 0. {
            return Err("Coefficients LTI invalides".into());
        }
        if i == 1 && raw.contains('/') {
            std::mem::swap(&mut n, &mut d)
        }
        num = crate::control::product(&num, &n);
        den = crate::control::product(&den, &d);
    }
    Transfer::new(num, den)
}
pub(crate) fn parameters(blocks: &[Value]) -> Vec<String> {
    let mut keys = std::collections::BTreeSet::new();
    let separate = blocks.iter().filter(|b| b["type"] == "Inport").count() > 1;
    for b in blocks {
        if b["type"] == "Reference"
            && b["params"]["SourceBlock"] == "SignalEditorBlockLib/Signal Editor"
        {
            keys.insert(format!("Signal:{}", b["name"].as_str().unwrap_or_default()));
        }
        if b["type"] == "FromWorkspace" {
            keys.insert(format!("Signal:{}", signal_name(b)));
        }
        if b["params"]["SourceBlock"] == "cstblocks/LTI System" {
            if let Some(raw) = b["params"]["sys"].as_str() {
                if let Ok(names) = transfer_names(raw) {
                    for name in names {
                        keys.insert(format!("LTI:{name}"));
                    }
                }
            }
        }
        if matches!(
            b["type"].as_str(),
            Some("StateSpace" | "DiscreteStateSpace")
        ) {
            for key in ["A", "B", "C", "InitialCondition", "X0", "InitialStates"] {
                if let Some(raw) = b["params"][key].as_str() {
                    if crate::script::valid_name(raw.trim()) && raw.trim() != "pi" {
                        keys.insert(format!("Matrix:{}", raw.trim()));
                    } else if raw.starts_with('[') {
                        for term in raw
                            .trim_matches(['[', ']'])
                            .split([';', ',', ' '])
                            .filter(|t| !t.is_empty())
                        {
                            if let Ok((_, names)) = crate::kernel::parameter(term, None) {
                                keys.extend(names)
                            }
                        }
                    }
                }
            }
        }
        if b["type"] == "Lookup_n-D" {
            let even = b["params"]["BreakpointsSpecification"] == "Even spacing";
            if even {
                for key in [
                    "BreakpointsForDimension1FirstPoint",
                    "BreakpointsForDimension1Spacing",
                    "BreakpointsForDimension2FirstPoint",
                    "BreakpointsForDimension2Spacing",
                ] {
                    if let Some(raw) = b["params"][key].as_str() {
                        if let Ok((_, names)) = crate::kernel::parameter(raw, None) {
                            keys.extend(names);
                        }
                    }
                }
            }
            for key in [
                "BreakpointsForDimension1",
                "BreakpointsForDimension2",
                "Table",
            ] {
                if even && key != "Table" {
                    continue;
                }
                if let Some(raw) = b["params"][key].as_str() {
                    if crate::script::valid_name(raw.trim()) {
                        keys.insert(format!("Matrix:{}", raw.trim()));
                    }
                }
            }
        }
        for key in ["Numerator", "Denominator", "Zeros", "Poles"] {
            if let Some(s) = b["params"][key].as_str() {
                if crate::script::valid_name(s.trim()) && s.trim() != "pi" {
                    keys.insert(format!("Coeffs:{}", s.trim()));
                } else {
                    for term in terms(s) {
                        if let Ok((_, names)) = crate::kernel::parameter(term, None) {
                            keys.extend(names)
                        }
                    }
                }
            }
        }
        if b["type"] == "Inport" {
            let name = b["name"].as_str().unwrap_or_default();
            match b["params"]["PortDimensions"]
                .as_str()
                .and_then(|s| s.parse::<usize>().ok())
            {
                Some(n @ 2..=64) => {
                    for i in 1..=n {
                        keys.insert(format!("In:{name}[{i}]"));
                    }
                }
                _ if separate => {
                    keys.insert(format!("In:{name}"));
                }
                _ => {}
            }
        }
        for key in [
            "mass",
            "heat_tr_coeff",
            "rad_tr_coeff",
            "inertia",
            "alpha",
            "T_ref",
            "sp_heat",
            "T",
            "thickness",
            "d_in",
            "d_out",
            "area",
            "th_cond",
            "temperature",
            "heat_flow",
            "v",
            "spr_rate",
            "x",
            "amp",
            "shift",
            "frequency",
            "v0",
            "i0",
            "DCVoltage",
            "DCCurrent",
            "Threshold",
            "const",
            "Minimum",
            "Maximum",
            "DelayTime",
            "InitialOutput",
            "Period",
            "PulseWidth",
            "PhaseDelay",
            "slope",
            "start",
            "BacklashWidth",
            "QuantizationInterval",
            "DelayLength",
            "UpperIntegratorSaturationLimit",
            "LowerIntegratorSaturationLimit",
            "LowerSaturationLimit",
            "UpperSaturationLimit",
            "Kb",
            "OnSwitchValue",
            "OffSwitchValue",
            "OnOutputValue",
            "OffOutputValue",
            "RisingSlewLimit",
            "FallingSlewLimit",
            "Gain",
            "Value",
            "Time",
            "Before",
            "After",
            "Amplitude",
            "Bias",
            "Frequency",
            "Phase",
            "InitialCondition",
            "LowerLimit",
            "LowerValue",
            "UpperValue",
            "UpperLimit",
            "P",
            "I",
            "D",
            "N",
            "SampleTime",
            "OutPortSampleTime",
            "nPolePairs",
            "pm_flux_linkage",
            "theta_constant",
            "SwitchingFrequency",
            "PolePairs",
            "StatorR",
            "StatorL",
            "MagnetFlux",
            "LoadTorque",
            "InitialAngle",
            "InitialD",
            "InitialQ",
            "DCBus",
            "ArmatureR",
            "ArmatureL",
            "Inertia",
            "MotorK",
            "Friction",
            "InitialSpeed",
            "InitialCurrent",
            "gainval",
            "R",
            "c",
            "L",
            "l",
            "vc",
            "i_L",
            "Cds",
            "Vds0",
            "Vth",
            "Rds_on",
            "Vf",
            "Ron",
            "Goff",
            "V",
        ] {
            if key == "InitialCondition"
                && matches!(
                    b["type"].as_str(),
                    Some("StateSpace" | "DiscreteStateSpace")
                )
                && b["params"][key]
                    .as_str()
                    .is_some_and(|s| crate::script::valid_name(s.trim()))
            {
                continue;
            }
            if let Some(s) = b["params"][key].as_str() {
                if matches!(key, "OnSwitchValue" | "OffSwitchValue") && s == "eps" {
                    continue;
                }
                let s = if key == "Gain"
                    && matches!(b["type"].as_str(), Some("ZeroPole" | "DiscreteZeroPole"))
                {
                    s.trim().trim_matches(['[', ']'])
                } else {
                    s
                };
                if let Ok((_, names)) = crate::kernel::parameter(s, None) {
                    keys.extend(names)
                }
            }
        }
    }
    keys.into_iter().collect()
}
fn number(s: &str) -> Result<f64> {
    s.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| "Nombre réel fini attendu".into())
}
pub(crate) fn scalar(s: &str, bindings: &Value) -> Result<f64> {
    if let Ok(x) = number(s) {
        return Ok(x);
    }
    crate::kernel::parameter(s, Some(bindings)).map(|(x, _)| x)
}
pub(crate) fn vector(s: &str) -> Result<Vec<f64>> {
    let s = s.trim();
    let raw = if s.starts_with('[') {
        s.strip_prefix('[')
            .and_then(|v| v.strip_suffix(']'))
            .ok_or("Vecteur incomplet")?
    } else {
        s
    };
    if raw.len() > 1024 || raw.contains(';') {
        return Err("Vecteur ligne de coefficients attendu".into());
    }
    raw.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|v| !v.is_empty())
        .map(number)
        .collect()
}
fn matrix(s: &str) -> Result<Matrix> {
    let s = s.trim();
    if s.len() > 8192 {
        return Err("Matrice de bloc trop grande".into());
    }
    let body = if let Some(raw) = s.strip_prefix('[') {
        raw.strip_suffix(']').ok_or("Matrice incomplète")?
    } else {
        s
    };
    let rows = body.split(';').map(vector).collect::<Result<Vec<_>>>()?;
    let n = rows[0].len();
    if rows.len() > 16 || n == 0 || n > 16 || rows.iter().any(|r| r.len() != n) {
        return Err("Matrice de bloc invalide".into());
    }
    Matrix::new(rows.len(), n, |i, j| rows[i][j])
}
fn state_matrix(s: &str, bindings: &Value) -> Result<Matrix> {
    let s = s.trim();
    if crate::script::valid_name(s) && s != "pi" {
        let key = format!("Matrix:{s}");
        let v = bindings
            .get(&key)
            .or_else(|| bindings.get(s))
            .ok_or_else(|| format!("Renseignez {key}"))?;
        if let Some(n) = v.as_f64() {
            return Ok(Matrix::scalar(n));
        }
        return matrix(v.as_str().ok_or("Matrice de bloc attendue")?);
    }
    if !s.starts_with('[') {
        return Ok(Matrix::scalar(scalar(s, bindings)?));
    }
    let raw = s[1..]
        .strip_suffix(']')
        .filter(|s| s.len() <= 8192)
        .ok_or("Matrice de bloc invalide")?;
    let rows = raw
        .split(';')
        .map(|r| {
            r.split(|c: char| c.is_whitespace() || c == ',')
                .filter(|v| !v.is_empty())
                .map(|v| scalar(v, bindings))
                .collect::<Result<Vec<_>>>()
        })
        .collect::<Result<Vec<_>>>()?;
    let n = rows[0].len();
    if rows.len() > 16 || n == 0 || n > 16 || rows.iter().any(|r| r.len() != n) {
        return Err("Dimensions de matrice invalides".into());
    }
    Matrix::new(rows.len(), n, |i, j| rows[i][j])
}
fn parse(
    b: &Value,
    bindings: &Value,
    state: &mut Vec<f64>,
    input: f64,
    step: f64,
) -> Result<Block> {
    let p = &b["params"];
    let prop = |k: &str| p[k].as_str();
    let num = |key: &str, fallback: f64| {
        prop(key)
            .map(|s| scalar(s, bindings))
            .unwrap_or(Ok(fallback))
    };
    let name = b["name"].as_str().unwrap_or("").to_string();
    let mut kind = b["type"].as_str().unwrap_or("");
    if kind == "Reference"
        && prop("SourceBlock").is_some_and(|v| {
            v.ends_with("/PID Controller") || v.ends_with("/Discrete PID Controller")
        })
    {
        kind = if prop("SourceBlock").unwrap().contains("Discrete") {
            "DiscretePIDController"
        } else {
            "PIDController"
        };
    }
    if kind == "Reference" {
        let path = prop("SourceBlock")
            .unwrap_or("")
            .split_whitespace()
            .collect::<String>();
        kind = match path.as_str() {
            "simulink/Discontinuities/Quantizer" | "dspquant2/Quantizer" => "Quantizer",
            "simulink/Discontinuities/Relay" => "Relay",
            "simulink/MathOperations/RoundingFunction" => "Rounding",
            "simulink/MathOperations/TrigonometricFunction" => "Trigonometry",
            "simulink/MathOperations/MathFunction" => "Math",
            "simulink/MathOperations/Sqrt" => "Sqrt",
            "simulink/MathOperations/UnaryMinus" => "UnaryMinus",
            "simulink/MathOperations/Sum" => "Sum",
            "simulink/MathOperations/MinMax" => "MinMax",
            _ => kind,
        };
        kind = match path.rsplit('/').next() {
            Some("PulseGenerator") => "DiscretePulseGenerator",
            Some("Ramp") => "Ramp",
            Some("SaturationDynamic") => "SaturationDynamic",
            Some("DeadZoneDynamic") => "DeadZoneDynamic",
            _ => kind,
        };
    }
    if kind == "Reference" && prop("SourceBlock") == Some("simulink/Discrete/Discrete Derivative") {
        kind = "DiscreteDerivative"
    }
    if kind == "Reference"
        && prop("SourceBlock").is_some_and(|s| {
            s.split_whitespace()
                .collect::<String>()
                .ends_with("/CompareToConstant")
        })
    {
        kind = "CompareToConstant";
    }
    if kind == "Reference" && prop("SourceBlock") == Some("cstblocks/LTI System") {
        if prop("IC").is_some_and(|s| !matches!(s, "[]" | "0"))
            || prop("PadeOrder").is_some_and(|s| s != "0")
        {
            return Err("LTI continu sans retard et à état initial nul attendu".into());
        }
        kind = "ContinuousLTI";
    }
    let limited = matches!(kind, "PIDController" | "DiscretePIDController" | "PID")
        && prop("LimitOutput") == Some("on");
    let theta = |key: &str| -> Result<f64> {
        match prop(key)
            .unwrap_or("Forward Euler")
            .trim_start_matches("Integration: ")
        {
            "Forward Euler" => Ok(0.),
            "Backward Euler" => Ok(1.),
            "Trapezoidal" => Ok(0.5),
            _ => Err(format!("Méthode non prise en charge · {key}")),
        }
    };
    for (key, expected) in [
        ("ExternalReset", "none"),
        ("InitialConditionSource", "internal"),
        ("LimitOutput", "off"),
        ("Commented", "off"),
        ("SineType", "Time based"),
        ("TimeSource", "Use simulation time"),
    ] {
        if kind == "Integrator"
            && ((key == "LimitOutput" && prop(key) == Some("on"))
                || (key == "InitialConditionSource" && prop(key) == Some("external")))
        {
            continue;
        }
        if limited && matches!(key, "ExternalReset" | "LimitOutput") {
            continue;
        }
        if prop(key).is_some_and(|s| !s.eq_ignore_ascii_case(expected)) {
            return Err(format!("Option {key} non prise en charge"));
        }
    }
    let fixed_constant =
        kind == "Constant" && prop("SampleTime").is_some_and(|s| s.eq_ignore_ascii_case("inf"));
    if kind == "RateTransition" {
        // An inherited output runs on the base tick in this single-task solver.
        kind = "ZeroOrderHold";
    }

    let pulse = matches!(kind, "DiscretePulseGenerator" | "PulseGenerator");
    let timed = pulse && prop("PulseType").unwrap_or("Time based") == "Time based";
    let sample = if fixed_constant || timed {
        -1.
    } else if let Some(s) = prop("OutPortSampleTime").or_else(|| prop("SampleTime")) {
        if s.trim().starts_with('[') {
            let pair = vector(s)?;
            if pair.len() != 2 || pair[1] != 0. {
                return Err("Décalage d’échantillonnage non pris en charge".into());
            }
            pair[0]
        } else {
            scalar(s, bindings)?
        }
    } else {
        -1.
    };
    let discrete = (kind.starts_with("Discrete") || pulse) && !timed
        || matches!(
            kind,
            "UnitDelay" | "ZeroOrderHold" | "DigitalClock" | "Delay" | "UniformRandomNumber"
        )
        || matches!(kind, "Step" | "FromWorkspace" | "ToWorkspace") && sample > 0.
        || prop("TimeDomain") == Some("Discrete-time");
    let boundary = matches!(kind, "Inport" | "Outport") && (sample / step - 1.).abs() < 1e-8;
    let period = if discrete {
        if sample == -1. {
            step
        } else {
            sample
        }
    } else {
        0.
    };
    let ratio = period / step;
    if discrete && (ratio < 1. - 1e-9 || ratio > 1e9 || (ratio - ratio.round()).abs() > 1e-8) {
        return Err("La période doit être un multiple entier positif du pas".into());
    }
    let stride = ratio.round() as usize;
    if !discrete && !boundary && !matches!(sample, -1. | 0.) {
        return Err("Période explicite sur un bloc sans traitement discret".into());
    }
    let (op, n) = match kind {
        "Integrator"
            if prop("LimitOutput") == Some("on")
                || prop("InitialConditionSource") == Some("external") =>
        {
            let active = prop("LimitOutput") == Some("on");
            let low = if active {
                num("LowerSaturationLimit", f64::NEG_INFINITY)?
            } else {
                f64::NEG_INFINITY
            };
            let high = if active {
                num("UpperSaturationLimit", f64::INFINITY)?
            } else {
                f64::INFINITY
            };
            if low >= high {
                return Err("Bornes de l’intégrateur incorrectes".into());
            }
            let start = state.len();
            let external = prop("InitialConditionSource") == Some("external");
            let initial = if external {
                0.
            } else {
                num("InitialCondition", 0.)?
            };
            if !external && !(low..=high).contains(&initial) {
                return Err("État initial hors limites".into());
            }
            state.push(initial);
            (
                Op::Bounded { start, low, high },
                if external { 2 } else { 1 },
            )
        }
        "FirstOrderHold" => (
            Op::LinearHold {
                previous: None,
                initial: num("InitialOutput", 0.)?,
                slope: 0.,
                stride: 1,
            },
            1,
        ),
        "TransportDelay" => {
            let delay = num("DelayTime", 1.)?;
            if delay == 0. {
                (Op::Gain(1.), 1)
            } else if delay < step {
                return Err("Retard positif au moins égal au pas requis".into());
            } else {
                (
                    Op::Transport {
                        delay,
                        initial: num("InitialOutput", 0.)?,
                        history: VecDeque::new(),
                    },
                    1,
                )
            }
        }
        "Backlash" => {
            let half = num("BacklashWidth", 1.)? / 2.;
            if half < 0. {
                return Err("Largeur de jeu négative".into());
            }
            (
                Op::Backlash {
                    half,
                    last: num("InitialOutput", 0.)?,
                },
                1,
            )
        }
        "FromWorkspace" => {
            let key = format!("Signal:{}", signal_name(b));
            let raw = bindings[&key]
                .as_str()
                .ok_or_else(|| format!("Série temporelle requise · {key}"))?;
            let s = operators::Signal::workspace(
                raw,
                prop("Interpolate") != Some("off"),
                prop("OutputAfterFinalValue").unwrap_or("Extrapolation"),
            )?;
            (
                if discrete {
                    Op::SampledSource(s, stride, 0.)
                } else {
                    Op::Signal(s)
                },
                0,
            )
        }
        "RateLimiter" => {
            let rising = num("RisingSlewLimit", 1.)?;
            let falling = num("FallingSlewLimit", -1.)?;
            if rising < 0. || falling > 0. {
                return Err("Limites de pente incohérentes".into());
            }
            (
                Op::Slew {
                    rising,
                    falling,
                    previous: None,
                },
                1,
            )
        }
        "Relay" => {
            let threshold = |key| match prop(key) {
                Some("eps") => Ok(f64::EPSILON),
                _ => num(key, f64::EPSILON),
            };
            let on = threshold("OnSwitchValue")?;
            let off = threshold("OffSwitchValue")?;
            if off > on {
                return Err("Seuils de relais inversés".into());
            }
            (
                Op::Relay {
                    locate: match prop("ZeroCross") {
                        None | Some("on") => true,
                        Some("off") => false,
                        _ => return Err("ZeroCross attend on ou off".into()),
                    },
                    on,
                    off,
                    low: num("OffOutputValue", 0.)?,
                    high: num("OnOutputValue", 1.)?,
                    active: false,
                },
                1,
            )
        }
        "StateMachine" => (Op::Machine(machine::Machine::parse(b)?), 1),
        "Inport" if !matches!(num("PortDimensions", -1.)?, -1. | 1.) => {
            let n = num("PortDimensions", -1.)?;
            if !(2. ..=64.).contains(&n) || n.fract() != 0. {
                return Err("Vecteur de 2 à 64 composantes attendu".into());
            }
            let values = (1..=n as usize)
                .map(|i| {
                    let k = format!("In:{name}[{i}]");
                    bindings[&k]
                        .as_f64()
                        .ok_or_else(|| format!("Renseignez {k}"))
                })
                .collect::<Result<Vec<_>>>()?;
            (Op::Vector(values), 0)
        }
        "Selector" => {
            let ids = vector(prop("Indices").unwrap_or("[1]"))?;
            let width = num("InputPortWidth", -1.)?;
            if prop("IndexOptions").is_some_and(|s| s != "Index vector (dialog)")
                || prop("IndexMode").is_some_and(|s| s != "One-based")
                || ids.len() != 1
                || !(1. ..=64.).contains(&ids[0])
                || ids[0].fract() != 0.
                || (width != -1. && (!(1. ..=64.).contains(&width) || width.fract() != 0.))
            {
                return Err("Selector attend un indice scalaire à partir de 1".into());
            }
            (Op::Select(ids[0] as usize - 1, width as usize), 1)
        }
        "DigitalClock" => (Op::DigitalClock(stride, 0.), 0),
        "Reference" if prop("SourceBlock") == Some("SignalEditorBlockLib/Signal Editor") => {
            if prop("IsBus") == Some("on")
                || prop("OutputAfterFinalValue").is_some_and(|s| s != "Holding final value")
            {
                return Err("Signal scalaire avec maintien de la dernière valeur attendu".into());
            }
            let key = format!("Signal:{name}");
            let signal = bindings[&key].as_str().ok_or_else(|| {
                format!("Fournissez les points temps:valeur pour {key} (scénario externe)")
            })?;
            (
                Op::Signal(operators::Signal::parse(
                    signal,
                    prop("Interpolate") != Some("off"),
                )?),
                0,
            )
        }
        "Stop" => (Op::Stop, 1),
        "UniformRandomNumber" => {
            let (lo, hi) = (num("Minimum", -1.)?, num("Maximum", 1.)?);
            if lo != hi {
                return Err("Bruit aléatoire non pris en charge. Pour une étude sans bruit, fixez les bornes à zéro.".into());
            }
            (Op::Constant(lo), 0)
        }
        "Delay" => {
            let length = num("DelayLength", 1.)?;
            if !(0. ..=1024.).contains(&length) || length.fract() != 0. || stride != 1 {
                return Err("Retard entier de 0 à 1024 pas de base attendu".into());
            }
            let pins = match prop("DelayLengthSource").unwrap_or("Dialog") {
                "Dialog" => 1,
                "Input port" => 2,
                _ => return Err("Source de retard non gérée".into()),
            };
            (
                Op::Delay(VecDeque::from(vec![
                    num("InitialCondition", 0.)?;
                    length as usize
                ])),
                pins,
            )
        }
        _ if limited && !discrete => {
            let controller = prop("Controller").unwrap_or("PID");
            if !(controller == "PI" || controller == "PID" && num("D", 0.)? == 0.)
                || [
                    ("Form", "Parallel"),
                    ("ExternalReset", "none"),
                    ("TrackingMode", "off"),
                    ("SatLimitsSource", "internal"),
                ]
                .iter()
                .any(|(k, v)| prop(k).is_some_and(|s| s != *v))
            {
                return Err("PI continu parallèle à limites internes attendu".into());
            }
            let low = num("LowerSaturationLimit", -1.)?;
            let high = num("UpperSaturationLimit", 1.)?;
            let (state_low, state_high) = if prop("LimitIntegrator") == Some("on") {
                (
                    num("LowerIntegratorSaturationLimit", f64::NEG_INFINITY)?,
                    num("UpperIntegratorSaturationLimit", f64::INFINITY)?,
                )
            } else {
                (f64::NEG_INFINITY, f64::INFINITY)
            };
            let initial = num("InitialConditionForIntegrator", 0.)?;
            if low >= high
                || state_low >= state_high
                || !(state_low..=state_high).contains(&initial)
            {
                return Err("Bornes du PI invalides".into());
            }
            let feedback = match prop("AntiWindupMode").unwrap_or("none") {
                "none" => Some(0.),
                "clamping" => None,
                "back-calculation" => Some(num("Kb", 1.)?),
                _ => return Err("Méthode anti-saturation non prise en charge".into()),
            };
            let start = state.len();
            state.push(initial);
            (
                Op::ContinuousPi {
                    start,
                    kp: num("P", 1.)?,
                    ki: num("I", 0.)?,
                    low,
                    high,
                    feedback,
                    state_low,
                    state_high,
                },
                1,
            )
        }
        _ if limited => {
            if !discrete
                || prop("Controller") != Some("PI")
                || theta("IntegratorMethod")? != 0.
                || [
                    ("Form", "Parallel"),
                    ("UseKiTs", "off"),
                    ("TrackingMode", "off"),
                    ("LimitIntegrator", "off"),
                    ("UseExternalTs", "off"),
                    ("SatLimitsSource", "internal"),
                ]
                .iter()
                .any(|(k, v)| prop(k).is_some_and(|s| s != *v))
            {
                return Err("Limitation disponible pour PI discret parallèle à Euler avant".into());
            }
            let pins = match prop("ExternalReset").unwrap_or("none") {
                "none" => 1,
                "level" => 2,
                _ => return Err("Réinitialisation par niveau attendue".into()),
            };
            let lower = num("LowerSaturationLimit", -1.)?;
            let upper = num("UpperSaturationLimit", 1.)?;
            if lower >= upper {
                return Err("Bornes du PI invalides".into());
            }
            let feedback = match prop("AntiWindupMode").unwrap_or("none") {
                "none" => Some(0.),
                "clamping" => None,
                "back-calculation" => Some(num("Kb", 1.)?),
                _ => return Err("Méthode anti-saturation non prise en charge".into()),
            };
            let start = state.len();
            let initial = num("InitialConditionForIntegrator", 0.)?;
            state.push(initial);
            (
                Op::Limited(LimitedPi {
                    start,
                    initial,
                    lower,
                    upper,
                    period,
                    stride,
                    held: 0.,
                    kp: num("P", 1.)?,
                    ki: num("I", 0.)?,
                    feedback,
                }),
                pins,
            )
        }
        "Trigonometry" | "Math" | "Sqrt" | "Fcn" | "Product" | "Abs" | "Signum" | "MinMax"
        | "SaturationDynamic" | "DeadZoneDynamic" | "Switch" | "RelationalOperator"
        | "CompareToConstant" | "Logic" | "Bias" | "Quantizer" | "Rounding" | "Lookup_n-D" => {
            let (formula, pins) = Formula::parse(kind, p, bindings)?;
            (Op::Formula(formula), pins)
        }
        "Inport" => (
            Op::Constant(bindings[format!("In:{name}")].as_f64().unwrap_or(input)),
            0,
        ),
        "DiscretePulseGenerator" | "PulseGenerator" => {
            (Op::Pulse(Pulse::parse(p, bindings, step)?), 0)
        }
        "Ramp" => (
            Op::Ramp(
                num("start", 0.)?,
                num("slope", 1.)?,
                num("InitialOutput", 0.)?,
            ),
            0,
        ),
        "Constant" => (Op::Constant(num("Value", 1.)?), 0),
        "Clock" => (Op::Clock, 0),
        "Step" => (
            Op::Step(
                {
                    let t = num("Time", 1.)?;
                    if discrete {
                        ((t / period - 1e-10).ceil() * period).max(0.)
                    } else {
                        t
                    }
                },
                num("Before", 0.)?,
                num("After", 1.)?,
            ),
            0,
        ),
        "SignalGenerator" => {
            let omega = num("Frequency", 1.)?
                * match prop("Units").unwrap_or("rad/sec") {
                    "rad/sec" => 1.,
                    "Hertz" => std::f64::consts::TAU,
                    _ => return Err("Unité de fréquence inconnue".into()),
                };
            let gain = num("Amplitude", 1.)?;
            if !omega.is_finite() || omega <= 0. {
                return Err("Fréquence positive attendue".into());
            }
            let op = match prop("WaveForm").unwrap_or("sine") {
                "sine" => Op::Sine(gain, omega, 0., 0.),
                "square" => Op::Square(gain, std::f64::consts::PI / omega),
                _ => return Err("Générateur sinusoïdal ou carré attendu".into()),
            };
            (op, 0)
        }
        "Sin" | "SineWave" => (
            Op::Sine(
                num("Amplitude", 1.)?,
                num("Frequency", 1.)?,
                num("Phase", 0.)?,
                num("Bias", 0.)?,
            ),
            0,
        ),
        "DeadZone" => {
            let lo = num("LowerValue", -0.5)?;
            let hi = num("UpperValue", 0.5)?;
            if lo > hi {
                return Err("Seuils de zone morte inversés".into());
            }
            (Op::DeadZone(lo, hi), 1)
        }
        "Saturate" => {
            let lo = num("LowerLimit", -0.5)?;
            let hi = num("UpperLimit", 0.5)?;
            if lo > hi {
                return Err("Limites de saturation inversées".into());
            }
            (Op::Saturate(lo, hi), 1)
        }
        "AveragedHBridge" | "AveragedBuck" => {
            let bus = num("DCBus", 24.)?;
            if !bus.is_finite() || bus <= 0. {
                return Err("Tension de bus positive attendue".into());
            }
            (
                Op::Converter(bus, if kind == "AveragedBuck" { 0. } else { -1. }),
                1,
            )
        }
        "PWMBridge" | "PWMBuck" => (
            Op::Pwm(drives::Pwm::new(
                num("DCBus", 24.)?,
                num("SwitchingFrequency", 10.)?,
                step,
                kind == "PWMBridge",
            )?),
            1,
        ),
        "PMSM" => (
            Op::Motor(drives::Motor::new(
                num,
                prop("MotorOutput").unwrap_or("speed"),
                state,
            )?),
            3,
        ),
        "DCMotor" | "LoadedDCMotor" => {
            let r = num("ArmatureR", 1.)?;
            let l = num("ArmatureL", 0.1)?;
            let j = num("Inertia", 0.01)?;
            let k = num("MotorK", 0.1)?;
            let f = num("Friction", 0.01)?;
            let x0 = [num("InitialCurrent", 0.)?, num("InitialSpeed", 0.)?];
            if [r, l, j, k].iter().any(|&v| v <= 0. || !v.is_finite())
                || f < 0.
                || !f.is_finite()
                || x0.iter().any(|v| !v.is_finite())
            {
                return Err("Paramètres du moteur CC invalides".into());
            }
            // SI, x = [armature current, angular velocity].
            let loaded = kind == "LoadedDCMotor";
            let output = match prop("MotorOutput").unwrap_or("speed") {
                "current" => [1., 0.],
                "speed" => [0., 1.],
                "torque" if loaded => [k, 0.],
                "backEmf" if loaded => [0., k],
                _ => return Err("Sortie moteur inconnue".into()),
            };
            let a = [[-r / l, -k / l], [k / j, -f / j]];
            let sys = State::from_matrices(
                Matrix::new(2, 2, |i, j| a[i][j])?,
                Matrix::new(2, 1, |i, _| if i == 0 { 1. / l } else { 0. })?,
                Matrix::new(1, 2, |_, i| output[i])?,
                0.,
            )?;
            let start = state.len();
            state.extend(x0);
            (
                Op::Dynamic {
                    sys,
                    start,
                    stride: 0,
                    held: 0.,
                    load: loaded.then_some(1. / j),
                },
                if loaded { 2 } else { 1 },
            )
        }
        "Gain" => (Op::Gain(num("Gain", 1.)?), 1),
        "UnaryMinus" => (Op::Gain(-1.), 1),
        "Sum" | "Add" => {
            let signs = prop("Inputs").unwrap_or("++").trim();
            let weights = if let Ok(n) = signs.parse::<usize>() {
                if !(1..=32).contains(&n) {
                    return Err("Somme de 1 à 32 entrées scalaires attendue".into());
                }
                vec![1.; n]
            } else {
                signs
                    .chars()
                    .filter(|&c| c != '|')
                    .map(|c| match c {
                        '+' => Ok(1.),
                        '-' => Ok(-1.),
                        _ => Err("Signes + et − attendus"),
                    })
                    .collect::<std::result::Result<Vec<_>, _>>()?
            };
            let n = weights.len();
            if !(1..=32).contains(&n) {
                return Err("Nombre d’entrées invalide".into());
            }
            (Op::Sum(weights), n)
        }
        "StateSpace"
        | "DiscreteStateSpace"
        | "Integrator"
        | "ContinuousLTI"
        | "ZeroPole"
        | "DiscreteZeroPole"
        | "TransferFcn"
        | "DiscreteTransferFcn"
        | "UnitDelay"
        | "ZeroOrderHold"
        | "DiscreteDerivative"
        | "DiscreteIntegrator"
        | "PIDController"
        | "DiscretePIDController"
        | "PID" => {
            let start = state.len();
            let tf = |a, b| Transfer::new(a, b).map(State::companion);
            let sys = match kind {
                "StateSpace" | "DiscreteStateSpace" => State::from_matrices(
                    state_matrix(prop("A").unwrap_or("1"), bindings)?,
                    state_matrix(prop("B").unwrap_or("1"), bindings)?,
                    state_matrix(prop("C").unwrap_or("1"), bindings)?,
                    num("D", 0.)?,
                )?,
                "ContinuousLTI" => {
                    State::companion(transfer_expression(prop("sys").unwrap_or(""), bindings)?)
                }
                "ZeroPole" | "DiscreteZeroPole" => {
                    if kind == "ZeroPole" && discrete {
                        return Err("Zero-Pole continu attendu".into());
                    }
                    State::companion(zero_pole(
                        prop("Zeros").unwrap_or("[1]"),
                        prop("Poles").unwrap_or(if discrete { "[0 0.5]" } else { "[0 -1]" }),
                        prop("Gain").unwrap_or("1"),
                        bindings,
                    )?)
                }
                "Integrator" => tf(vec![1.], vec![1., 0.])?,
                "UnitDelay" => tf(vec![1.], vec![1., 0.])?,
                "ZeroOrderHold" => tf(vec![1.], vec![1.])?,
                "DiscreteDerivative" => {
                    let k = num("gainval", 1.)? / period;
                    tf(vec![k, -k], vec![1., 0.])?
                }
                "DiscreteIntegrator" => {
                    let k = num("gainval", 1.)? * period;
                    let fraction = theta("IntegratorMethod")?;
                    State::from_matrices(
                        Matrix::scalar(1.),
                        Matrix::scalar(k),
                        Matrix::scalar(1.),
                        fraction * k,
                    )?
                }
                "PIDController" | "DiscretePIDController" | "PID" => {
                    if prop("Form").is_some_and(|s| s != "Parallel")
                        || num("InitialConditionForIntegrator", 0.)? != 0.
                        || num("InitialConditionForFilter", 0.)? != 0.
                    {
                        return Err("PID parallèle à états initiaux nuls attendu".into());
                    }
                    let controller = prop("Controller").unwrap_or("PID");
                    if !matches!(controller, "P" | "I" | "PI" | "PD" | "PID") {
                        return Err("Type PID non pris en charge".into());
                    }
                    let coefficient = |key: &str, default| {
                        if controller.contains(key) {
                            num(key, default)
                        } else {
                            Ok(0.)
                        }
                    };
                    let n = num("N", 100.)?;
                    if n <= 0. {
                        return Err("Coefficient de filtre N positif attendu".into());
                    }
                    let (p, i, d) = (
                        coefficient("P", 1.)?,
                        coefficient("I", 0.)?,
                        coefficient("D", 0.)?,
                    );
                    if discrete {
                        State::sampled_pid(
                            p,
                            i,
                            d,
                            n,
                            period,
                            theta("IntegratorMethod")?,
                            theta("FilterMethod")?,
                        )
                    } else {
                        let (a, b) = linear::pid(p, i, d, 1. / n, 0.)?;
                        tf(linear::trim(a), linear::trim(b))?
                    }
                }
                _ => tf(
                    coefficients(prop("Numerator").unwrap_or("[1]"), bindings)?,
                    coefficients(prop("Denominator").unwrap_or("[1 1]"), bindings)?,
                )?,
            };
            let n = sys.order();
            let initial = prop("InitialCondition")
                .or_else(|| prop("InitialStates"))
                .or_else(|| prop("X0"))
                .unwrap_or("0");
            let initial = if matches!(kind, "StateSpace" | "DiscreteStateSpace") {
                let m = state_matrix(initial, bindings)?;
                if m.cols.min(m.rows) != 1 {
                    return Err("Vecteur initial attendu".into());
                }
                m.real_data()?
            } else if initial.trim().starts_with('[') {
                vector(&initial.replace(';', " "))?
            } else {
                vec![scalar(initial, bindings)?]
            };
            if initial.len() != 1 && initial.len() != n {
                return Err("Dimension de l’état initial incorrecte".into());
            }
            for i in 0..n {
                state.push(initial[if initial.len() == 1 { 0 } else { i }])
            }
            (
                Op::Dynamic {
                    sys,
                    start,
                    stride,
                    held: 0.,
                    load: None,
                },
                1,
            )
        }
        "Scope" | "ToWorkspace" | "Outport" => {
            let count = prop("NumInputPorts")
                .unwrap_or("1")
                .parse::<usize>()
                .map_err(|_| "Nombre de ports Scope invalide")?;
            if !(1..=16).contains(&count) {
                return Err("Scope limité à 16 ports".into());
            }
            (Op::Sink, count)
        }
        "Terminator" => (Op::Sink, 1),
        _ => return Err(format!("Bloc {kind} non pris en charge par le simulateur")),
    };
    let log_stride = if kind == "ToWorkspace" {
        let factor = prop("Decimation")
            .unwrap_or("1")
            .parse::<usize>()
            .ok()
            .filter(|v| (1..=20001).contains(v))
            .ok_or("Décimation incorrecte")?;
        stride.max(1).saturating_mul(factor).min(20001)
    } else {
        1
    };
    Ok(Block {
        log_stride,
        op,
        inputs: vec![usize::MAX; n],
        name,
    })
}

pub(crate) fn endpoint<'a>(s: &'a str, direction: &str) -> Result<(&'a str, usize)> {
    if let Some((id, suffix)) = s.rsplit_once('#') {
        let port = suffix
            .strip_prefix(direction)
            .and_then(|v| v.parse::<usize>().ok())
            .and_then(|v| v.checked_sub(1))
            .ok_or("Port non numérique ou de sens incorrect")?;
        Ok((id, port))
    } else {
        Ok((s, 0))
    }
}

mod conditional;
mod coupled;
mod drives;
struct Network {
    conditional: Option<conditional::Controls>,
    blocks: Vec<Block>,
    order: Vec<usize>,
    values: Vec<f64>,
    independent: Option<Vec<usize>>,
    coupled: Option<coupled::Plan>,
    implicit: Option<crate::stiff::Linear>,
}

// Only re-use inputs proven constant through the dependency graph. A
// time-varying source or feedback must recompute signals at each stage.
fn independent_linear(blocks: &[Block], order: &[usize]) -> Option<Vec<usize>> {
    let mut fixed = vec![false; blocks.len()];
    let mut systems = vec![];
    for &i in order {
        let b = &blocks[i];
        match b.op {
            Op::Constant(_) => fixed[i] = true,
            Op::Gain(_)
            | Op::Converter(..)
            | Op::Saturate(..)
            | Op::DeadZone(..)
            | Op::Sum(_)
            | Op::Formula(_) => {
                fixed[i] = b.inputs.iter().all(|&src| fixed[src]);
            }
            Op::Dynamic { stride: 0, .. } => systems.push(i),
            Op::Sink | Op::Stop => (),
            _ => return None,
        }
    }
    systems
        .iter()
        .all(|&i| blocks[i].inputs.iter().all(|&src| fixed[src]))
        .then_some(systems)
}

fn linear_rhs(b: &Block, v: &[f64], state: &[f64], dx: &mut [f64]) {
    if let Op::Dynamic {
        sys,
        start,
        stride: 0,
        load,
        ..
    } = &b.op
    {
        sys.derivative(&state[*start..], v[b.inputs[0]], &mut dx[*start..]);
        if let Some(inverse_inertia) = load {
            dx[*start + 1] -= inverse_inertia * v[b.inputs[1]];
        }
    }
}
impl Network {
    fn new(sys: &Value, state: &mut Vec<f64>, input: f64, step: f64) -> Result<Self> {
        let raw = sys["blocks"].as_array().ok_or("Blocs absents")?;
        let links = sys["links"].as_array().ok_or("Connexions absentes")?;
        if raw.is_empty() || raw.len() > 256 || links.len() > 1024 {
            return Err("Limite de 256 blocs et 1024 connexions".into());
        }
        let mut ids = BTreeMap::new();
        let mut blocks = Vec::new();
        for (i, b) in raw.iter().enumerate() {
            let id = b["id"].as_str().ok_or("Identifiant absent")?;
            if id.is_empty() || ids.insert(id, i).is_some() {
                return Err("Identifiant vide ou dupliqué".into());
            }
            blocks.push(
                parse(b, &sys["bindings"], state, input, step)
                    .map_err(|e| format!("{} · {e}", b["name"].as_str().unwrap_or(id)))?,
            );
        }
        let mut successors = vec![Vec::new(); blocks.len()];
        let mut degree = vec![0usize; blocks.len()];
        for link in links {
            if link["physical"] == true {
                return Err("Liaisons physiques non prises en charge".into());
            }
            let (src, port) = endpoint(link["from"].as_str().ok_or("Source absente")?, "out:")?;
            let (dst, pin) = endpoint(link["to"].as_str().ok_or("Destination absente")?, "in:")?;
            let a = *ids.get(src).ok_or("Source inconnue")?;
            let b = *ids.get(dst).ok_or("Destination inconnue")?;
            if let Op::Vector(ref values) = blocks[a].op {
                match blocks[b].op {
                    Op::Select(index, width)
                        if index < values.len() && (width == 0 || width == values.len()) => {}
                    _ => {
                        return Err(
                            "Entrée vectorielle attendue directement sur un Selector compatible"
                                .into(),
                        )
                    }
                }
            } else if matches!(blocks[b].op, Op::Select(..)) {
                return Err("Selector attend une entrée vectorielle".into());
            }
            if let Op::Delay(ref q) = blocks[b].op {
                if pin == 1 && !matches!(blocks[a].op,Op::Constant(n) if n==q.len() as f64) {
                    return Err(
                        "Le port de retard doit recevoir une constante égale à DelayLength".into(),
                    );
                }
            }
            if port != 0 || matches!(blocks[a].op, Op::Sink | Op::Stop) {
                return Err("Port de sortie invalide".into());
            }
            let slot = blocks[b]
                .inputs
                .get_mut(pin)
                .ok_or("Port d’entrée invalide")?;
            if *slot != usize::MAX {
                return Err("Plusieurs sources sur la même entrée".into());
            }
            *slot = a;
            if blocks[b].feedthrough() {
                successors[a].push(b);
                degree[b] += 1
            }
        }
        let conditional = conditional::Controls::compile(
            raw,
            &ids,
            &blocks,
            state,
            &sys["bindings"],
            &mut successors,
            &mut degree,
        )?;
        // Explicit sample periods are inherited by the first-order hold from its source.
        for i in 0..blocks.len() {
            if matches!(blocks[i].op, Op::LinearHold { .. }) {
                let source = blocks
                    .get(blocks[i].inputs[0])
                    .ok_or("Entrée de maintien non reliée")?;
                let period = match &source.op {
                    Op::SampledSource(_, k, _)
                    | Op::DigitalClock(k, _)
                    | Op::Dynamic { stride: k, .. }
                        if *k > 0 =>
                    {
                        *k
                    }
                    _ => {
                        return Err(
                            "Maintien d’ordre un sur une source échantillonnée attendu".into()
                        )
                    }
                };
                if let Op::LinearHold { stride, .. } = &mut blocks[i].op {
                    *stride = period
                }
            }
        }
        let mut ready = VecDeque::new();
        for (i, b) in blocks.iter().enumerate() {
            if b.inputs.contains(&usize::MAX) {
                return Err(format!("{} · entrée non connectée", b.name));
            }
            if degree[i] == 0 {
                ready.push_back(i)
            }
        }
        let mut order = vec![];
        while let Some(i) = ready.pop_front() {
            order.push(i);
            for &j in &successors[i] {
                degree[j] -= 1;
                if degree[j] == 0 {
                    ready.push_back(j)
                }
            }
        }
        if order.len() != blocks.len() {
            return Err(
                "Boucle algébrique sans état. Ajoutez une dynamique ou corrigez les connexions."
                    .into(),
            );
        }
        let independent = if conditional.is_none() {
            independent_linear(&blocks, &order)
        } else {
            None
        };
        let stiff = sys["solver"] == "stiff";
        let coupled = if (independent.is_none() || stiff) && conditional.is_none() {
            coupled::Plan::compile(&blocks, &order)
        } else {
            None
        };
        let implicit = if stiff {
            coupled
                .as_ref()
                .and_then(|p| p.linear_solver(&blocks, state.len()))
        } else {
            None
        };
        Ok(Self {
            conditional,
            independent,
            coupled,
            implicit,
            order,
            values: vec![0.; blocks.len()],
            blocks,
        })
    }
    fn eval(&mut self, t: f64, event_time: f64, x: &[f64], tick: Option<usize>) {
        let v = &mut self.values;
        if let Some(plan) = &self.coupled {
            return plan.eval(&self.blocks, v, x, t, event_time);
        }
        for &i in &self.order {
            let Block { op, inputs, .. } = &self.blocks[i];
            let mut x = x;
            if let Some(c) = &mut self.conditional {
                if tick.is_none() && c.owner[i].is_some() {
                    v[i] = c.held[i];
                    continue;
                }
                if tick.is_some() {
                    let (active, frozen, restart) = c.owner[i].map_or((true, false, false), |k| {
                        let g = c.gates[k].as_ref().unwrap();
                        (g.active, g.frozen, g.restarting)
                    });
                    if let Some(gate) = &mut c.gates[i] {
                        gate.prepare(!active, restart);
                    }
                    if !active {
                        // During an ancestor pause the local clock does not run.
                        v[i] = if restart || (!frozen && c.reset_output[i]) {
                            c.initial_output[i]
                        } else {
                            c.held[i]
                        };
                        continue;
                    }
                    if restart {
                        x = &c.initial_state;
                    }
                }
            }
            v[i] = match op {
                Op::SampledSource(s, stride, held) => {
                    if tick.is_some_and(|k| k % stride == 0) {
                        s.at(t, event_time)
                    } else {
                        *held
                    }
                }
                Op::Backlash { half, last } => {
                    let u = v[inputs[0]];
                    if u.is_finite() {
                        last.clamp(u - half, u + half)
                    } else {
                        u
                    }
                }
                Op::Transport {
                    delay,
                    initial,
                    history,
                } => {
                    // Only committed grid points enter the history. Adaptive trial steps are read-only.
                    let at = t - delay;
                    if at < -1e-12 * delay || history.is_empty() {
                        *initial
                    } else {
                        let j = history.partition_point(|(time, _)| *time <= at);
                        if j == 0 {
                            history[0].1
                        } else if j == history.len() {
                            history[j - 1].1
                        } else {
                            let (a, x) = history[j - 1];
                            let (b, y) = history[j];
                            x + (y - x) * ((at - a) / (b - a))
                        }
                    }
                }
                Op::Relay {
                    locate,
                    on,
                    off,
                    low,
                    high,
                    active,
                } => {
                    let u = v[inputs[0]];
                    // A trial stage must see a single branch, even for the
                    // perturbed states used to evaluate a Newton Jacobian.
                    let locked = *locate && tick.is_none() && self.conditional.is_none();
                    let enabled = if locked {
                        *active
                    } else {
                        relay::next(u, *active, *on, *off)
                    };
                    if enabled {
                        *high
                    } else {
                        *low
                    }
                }
                Op::Slew {
                    rising,
                    falling,
                    previous,
                } => {
                    let u = v[inputs[0]];
                    if let Some((at, y)) = previous {
                        let h = (t - at).max(0.);
                        u.clamp(y + falling * h, y + rising * h)
                    } else {
                        u
                    }
                }
                Op::Machine(m) => m.output(v[inputs[0]], tick),
                Op::Formula(f) => f.apply(inputs, v),
                Op::Limited(pi) => pi.output(inputs, v, x, tick),
                Op::Delay(q) => q.front().copied().unwrap_or_else(|| v[inputs[0]]),
                Op::DigitalClock(stride, held) => {
                    if tick.is_some_and(|k| k % stride == 0) {
                        t
                    } else {
                        *held
                    }
                }
                Op::Vector(_) | Op::Stop => 0.,
                Op::Select(j, _) => match &self.blocks[inputs[0]].op {
                    Op::Vector(data) => data[*j],
                    _ => unreachable!(),
                },
                Op::Constant(n) => *n,
                Op::Signal(s) => s.at(t, event_time),
                Op::Clock => t,
                Op::Pulse(p) => p.at(event_time),
                Op::Ramp(start, slope, initial) => initial + slope * (t - start).max(0.),
                Op::Step(time, before, after) => {
                    if event_time < *time {
                        *before
                    } else {
                        *after
                    }
                }
                Op::Square(gain, half) => {
                    if (event_time / half + 1e-12).floor() % 2. == 0. {
                        *gain
                    } else {
                        -*gain
                    }
                }
                Op::Sine(a, w, p, b) => a * (w * t + p).sin() + b,
                Op::DeadZone(lo, hi) => {
                    let u = v[inputs[0]];
                    u - u.clamp(*lo, *hi)
                }
                Op::Saturate(lo, hi) => v[inputs[0]].clamp(*lo, *hi),
                Op::Pwm(pwm) => pwm.output(tick, v[inputs[0]]),
                Op::Motor(motor) => motor.output(x),
                Op::Converter(bus, min) => bus * v[inputs[0]].clamp(*min, 1.),
                Op::Gain(g) => v[inputs[0]] * g,
                Op::Sum(weights) => weights.iter().zip(inputs).map(|(s, &j)| s * v[j]).sum(),
                Op::Dynamic {
                    sys,
                    start,
                    stride,
                    held,
                    ..
                } => {
                    if *stride != 0 && !tick.is_some_and(|i| i % stride == 0) {
                        *held
                    } else {
                        sys.output(
                            &x[*start..],
                            if sys.direct == 0. { 0. } else { v[inputs[0]] },
                        )
                    }
                }
                Op::Bounded { start, low, high } => x[*start].clamp(*low, *high),
                Op::ContinuousPi {
                    start,
                    kp,
                    low,
                    high,
                    state_low,
                    state_high,
                    ..
                } => (kp * v[inputs[0]] + x[*start].clamp(*state_low, *state_high))
                    .clamp(*low, *high),
                Op::LinearHold {
                    previous,
                    initial,
                    slope,
                    ..
                } => previous.map_or(*initial, |(at, y)| y + slope * (t - at)),
                Op::Sink => 0.,
            };
            if let Some(c) = &mut self.conditional {
                if let (Some(gate), Some(_)) = (&mut c.gates[i], tick) {
                    gate.sample(v[i]);
                }
            }
        }
    }
    // All simultaneous updates use the same pre-update signal values.
    fn latch(&mut self, x: &mut [f64], tick: usize, t: f64) {
        let mut next = [0.; 16];
        for (i, b) in self.blocks.iter_mut().enumerate() {
            if let Some(c) = &mut self.conditional {
                if let Some(gate) = &mut c.gates[i] {
                    gate.commit(self.values[i]);
                }
                if let Some(k) = c.owner[i] {
                    c.held[i] = self.values[i];
                    let gate = c.gates[k].as_ref().unwrap();
                    if gate.restarting {
                        if let Op::Dynamic { start, ref sys, .. } = b.op {
                            let range = start..start + sys.order();
                            x[range.clone()].copy_from_slice(&c.initial_state[range]);
                        }
                    }
                    if !gate.active {
                        continue;
                    }
                }
            }
            match &mut b.op {
                Op::LinearHold {
                    previous,
                    slope,
                    stride,
                    ..
                } if tick.is_multiple_of(*stride) => {
                    let u = self.values[b.inputs[0]];
                    if let Some((at, y)) = previous {
                        *slope = (u - *y) / (t - *at)
                    }
                    *previous = Some((t, u));
                }
                Op::SampledSource(_, _, held) => *held = self.values[i],
                Op::Backlash { last, .. } => *last = self.values[i],
                Op::Transport { delay, history, .. } => {
                    while history.len() > 1 && history[1].0 <= t - *delay {
                        history.pop_front();
                    }
                    history.push_back((t, self.values[b.inputs[0]]));
                }
                Op::Relay {
                    active, on, off, ..
                } => {
                    let u = self.values[b.inputs[0]];
                    *active = relay::next(u, *active, *on, *off)
                }
                Op::Slew { previous, .. } => *previous = Some((t, self.values[i])),
                Op::Pwm(pwm) => pwm.commit(tick, self.values[b.inputs[0]], self.values[i]),
                Op::Machine(m) => m.latch(self.values[b.inputs[0]], tick),
                Op::Limited(pi) if tick.is_multiple_of(pi.stride) => {
                    pi.update(&b.inputs, &self.values, x, self.values[i])
                }
                Op::DigitalClock(stride, held) if tick.is_multiple_of(*stride) => {
                    *held = self.values[i]
                }
                Op::Delay(q) if !q.is_empty() => {
                    q.pop_front();
                    q.push_back(self.values[b.inputs[0]]);
                }
                _ => {}
            }
            if let Op::Dynamic {
                sys,
                start,
                stride,
                held,
                ..
            } = &mut b.op
            {
                if *stride != 0 && tick.is_multiple_of(*stride) {
                    *held = self.values[i];
                    let state = &mut x[*start..*start + sys.order()];
                    sys.derivative(state, self.values[b.inputs[0]], &mut next);
                    state.copy_from_slice(&next[..sys.order()]);
                }
            }
        }
    }
    fn step(&mut self, x: &mut [f64], t: f64, end: f64, stiff: bool) -> Result<()> {
        self.interval(x, t, end, stiff, false)
    }
    fn interval(
        &mut self,
        x: &mut [f64],
        t: f64,
        end: f64,
        stiff: bool,
        sampled_start: bool,
    ) -> Result<()> {
        let h = end - t;
        if let (Some(plan), Some(solver)) = (&self.coupled, &mut self.implicit) {
            let event = t + h / 2.;
            return solver.step(x, t, end, |at, state, dx| {
                plan.eval(&self.blocks, &mut self.values, state, at, event);
                plan.rhs(&self.blocks, &self.values, state, dx);
                Ok(())
            });
        }
        if !stiff {
            if let Some(plan) = &self.coupled {
                let event = t + h / 2.;
                return advance(x, h, |fraction, state, dx| {
                    // A fixed-grid continuous plan does not latch discrete state.
                    // Reuse only the right-limit sample, never an intermediate
                    // stage, adaptive trial, or a discontinuity inside a step.
                    if !sampled_start || fraction != 0. {
                        plan.eval(
                            &self.blocks,
                            &mut self.values,
                            state,
                            t + fraction * h,
                            event,
                        );
                    }
                    plan.rhs(&self.blocks, &self.values, state, dx);
                });
            }
            if let Some(indices) = &self.independent {
                // Grid evaluation at t=0 populated every invariant input.
                // Integrate each uncoupled system with the original RK4
                // operations and arithmetic order, including adaptive trials.
                if indices.is_empty() {
                    return Ok(());
                }
                return advance(x, h, |_, state, dx| {
                    for &i in indices {
                        linear_rhs(&self.blocks[i], &self.values, state, dx);
                    }
                });
            }
        }
        let mut derivative = |at: f64, state: &[f64], dx: &mut [f64]| {
            self.eval(at, t + h / 2., state, None);
            for b in &self.blocks {
                if matches!(b.op, Op::Dynamic { .. }) {
                    linear_rhs(b, &self.values, state, dx);
                } else if let Op::Motor(motor) = &b.op {
                    motor.derivative(state, [0, 1, 2].map(|i| self.values[b.inputs[i]]), dx);
                } else if let Op::Bounded { start, .. } = b.op {
                    dx[start] = self.values[b.inputs[0]];
                } else if let Op::ContinuousPi {
                    start,
                    kp,
                    ki,
                    low,
                    high,
                    feedback,
                    state_low,
                    state_high,
                } = b.op
                {
                    let error = self.values[b.inputs[0]];
                    let raw = kp * error + state[start].clamp(state_low, state_high);
                    let rate = ki * error;
                    dx[start] = match feedback {
                        Some(k) => rate + k * (raw.clamp(low, high) - raw),
                        None if (raw >= high && rate > 0.) || (raw <= low && rate < 0.) => 0.,
                        None => rate,
                    };
                }
            }
        };
        if stiff {
            crate::stiff::step_into(x, t, end, &mut |at, state, dx| {
                derivative(at, state, dx);
                Ok(())
            })
        } else {
            advance(x, h, |fraction, state, dx| {
                derivative(t + fraction * h, state, dx)
            })
        }?;
        // Project after each accepted solver interval. Trial states never change the network.
        for b in &self.blocks {
            if let Op::Bounded { start, low, high }
            | Op::ContinuousPi {
                start,
                state_low: low,
                state_high: high,
                ..
            } = b.op
            {
                x[start] = x[start].clamp(low, high)
            }
        }
        Ok(())
    }
}

pub fn simulate(system: &Value, duration: f64, step: f64, input: f64) -> Result<Value> {
    simulate_into(system, duration, step, input, None)
}

pub(crate) fn simulate_into(
    system: &Value,
    duration: f64,
    step: f64,
    input: f64,
    mut columns: Option<&mut Vec<Vec<f64>>>,
) -> Result<Value> {
    if !duration.is_finite()
        || !step.is_finite()
        || !input.is_finite()
        || duration <= 0.
        || step <= 0.
        || step > duration
        || duration / step > 20000.
    {
        return Err("Durée et pas positifs attendus, 1 à 20 000 pas".into());
    }
    if let Some(error) = system["expansionError"].as_str() {
        return Err(error.to_string());
    }
    if system["expanded"].is_object() {
        let mut flat = system["expanded"].clone();
        flat["bindings"] = system["bindings"].clone();
        flat["solver"] = system["solver"].clone();
        return simulate_into(&flat, duration, step, input, columns);
    }
    let mut time = Vec::with_capacity((duration / step).ceil() as usize + 1);
    time.push(0.);
    for i in 1..(duration / step).ceil() as usize {
        let t = i as f64 * step;
        if t < duration {
            time.push(t)
        }
    }
    time.push(duration);
    if system["links"]
        .as_array()
        .is_some_and(|links| links.iter().any(|l| l["physical"] == true))
    {
        return crate::electrical::simulate(system, &time, step, input);
    }
    if let Some(flat) = routes::expand(system)? {
        return simulate_into(&flat, duration, step, input, columns);
    }
    let mut x = vec![];
    let mut model = Network::new(system, &mut x, input, step)?;
    // External initial states may depend on feedthrough blocks, but must not depend
    // on other externally initialized states. Refuse ambiguous initialization loops.
    if model
        .blocks
        .iter()
        .any(|b| matches!(b.op, Op::Bounded { .. }) && b.inputs.len() == 2)
    {
        let mut depends = vec![false; model.blocks.len()];
        for &idx in &model.order {
            let b = &model.blocks[idx];
            depends[idx] = matches!(b.op, Op::Bounded { .. }) && b.inputs.len() == 2
                || b.feedthrough() && b.inputs.iter().any(|&src| depends[src]);
        }
        model.eval(0., 0., &x, Some(0));
        for b in &model.blocks {
            if let Op::Bounded { start, low, high } = b.op {
                if let Some(&src) = b.inputs.get(1) {
                    let u = model.values[src];
                    if depends[src] || !u.is_finite() || !(low..=high).contains(&u) {
                        return Err("Initialisation externe ambiguë ou hors limites".into());
                    }
                    x[start] = u;
                }
            }
        }
    }
    let mut signals = vec![];
    let mut strides = BTreeMap::new();
    let mut events = vec![];
    for (i, b) in model.blocks.iter().enumerate() {
        if let Op::Signal(ref signal) = b.op {
            events.extend(
                signal
                    .points
                    .iter()
                    .map(|p| p.0)
                    .filter(|t| *t > 0. && *t < duration),
            );
            if events.len() > 20000 {
                return Err("Trop de ruptures dans les signaux".into());
            }
        }
        if let Op::Pulse(p) = b.op {
            p.events(duration, &mut events)?;
        }
        if let Op::Square(_, half) = b.op {
            let transitions = (duration / half).floor();
            if transitions > 20000. || events.len() + transitions as usize > 20000 {
                return Err("Trop de transitions du générateur".into());
            }
            events.extend(
                (1..=transitions as usize)
                    .map(|k| k as f64 * half)
                    .filter(|v| *v < duration),
            );
        }
        if let Op::Step(t, _, _) | Op::Ramp(t, _, _) = b.op {
            if t > 0. && t < duration {
                events.push(t)
            }
        }
        let kind = &system["blocks"][i]["type"];
        if matches!(kind.as_str(), Some("Scope" | "Outport" | "ToWorkspace")) {
            let label = if kind == "ToWorkspace" {
                let key = signal_name(&system["blocks"][i]);
                if strides.insert(key, b.log_stride).is_some() {
                    return Err(format!("Destination To Workspace dupliquée · {key}"));
                }
                format!("Workspace · {}", signal_name(&system["blocks"][i]))
            } else {
                b.name.clone()
            };
            for (j, &source) in b.inputs.iter().enumerate() {
                let var =
                    (kind == "ToWorkspace").then(|| signal_name(&system["blocks"][i]).to_owned());
                signals.push((label.clone(), j + 1, source, Vec::new(), var));
            }
        }
    }
    if signals.is_empty() {
        // Block probes are read-only and do not alter the signal graph.
        for (i, b) in model.blocks.iter().enumerate() {
            if matches!(
                b.op,
                Op::Motor(_) | Op::Dynamic { .. } | Op::Bounded { .. } | Op::ContinuousPi { .. }
            ) {
                signals.push(("Sonde".to_owned(), signals.len() + 1, i, Vec::new(), None));
            }
        }
    }
    if signals.is_empty() || signals.len() > 16 {
        return Err("Reliez 1 à 16 signaux à un Scope ou Outport".into());
    }
    for (_, _, _, values, _) in &mut signals {
        values.reserve_exact(time.len());
    }
    let mut relays =
        relay::Locator::new(&model, x.len(), duration, &mut events, &system["solver"])?;
    events.sort_by(f64::total_cmp);
    events.dedup();
    let mut event = 0;
    let mut start = 0.;
    let stiff = system["solver"] == "stiff";
    if stiff && x.len().saturating_mul(x.len()).saturating_mul(time.len()) > 2_000_000 {
        return Err("Trop de calculs implicites. Augmentez le pas.".into());
    }
    let adaptive = system["solver"] == "adaptive";
    let mut solver = crate::adaptive::Integrator::new(4);
    let stops: Vec<_> = model
        .blocks
        .iter()
        .filter(|b| matches!(b.op, Op::Stop))
        .map(|b| b.inputs[0])
        .collect();
    let mut count = 0;
    for (sample, &t) in time.iter().enumerate() {
        let sampled = start;
        let mut integrate = |from, to| {
            if let Some(locator) = &mut relays {
                locator.advance(&mut model, &mut x, from, to, &mut solver)
            } else if adaptive && !x.is_empty() {
                solver.advance(
                    &mut x,
                    from,
                    to,
                    |state, a, b| model.step(state, a, b, false),
                    |v| *v,
                )
            } else {
                // If rounding moves the midpoint onto the next discontinuity,
                // retain the original event-side selection.
                model.interval(
                    &mut x,
                    from,
                    to,
                    stiff,
                    from == sampled && from + (to - from) / 2. < to,
                )
            }
        };
        // Split each interval at discontinuities, sample the right limit.
        while event < events.len() && events[event] <= t {
            let at = events[event];
            if start < at {
                integrate(start, at)?
            }
            start = at;
            event += 1;
        }
        if t > start {
            integrate(start, t)?
        }
        start = t;
        let tick = ((t / step - sample as f64).abs() < 1e-8).then_some(sample);
        model.eval(t, t, &x, tick);
        if let Some(i) = tick.filter(|_| model.independent.is_none() && model.coupled.is_none()) {
            model.latch(&mut x, i, t)
        }
        if !model.values.iter().chain(&x).all(|v| v.is_finite()) {
            return Err("Signal non fini. Vérifiez le modèle et le pas.".into());
        }
        for (_, _, source, values, _) in &mut signals {
            values.push(model.values[*source])
        }
        count += 1;
        if stops.iter().any(|&i| model.values[i] != 0.) {
            break;
        }
    }
    time.truncate(count);
    // The binary path moves complete columns without constructing a JSON
    // value per sample. Keep the public simulate() representation unchanged.
    let time = if let Some(out) = &mut columns {
        out.push(time);
        Value::Null
    } else {
        json!(time)
    };
    let traces: Vec<_> = signals
        .into_iter()
        .map(|(scope, port, i, values, var)| {
            let mut tr = json!({"scope":scope,"port":port,"source":model.blocks[i].name});
            if let Some(out) = &mut columns {
                out.push(values);
            } else {
                tr["values"] = json!(values);
            }
            if let Some(name) = var {
                tr["variable"] = json!(name);
                tr["stride"] = json!(strides[&name.as_str()]);
                tr["gridStep"] = json!(step)
            }
            tr
        })
        .collect();
    let sampled = model.conditional.is_some()
        || model.blocks.iter().any(|b| {
            matches!(b.op, Op::Pwm(_))
                || matches!(b.op,Op::Dynamic{stride,..} if stride>0)
                || matches!(
                    b.op,
                    Op::Relay { .. }
                        | Op::Slew { .. }
                        | Op::Machine(_)
                        | Op::Limited(_)
                        | Op::Transport { .. }
                        | Op::Backlash { .. }
                        | Op::SampledSource(..)
                        | Op::LinearHold { .. }
                        | Op::DigitalClock(..)
                        | Op::Delay(_)
                )
        });
    Ok(
        json!({"time":time,"traces":traces,"states":x.len(),"substeps":solver.accepted,"method":if stiff && !x.is_empty(){if sampled{"TR-BDF2 + échantillonnage"}else{"TR-BDF2"}}else if adaptive && !x.is_empty(){if sampled{"RK4 adaptatif + échantillonnage"}else{"RK4 adaptatif"}}else if sampled{"RK4 + échantillonnage"}else{"RK4"}}),
    )
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pulse {
    gain: f64,
    delay: f64,
    period: f64,
    width: f64,
}
impl Pulse {
    pub(crate) fn parse(p: &Value, bindings: &Value, step: f64) -> Result<Self> {
        let read = |key: &str, d: f64| {
            p[key]
                .as_str()
                .map(|s| scalar(s, bindings))
                .unwrap_or(Ok(d))
        };
        let mut period = read("Period", 10.)?;
        let mut delay = read("PhaseDelay", 0.)?;
        let mut width = read("PulseWidth", 5.)?;
        let gain = read("Amplitude", 1.)?;
        if period <= 0.
            || delay < 0.
            || width < 0.
            || p["TimeSource"]
                .as_str()
                .is_some_and(|s| s != "Use simulation time")
        {
            return Err("Période, largeur, délai ou horloge incorrects".into());
        }
        match p["PulseType"].as_str().unwrap_or("Time based") {
            "Time based" if width <= 100. => width = period * (width / 100.),
            "Sample based"
                if period.fract() == 0.
                    && delay.fract() == 0.
                    && width.fract() == 0.
                    && width <= period =>
            {
                let mut dt = read("SampleTime", 1.)?;
                if dt == -1. {
                    dt = step;
                }
                if dt <= 0.
                    || dt < step * (1. - 1e-9)
                    || ((dt / step).round() - dt / step).abs() > 1e-8
                {
                    return Err("Période d’échantillonnage incompatible".into());
                }
                period *= dt;
                delay *= dt;
                width *= dt;
            }
            _ => return Err("Paramètres du générateur d’impulsions invalides".into()),
        }
        if ![gain, period, delay, width].iter().all(|v| v.is_finite()) || period <= 0. {
            return Err("Impulsion non finie".into());
        }
        Ok(Self {
            gain,
            delay,
            period,
            width,
        })
    }
    pub(crate) fn at(&self, t: f64) -> f64 {
        if self.width == 0. {
            return 0.;
        }
        let dt = t - self.delay;
        let tol = 8. * f64::EPSILON * t.abs().max(self.period);
        if dt < -tol {
            return 0.;
        }
        let phase = (dt + tol).rem_euclid(self.period);
        if phase < self.width {
            self.gain
        } else {
            0.
        }
    }
    pub(crate) fn events(self, duration: f64, out: &mut Vec<f64>) -> Result<()> {
        if self.delay >= duration || self.width == 0. {
            return Ok(());
        }
        if self.width == self.period {
            out.push(self.delay);
            return Ok(());
        }
        let cycles = ((duration - self.delay) / self.period).ceil();
        if cycles > 10000. || out.len() + 2 * cycles as usize > 20000 {
            return Err("Trop de fronts d’impulsion".into());
        }
        for i in 0..cycles as usize {
            let at = self.delay + i as f64 * self.period;
            for edge in [at, at + self.width] {
                if edge > 0. && edge < duration {
                    out.push(edge);
                }
            }
        }
        Ok(())
    }
}
