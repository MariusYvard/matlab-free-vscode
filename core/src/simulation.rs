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

mod frames;
pub(crate) use frames::FrameCache;
mod rk4;
pub(crate) use rk4::advance;
mod affine;
mod clocks;
mod events;
mod filter;
mod lookup;
mod machine;
mod operators;
mod relay;
mod routes;
mod vectors;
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
    Detector(events::Detector),
    Formula(Formula),
    Signal(operators::Signal),
    Vector(Vec<f64>),
    Select(usize, usize),
    DigitalClock(usize, f64),
    Delay(VecDeque<f64>, usize, f64),
    Limited(LimitedPi),
    Filter(Box<filter::Filter>),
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
    Affine(f64, Vec<f64>),
    LimitedAffine(f64, Vec<f64>, f64, f64, f64),
    BoundedLoop(std::sync::Arc<affine::Bounded>, usize),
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
    clock: clocks::Clock,
    offset: usize,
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
            | Op::Affine(..)
            | Op::LimitedAffine(..)
            | Op::BoundedLoop(..)
            | Op::Sum(_)
            | Op::Saturate(..)
            | Op::DeadZone(..)
            | Op::Formula(_)
            | Op::Limited(_)
            | Op::Filter(_)
            | Op::Machine(_)
            | Op::Detector(_) => true,
            Op::Delay(q, ..) => q.is_empty(),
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
        if let Some(raw) = b["params"]["coefs"]
            .as_str()
            .or_else(|| b["params"]["Coefs"].as_str())
        {
            if crate::script::valid_name(raw.trim()) && raw.trim() != "pi" {
                keys.insert(format!("Coeffs:{}", raw.trim()));
            } else {
                for term in terms(raw) {
                    if let Ok((_, names)) = crate::kernel::parameter(term, None) {
                        keys.extend(names);
                    }
                }
            }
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
            Some("StateSpace" | "DiscreteStateSpace" | "DiscreteFilter")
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
            "R0",
            "T0",
            "K_d",
            "tc",
            "resistance",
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
            "gain",
            "offset",
            "bias",
            "lowlimit",
            "uplimit",
            "upper_limit",
            "lower_limit",
            "vinit",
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
mod blocks;
use blocks::parse;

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
        let initial = state.len();
        for (i, b) in raw.iter().enumerate() {
            let id = b["id"].as_str().ok_or("Identifiant absent")?;
            if id.is_empty() || ids.insert(id, i).is_some() {
                return Err("Identifiant vide ou dupliqué".into());
            }
            blocks.push(
                parse(b, sys, state, input, step, 1)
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
                    Op::Filter(ref filter) if filter.vector_port(pin) => {}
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
            if let Op::Delay(ref q, ..) = blocks[b].op {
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
        }
        for b in &blocks {
            if b.inputs.contains(&usize::MAX) {
                return Err(format!("{} · entrée non connectée", b.name));
            }
        }
        let clocks = clocks::resolve(&blocks)?;
        if blocks
            .iter()
            .zip(&clocks)
            .any(|(b, &k)| b.clock.needs_period() && k.period > 1)
        {
            // Period-dependent realizations (derivative, integrator and PID)
            // must be rebuilt before topology and initial states are frozen.
            state.truncate(initial);
            for (i, b) in blocks.iter_mut().enumerate() {
                let k = if b.clock.needs_period() {
                    clocks[i].period.max(1)
                } else {
                    1
                };
                let mut parsed = parse(&raw[i], sys, state, input, step, k)
                    .map_err(|e| format!("{} · {e}", b.name))?;
                if b.clock.needs_period() {
                    parsed.offset = clocks[i].phase;
                }
                parsed.inputs = std::mem::take(&mut b.inputs);
                *b = parsed;
            }
        }
        for (i, b) in blocks.iter().enumerate() {
            if b.feedthrough() {
                for &src in &b.inputs {
                    successors[src].push(i);
                    degree[i] += 1;
                }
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
                    Op::Filter(f) => f.stride,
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
        for (i, _) in blocks.iter().enumerate() {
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
            if conditional.is_some() {
                return Err("Boucle algébrique dans un modèle conditionnel".into());
            }
            order = affine::resolve(&mut blocks, &successors)?;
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
            let mut restarting = false;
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
                        restarting = true;
                        x = &c.initial_state;
                    }
                }
            }
            let tick = tick.and_then(|k| k.checked_sub(self.blocks[i].offset));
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
                Op::Detector(d) => d.output(v[inputs[0]], tick, restarting),
                Op::Formula(f) => f.apply(inputs, v),
                Op::Limited(pi) => pi.output(inputs, v, x, tick),
                Op::Filter(f) => f.output(inputs, v, x, tick, restarting),
                Op::Delay(q, stride, held) => {
                    if tick.is_some_and(|k| k.is_multiple_of(*stride)) {
                        q.front().copied().unwrap_or_else(|| v[inputs[0]])
                    } else {
                        *held
                    }
                }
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
                Op::BoundedLoop(solver, slot) => solver.eval(*slot, inputs, v),
                Op::LimitedAffine(c, weights, divisor, lo, hi) => {
                    let u = weights
                        .iter()
                        .zip(inputs)
                        .fold(*c, |v0, (w, &j)| v0 + w * v[j]);
                    (u / divisor).clamp(*lo, *hi)
                }
                Op::Affine(c, weights) => weights
                    .iter()
                    .zip(inputs)
                    .fold(*c, |v0, (w, &j)| v0 + w * v[j]),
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
                        if let Op::Filter(ref mut f) = b.op {
                            f.restart(x);
                        }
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
            let Some(tick) = tick.checked_sub(b.offset) else {
                continue;
            };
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
                Op::Detector(d) => d.commit(self.values[b.inputs[0]], self.values[i], tick),
                Op::Limited(pi) if tick.is_multiple_of(pi.stride) => {
                    pi.update(&b.inputs, &self.values, x, self.values[i])
                }
                Op::Filter(f) if tick.is_multiple_of(f.stride) => {
                    f.update(&b.inputs, &self.values, x, self.values[i])
                }
                Op::DigitalClock(stride, held) if tick.is_multiple_of(*stride) => {
                    *held = self.values[i]
                }
                Op::Delay(q, stride, held) if tick.is_multiple_of(*stride) => {
                    *held = self.values[i];
                    if !q.is_empty() {
                        q.pop_front();
                        q.push_back(self.values[b.inputs[0]]);
                    }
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

mod driver;
pub use driver::simulate;
pub(crate) use driver::simulate_into;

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
