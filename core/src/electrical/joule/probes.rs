//! Resolve Simscape ports by their declared component IDs, then eliminate
//! ideal series sensors while retaining their orientation and observation.
use super::*;
mod signals;
type Pins = BTreeMap<String, usize>;

pub(super) fn instrument(kind: &str) -> bool {
    matches!(
        kind,
        "Temperature Sensor"
            | "Voltage Sensor"
            | "Current Sensor"
            | "Heat Flow Rate Sensor"
            | "PS Gain"
            | "PS Abs"
            | "PS Bias"
            | "PS Saturation"
            | "PS-Simulink Converter"
            | "Scope"
            | "Outport"
            | "Solver Configuration"
    )
}

fn absolute_sensor(b: &Value) -> Result<bool> {
    match b["params"]["temperature_measure"].as_str() {
        None | Some("Difference" | "foundation.enum.MeasurementReference.difference") => Ok(false),
        Some("Absolute" | "foundation.enum.MeasurementReference.absolute") => Ok(true),
        _ => Err("Référence de température inconnue".into()),
    }
}

fn pin(pins: &Pins, id: &str, port: &str) -> Result<usize> {
    pins.get(&endpoint(id, port))
        .copied()
        .ok_or_else(|| format!("Borne absente · {id}#{port}"))
}

// Physical connector order can differ between a hand-written MDL and a
// native Simscape SLX, even for the same library block.
pub(super) fn normalize(raw: &[Value], pins: &Pins) -> Result<Pins> {
    let mut result = pins.clone();
    for b in raw {
        let Some(config) = b["params"]["InternalSimscapePortConfiguration"].as_str() else {
            continue;
        };
        let typ = kind(b);
        if !matches!(
            typ.as_str(),
            "Thermal Resistor"
                | "Thermal Mass"
                | "Temperature Sensor"
                | "Voltage Sensor"
                | "Current Sensor"
                | "Heat Flow Rate Sensor"
                | "Controlled Voltage Source"
                | "Controlled Current Source"
                | "Controlled Heat Flow Rate Source"
                | "Heat Flow Rate Source"
        ) {
            continue;
        }
        let id = b["id"].as_str().ok_or("Identifiant physique absent")?;
        let meta: Value =
            serde_json::from_str(config).map_err(|_| "Description de ports Simscape invalide")?;
        let mut mapping = BTreeMap::new();
        for (side, prefix) in [("Left", "lconn"), ("Right", "rconn")] {
            for (i, p) in meta[side]
                .as_array()
                .ok_or("Côté de port Simscape absent")?
                .iter()
                .enumerate()
            {
                let name = p["id"].as_str().ok_or("Nom de port Simscape absent")?;
                let internal = match (typ.as_str(), name) {
                    ("Thermal Resistor", "H") => "rconn:2",
                    ("Thermal Resistor", "n") => "rconn:1",
                    ("Thermal Mass", "M") => "lconn:1",
                    // Fixed sources have no signal terminal. Simscape can
                    // place outlet B on the left, while MDL uses A first.
                    ("Heat Flow Rate Source", "A") => "lconn:1",
                    ("Heat Flow Rate Source", "B") => "rconn:1",
                    ("Heat Flow Rate Source", _) => {
                        return Err(format!("Port de source thermique inconnu · {name}"))
                    }
                    ("Controlled Voltage Source", "vT")
                    | ("Controlled Current Source", "iT")
                    | ("Controlled Heat Flow Rate Source", "S") => "rconn:1",
                    (_, "p" | "A") => "lconn:1",
                    (_, "n" | "B") => "rconn:2",
                    ("Temperature Sensor", "T")
                    | ("Voltage Sensor", "V")
                    | ("Current Sensor", "I")
                    | ("Heat Flow Rate Sensor", "H") => "rconn:1",
                    (
                        "Controlled Voltage Source"
                        | "Controlled Current Source"
                        | "Controlled Heat Flow Rate Source",
                        _,
                    ) if p["type"] == "input" => "rconn:1",
                    _ => return Err(format!("Port Simscape non reconnu · {typ} {name}")),
                };
                let original = endpoint(id, &format!("{prefix}:{}", i + 1));
                let net = result
                    .remove(&original)
                    .ok_or_else(|| format!("Borne Simscape non reliée · {original}"))?;
                if mapping.insert(endpoint(id, internal), net).is_some() {
                    return Err("Borne Simscape dupliquée".into());
                }
            }
        }
        let expected = match typ.as_str() {
            "Thermal Mass" => 1,
            "Heat Flow Rate Source" => 2,
            "Temperature Sensor" if absolute_sensor(b)? => 2,
            _ => 3,
        };
        if mapping.len() != expected || mapping.keys().any(|key| result.contains_key(key)) {
            return Err(format!("{expected} bornes Simscape distinctes attendues"));
        }
        result.extend(mapping);
    }
    Ok(result)
}

#[derive(Clone, Copy, PartialEq)]
enum Node {
    Mass(usize),
    Junction(usize),
    Ambient,
    Zero,
}
impl Node {
    fn value(self, state: &[f64], ambient: f64, junctions: &[f64]) -> f64 {
        match self {
            Self::Mass(i) => state[i],
            Self::Junction(i) => junctions[i],
            Self::Ambient => ambient,
            Self::Zero => 0.,
        }
    }
}
#[derive(Clone, Copy)]
enum Quantity {
    Temperature(Node, Node),
    Current(usize, f64),
    Voltage(usize, usize),
    Heat(usize, f64),
}
struct Probe {
    name: String,
    scope: String,
    port: usize,
    order: usize,
    quantity: Quantity,
    stages: Vec<signals::Stage>,
    unit: String,
    divisor: f64,
    offset: f64,
    values: Vec<f64>,
}
pub(super) struct Probes {
    channels: Vec<Probe>,
    pub terminals: usize,
    pub config: Option<usize>,
}

// A series sensor is unambiguous when one side isolates a resistor terminal.
// Thermal probes and a solver configuration are ideal, non-loading branches.
pub(super) fn collapse(
    raw: &[Value],
    pins: &mut Pins,
) -> Result<BTreeMap<String, (String, String, f64)>> {
    let mut series = BTreeMap::new();
    for sensor in raw {
        let current = match kind(sensor).as_str() {
            "Current Sensor" => true,
            "Heat Flow Rate Sensor" => false,
            _ => continue,
        };
        let id = sensor["id"].as_str().ok_or("Capteur sans identifiant")?;
        let a = pin(pins, id, "lconn:1")?;
        let b = pin(pins, id, "rconn:2")?;
        if a == b {
            return Err("Capteur série court-circuité".into());
        }
        let mut isolated = None;
        for (side, sign) in [(a, -1.), (b, 1.)] {
            let mut ends = Vec::new();
            for block in raw {
                let typ = kind(block);
                let other = block["id"].as_str().ok_or("Composant sans identifiant")?;
                if other == id
                    || matches!(
                        typ.as_str(),
                        "Temperature Sensor" | "Voltage Sensor" | "Solver Configuration"
                    )
                {
                    continue;
                }
                for port in ["lconn:1", "rconn:1", "rconn:2"] {
                    if pins.get(&endpoint(other, port)) == Some(&side) {
                        ends.push((other, port, typ.clone()))
                    }
                }
            }
            if let [(other, port, typ)] = ends.as_slice() {
                let valid = if current {
                    matches!(typ.as_str(), "Thermal Resistor" | "Resistor")
                } else if circuit::heat_source(typ) {
                    let outlet = if typ.starts_with("Controlled") {
                        "rconn:2"
                    } else {
                        "rconn:1"
                    };
                    *port == "lconn:1" || *port == outlet
                } else {
                    graph::path_kind(typ)
                };
                if valid && (*port != "rconn:2" || circuit::heat_source(typ)) {
                    isolated = Some(((*other).to_owned(), (*port).to_owned(), sign));
                    break;
                }
            }
        }
        series.insert(
            id.to_owned(),
            isolated.ok_or("Capteur de courant ou de flux attendu en série avec une résistance")?,
        );
        for net in pins.values_mut() {
            if *net == b {
                *net = a;
            }
        }
    }
    Ok(series)
}

pub(super) struct Nodes<'a> {
    pub masses: &'a [usize],
    pub circuit: &'a circuit::Circuit<'a>,
    pub air: usize,
    pub zero: usize,
}

impl Probes {
    pub(super) fn compile(
        sys: &Value,
        pins: &Pins,
        nodes: Nodes<'_>,
        series: BTreeMap<String, (String, String, f64)>,
        graph: &Graph<'_>,
    ) -> Result<Self> {
        let raw = sys["blocks"].as_array().ok_or("Blocs absents")?;
        let links = sys["links"].as_array().ok_or("Liaisons absentes")?;
        let node = |net| match net {
            n if n == nodes.air => Ok(Node::Ambient),
            n if n == nodes.zero => Ok(Node::Zero),
            n => nodes
                .masses
                .iter()
                .position(|&id| id == n)
                .map(Node::Mass)
                .or_else(|| {
                    graph
                        .junctions
                        .iter()
                        .position(|&id| id == n)
                        .map(Node::Junction)
                })
                .ok_or("Sonde hors du réseau thermique"),
        };
        let mut channels = Vec::new();
        let mut terminals = 0;
        let mut config = None;
        let mut converters = signals::Lines::default();
        let mut sinks = BTreeMap::new();
        let mut orders = BTreeSet::new();
        for b in raw {
            let id = b["id"].as_str().ok_or("Identifiant absent")?;
            match kind(b).as_str() {
                "Solver Configuration" => {
                    if config.replace(pin(pins, id, "rconn:1")?).is_some() {
                        return Err("Configuration de solveur dupliquée".into());
                    }
                    terminals += 1;
                }
                typ @ ("PS-Simulink Converter"
                | "PS Gain"
                | "PS Abs"
                | "PS Bias"
                | "PS Saturation") => {
                    let signal = pin(pins, id, "lconn:1")?;
                    converters.add(signal, id, b);
                    terminals += if typ == "PS-Simulink Converter" { 1 } else { 2 };
                }
                "Scope" | "Outport" => {
                    let out = b["type"] == "Outport";
                    let order = if out {
                        b["params"]["Port"]
                            .as_str()
                            .unwrap_or("1")
                            .parse::<usize>()
                            .map_err(|_| "Numéro de sortie invalide")?
                    } else {
                        0
                    };
                    if out && (order == 0 || !orders.insert(order)) {
                        return Err("Numéro de sortie absent ou dupliqué".into());
                    }
                    let count = b["params"]["NumInputPorts"]
                        .as_str()
                        .unwrap_or("1")
                        .parse::<usize>()
                        .map_err(|_| "Nombre de voies invalide")?;
                    if !(1..=32).contains(&count) || (out && count != 1) {
                        return Err("Une à trente-deux voies de mesure attendues".into());
                    }
                    for port in 1..=count {
                        sinks.insert(
                            endpoint(id, &format!("in:{port}")),
                            (order, port, b["name"].as_str().unwrap_or(id)),
                        );
                    }
                }
                _ => {}
            }
        }
        for b in raw {
            let typ = kind(b);
            if !matches!(
                typ.as_str(),
                "Temperature Sensor"
                    | "Current Sensor"
                    | "Voltage Sensor"
                    | "Heat Flow Rate Sensor"
            ) {
                continue;
            }
            let id = b["id"].as_str().ok_or("Identifiant de sonde absent")?;
            let signal = pin(pins, id, "rconn:1")?;
            let si = match typ.as_str() {
                "Current Sensor" => "A",
                "Voltage Sensor" => "V",
                "Temperature Sensor" => "K",
                _ => "W",
            };
            let receivers = converters.take(signal, si, pins, &sys["bindings"])?;
            let absolute = typ == "Temperature Sensor" && absolute_sensor(b)?;
            terminals += if absolute { 2 } else { 3 };
            for (converter, c, stages) in receivers {
                let p = &c["params"];
                let unit = p["Unit"].as_str().unwrap_or("inherit");
                if typ != "Temperature Sensor" && p["AffineConversion"] == "on" {
                    return Err("Conversion affine réservée aux températures".into());
                }
                let (quantity, unit, divisor, offset) = if typ == "Temperature Sensor" {
                    let a = node(pin(pins, id, "lconn:1")?)?;
                    let b = if absolute {
                        Node::Zero
                    } else {
                        node(pin(pins, id, "rconn:2")?)?
                    };
                    let (u, d, o) = match unit {
                        "inherit" | "K" => ("K", 1., 0.),
                        "mK" if p["AffineConversion"] != "on" => ("mK", 1e-3, 0.),
                        "degC" | "degF" if b != Node::Zero || p["AffineConversion"] == "on" => {
                            thermal::reading(p, b == Node::Zero)?
                        }
                        _ => return Err("Conversion de température incompatible".into()),
                    };
                    (Quantity::Temperature(a, b), u, d, o)
                } else if typ == "Voltage Sensor" {
                    let terminal = |port| nodes.circuit.terminal(pin(pins, id, port)?);
                    let (u, d) = super::super::converter_unit(p, false)?;
                    (
                        Quantity::Voltage(terminal("lconn:1")?, terminal("rconn:2")?),
                        u,
                        d,
                        0.,
                    )
                } else {
                    let (element, side, sign) =
                        series.get(id).cloned().ok_or("Sonde série absente")?;
                    if typ == "Current Sensor" {
                        let (u, d) = super::super::converter_unit(p, true)?;
                        (
                            Quantity::Current(
                                nodes.circuit.branch(&element)?,
                                if side == "lconn:1" { sign } else { -sign },
                            ),
                            u,
                            d,
                            0.,
                        )
                    } else {
                        let branch = graph.branch(&element)?;
                        let sign = if side == "lconn:1" { sign } else { -sign };
                        let (u, d) = match unit {
                            "inherit" | "W" => ("W", 1.),
                            "mW" => ("mW", 1e-3),
                            "uW" | "µW" => ("uW", 1e-6),
                            "nW" => ("nW", 1e-9),
                            "MW" => ("MW", 1e6),
                            "kW" => ("kW", 1e3),
                            _ => {
                                return Err(
                                    "Flux thermique attendu en nW, uW, mW, W, kW ou MW".into()
                                )
                            }
                        };
                        (Quantity::Heat(branch, sign), u, d, 0.)
                    }
                };
                let output = endpoint(converter, "out:1");
                let mut wired = links
                    .iter()
                    .filter(|l| l["physical"] != true && l["from"] == output)
                    .peekable();
                if wired.peek().is_none() {
                    return Err("Signal de mesure non relié".into());
                }
                for link in wired {
                    let dst = link["to"].as_str().ok_or("Sortie de mesure manquante")?;
                    let (order, port, scope) = sinks
                        .remove(dst)
                        .ok_or("Sortie de mesure absente ou déjà utilisée")?;
                    channels.push(Probe {
                        name: b["name"].as_str().unwrap_or(id).to_owned(),
                        scope: scope.to_owned(),
                        port,
                        order,
                        quantity,
                        stages: stages.clone(),
                        unit: unit.to_owned(),
                        divisor,
                        offset,
                        values: Vec::new(),
                    });
                }
            }
        }
        if !converters.is_empty() || !sinks.is_empty() || !(1..=32).contains(&channels.len()) {
            return Err("Relier chaque capteur à un convertisseur et une sortie".into());
        }
        channels.sort_by_key(|c| (c.order, c.port));
        Ok(Self {
            channels,
            terminals,
            config,
        })
    }
    pub(super) fn count(&self) -> usize {
        self.channels.len()
    }
    pub(super) fn record(
        &mut self,
        state: &[f64],
        ambient: f64,
        sample: &circuit::Sample,
        flux: &[f64],
        junctions: &[f64],
    ) -> Result<()> {
        for channel in &mut self.channels {
            let value = match channel.quantity {
                Quantity::Temperature(a, b) => {
                    a.value(state, ambient, junctions) - b.value(state, ambient, junctions)
                }
                Quantity::Current(i, sign) => sign * sample.currents[i],
                Quantity::Voltage(a, b) => sample.potential[a] - sample.potential[b],
                Quantity::Heat(branch, sign) => sign * flux[branch],
            };
            let value = channel.stages.iter().try_fold(value, |x, op| op.apply(x))?
                / channel.divisor
                + channel.offset;
            if !value.is_finite() {
                return Err("Mesure électrothermique non finie".into());
            }
            channel.values.push(value);
        }
        Ok(())
    }
    pub(super) fn finish(self, housing: Option<&Value>, case_values: Vec<f64>) -> Vec<Value> {
        let mut traces = Vec::new();
        let mut legacy = None;
        if let [c] = self.channels.as_slice() {
            if c.order == 0
                && matches!(c.quantity, Quantity::Temperature(Node::Mass(0), Node::Zero))
            {
                legacy = Some((c.divisor, c.offset, c.unit.clone()));
            }
        }
        for c in self.channels {
            traces.push(json!({"scope":c.scope,"port":c.port,"source":format!("{} ({})",c.name,c.unit),"values":c.values}));
        }
        if let (Some(b), Some((divisor, offset, unit))) = (housing, legacy) {
            let label = b["name"].as_str().unwrap_or("Boîtier");
            let values = case_values
                .into_iter()
                .map(|t| t / divisor + offset)
                .collect::<Vec<_>>();
            traces.push(json!({"scope":"État thermique","port":1,"source":format!("{label} ({unit})"),"values":values}));
        }
        traces
    }
}
