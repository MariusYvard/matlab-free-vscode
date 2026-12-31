//! Switched and DC resistive circuits coupled to a thermal network.
//! Validate every net before eliminating the algebraic voltage and current.
use super::{
    endpoint, foundation::number, json, kind, thermal, BTreeMap, BTreeSet, Drive, Result, Value,
};

mod circuit;
mod graph;
mod probes;
use graph::Graph;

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
    previous: Option<(f64, f64, f64, f64)>,
    imposed: f64,
    injection: [Vec<f64>; 2],
    supplied: f64,
    transferred: f64,
}

impl Balance {
    fn record(
        &mut self,
        time: f64,
        rates: &graph::HeatRates,
        stored: f64,
        output: bool,
    ) -> Result<()> {
        let (power, losses, imposed) = (rates.power, rates.external, rates.imposed);
        let total = losses.iter().sum::<f64>();
        if let Some((t, p, q, i)) = self.previous.replace((time, power, total, imposed)) {
            let half = 0.5 * (time - t);
            self.supplied += half * (p + power);
            self.transferred += half * (q + total);
            self.imposed += half * (i + imposed);
        }
        let residual = stored + self.transferred - self.supplied - self.imposed;
        if !residual.is_finite() {
            return Err("Bilan électrothermique non fini".into());
        }
        if !output {
            return Ok(());
        }
        self.injection[0].push(imposed);
        self.injection[1].push(self.imposed);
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
    let mut electrical = Vec::new();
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
        } else if circuit::electrical(&typ) {
            electrical.push((id, b));
        } else if graph::path_kind(&typ) {
            paths.push((typ, id, &b["params"]));
        } else if blocks.insert(typ, (id, b)).is_some() {
            return Err("Un exemplaire de chaque composant électrothermique attendu".into());
        }
    }
    let get = |k: &str| {
        blocks
            .get(k)
            .copied()
            .ok_or_else(|| format!("Composant manquant · {k}"))
    };
    let bind = &sys["bindings"];
    let mut events = Vec::new();
    let mut nets = BTreeSet::new();
    let mut terminals = 3 + 2 * paths.len() + masses.len();
    let net = |name| -> Result<usize> {
        pins.get(&endpoint(get(name)?.0, "lconn:1"))
            .copied()
            .ok_or_else(|| format!("Borne absente · {name}"))
    };
    let ground = net("Electrical Reference")?;
    let air = net("Temperature Source")?;
    let zero = net("Thermal Reference")?;
    if let Some(pin) = pins.get(&endpoint(get("Temperature Source")?.0, "rconn:1")) {
        if *pin != zero {
            return Err("Relier la source de température à la référence thermique".into());
        }
        terminals += 1;
    }
    let mut circuit = circuit::Circuit::compile(&electrical, sys, pins, ground, time, &mut events)?;
    terminals += circuit.terminals;
    for &pin in circuit
        .electrical_nodes()
        .iter()
        .chain(&circuit.signals)
        .chain(&[air, zero])
    {
        if !nets.insert(pin) {
            return Err("Nœuds électrothermiques confondus".into());
        }
    }
    // Ideal thermal connections constrain all temperatures on the net to
    // be equal. Sum the storage equations to cancel internal constraint
    // flows. Keep each electrical branch and its power measurement distinct.
    let mut mass_nets = Vec::new();
    let mut storage: Vec<Mass> = Vec::new();
    let mut attach = |pin: usize, mass: Mass| -> Result<()> {
        if let Some(i) = mass_nets.iter().position(|&n| n == pin) {
            let existing = &mut storage[i];
            if (existing.initial - mass.initial).abs() > 1e-10 {
                return Err(
                    "Températures initiales incompatibles sur un nœud thermique commun".into(),
                );
            }
            existing.capacity += mass.capacity;
            if !existing.capacity.is_finite() {
                return Err("Capacité thermique cumulée non finie".into());
            }
        } else {
            if !nets.insert(pin) {
                return Err("Nœud thermique de masse confondu avec un autre nœud".into());
            }
            if storage.len() == graph::MAX_MASSES {
                return Err(format!(
                    "Au plus {} masses thermiques, chauffage inclus",
                    graph::MAX_MASSES
                ));
            }
            mass_nets.push(pin);
            storage.push(mass);
        }
        Ok(())
    };
    for h in &circuit.heaters {
        if h.integrated {
            attach(h.thermal, Mass::integrated(&h.block["params"], bind)?)?;
        }
    }
    let mut housing = None;
    for (id, b) in masses {
        let pin = *pins
            .get(&endpoint(id, "lconn:1"))
            .ok_or("Masse non connectée")?;
        if !circuit.heaters.iter().any(|h| h.thermal == pin) {
            housing = Some(b);
        }
        attach(pin, Mass::read(b, bind)?)?;
    }
    // Preserve the single-probe case/temperature convention without
    // assuming a particular order of blocks in the source file.
    if storage.len() == 2 && housing.is_some() {
        if circuit.heaters[0].thermal == mass_nets[1] {
            storage.swap(0, 1);
            mass_nets.swap(0, 1);
        }
    } else {
        housing = None;
    }
    for h in &mut circuit.heaters {
        h.state = mass_nets
            .iter()
            .position(|&node| node == h.thermal)
            .ok_or("Relier une masse thermique à la résistance chauffante")?;
    }
    let graph = Graph::compile(
        paths,
        pins,
        &mass_nets,
        [air, zero],
        &nets,
        bind,
        &circuit.heat,
    )?;
    for &pin in &graph.junctions {
        if !nets.insert(pin) {
            return Err("Jonction thermique confondue avec un autre domaine".into());
        }
    }
    let mut probes = probes::Probes::compile(
        sys,
        pins,
        probes::Nodes {
            masses: &mass_nets,
            circuit: &circuit,
            air,
            zero,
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
    if blocks.len() != 3
        || pins.len() != terminals
        || links.len() != probes.count() + circuit.commands
    {
        return Err("Connexion électrothermique supplémentaire ou incomplète".into());
    }
    let mut balance = match get("Thermal Reference")?.1["params"].get("EnergyBalance") {
        None => None,
        Some(v) if v == "off" => None,
        Some(v) if v == "on" => Some(Balance::default()),
        _ => return Err("EnergyBalance attend on ou off".into()),
    };
    let ambient = thermal::absolute(&get("Temperature Source")?.1["params"], "temperature", bind)?;
    let varying = circuit.varies_within_step();
    let supply = |t| circuit.levels(t, t);
    let mut implicit = if circuit.fixed_resistance() {
        graph.linear(&storage, !varying)
    } else {
        None
    };
    let mut evolve = |state: &mut [f64], a, b, (midpoint, levels)| {
        let mut rhs = |at: f64, y: &[f64], dx: &mut [f64]| {
            // Evaluate smooth controls at the implicit stage. Even on retries,
            // switched controls use the same side of the discontinuity.
            let (drive, heat) = if varying {
                circuit.levels(at, midpoint)
            } else {
                levels
            };
            let sample = circuit.sample(y, drive)?;
            let q = graph.rates(y, ambient, sample.deposits, &heat)?;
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
    let labels = circuit.labels();
    let mut branch_values = vec![Vec::<f64>::new(); labels.len()];
    let mut record = |t: f64, y: &[f64], (drive, heat), output: bool| -> Result<()> {
        let sample = circuit.sample(y, drive)?;
        let q = graph.rates(y, ambient, sample.deposits, &heat)?;
        if let Some(observer) = &mut balance {
            let stored = storage
                .iter()
                .zip(y)
                .map(|(mass, &t)| mass.capacity * (t - mass.initial))
                .sum();
            if housing.is_some() && output {
                transfers.push(q.internal);
            }
            if output {
                for (trace, value) in branch_values.iter_mut().zip(circuit.powers(&sample)) {
                    trace.push(value);
                }
            }
            observer.record(t, &q, stored, output)?;
        }
        if !output {
            return Ok(());
        }
        if housing.is_some() {
            case_values.push(y[1])
        }
        probes.record(y, ambient, &sample, &q.flux, &q.junctions)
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
            let midpoint = start + (end - start) / 2.;
            let level = (midpoint, supply(midpoint));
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
            let left = if varying {
                circuit.levels(end, midpoint)
            } else {
                level.1
            };
            if right != left {
                record(end, &state, left, false)?;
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
        for (i, (name, series)) in labels.into_iter().zip(branch_values).enumerate() {
            traces.push(
                json!({"scope":"Puissances électriques","port":i+1,"source":name,"values":series}),
            );
        }
        if housing.is_some() {
            traces.push(json!({"scope":"Bilan électrothermique","port":LABELS.len()+1,"source":"Flux vers le boîtier (W)","values":transfers}));
        }
        if !circuit.heat.is_empty() {
            let start = LABELS.len() + 1 + usize::from(housing.is_some());
            for (i, (name, series)) in [
                "Puissance thermique imposée (W)",
                "Énergie thermique imposée (J)",
            ]
            .into_iter()
            .zip(observer.injection)
            .enumerate()
            {
                traces.push(json!({"scope":"Bilan électrothermique","port":start+i,"source":name,"values":series}));
            }
        }
    }
    Ok(
        json!({"states":state.len(),"substeps":integrator.accepted,"time":time,
        "method":if adaptive{"Électrothermique · TR-BDF2 adaptatif"}else{"Électrothermique · TR-BDF2"},
        "traces":traces}),
    )
}
