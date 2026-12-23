//! Resolve Simscape ports by their declared component IDs, then eliminate
//! ideal series sensors while retaining their orientation and observation.
use super::*;
type Pins = BTreeMap<String, usize>;

pub(super) fn instrument(kind: &str) -> bool {
    matches!(
        kind,
        "Temperature Sensor"
            | "Current Sensor"
            | "Heat Flow Rate Sensor"
            | "PS-Simulink Converter"
            | "Scope"
            | "Outport"
            | "Solver Configuration"
    )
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
                | "Current Sensor"
                | "Heat Flow Rate Sensor"
                | "Controlled Voltage Source"
                | "Controlled Current Source"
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
                    ("Controlled Voltage Source", "vT") | ("Controlled Current Source", "iT") => {
                        "rconn:1"
                    }
                    (_, "p" | "A") => "lconn:1",
                    (_, "n" | "B") => "rconn:2",
                    ("Temperature Sensor", "T")
                    | ("Current Sensor", "I")
                    | ("Heat Flow Rate Sensor", "H") => "rconn:1",
                    ("Controlled Voltage Source" | "Controlled Current Source", _)
                        if p["type"] == "input" =>
                    {
                        "rconn:1"
                    }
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
        let expected = if typ == "Thermal Mass" { 1 } else { 3 };
        if mapping.len() != expected || mapping.keys().any(|key| result.contains_key(key)) {
            return Err(format!("{expected} bornes Simscape distinctes attendues"));
        }
        result.extend(mapping);
    }
    Ok(result)
}

#[derive(Clone, Copy, PartialEq)]
enum Node {
    Body,
    Case,
    Ambient,
    Zero,
}
impl Node {
    fn value(self, state: &[f64], ambient: f64) -> f64 {
        match self {
            Self::Body => state[0],
            Self::Case => state[1],
            Self::Ambient => ambient,
            Self::Zero => 0.,
        }
    }
}
enum Quantity {
    Temperature(Node, Node),
    Current(f64),
    Heat(Node, Node, f64),
}
struct Probe {
    name: String,
    scope: String,
    port: usize,
    order: usize,
    quantity: Quantity,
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
                    || matches!(typ.as_str(), "Temperature Sensor" | "Solver Configuration")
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
                } else {
                    typ == "Thermal Resistance"
                };
                if valid && *port != "rconn:2" {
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

pub(super) struct Nodes {
    pub body: usize,
    pub case: Option<usize>,
    pub air: usize,
    pub zero: usize,
}

impl Probes {
    pub(super) fn compile(
        sys: &Value,
        pins: &Pins,
        nodes: Nodes,
        mut series: BTreeMap<String, (String, String, f64)>,
    ) -> Result<Self> {
        let raw = sys["blocks"].as_array().ok_or("Blocs absents")?;
        let links = sys["links"].as_array().ok_or("Liaisons absentes")?;
        let node = |net| match net {
            n if n == nodes.body => Ok(Node::Body),
            n if Some(n) == nodes.case => Ok(Node::Case),
            n if n == nodes.air => Ok(Node::Ambient),
            n if n == nodes.zero => Ok(Node::Zero),
            _ => Err("Sonde hors du réseau thermique"),
        };
        let mut channels = Vec::new();
        let mut terminals = 0;
        let mut config = None;
        let mut converters = BTreeMap::new();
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
                "PS-Simulink Converter" => {
                    let signal = pin(pins, id, "lconn:1")?;
                    if pins.values().filter(|&&net| net == signal).count() != 2
                        || converters.insert(signal, (id, b)).is_some()
                    {
                        return Err("Connexion de mesure physique ambiguë".into());
                    }
                    terminals += 1;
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
                    if !(1..=16).contains(&count) || (out && count != 1) {
                        return Err("Une à seize voies de mesure attendues".into());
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
                "Temperature Sensor" | "Current Sensor" | "Heat Flow Rate Sensor"
            ) {
                continue;
            }
            let id = b["id"].as_str().ok_or("Identifiant de sonde absent")?;
            let signal = pin(pins, id, "rconn:1")?;
            let (converter, c) = converters
                .remove(&signal)
                .ok_or("Convertisseur de mesure absent")?;
            let output = endpoint(converter, "out:1");
            let mut wired = links
                .iter()
                .filter(|l| l["physical"] != true && l["from"] == output);
            let dst = wired
                .next()
                .and_then(|l| l["to"].as_str())
                .ok_or("Signal de mesure non relié")?;
            if wired.next().is_some() {
                return Err("Une sortie par convertisseur de mesure attendue".into());
            }
            let (order, port, scope) = sinks
                .remove(dst)
                .ok_or("Sortie de mesure absente ou déjà utilisée")?;
            let p = &c["params"];
            let unit = p["Unit"].as_str().unwrap_or("inherit");
            let (quantity, unit, divisor, offset) = if typ == "Temperature Sensor" {
                let a = node(pin(pins, id, "lconn:1")?)?;
                let b = node(pin(pins, id, "rconn:2")?)?;
                let (u, d, o) = match unit {
                    "inherit" | "K" => ("K", 1., 0.),
                    "degC" | "degF" if b != Node::Zero || p["AffineConversion"] == "on" => {
                        thermal::reading(p, b == Node::Zero)?
                    }
                    _ => return Err("Conversion de température incompatible".into()),
                };
                (Quantity::Temperature(a, b), u, d, o)
            } else {
                let (element, side, sign) = series.remove(id).ok_or("Sonde série absente")?;
                if p["AffineConversion"] == "on" {
                    return Err("Conversion affine réservée aux températures".into());
                }
                if typ == "Current Sensor" {
                    let (u, d) = super::super::converter_unit(p, true)?;
                    (
                        Quantity::Current(if side == "lconn:1" { sign } else { -sign }),
                        u,
                        d,
                        0.,
                    )
                } else {
                    let resistance = raw
                        .iter()
                        .find(|r| r["id"] == element)
                        .ok_or("Résistance thermique absente")?;
                    let r = thermal::resistance(&resistance["params"], &sys["bindings"])?;
                    let other = if side == "lconn:1" {
                        "rconn:1"
                    } else {
                        "lconn:1"
                    };
                    let a = node(pin(pins, &element, &side)?)?;
                    let b = node(pin(pins, &element, other)?)?;
                    let (u, d) = match unit {
                        "inherit" | "W" => ("W", 1.),
                        "mW" => ("mW", 1e-3),
                        "kW" => ("kW", 1e3),
                        _ => return Err("Flux thermique attendu en W, mW ou kW".into()),
                    };
                    (Quantity::Heat(a, b, sign / r), u, d, 0.)
                }
            };
            terminals += 3;
            channels.push(Probe {
                name: b["name"].as_str().unwrap_or(id).to_owned(),
                scope: scope.to_owned(),
                port,
                order,
                quantity,
                unit: unit.to_owned(),
                divisor,
                offset,
                values: Vec::new(),
            });
        }
        if !converters.is_empty() || !sinks.is_empty() || !(1..=16).contains(&channels.len()) {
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
    pub(super) fn record(&mut self, state: &[f64], ambient: f64, current: f64) -> Result<()> {
        for channel in &mut self.channels {
            let value = match channel.quantity {
                Quantity::Temperature(a, b) => a.value(state, ambient) - b.value(state, ambient),
                Quantity::Current(sign) => sign * current,
                Quantity::Heat(a, b, g) => g * (a.value(state, ambient) - b.value(state, ambient)),
            } / channel.divisor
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
            if c.order == 0 && matches!(c.quantity, Quantity::Temperature(Node::Body, Node::Zero)) {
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
