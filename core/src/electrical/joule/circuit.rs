//! Ground-referenced or floating sources and resistors coupled through their temperature.
//! Rebuild the electrical conductance equations at BOTH implicit stages.
use super::*;
use graph::MAX_MASSES;
use nalgebra::{DMatrix, DVector};
type Pins = BTreeMap<String, usize>;
pub(super) const MAX_SOURCES: usize = 8;
const MAX_NODES: usize = 2 * MAX_MASSES + 1;
pub(super) type Levels = [f64; MAX_SOURCES];
pub(super) fn heat_source(typ: &str) -> bool {
    matches!(
        typ,
        "Controlled Heat Flow Rate Source" | "Heat Flow Rate Source"
    )
}

pub(super) struct Heat<'a> {
    pub id: &'a str,
    pub from: usize,
    pub to: usize,
    drive: Drive,
    scale: f64,
}

struct Source<'a> {
    label: &'a str,
    node: usize,
    negative: usize,
    voltage: bool,
    drive: Drive,
    scale: f64,
}

pub(super) struct Heater<'a> {
    pub id: &'a str,
    pub block: &'a Value,
    pub thermal: usize,
    pub state: usize,
    pub integrated: bool,
    a: usize,
    b: usize,
    r: f64,
    alpha: f64,
    reference: f64,
}
pub(super) struct Circuit<'a> {
    sources: Vec<Source<'a>>,
    pub heat: Vec<Heat<'a>>,
    pub heaters: Vec<Heater<'a>>,
    nodes: Vec<usize>,
    pub commands: usize,
    pub terminals: usize,
    pub signals: Vec<usize>,
    first_free: usize,
    floating: bool,
}
#[derive(Default)]
pub(super) struct Sample {
    pub potential: [f64; MAX_NODES],
    pub currents: [f64; MAX_MASSES],
    pub power: [f64; MAX_MASSES],
    pub deposits: [f64; MAX_MASSES],
    pub supplied: Levels,
}
pub(super) fn electrical(typ: &str) -> bool {
    heat_source(typ)
        || matches!(
            typ,
            "DC Voltage Source"
                | "Controlled Voltage Source"
                | "DC Current Source"
                | "Controlled Current Source"
                | "Thermal Resistor"
                | "Resistor"
                | "Simulink-PS Converter"
                | "Constant"
                | "Step"
                | "Ramp"
                | "Sin"
                | "SineWave"
                | "PulseGenerator"
                | "DiscretePulseGenerator"
        )
}
fn pin(pins: &Pins, id: &str, port: &str) -> Result<usize> {
    pins.get(&endpoint(id, port))
        .copied()
        .ok_or_else(|| format!("Borne absente · {id}#{port}"))
}
fn command(generator: &Value, bind: &Value, time: &[f64], events: &mut Vec<f64>) -> Result<Drive> {
    let p = &generator["params"];
    let duration = time[time.len() - 1];
    let read = |key, default| super::super::param(p, key, default, bind);
    let kind = kind(generator);
    if matches!(kind.as_str(), "Sin" | "SineWave" | "Ramp") {
        if !matches!(read("SampleTime", 0.)?, -1. | 0.) {
            return Err("Commande électrothermique continue attendue".into());
        }
        if kind == "Ramp" {
            let at = read("start", 0.)?;
            if at > 0. && at < duration {
                events.push(at);
            }
            return Ok(Drive::Ramp(
                at,
                read("slope", 1.)?,
                read("InitialOutput", 0.)?,
            ));
        }
        if p["SineType"].as_str().unwrap_or("Time based") != "Time based"
            || p["TimeSource"].as_str().unwrap_or("Use simulation time") != "Use simulation time"
        {
            return Err("Sinusoïde fonction du temps de simulation attendue".into());
        }
        return Ok(Drive::Sine(
            read("Amplitude", 1.)?,
            read("Frequency", 1.)?,
            read("Phase", 0.)?,
            read("Bias", 0.)?,
        ));
    }
    if kind == "Constant" {
        Ok(Drive::Fixed(super::super::param(p, "Value", 1., bind)?))
    } else if kind == "Step" {
        let at = super::super::param(p, "Time", 1., bind)?;
        if at > 0. && at < duration {
            events.push(at);
        }
        Ok(Drive::Step(
            at,
            super::super::param(p, "Before", 0., bind)?,
            super::super::param(p, "After", 1., bind)?,
        ))
    } else {
        let pulse = crate::simulation::Pulse::parse(p, bind, time[1])?;
        pulse.events(duration, events)?;
        Ok(Drive::Pulse(pulse))
    }
}
impl<'a> Circuit<'a> {
    pub fn compile(
        blocks: &[(&'a str, &'a Value)],
        sys: &Value,
        pins: &Pins,
        ground: usize,
        time: &[f64],
        events: &mut Vec<f64>,
    ) -> Result<Self> {
        let bind = &sys["bindings"];
        let mut sources = Vec::new();
        let mut heat = Vec::new();
        let mut loads = Vec::new();
        let mut generators = BTreeMap::new();
        let mut converters = BTreeMap::new();
        let mut nodes = Vec::new();
        let mut signals = BTreeMap::new();
        let mut used_generators = BTreeSet::new();
        let mut controlled_count = 0;
        for &(id, b) in blocks {
            match kind(b).as_str() {
                "Thermal Resistor" | "Resistor" => loads.push((id, b)),
                "Constant"
                | "Step"
                | "Ramp"
                | "Sin"
                | "SineWave"
                | "PulseGenerator"
                | "DiscretePulseGenerator" => {
                    generators.insert(endpoint(id, "out:1"), b);
                }
                "Simulink-PS Converter" => {
                    let signal = pin(pins, id, "rconn:1")?;
                    if converters.insert(signal, (id, b)).is_some() {
                        return Err("Commandes électriques confondues".into());
                    }
                }
                _ => {}
            }
        }
        let commands = converters.len();
        if loads.is_empty() || loads.len() > MAX_MASSES {
            return Err("Une à huit résistances chauffantes attendues".into());
        }
        for &(id, b) in blocks {
            let typ = kind(b);
            if !typ.ends_with(" Source") {
                continue;
            }
            let controlled = typ.starts_with("Controlled");
            let thermal = heat_source(&typ);
            let voltage = typ.ends_with("Voltage Source");
            let net = pin(pins, id, "lconn:1")?;
            let to = pin(pins, id, if controlled { "rconn:2" } else { "rconn:1" })?;
            let (drive, scale) = if controlled {
                controlled_count += 1;
                let signal = pin(pins, id, "rconn:1")?;
                let (converter, c) = converters
                    .get(&signal)
                    .copied()
                    .ok_or("Convertisseur de commande absent")?;
                if c["params"]["FilteringAndDerivatives"] == "filter" {
                    return Err("Filtrage du convertisseur de commande non pris en charge".into());
                }
                let dimension = (voltage, thermal);
                if signals
                    .insert(signal, dimension)
                    .is_some_and(|first| first != dimension)
                {
                    return Err("Commande partagée entre grandeurs incompatibles".into());
                }
                let scale = if thermal {
                    match c["params"]["Unit"].as_str().unwrap_or("inherit") {
                        "W" | "1" | "inherit" => 1.,
                        "mW" => 1e-3,
                        "kW" => 1e3,
                        "uW" | "µW" => 1e-6,
                        _ => return Err("Commande thermique attendue en watts".into()),
                    }
                } else {
                    super::super::converter_unit(&c["params"], !voltage)?.1
                };
                let dst = endpoint(converter, "in:1");
                let input = sys["links"]
                    .as_array()
                    .and_then(|links| {
                        links
                            .iter()
                            .find(|l| l["physical"] != true && l["to"] == dst)
                    })
                    .and_then(|l| l["from"].as_str())
                    .ok_or("Entrée de commande absente")?;
                let generator = generators
                    .get(input)
                    .copied()
                    .ok_or("Commande électrothermique absente ou non prise en charge")?;
                used_generators.insert(input);
                (command(generator, bind, time, events)?, scale)
            } else if thermal {
                (Drive::Fixed(thermal::heat_flow(&b["params"], bind)?), 1.)
            } else {
                let (key, unit) = if voltage { ("v0", "V") } else { ("i0", "A") };
                (Drive::Fixed(number(&b["params"], key, unit, bind)?), 1.)
            };
            if thermal {
                if heat.len() == MAX_SOURCES || net == to {
                    return Err("Huit sources de chaleur maximum, à bornes distinctes".into());
                }
                heat.push(Heat {
                    id,
                    from: net,
                    to,
                    drive,
                    scale,
                });
                continue;
            }
            if net == to {
                return Err("Source électrique court-circuitée".into());
            }
            nodes.push((net, to));
            sources.push(Source {
                label: b["name"].as_str().unwrap_or(id),
                node: nodes.len() - 1,
                negative: 0,
                voltage,
                drive,
                scale,
            });
        }
        if sources.is_empty()
            || sources.len() > MAX_SOURCES
            || converters.len() != signals.len()
            || generators.len() != used_generators.len()
        {
            return Err("Une à huit sources attendues, sans commande orpheline".into());
        }
        // Ground and prescribed potentials come first. Current sources inject
        // into the unknowns, just like internal junctions between resistors.
        let original = nodes;
        let mut nodes = vec![ground];
        let mut floating = false;
        for voltage in [true, false] {
            for src in sources.iter_mut().filter(|s| s.voltage == voltage) {
                let (positive, negative) = original[src.node];
                floating |= negative != ground || nodes.contains(&positive);
                let mut index = |pin| {
                    if let Some(i) = nodes.iter().position(|&id| id == pin) {
                        i
                    } else {
                        nodes.push(pin);
                        nodes.len() - 1
                    }
                };
                src.node = index(positive);
                src.negative = index(negative);
            }
        }
        let first_free = 1 + sources.iter().filter(|s| s.voltage).count();
        let mut heaters = Vec::new();
        let mut degree = [0usize; MAX_NODES];
        for (id, b) in loads {
            let mut index = |port| -> Result<usize> {
                let net = pin(pins, id, port)?;
                if let Some(pos) = nodes.iter().position(|&n| n == net) {
                    return Ok(pos);
                }
                if nodes.len() >= MAX_NODES {
                    return Err("Réseau électrique trop grand".into());
                }
                nodes.push(net);
                Ok(nodes.len() - 1)
            };
            let a = index("lconn:1")?;
            let negative = index("rconn:1")?;
            if a == negative {
                return Err(format!("Résistance court-circuitée · {id}"));
            }
            degree[a] += 1;
            degree[negative] += 1;
            let thermal = pin(pins, id, "rconn:2")?;
            let integrated = kind(b) == "Thermal Resistor";
            let p = &b["params"];
            let r = number(p, if integrated { "R0" } else { "R" }, "Ohm", bind)?;
            let alpha = if !integrated && p["alpha"].is_null() {
                0.
            } else {
                number(p, "alpha", "1/K", bind)?
            };
            let reference = if integrated {
                thermal::absolute(p, "T0", bind)?
            } else if p["T_ref"].is_null() {
                293.15
            } else {
                thermal::absolute(p, "T_ref", bind)?
            };
            if r <= 0. || !r.is_finite() || (integrated && (reference <= 0. || alpha <= 0.)) {
                return Err("Propriétés électrothermiques non physiques".into());
            }
            heaters.push(Heater {
                id,
                block: b,
                thermal,
                state: usize::MAX,
                integrated,
                a,
                b: negative,
                r,
                alpha,
                reference,
            });
        }
        for src in &sources {
            degree[src.node] += 1;
            degree[src.negative] += 1;
        }
        if degree[1..nodes.len()].iter().any(|&d| d < 2) {
            return Err("Source sans charge ou branche électrique ouverte".into());
        }
        // A current injection fixes no potential. Every node needs a DC
        // path to ground through conductors or prescribed voltage drops.
        let mut reachable = [false; MAX_NODES];
        reachable[0] = true;
        for _ in 1..nodes.len() {
            for (a, b) in heaters.iter().map(|h| (h.a, h.b)).chain(
                sources
                    .iter()
                    .filter(|s| s.voltage)
                    .map(|s| (s.node, s.negative)),
            ) {
                if reachable[a] || reachable[b] {
                    reachable[a] = true;
                    reachable[b] = true;
                }
            }
        }
        if reachable[..nodes.len()].contains(&false) {
            return Err("Îlot électrique flottant".into());
        }
        // Each ideal voltage source introduces one Lagrange multiplier.
        // A cycle would leave that current indeterminate even if all the
        // imposed potential drops happen to agree at the first instant.
        let mut group: [usize; MAX_NODES] = std::array::from_fn(|i| i);
        for src in sources.iter().filter(|s| s.voltage) {
            let (a, b) = (group[src.node], group[src.negative]);
            if a == b {
                return Err("Cycle de sources de tension idéales".into());
            }
            for id in &mut group {
                if *id == b {
                    *id = a;
                }
            }
        }
        let terminals =
            2 * (sources.len() + heat.len()) + commands + controlled_count + 3 * heaters.len();
        events.sort_by(f64::total_cmp);
        events.dedup();
        Ok(Self {
            sources,
            heat,
            heaters,
            nodes,
            commands,
            terminals,
            signals: signals.into_keys().collect(),
            first_free,
            floating,
        })
    }

    pub fn electrical_nodes(&self) -> &[usize] {
        &self.nodes
    }
    pub fn terminal(&self, net: usize) -> Result<usize> {
        self.nodes
            .iter()
            .position(|&n| n == net)
            .ok_or_else(|| "Voltmètre hors du circuit électrique".into())
    }
    pub fn branch(&self, id: &str) -> Result<usize> {
        self.heaters
            .iter()
            .position(|h| h.id == id)
            .ok_or_else(|| "Ampèremètre sans branche".into())
    }
    pub fn fixed_resistance(&self) -> bool {
        self.heaters.iter().all(|h| h.alpha == 0.)
    }
    pub fn varies_within_step(&self) -> bool {
        self.sources
            .iter()
            .map(|s| s.drive)
            .chain(self.heat.iter().map(|s| s.drive))
            .any(|d| matches!(d, Drive::Ramp(..) | Drive::Sine(..)))
    }
    pub fn levels(&self, t: f64, event_time: f64) -> (Levels, Levels) {
        let mut values = [0.; MAX_SOURCES];
        for (value, src) in values.iter_mut().zip(&self.sources) {
            *value = src.drive.value(t, event_time) * src.scale;
        }
        let mut watts = [0.; MAX_SOURCES];
        for (value, src) in watts.iter_mut().zip(&self.heat) {
            *value = src.drive.value(t, event_time) * src.scale;
        }
        (values, watts)
    }
    pub fn labels(&self) -> Vec<String> {
        if self.heaters.len() == 1 && self.sources.len() == 1 {
            return vec![];
        }
        self.sources
            .iter()
            .map(|s| format!("Puissance fournie · {} (W)", s.label))
            .chain(self.heaters.iter().map(|h| {
                format!(
                    "Puissance dissipée · {} (W)",
                    h.block["name"].as_str().unwrap_or(h.id)
                )
            }))
            .collect()
    }
    pub fn powers<'b>(&self, s: &'b Sample) -> impl Iterator<Item = f64> + 'b {
        s.supplied[..self.sources.len()]
            .iter()
            .chain(&s.power[..self.heaters.len()])
            .copied()
    }
    pub fn sample(&self, y: &[f64], levels: Levels) -> Result<Sample> {
        if y.iter().any(|t| *t < 0. || !t.is_finite()) {
            return Err("Température hors domaine".into());
        }
        let mut result = Sample::default();
        let v = &mut result.potential;
        let mut g = [0.; MAX_MASSES];
        for (i, h) in self.heaters.iter().enumerate() {
            let resistance = h.r * (1. + h.alpha * (y[h.state] - h.reference));
            if resistance <= 0. || !resistance.is_finite() {
                return Err("Résistance hors domaine".into());
            }
            g[i] = resistance.recip();
        }
        if self.floating {
            result.supplied = self.constrained(&g, levels, v)?;
        } else {
            let free = self.first_free;
            let count = self.nodes.len() - free;
            let mut rhs = DVector::zeros(count);
            for (src, level) in self.sources.iter().zip(levels) {
                if src.voltage {
                    v[src.node] = level;
                } else {
                    rhs[src.node - free] = level;
                }
            }
            if count > 0 {
                let mut matrix = DMatrix::<f64>::zeros(count, count);
                for (h, conductance) in self.heaters.iter().zip(g) {
                    for (i, j) in [(h.a, h.b), (h.b, h.a)] {
                        if i < free {
                            continue;
                        }
                        matrix[(i - free, i - free)] += conductance;
                        if j < free {
                            rhs[i - free] += conductance * v[j];
                        } else {
                            matrix[(i - free, j - free)] -= conductance;
                        }
                    }
                }
                matrix
                    .cholesky()
                    .ok_or("Réseau de conductances singulier")?
                    .solve_mut(&mut rhs);
                v[free..self.nodes.len()].copy_from_slice(rhs.as_slice());
            }
        }
        let mut outgoing = [0.; MAX_NODES];
        for (i, h) in self.heaters.iter().enumerate() {
            let delta = v[h.a] - v[h.b];
            let current = delta * g[i];
            result.currents[i] = current;
            outgoing[h.a] += current;
            outgoing[h.b] -= current;
            result.power[i] = delta * current;
            result.deposits[h.state] += result.power[i];
        }
        if !self.floating {
            for (i, src) in self.sources.iter().enumerate() {
                result.supplied[i] = v[src.node]
                    * if src.voltage {
                        outgoing[src.node]
                    } else {
                        levels[i]
                    };
            }
        }
        if !result
            .supplied
            .iter()
            .chain(&result.power)
            .chain(v.iter())
            .chain(&result.currents)
            .all(|x| x.is_finite())
        {
            return Err("Puissance électrothermique non finie".into());
        }
        Ok(result)
    }
}

impl Circuit<'_> {
    // Modified nodal analysis, excluding the reference row.
    // [ G B ][V] = [I]  with positive source current flowing from n to p
    // [ B'0 ][j]   [E]  and voltage multiplier j flowing from p to n.
    fn constrained(
        &self,
        g: &[f64; MAX_MASSES],
        levels: Levels,
        v: &mut [f64; MAX_NODES],
    ) -> Result<Levels> {
        let nodes = self.nodes.len() - 1;
        let size = nodes + self.sources.iter().filter(|s| s.voltage).count();
        let mut a = DMatrix::<f64>::zeros(size, size);
        let mut rhs = DVector::zeros(size);
        for (h, &conductance) in self.heaters.iter().zip(g) {
            for (i, j) in [(h.a, h.b), (h.b, h.a)] {
                if i != 0 {
                    a[(i - 1, i - 1)] += conductance;
                    if j != 0 {
                        a[(i - 1, j - 1)] -= conductance;
                    }
                }
            }
        }
        let mut k = nodes;
        for (src, level) in self.sources.iter().zip(levels) {
            for (i, sign) in [(src.node, 1.), (src.negative, -1.)] {
                if i == 0 {
                    continue;
                }
                if src.voltage {
                    a[(i - 1, k)] = sign;
                    a[(k, i - 1)] = sign;
                } else {
                    rhs[i - 1] += level * sign;
                }
            }
            if src.voltage {
                rhs[k] = level;
                k += 1;
            }
        }
        // Pivoting is required because the voltage rows have a zero diagonal.
        let solution = a
            .clone()
            .full_piv_lu()
            .solve(&rhs)
            .ok_or("Contraintes électriques singulières")?;
        for i in 0..size {
            let mut residual = -rhs[i];
            let mut scale = rhs[i].abs();
            for j in 0..size {
                let t = a[(i, j)] * solution[j];
                residual += t;
                scale += t.abs();
            }
            if !residual.is_finite()
                || !scale.is_finite()
                || residual.abs() > 512. * f64::EPSILON * scale.max(1.)
            {
                return Err("Résidu de la contrainte électrique trop élevé".into());
            }
        }
        v[1..=nodes].copy_from_slice(&solution.as_slice()[..nodes]);
        let mut supplied = [0.; MAX_SOURCES];
        k = nodes;
        for (i, src) in self.sources.iter().enumerate() {
            let amps = if src.voltage {
                k += 1;
                -solution[k - 1]
            } else {
                levels[i]
            };
            supplied[i] = (v[src.node] - v[src.negative]) * amps;
        }
        Ok(supplied)
    }
}
