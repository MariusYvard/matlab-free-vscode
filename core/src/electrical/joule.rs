//! A DC or switched resistive load coupled to a thermal network.
//! Validate every net before eliminating the algebraic voltage and current.
use super::{
    endpoint, foundation::number, json, kind, thermal, BTreeMap, BTreeSet, Drive, Result, Value,
};

mod graph;
mod probes;
use graph::{Graph, HeatRates};

#[derive(Default)]
struct Cooling {
    table: Option<thermal::Table>,
    conductance: f64,
    convection: f64,
    radiation: f64,
}

impl Cooling {
    fn linear(&self) -> bool {
        self.table.is_none() && self.radiation == 0.
    }

    fn losses(&self, t: f64, ambient: f64) -> [f64; 3] {
        let delta = t - ambient;
        let emitted = if self.radiation == 0. {
            0.
        } else {
            self.radiation * delta * (t + ambient) * (t * t + ambient * ambient)
        };
        let mut g = self.conductance;
        if let Some(table) = &self.table {
            g += table.value_slope(table.mean(t, ambient)).0;
        }
        [g * delta, self.convection * delta, emitted]
    }
}

struct Mass {
    capacity: f64,
    initial: f64,
}

impl Mass {
    fn read(b: &Value, bind: &Value) -> Result<Self> {
        let p = &b["params"];
        let capacity = thermal::capacity(p, bind)?;
        Ok(Self {
            capacity,
            initial: thermal::absolute(p, "T", bind)?,
        })
    }

    // Foundation Thermal Resistor uses its own thermal storage. K_d * tc
    // is a heat capacity, not a second path to the ambient temperature.
    fn integrated(p: &Value, bind: &Value) -> Result<Self> {
        if ["mass", "cp", "thermalMassParameterization"]
            .iter()
            .any(|key| p.get(*key).is_some())
        {
            return Err("Thermal Resistor attend la paramétrisation tc et K_d".into());
        }
        let tc = match p["tc_unit"].as_str() {
            Some("ms") => number(p, "tc", "ms", bind)? * 1e-3,
            _ => number(p, "tc", "s", bind)?,
        };
        let kd = match p["K_d_unit"].as_str() {
            Some("mW/K") => number(p, "K_d", "mW/K", bind)? * 1e-3,
            _ => number(p, "K_d", "W/K", bind)?,
        };
        let capacity = tc * kd;
        if tc <= 0. || kd <= 0. || capacity <= 0. || !capacity.is_finite() {
            return Err(
                "Constante de temps et facteur de dissipation positifs et finis attendus".into(),
            );
        }
        Ok(Self {
            capacity,
            initial: thermal::absolute(p, "T", bind)?,
        })
    }
}

const LABELS: [&str; 8] = [
    "Puissance Joule (W)",
    "Flux par résistance thermique (W)",
    "Flux convectif (W)",
    "Flux radiatif (W)",
    "Énergie Joule (J)",
    "Énergie vers le milieu (J)",
    "Variation d’énergie interne (J)",
    "Résidu énergétique (J)",
];

#[derive(Default)]
struct Balance {
    traces: [Vec<f64>; LABELS.len()],
    previous: Option<(f64, f64, f64)>,
    supplied: f64,
    transferred: f64,
}

impl Balance {
    fn record(
        &mut self,
        time: f64,
        power: f64,
        losses: [f64; 3],
        stored: f64,
        output: bool,
    ) -> Result<()> {
        let total = losses.iter().sum::<f64>();
        if let Some((t, p, q)) = self.previous.replace((time, power, total)) {
            let half = 0.5 * (time - t);
            self.supplied += half * (p + power);
            self.transferred += half * (q + total);
        }
        let residual = stored + self.transferred - self.supplied;
        if !residual.is_finite() {
            return Err("Bilan électrothermique non fini".into());
        }
        if !output {
            return Ok(());
        }
        let values = [
            power,
            losses[0],
            losses[1],
            losses[2],
            self.supplied,
            self.transferred,
            stored,
            residual,
        ];
        for (trace, value) in self.traces.iter_mut().zip(values) {
            trace.push(value);
        }
        Ok(())
    }
}

pub(super) fn simulate(sys: &Value, time: &[f64], pins: &BTreeMap<String, usize>) -> Result<Value> {
    let raw = sys["blocks"].as_array().ok_or("Blocs absents")?;
    let mut normalized = probes::normalize(raw, pins)?;
    let series = probes::collapse(raw, &mut normalized)?;
    let pins = &normalized;
    let mut ids = BTreeSet::new();
    let mut blocks = BTreeMap::new();
    let mut paths = Vec::new();
    let mut masses = Vec::new();
    for b in raw {
        let id = b["id"].as_str().ok_or("Identifiant absent")?;
        if !ids.insert(id) {
            return Err("Identifiant électrothermique dupliqué".into());
        }
        let typ = kind(b);
        if probes::instrument(&typ) {
            continue;
        }
        if typ == "Thermal Mass" {
            masses.push((id, b));
        } else if graph::path_kind(&typ) {
            paths.push((typ, id, &b["params"]));
        } else if blocks.insert(typ, (id, b)).is_some() {
            return Err("Un exemplaire de chaque composant électrothermique attendu".into());
        }
    }
    let integrated = blocks.contains_key("Thermal Resistor");
    let resistor = if integrated {
        "Thermal Resistor"
    } else {
        "Resistor"
    };
    let heater = blocks
        .get(resistor)
        .and_then(|(id, _)| pins.get(&endpoint(id, "rconn:2")))
        .ok_or("Port thermique de la résistance chauffante manquant")?;
    if !integrated {
        let heated = masses
            .iter()
            .position(|(id, _)| pins.get(&endpoint(id, "lconn:1")) == Some(heater))
            .ok_or("Relier une masse thermique à la résistance chauffante")?;
        blocks.insert("Thermal Mass".into(), masses.swap_remove(heated));
    }
    if masses.len() >= graph::MAX_MASSES {
        return Err(format!(
            "Au plus {} masses thermiques, chauffage inclus",
            graph::MAX_MASSES
        ));
    }
    let housing = if let [(_, b)] = masses.as_slice() {
        Some(*b)
    } else {
        None
    };
    let mut sources = [
        "DC Voltage Source",
        "DC Current Source",
        "Controlled Voltage Source",
        "Controlled Current Source",
    ]
    .into_iter()
    .filter(|name| blocks.contains_key(*name));
    let source = sources.next().ok_or("Source électrothermique manquante")?;
    if sources.next().is_some() {
        return Err("Une seule source électrothermique attendue".into());
    }
    let controlled = source.starts_with("Controlled");
    let voltage = source.ends_with("Voltage Source");
    let get = |k: &str| {
        blocks
            .get(k)
            .copied()
            .ok_or_else(|| format!("Composant manquant · {k}"))
    };
    let mut nets = BTreeSet::new();
    let mut terminals = 0;
    for group in [
        &[(source, "lconn:1"), (resistor, "lconn:1")][..],
        &[
            (source, if controlled { "rconn:2" } else { "rconn:1" }),
            (resistor, "rconn:1"),
            ("Electrical Reference", "lconn:1"),
        ],
        &[(resistor, "rconn:2")],
        &[("Temperature Source", "lconn:1")],
        &[("Thermal Reference", "lconn:1")],
    ] {
        let mut net = None;
        for &(name, port) in group {
            let key = endpoint(get(name)?.0, port);
            let pin = *pins
                .get(&key)
                .ok_or_else(|| format!("Borne manquante · {key}"))?;
            if net.replace(pin).is_some_and(|p| p != pin) {
                return Err(format!("Connexion incorrecte · {name}"));
            }
            terminals += 1;
        }
        if !nets.insert(net.unwrap()) {
            return Err("Nœuds électrothermiques confondus".into());
        }
    }
    let bind = &sys["bindings"];
    let mut events = Vec::new();
    let mut command = None;
    let (drive, scale) = if controlled {
        let duration = time[time.len() - 1];
        let (converter, block) = get("Simulink-PS Converter")?;
        if block["params"]["FilteringAndDerivatives"] == "filter" {
            return Err("Filtrage du convertisseur de commande non pris en charge".into());
        }
        let signal = pins
            .get(&endpoint(converter, "rconn:1"))
            .copied()
            .ok_or("Convertisseur de commande non relié")?;
        if pins.get(&endpoint(get(source)?.0, "rconn:1")) != Some(&signal) || !nets.insert(signal) {
            return Err("Port de commande de la source mal relié".into());
        }
        terminals += 2;
        let (_, scale) = super::converter_unit(&block["params"], !voltage)?;
        let mut generators = ["Step", "PulseGenerator", "DiscretePulseGenerator"]
            .into_iter()
            .filter_map(|name| blocks.get(name).copied());
        let (id, generator) = generators
            .next()
            .ok_or("Échelon ou impulsion de commande attendu")?;
        if generators.next().is_some() {
            return Err("Une seule commande électrique attendue".into());
        }
        command = Some((id, converter));
        let p = &generator["params"];
        let drive = if kind(generator) == "Step" {
            let at = super::param(p, "Time", 1., bind)?;
            if at > 0. && at < duration {
                events.push(at);
            }
            Drive::Step(
                at,
                super::param(p, "Before", 0., bind)?,
                super::param(p, "After", 1., bind)?,
            )
        } else {
            let pulse = crate::simulation::Pulse::parse(p, bind, time[1])?;
            pulse.events(duration, &mut events)?;
            Drive::Pulse(pulse)
        };
        (drive, scale)
    } else {
        let (key, unit) = if voltage { ("v0", "V") } else { ("i0", "A") };
        (
            Drive::Fixed(number(&get(source)?.1["params"], key, unit, bind)?),
            1.,
        )
    };
    let supply = |t| drive.value(t, t) * scale;
    let net = |name| -> Result<usize> { Ok(pins[&endpoint(get(name)?.0, "lconn:1")]) };
    if let Some(pin) = pins.get(&endpoint(get("Temperature Source")?.0, "rconn:1")) {
        if *pin != net("Thermal Reference")? {
            return Err("Relier la source de température à la référence thermique".into());
        }
        terminals += 1;
    }
    let air = net("Temperature Source")?;
    let mut mass_nets = vec![*heater];
    terminals += usize::from(!integrated) + masses.len() + 2 * paths.len();
    for (id, _) in &masses {
        let pin = *pins
            .get(&endpoint(id, "lconn:1"))
            .ok_or("Masse non connectée")?;
        if !nets.insert(pin) {
            return Err("Nœud thermique de masse confondu avec un autre nœud".into());
        }
        mass_nets.push(pin);
    }
    let graph = Graph::compile(paths, pins, &mass_nets, air, bind)?;
    let mut probes = probes::Probes::compile(
        sys,
        pins,
        probes::Nodes {
            masses: &mass_nets,
            positive: net(resistor)?,
            ground: net("Electrical Reference")?,
            air,
            zero: net("Thermal Reference")?,
        },
        series,
        &graph,
    )?;
    terminals += probes.terminals;
    if probes.config.is_some_and(|pin| !nets.contains(&pin)) {
        return Err("Configuration de solveur hors du réseau physique".into());
    }
    let links: Vec<_> = sys["links"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["physical"] != true)
        .collect();
    let wired = |from, to| {
        links.iter().any(|link| {
            link["from"] == endpoint(from, "out:1") && link["to"] == endpoint(to, "in:1")
        })
    };
    if blocks.len() != 5 + usize::from(!integrated) + 2 * usize::from(controlled)
        || pins.len() != terminals
        || links.len() != probes.count() + usize::from(controlled)
        || command.is_some_and(|(from, to)| !wired(from, to))
    {
        return Err("Une mesure de température vers un oscilloscope est attendue".into());
    }
    let mut balance = match get("Thermal Reference")?.1["params"].get("EnergyBalance") {
        None => None,
        Some(v) if v == "off" => None,
        Some(v) if v == "on" => Some(Balance::default()),
        _ => return Err("EnergyBalance attend on ou off".into()),
    };
    let read = |k, key, unit| number(&get(k)?.1["params"], key, unit, bind);
    let p = &get(resistor)?.1["params"];
    let r = read(resistor, if integrated { "R0" } else { "R" }, "Ohm")?;
    let body_mass = if integrated {
        Mass::integrated(p, bind)?
    } else {
        Mass::read(get("Thermal Mass")?.1, bind)?
    };
    let mut storage = vec![body_mass];
    for (_, b) in masses {
        storage.push(Mass::read(b, bind)?);
    }
    let ambient = thermal::absolute(&get("Temperature Source")?.1["params"], "temperature", bind)?;
    let alpha = if !integrated && p["alpha"].is_null() {
        0.
    } else {
        read(resistor, "alpha", "1/K")?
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
    let rates = |y: &[f64], drive: f64| -> Result<HeatRates> {
        let temp = y[0];
        let resistance = r * (1. + alpha * (temp - reference));
        if y.iter().any(|t| *t < 0. || !t.is_finite())
            || resistance <= 0.
            || !resistance.is_finite()
        {
            return Err("Température ou résistance hors domaine".into());
        }
        let power = drive.powi(2) * if voltage { 1. / resistance } else { resistance };
        graph.rates(y, ambient, power)
    };
    let mut implicit = if alpha == 0. {
        graph.linear(&storage)
    } else {
        None
    };
    let mut evolve = |state: &mut [f64], a, b, drive| {
        let mut rhs = |_: f64, y: &[f64], dx: &mut [f64]| {
            let q = rates(y, drive)?;
            for (i, mass) in storage.iter().enumerate() {
                dx[i] = q.net[i] / mass.capacity;
            }
            Ok(())
        };
        if let Some(solver) = &mut implicit {
            return solver.step(state, a, b, rhs);
        }
        crate::stiff::step_into(state, a, b, &mut rhs)
    };
    let adaptive = sys["solver"] == "adaptive";
    let mut integrator = crate::adaptive::Integrator::new(2);
    let mut state: Vec<_> = storage.iter().map(|m| m.initial).collect();
    let mut case_values = Vec::new();
    let mut transfers = Vec::new();
    let mut record = |t: f64, y: &[f64], drive, output: bool| -> Result<()> {
        let q = rates(y, drive)?;
        if let Some(observer) = &mut balance {
            let stored = storage
                .iter()
                .zip(y)
                .map(|(mass, &t)| mass.capacity * (t - mass.initial))
                .sum();
            if housing.is_some() && output {
                transfers.push(q.internal);
            }
            observer.record(t, q.power, q.external, stored, output)?;
        }
        if !output {
            return Ok(());
        }
        if housing.is_some() {
            case_values.push(y[1])
        }
        let resistance = r * (1. + alpha * (y[0] - reference));
        let (current, potential) = if voltage {
            (drive / resistance, drive)
        } else {
            (drive, drive * resistance)
        };
        probes.record(y, ambient, current, potential, &q.flux)
    };
    // Both sides of an edge share the same thermal state. Record the left
    // power for integration and the right power for the next interval.
    // Never let an adaptive trial straddle a supply discontinuity.
    record(time[0], &state, supply(time[0]), true)?;
    let mut start = time[0];
    let mut edges = events.into_iter().peekable();
    for &t in &time[1..] {
        while start < t {
            let end = edges.next_if(|&edge| edge <= t).unwrap_or(t);
            if end <= start {
                continue;
            }
            let level = supply(start + (end - start) / 2.);
            if adaptive {
                integrator.advance(
                    &mut state,
                    start,
                    end,
                    |y, a, b| evolve(y, a, b, level),
                    |x| *x,
                )?;
            } else {
                evolve(&mut state, start, end, level)?;
            }
            let right = supply(end);
            if right != level {
                record(end, &state, level, false)?;
            }
            record(end, &state, right, end == t)?;
            start = end;
        }
    }
    let mut traces = probes.finish(housing, case_values);
    if let Some(observer) = balance {
        for (i, (name, series)) in LABELS.into_iter().zip(observer.traces).enumerate() {
            traces.push(
                json!({"scope":"Bilan électrothermique","port":i+1,"source":name,"values":series}),
            );
        }
        if housing.is_some() {
            traces.push(json!({"scope":"Bilan électrothermique","port":LABELS.len()+1,"source":"Flux vers le boîtier (W)","values":transfers}));
        }
    }
    Ok(
        json!({"states":state.len(),"substeps":integrator.accepted,"time":time,
        "method":if adaptive{"Électrothermique · TR-BDF2 adaptatif"}else{"Électrothermique · TR-BDF2"},
        "traces":traces}),
    )
}
