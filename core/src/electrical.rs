//! Modified nodal analysis for a bounded subset of linear electrical Foundation blocks.
//! Sharp step changes use the left limit during integration, then the right limit for observation.
use crate::{simulation::scalar, Result};
use nalgebra::{DMatrix, DVector};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

mod bldc;
mod energy;
mod foundation;
mod joule;
mod networks;
mod radiation;
mod thermal;
type Pin = Option<usize>;
#[derive(Clone, Copy)]
enum Drive {
    Fixed(f64),
    Step(f64, f64, f64),
    Ramp(f64, f64, f64),
    Sine(f64, f64, f64, f64),
    Pulse(crate::simulation::Pulse),
}
impl Drive {
    fn value(self, t: f64, event_time: f64) -> f64 {
        match self {
            Self::Fixed(value) => value,
            Self::Step(at, before, after) => {
                if event_time < at {
                    before
                } else {
                    after
                }
            }
            Self::Ramp(at, slope, initial) => initial + slope * (t - at).max(0.),
            Self::Sine(a, w, p, b) => a * (w * t + p).sin() + b,
            Self::Pulse(p) => p.at(event_time),
        }
    }
}
#[derive(Clone)]
enum Element {
    Resistor(f64),
    Damper {
        before: f64,
        after: f64,
        edge: f64,
    },
    Radiation(f64),
    Wall(thermal::Table),
    Mosfet {
        gate: Pin,
        polarity: f64,
        threshold: f64,
        ron: f64,
        goff: f64,
    },
    Diode {
        vf: f64,
        ron: f64,
        goff: f64,
    },
    Capacitor {
        c: f64,
        r: f64,
        g: f64,
    },
    Inductor {
        l: f64,
        r: f64,
    },
    Controlled {
        current: bool,
        signal: Drive,
        scale: f64,
    },
    FixedVoltage(f64),
    FixedCurrent(f64),
    Ac {
        current: bool,
        peak: f64,
        omega: f64,
        phase: f64,
    },
    Current,
    Probe,
}
#[derive(Clone)]
struct Branch {
    p: Pin,
    n: Pin,
    kind: Element,
    state: f64,
}
impl Branch {
    fn voltage(&self, v: &DVector<f64>) -> f64 {
        self.p.map_or(0., |i| v[i]) - self.n.map_or(0., |i| v[i])
    }
    fn next_state(&self, dt: f64, current: f64) -> f64 {
        match self.kind {
            Element::Capacitor { c, g, .. } => (c * self.state + dt * current) / (c + dt * g),
            Element::Inductor { .. } => current,
            _ => self.state,
        }
    }
    fn equation(&self, h: f64, event_time: f64, t: f64) -> (f64, f64, f64) {
        // a * (Vp - Vn) + b * I = rhs. Every branch is oriented from + to -.
        match self.kind {
            Element::Resistor(r) => (1., -r, 0.),
            Element::Damper { before, .. } => (before, -1., 0.),
            // Tangent at equal temperatures of 300 K. Only used as the
            // initial linear solve. Radiation::solve enforces the full law.
            Element::Radiation(gain) => (gain * 4. * 300f64.powi(3), -1., 0.),
            Element::Wall(ref table) => (table.value_slope(300.).0, -1., 0.),
            Element::Diode { goff, .. } | Element::Mosfet { goff, .. } => (goff, -1., 0.),
            Element::Capacitor { c, r, g } => {
                (1., -r - h / (c + h * g), self.state * c / (c + h * g))
            }
            Element::Inductor { l, r } => (h, -l - h * r, -l * self.state),
            Element::FixedVoltage(v) => (1., 0., v),
            Element::FixedCurrent(i) => (0., 1., i),
            Element::Ac {
                current,
                peak,
                omega,
                phase,
            } => {
                let x = peak * (omega * t + phase).sin();
                if current {
                    (0., 1., x)
                } else {
                    (1., 0., x)
                }
            }
            Element::Controlled {
                current,
                signal,
                scale,
            } => {
                let x = scale * signal.value(t, event_time);
                if current {
                    (0., 1., x)
                } else {
                    (1., 0., x)
                }
            }
            Element::Current => (1., 0., 0.),
            Element::Probe => (0., 1., 0.),
        }
    }
}
// One cache per time step size. Trial solves never mutate the accepted state.
struct Factors {
    off: DMatrix<f64>,
    radiation: Option<radiation::Radiation>,
    modes: std::cell::RefCell<BTreeMap<u64, DMatrix<f64>>>,
}
fn factor(branches: &[Branch], nodes: usize, h: f64) -> Result<Factors> {
    let off = inverse(branches, nodes, h, 0)?;
    Ok(Factors {
        radiation: radiation::Radiation::build(branches, nodes, &off)?,
        off,
        modes: Default::default(),
    })
}
fn inverse(branches: &[Branch], nodes: usize, h: f64, mask: u64) -> Result<DMatrix<f64>> {
    let mut m = DMatrix::zeros(nodes + branches.len(), nodes + branches.len());
    for (i, b) in branches.iter().enumerate() {
        let row = nodes + i;
        let (a, k, _) = match b.kind {
            Element::Damper { after, .. } if mask & (1u64 << i) != 0 => (after, -1., 0.),
            Element::Diode { ron, .. } | Element::Mosfet { ron, .. } if mask & (1u64 << i) != 0 => {
                (1., -ron, 0.)
            }
            _ => b.equation(h, 0., 0.),
        };
        for (pin, sign) in [(b.p, 1.), (b.n, -1.)] {
            if let Some(j) = pin {
                m[(j, row)] += sign;
                m[(row, j)] += sign * a;
            }
        }
        m[(row, row)] = k;
    }
    m.try_inverse()
        .ok_or("Réseau électrique singulier ou conditions initiales incompatibles".into())
}
fn solve(
    branches: &[Branch],
    nodes: usize,
    h: f64,
    event_time: f64,
    t: f64,
    inv: &Factors,
) -> Result<DVector<f64>> {
    let mut rhs = DVector::zeros(inv.off.nrows());
    for (i, b) in branches.iter().enumerate() {
        rhs[nodes + i] = b.equation(h, event_time, t).2;
    }
    if let Some(radiation) = &inv.radiation {
        return radiation.solve(&inv.off * &rhs);
    }
    // A prescribed edge changes the matrix, including at a zero damping
    // coefficient. Select its topology before iterating the unknown modes.
    let mut prescribed = 0u64;
    for (i, b) in branches.iter().enumerate() {
        if matches!(b.kind,Element::Damper {edge,..} if event_time>=edge) {
            prescribed |= 1u64 << i;
        }
    }
    let mut mask = prescribed;
    let mut seen = Vec::new();
    for _ in 0..32 {
        let v = if mask == 0 {
            &inv.off * &rhs
        } else {
            let mut modes = inv.modes.borrow_mut();
            if modes.len() >= 8 && !modes.contains_key(&mask) {
                modes.clear()
            }
            if let std::collections::btree_map::Entry::Vacant(slot) = modes.entry(mask) {
                slot.insert(inverse(branches, nodes, h, mask)?);
            }
            &modes[&mask] * &rhs
        };
        if !v.iter().all(|v| v.is_finite()) {
            return Err("Solution électrique non finie".into());
        }
        let mut next = prescribed;
        for (i, b) in branches.iter().enumerate() {
            if let Element::Mosfet {
                gate,
                polarity,
                threshold,
                ..
            } = b.kind
            {
                let vgs = gate.map_or(0., |j| v[j]) - b.n.map_or(0., |j| v[j]);
                if polarity * vgs > threshold {
                    next |= 1u64 << i
                }
            }
            if let Element::Diode { vf, ron, goff } = b.kind {
                // Continuous at the knee, including the off-state leakage.
                let on = b.voltage(&v) > vf + 1e-12 * vf.max(1.);
                if on {
                    next |= 1u64 << i
                }
                rhs[nodes + i] = if on { vf * (1. - ron * goff) } else { 0. };
            }
        }
        if next == mask {
            return Ok(v);
        }
        if seen.contains(&next) {
            break;
        }
        seen.push(mask);
        mask = next;
    }
    Err("Commutation des semi-conducteurs non convergente".into())
}
// The network equations use SI. A converter scales each boundary only once.
fn converter_unit(p: &Value, current: bool) -> Result<(&str, f64)> {
    let unit = p["Unit"].as_str().unwrap_or("inherit");
    let base = if current { "A" } else { "V" };
    if matches!(unit, "inherit" | "1") {
        return Ok((base, 1.));
    }
    let prefix = unit
        .strip_suffix(base)
        .ok_or("Le convertisseur doit respecter la grandeur physique du port")?;
    let scale = match prefix {
        "" => 1.,
        "m" => 1e-3,
        "u" | "µ" => 1e-6,
        "n" => 1e-9,
        "k" => 1e3,
        _ => return Err(format!("Unité de convertisseur inconnue · {unit}")),
    };
    Ok((unit, scale))
}
fn param(p: &Value, key: &str, default: f64, bindings: &Value) -> Result<f64> {
    let Some(s) = p[key].as_str() else {
        return Ok(default);
    };
    let unit = p[format!("{key}_unit")].as_str().unwrap_or("");
    let factor = match unit {
        "" | "F" | "H" | "Ohm" | "V" | "A" | "1/Ohm" | "S" => 1.,
        "kOhm" => 1e3,
        "MOhm" => 1e6,
        "mOhm" | "mF" | "mH" | "mV" | "mA" => 1e-3,
        "kV" | "kA" => 1e3,
        "uF" | "µF" | "uH" | "uV" | "uA" | "µV" | "µA" => 1e-6,
        "nF" | "nH" | "nV" | "nA" => 1e-9,
        "pF" => 1e-12,
        _ => return Err(format!("Unité électrique non prise en charge · {unit}")),
    };
    Ok(scalar(s, bindings)? * factor)
}
fn endpoint(id: &str, port: &str) -> String {
    format!("{id}#{port}")
}
fn ports(sys: &Value) -> Result<BTreeMap<String, usize>> {
    let mut groups = BTreeMap::<String, usize>::new();
    for link in sys["links"].as_array().ok_or("Connexions absentes")? {
        if link["physical"] != true {
            continue;
        }
        let a = link["from"].as_str().ok_or("Borne absente")?;
        let b = link["to"].as_str().ok_or("Borne absente")?;
        let next = groups.len();
        let k = *groups.entry(a.into()).or_insert(next);
        if let Some(previous) = groups.insert(b.into(), k) {
            if previous != k {
                for v in groups.values_mut() {
                    if *v == previous {
                        *v = k
                    }
                }
            }
        }
    }
    Ok(groups)
}
fn kind(block: &Value) -> String {
    if block["type"] == "Reference"
        && block["params"]["SourceBlock"]
            .as_str()
            .is_some_and(|p| p.ends_with("/Ramp"))
    {
        return "Ramp".into();
    }
    if block["type"] == "Reference" {
        block["params"]["SourceType"]
            .as_str()
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        block["type"].as_str().unwrap_or("").into()
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Observation {
    Plain,
    Mechanical,
    TranslationBalance,
    RotationBalance,
    Thermal,
}

pub fn simulate(sys: &Value, time: &[f64], h: f64, input: f64) -> Result<Value> {
    networks::simulate(sys, time, h, input)
}

fn simulate_inner(
    sys: &Value,
    time: &[f64],
    h: f64,
    input: f64,
    observation: Observation,
) -> Result<Value> {
    let raw = sys["blocks"].as_array().ok_or("Blocs absents")?;
    let links = sys["links"].as_array().ok_or("Connexions absentes")?;
    let electrothermal = raw.iter().any(|b| kind(b) == "Electrical Reference")
        && raw.iter().any(|b| kind(b) == "Thermal Reference");
    if raw.len() > (if electrothermal { 128 } else { 80 }) || links.len() > 256 {
        return Err("Réseau physique trop grand".into());
    }
    let pins = ports(sys)?;
    let mut electrical_balance = false;
    for b in raw.iter().filter(|b| kind(b) == "Electrical Reference") {
        match b["params"].get("EnergyBalance") {
            Some(value) if value == "on" => electrical_balance = true,
            Some(value) if value != "off" => return Err("EnergyBalance attend on ou off".into()),
            _ => {}
        }
    }
    if electrical_balance
        && raw.iter().any(|b| {
            matches!(
                kind(b).as_str(),
                "Thermal Reference"
                    | "BLDC"
                    | "Mechanical Translational Reference"
                    | "Mechanical Rotational Reference"
                    | "Inertia"
                    | "Rotational Spring"
                    | "Rotational Damper"
            )
        })
    {
        return Err("Bilan électrique limité aux réseaux RLC linéaires".into());
    }
    let mechanical = matches!(
        observation,
        Observation::TranslationBalance | Observation::RotationBalance | Observation::Mechanical
    );
    let audit = matches!(
        observation,
        Observation::RotationBalance | Observation::TranslationBalance
    ) || electrical_balance;
    if electrothermal {
        return joule::simulate(sys, time, &pins);
    }
    if raw.iter().any(|b| kind(b) == "BLDC") {
        return bldc::simulate(sys, time, &pins, input);
    }
    if let Some(domain) = raw.iter().find_map(|b| match kind(b).as_str() {
        "Thermal Reference" => Some(foundation::Domain::Thermal),
        "Mechanical Translational Reference" => Some(foundation::Domain::Translation),
        "Mechanical Rotational Reference"
        | "Inertia"
        | "Rotational Spring"
        | "Rotational Damper" => Some(foundation::Domain::Rotation),
        _ => None,
    }) {
        return foundation::simulate(sys, time, h, input, &pins, domain);
    }
    let net = |id: &str, port: &str| {
        pins.get(&endpoint(id, port))
            .copied()
            .ok_or_else(|| format!("Borne absente · {id}#{port}"))
    };
    let mut blocks = BTreeMap::new();
    let mut grounds = BTreeSet::new();
    let mut incoming = BTreeMap::new();
    for link in links {
        if link["physical"] == true {
            continue;
        }
        let src = link["from"]
            .as_str()
            .and_then(|v| v.strip_suffix("#out:1"))
            .ok_or("Sortie scalaire attendue")?;
        let dst = link["to"].as_str().ok_or("Entrée absente")?;
        if incoming.insert(dst, src).is_some() {
            return Err("Entrée électrique dupliquée".into());
        }
    }
    let source = |id: &str, port: usize| {
        incoming
            .get(endpoint(id, &format!("in:{port}")).as_str())
            .copied()
            .ok_or("Signal du convertisseur ou de la sortie absent")
    };
    for b in raw {
        let id = b["id"].as_str().ok_or("Identifiant absent")?;
        if blocks.insert(id, b).is_some() {
            return Err("Identifiant physique dupliqué".into());
        }
        if kind(b) == "Electrical Reference" {
            grounds.insert(net(id, "lconn:1")?);
        }
    }
    if grounds.is_empty() {
        return Err("Référence électrique requise".into());
    }
    let mut nodes = BTreeMap::new();
    let mut pin = |id: &str, port: &str| -> Result<Pin> {
        let k = net(id, port)?;
        let n = nodes.len();
        Ok(if grounds.contains(&k) {
            None
        } else {
            Some(*nodes.entry(k).or_insert(n))
        })
    };
    let mut branches = vec![];
    let mut sensors = BTreeMap::new();
    let duration = time.last().copied().unwrap_or_default();
    let mut events = Vec::new();
    let bindings = &sys["bindings"];
    let mut states = 0;
    for (&id, b) in &blocks {
        let p = &b["params"];
        let get = |key, default| param(p, key, default, bindings);
        let mut pos = "lconn:1";
        let mut neg = "rconn:1";
        let (element, state) = match kind(b).as_str() {
            "Electrical Reference"
            | "Solver Configuration"
            | "Scope"
            | "Outport"
            | "Step"
            | "Ramp"
            | "Sin"
            | "SineWave"
            | "PulseGenerator"
            | "DiscretePulseGenerator"
            | "Inport"
            | "Constant"
            | "Terminator" => continue,
            "Simulink-PS Converter" | "PS-Simulink Converter" => continue,
            "N-Channel MOSFET (Ideal)"
            | "P-Channel MOSFET (Ideal)"
            | "MOSFET (Ideal, Switching)" => {
                // Electrical gate only. Require explicit coefficients instead of
                // guessing the characteristics of an imported device.
                let threshold = get("Vth", f64::NAN)?;
                let ron = get("Rds_on", f64::NAN)?;
                let goff = get("Goff", f64::NAN)?;
                if ![threshold, ron, goff]
                    .iter()
                    .all(|v| v.is_finite() && *v > 0.)
                    || ron * goff >= 1.
                {
                    return Err("MOSFET idéal : Vth, Rds_on et Goff positifs requis".into());
                }
                let gate = pin(id, "lconn:1")?;
                let polarity = if kind(b).starts_with("P-") { -1. } else { 1. };
                pos = "rconn:1";
                neg = "rconn:2";
                // Stamp optional parallel branches. The capacitance uses the
                // same accepted/trial state bookkeeping as a discrete capacitor.
                let drain = pin(id, pos)?;
                let source = pin(id, neg)?;
                let c = get("Cds", 0.)?;
                let initial = get("Vds0", 0.)?;
                if !c.is_finite() || c < 0. || !initial.is_finite() || (c == 0. && initial != 0.) {
                    return Err("Cds positive attendue pour une tension initiale Vds0".into());
                }
                if c > 0. {
                    states += 1;
                    branches.push(Branch {
                        kind: Element::Capacitor { c, r: 0., g: 0. },
                        state: initial,
                        p: drain,
                        n: source,
                    });
                }
                match p["BodyDiode"].as_str().unwrap_or("off") {
                    "off" => {}
                    "on" => {
                        let vf = get("Vf", f64::NAN)?;
                        let resistance = get("Ron", f64::NAN)?;
                        if ![vf, resistance].iter().all(|v| v.is_finite() && *v > 0.) {
                            return Err("Diode interne : Vf et Ron positifs requis".into());
                        }
                        let (p, n) = if polarity > 0. {
                            (source, drain)
                        } else {
                            (drain, source)
                        };
                        branches.push(Branch {
                            kind: Element::Diode {
                                vf,
                                ron: resistance,
                                goff: 0.,
                            },
                            state: 0.,
                            p,
                            n,
                        });
                    }
                    _ => return Err("BodyDiode attend on ou off".into()),
                }
                (
                    Element::Mosfet {
                        gate,
                        polarity,
                        threshold,
                        ron,
                        goff,
                    },
                    0.,
                )
            }
            "Diode" => {
                let (vf, ron, goff) = (get("Vf", 0.6)?, get("Ron", 0.3)?, get("Goff", 1e-8)?);
                if ![vf, ron, goff].iter().all(|x| x.is_finite() && *x > 0.) || ron * goff >= 1. {
                    return Err(
                        "Diode : Vf, Ron et Goff positifs et Ron × Goff < 1 attendus".into(),
                    );
                }
                (Element::Diode { vf, ron, goff }, 0.)
            }
            "Conductive Heat Transfer"
                if observation == Observation::Thermal && thermal::tabulated(p) =>
            {
                (
                    Element::Wall(thermal::Table::read(id, p, bindings, &pins)?),
                    0.,
                )
            }
            "Radiative Heat Transfer" if observation == Observation::Thermal => {
                let gain = thermal::radiation(id, p, bindings, &pins)?;
                (Element::Radiation(gain), 0.)
            }
            "Resistor" => {
                let r = get("R", 1.)?;
                if r <= 0. {
                    return Err("Résistance positive attendue".into());
                }
                (Element::Resistor(r), 0.)
            }
            "Capacitor" => {
                let (c, r, g) = (get("c", 1e-6)?, get("r", 0.)?, get("g", 0.)?);
                if c <= 0. || r < 0. || g < 0. {
                    return Err("Capacité ou pertes invalides".into());
                }
                let initial = get("vc", 0.)?;
                if observation == Observation::Thermal {
                    // Co-located masses share one temperature. Stamping
                    // multiple ideal initial voltages makes MNA singular.
                    let node = pin(id, pos)?.ok_or("Masse thermique sur la référence")?;
                    if let Some(branch) = branches.iter_mut().find(|branch| {
                        branch.p == Some(node) && matches!(branch.kind, Element::Capacitor { .. })
                    }) {
                        if (branch.state - initial).abs() > 1e-10 {
                            return Err(
                                "Températures initiales incompatibles sur le même nœud thermique"
                                    .into(),
                            );
                        }
                        if let Element::Capacitor { c: total, .. } = &mut branch.kind {
                            *total += c;
                            if !total.is_finite() {
                                return Err("Capacité thermique totale non finie".into());
                            }
                        }
                        continue;
                    }
                }
                // With zero series resistance, parallel capacitors impose the
                // same voltage constraint at t=0. Stamp one independent state
                // and add the leakage paths, respecting terminal orientation.
                // Sensors keep their own branch indices. A series resistance
                // gives a separate internal voltage, so never merge it.
                if (observation == Observation::Plain || mechanical) && r == 0. {
                    let (a, b) = (pin(id, pos)?, pin(id, neg)?);
                    if a == b {
                        if mechanical {
                            return Err("Masse ou inertie reliée à la référence".into());
                        }
                        return Err("Condensateur idéal court-circuité".into());
                    }
                    if let Some(branch) = branches.iter_mut().find(|branch| {
                        matches!(branch.kind, Element::Capacitor { r: 0., .. })
                            && ((branch.p, branch.n) == (a, b) || (branch.p, branch.n) == (b, a))
                    }) {
                        let oriented = if branch.p == a { initial } else { -initial };
                        if branch.state != oriented {
                            if mechanical {
                                return Err(
                                    "Vitesses initiales incompatibles sur le même nœud mécanique"
                                        .into(),
                                );
                            }
                            return Err("Tensions initiales incompatibles sur des condensateurs en parallèle".into());
                        }
                        if let Element::Capacitor {
                            c: total,
                            g: leakage,
                            ..
                        } = &mut branch.kind
                        {
                            *total += c;
                            *leakage += g;
                            if !total.is_finite() || !leakage.is_finite() {
                                return Err("Capacité ou conductance totale non finie".into());
                            }
                        }
                        continue;
                    }
                }
                states += 1;
                (Element::Capacitor { c, r, g }, initial)
            }
            "Inductor" => {
                let l = if p["l"].is_string() {
                    get("l", 1.)?
                } else {
                    get("L", 1e-3)?
                };
                let r = get("r", 0.)?;
                if l <= 0. || r < 0. {
                    return Err("Inductance ou résistance invalide".into());
                }
                states += 1;
                (Element::Inductor { l, r }, get("i_L", 0.)?)
            }
            "Voltage Sensor" | "Current Sensor" => {
                neg = "rconn:2";
                if sensors
                    .insert(net(id, "rconn:1")?, (branches.len(), b))
                    .is_some()
                {
                    return Err("Signaux physiques superposés".into());
                }
                (
                    if kind(b) == "Voltage Sensor" {
                        Element::Probe
                    } else {
                        Element::Current
                    },
                    0.,
                )
            }
            "AC Voltage Source" | "AC Current Source" => {
                let current = kind(b) == "AC Current Source";
                let unit = |key: &str| p[key].as_str().unwrap_or("");
                let frequency = scalar(p["frequency"].as_str().unwrap_or("60"), bindings)?
                    * match unit("frequency_unit") {
                        "" | "Hz" | "1/s" => 1.,
                        "kHz" => 1e3,
                        "MHz" => 1e6,
                        other => return Err(format!("Unité de fréquence inconnue · {other}")),
                    };
                let shift = scalar(p["shift"].as_str().unwrap_or("0"), bindings)?;
                let phase = match unit("shift_unit") {
                    "" | "deg" => shift.to_radians(),
                    "rad" => shift,
                    other => return Err(format!("Unité de phase inconnue · {other}")),
                };
                let peak = get("amp", 1.)?;
                if !matches!(
                    (current, unit("amp_unit")),
                    (_, "")
                        | (true, "A" | "mA" | "uA" | "µA" | "nA" | "kA")
                        | (false, "V" | "mV" | "uV" | "µV" | "nV" | "kV")
                ) || frequency <= 0.
                    || !frequency.is_finite()
                {
                    return Err("Fréquence ou unité de source alternative invalide".into());
                }
                (
                    Element::Ac {
                        current,
                        peak,
                        omega: std::f64::consts::TAU * frequency,
                        phase,
                    },
                    0.,
                )
            }
            "DC Voltage Source" => {
                let key = if p["v0"].is_string() {
                    "v0"
                } else if p["DCVoltage"].is_string() {
                    "DCVoltage"
                } else {
                    "V"
                };
                if !p[key].is_string() {
                    return Err("Tension continue non précisée".into());
                }
                (Element::FixedVoltage(get(key, 0.)?), 0.)
            }
            "DC Current Source" => {
                let key = if p["i0"].is_string() {
                    "i0"
                } else {
                    "DCCurrent"
                };
                if !p[key].is_string() {
                    return Err("Courant continu non précisé".into());
                }
                (Element::FixedCurrent(get(key, 0.)?), 0.)
            }
            "Controlled Voltage Source" | "Controlled Current Source" | "Damping port" => {
                let damping = kind(b) == "Damping port";
                if damping && !mechanical {
                    return Err("Amortissement hors domaine mécanique".into());
                }
                let minimum = if damping { get("B_min", 0.)? } else { 0. };
                let port = net(id, "rconn:1")?;
                let converter = blocks
                    .iter()
                    .find(|(k, v)| {
                        kind(v) == "Simulink-PS Converter" && net(k, "rconn:1") == Ok(port)
                    })
                    .ok_or("Convertisseur d’entrée absent")?
                    .0;
                let signal = blocks
                    .get(source(converter, 1)?)
                    .ok_or("Commande introuvable")?;
                let read = |k, d| param(&signal["params"], k, d, bindings);
                let (_, scale) = converter_unit(
                    &blocks[converter]["params"],
                    kind(b) == "Controlled Current Source",
                )?;
                let p = &signal["params"];
                let drive = match kind(signal).as_str() {
                    "Step" => {
                        Drive::Step(read("Time", 1.)?, read("Before", 0.)?, read("After", 1.)?)
                    }
                    "Constant" => Drive::Fixed(read("Value", 1.)?),
                    "Inport" => Drive::Fixed(input),
                    "Ramp" => Drive::Ramp(
                        read("start", 0.)?,
                        read("slope", 1.)?,
                        read("InitialOutput", 0.)?,
                    ),
                    "Sin" | "SineWave"
                        if p["SineType"].as_str().unwrap_or("Time based") == "Time based"
                            && p["TimeSource"].as_str().unwrap_or("Use simulation time")
                                == "Use simulation time"
                            && matches!(read("SampleTime", 0.)?, -1. | 0.) =>
                    {
                        Drive::Sine(
                            read("Amplitude", 1.)?,
                            read("Frequency", 1.)?,
                            read("Phase", 0.)?,
                            read("Bias", 0.)?,
                        )
                    }
                    "DiscretePulseGenerator" | "PulseGenerator" => {
                        Drive::Pulse(crate::simulation::Pulse::parse(p, bindings, h)?)
                    }
                    _ => return Err("Commande électrique non prise en charge".into()),
                };
                match drive {
                    Drive::Step(at, ..) | Drive::Ramp(at, ..) if at > 0. && at <= duration => {
                        events.push(at)
                    }
                    Drive::Pulse(p) => p.events(duration, &mut events)?,
                    _ => {}
                }
                neg = "rconn:2";
                if damping {
                    let (edge, before, after) =
                        match drive {
                            Drive::Step(at, a, b)
                                if matches!(read("SampleTime", 0.)?, -1. | 0.) && at > 0. =>
                            {
                                (at, a, b)
                            }
                            Drive::Step(_, _, b) if matches!(read("SampleTime", 0.)?, -1. | 0.) => {
                                (f64::INFINITY, b, b)
                            }
                            Drive::Fixed(v) => (f64::INFINITY, v, v),
                            _ => return Err(
                                "Commande d’amortissement constante ou échelon continu attendue"
                                    .into(),
                            ),
                        };
                    (
                        Element::Damper {
                            before: before.max(minimum),
                            after: after.max(minimum),
                            edge,
                        },
                        0.,
                    )
                } else {
                    (
                        Element::Controlled {
                            current: kind(b) == "Controlled Current Source",
                            signal: drive,
                            scale,
                        },
                        0.,
                    )
                }
            }
            other => return Err(format!("Composant physique non pris en charge · {other}")),
        };
        branches.push(Branch {
            kind: element,
            state,
            p: pin(id, pos)?,
            n: pin(id, neg)?,
        });
    }
    events.sort_by(f64::total_cmp);
    events.dedup();
    let mut events = events.into_iter().peekable();
    let adaptive = sys["solver"] == "adaptive";
    let mut solver = crate::adaptive::Integrator::new(1);
    let mut traces = vec![];
    for b in raw {
        if !matches!(kind(b).as_str(), "Scope" | "Outport") {
            continue;
        }
        let count = b["params"]["NumInputPorts"]
            .as_str()
            .unwrap_or("1")
            .parse::<usize>()
            .map_err(|_| "Nombre de ports invalide")?;
        if count == 0 || count > 16 - traces.len() {
            return Err("1 à 16 signaux maximum".into());
        }
        for j in 1..=count {
            let converter = source(b["id"].as_str().unwrap(), j)?;
            if !blocks
                .get(converter)
                .is_some_and(|b| kind(b) == "PS-Simulink Converter")
            {
                return Err("Convertisseur de sortie requis".into());
            }
            let &(i, sensor) = sensors
                .get(&net(converter, "lconn:1")?)
                .ok_or("Capteur non connecté")?;
            let params = &blocks[converter]["params"];
            let (unit, scale, offset) = if observation == Observation::Thermal
                && matches!(params["Unit"].as_str(), Some("degC" | "degF"))
            {
                thermal::reading(params, branches[i].n.is_none())?
            } else {
                let (unit, scale) =
                    converter_unit(params, matches!(branches[i].kind, Element::Current))?;
                (unit, scale, 0.)
            };
            traces.push((
                b["name"].clone(),
                j,
                format!("{} ({unit})", sensor["name"].as_str().unwrap_or("Capteur")),
                i,
                (scale, offset),
                Vec::new(),
            ));
        }
    }
    if traces.is_empty() && !audit {
        return Err("Aucun capteur relié à un Scope ou Outport".into());
    }
    if audit && traces.len() + energy::Balance::COUNT > 16 {
        return Err("Le bilan énergétique nécessite cinq traces libres sur les seize".into());
    }
    let mut balance = audit.then(energy::Balance::default);
    let n = nodes.len();
    if n + branches.len() > 64 {
        return Err("Réseau limité à 64 inconnues".into());
    }
    let nonlinear = branches.iter().any(|b| {
        matches!(
            b.kind,
            Element::Diode { .. }
                | Element::Damper { .. }
                | Element::Mosfet { .. }
                | Element::Radiation(_)
                | Element::Wall(_)
        )
    });
    if electrical_balance && nonlinear {
        return Err("Bilan électrique limité aux réseaux RLC linéaires".into());
    }
    let initial = factor(&branches, n, 0.)?;
    // TR-BDF2 with gamma=2-sqrt(2). Both stages have the same diagonal,
    // so even a split interval only needs one factorization.
    let stiff = sys["solver"] == "stiff";
    let gamma = 2. - std::f64::consts::SQRT_2;
    let scale = if stiff { gamma / 2. } else { 1. };
    let regular = factor(&branches, n, h * scale)?;
    let mut start = 0.;
    for &t in time {
        // Split every branch at the union of input edges. Continuous
        // controls use the endpoint, steps use the interval's interior.
        while start < t {
            let event = events.peek().is_some_and(|&edge| edge <= t);
            let end = if event { events.next().unwrap() } else { t };
            if end <= start {
                continue;
            }
            let evolve = |branches: &mut [Branch], a: f64, b: f64| -> Result<()> {
                let dt = (b - a) * scale;
                let inv = if ((b - a) / h - 1.).abs() < 1e-9 {
                    &regular
                } else {
                    &factor(branches, n, dt)?
                };
                let interior = a + (b - a) * 0.5;
                // For linear branches the trapezoidal stage is an Euler solve
                // for the mean state, with endpoint-averaged forcing.
                if stiff && nonlinear {
                    // Both nonlinear conduction and radiative exchange require
                    // the endpoint rates rather than a rate at the mean state.
                    let left = solve(branches, n, 0., interior, a, &initial)?;
                    let mut original = Vec::with_capacity(branches.len());
                    for (j, branch) in branches.iter_mut().enumerate() {
                        original.push(branch.state);
                        let rate = match branch.kind {
                            Element::Capacitor { c, g, .. } => (left[n + j] - g * branch.state) / c,
                            Element::Inductor { l, r } => {
                                (branch.voltage(&left) - r * branch.state) / l
                            }
                            _ => 0.,
                        };
                        branch.state += dt * rate;
                    }
                    let right = solve(branches, n, dt, interior, a + gamma * (b - a), inv)?;
                    for (j, branch) in branches.iter_mut().enumerate() {
                        let x = branch.next_state(dt, right[n + j]);
                        branch.state = original[j] + (x - original[j]) / (gamma * (2. - gamma));
                    }
                } else if stiff {
                    let mut rhs = DVector::zeros(n + branches.len());
                    for (j, branch) in branches.iter().enumerate() {
                        let left = branch.equation(dt, interior, a).2;
                        let right = branch.equation(dt, interior, a + gamma * (b - a)).2;
                        rhs[n + j] = 0.5 * left + 0.5 * right;
                    }
                    let mid = &inv.off * rhs;
                    for (j, branch) in branches.iter_mut().enumerate() {
                        let x = branch.next_state(dt, mid[n + j]);
                        branch.state += 2. * (x - branch.state) / (gamma * (2. - gamma));
                    }
                }
                let v = solve(branches, n, dt, interior, b, inv)?;
                for (j, branch) in branches.iter_mut().enumerate() {
                    branch.state = branch.next_state(dt, v[n + j]);
                    if !branch.state.is_finite() {
                        return Err("État électrique non fini".into());
                    }
                }
                Ok(())
            };
            if adaptive {
                solver.advance(&mut branches, start, end, evolve, |b| b.state)?
            } else {
                evolve(&mut branches, start, end)?
            }
            if event {
                if let Some(observer) = &mut balance {
                    let left = solve(&branches, n, 0., start, end, &initial)?;
                    observer.observe(end, &branches, &left, false)?;
                    // On the output grid, the regular observation below already
                    // samples the right limit.
                    if end < t {
                        let right = solve(&branches, n, 0., end, end, &initial)?;
                        observer.observe(end, &branches, &right, false)?;
                    }
                }
            }
            start = end;
        }
        let v = solve(&branches, n, 0., t, t, &initial)?;
        if observation == Observation::Thermal && v.rows(0, n).iter().any(|&temp| temp < -1e-10) {
            return Err(format!("Température inférieure au zéro absolu à t = {t} s"));
        }
        if let Some(observer) = &mut balance {
            observer.observe(t, &branches, &v, true)?;
        }
        for (_, _, _, j, (scale, offset), y) in &mut traces {
            let reading = if matches!(branches[*j].kind, Element::Current) {
                v[n + *j]
            } else {
                branches[*j].voltage(&v)
            };
            let mut value = reading / *scale;
            if *offset != 0. {
                value += *offset;
            }
            if !value.is_finite() {
                return Err("Conversion électrique non finie".into());
            }
            y.push(value);
        }
    }
    let mut traces:Vec<_>=traces.into_iter().map(|(scope,port,source,_,_,values)|json!({"scope":scope,"port":port,"source":source,"values":values})).collect();
    if let Some(observer) = balance {
        observer.append(&mut traces, electrical_balance);
    }
    Ok(
        json!({"time":time,"traces":traces,"states":states,"substeps":solver.accepted,"method":if stiff{"Électrique · TR-BDF2"}else if adaptive{"Électrique · Euler implicite adaptatif"}else{"Électrique · Euler implicite"}}),
    )
}
