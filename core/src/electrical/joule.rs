//! A DC or switched resistive load with a thermal port and optional housing.
//! Validate every net before eliminating the algebraic voltage and current.
use super::{
    endpoint, foundation::number, json, kind, thermal, BTreeMap, BTreeSet, Drive, Result, Value,
};

#[derive(Default)]
struct Cooling {
    tables: Vec<thermal::Table>,
    conductance: f64,
    convection: f64,
    radiation: f64,
}

impl Cooling {
    fn linear(&self) -> bool {
        self.tables.is_empty() && self.radiation == 0.
    }

    fn active(&self) -> bool {
        !self.tables.is_empty()
            || self.conductance > 0.
            || self.convection > 0.
            || self.radiation > 0.
    }

    fn losses(&self, t: f64, ambient: f64) -> [f64; 3] {
        let delta = t - ambient;
        let emitted = if self.radiation == 0. {
            0.
        } else {
            self.radiation * delta * (t + ambient) * (t * t + ambient * ambient)
        };
        let mut g = self.conductance;
        for table in &self.tables {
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

struct HeatRates {
    power: f64,
    direct: [f64; 3],
    housing: [f64; 3],
    internal: f64,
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
    let mut ids = BTreeSet::new();
    let mut blocks = BTreeMap::new();
    let mut paths = Vec::new();
    let mut masses = Vec::new();
    for b in sys["blocks"].as_array().ok_or("Blocs absents")? {
        let id = b["id"].as_str().ok_or("Identifiant absent")?;
        if !ids.insert(id) {
            return Err("Identifiant électrothermique dupliqué".into());
        }
        let typ = kind(b);
        if typ == "Thermal Mass" {
            masses.push((id, b));
        } else if matches!(
            typ.as_str(),
            "Thermal Resistance"
                | "Conductive Heat Transfer"
                | "Convective Heat Transfer"
                | "Radiative Heat Transfer"
        ) {
            paths.push((typ, id, &b["params"]));
        } else if blocks.insert(typ, (id, b)).is_some() {
            return Err("Un exemplaire de chaque composant électrothermique attendu".into());
        }
    }
    // The Thermal Resistor already contains the heated mass. In both
    // topologies at most one external housing can be connected.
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
    if masses.len() > 1 {
        return Err("Un seul boîtier thermique supplémentaire est pris en charge".into());
    }
    let housing = masses.pop();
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
        &[(resistor, "rconn:2"), ("Temperature Sensor", "lconn:1")],
        &[("Temperature Source", "lconn:1")],
        &[
            ("Thermal Reference", "lconn:1"),
            ("Temperature Sensor", "rconn:2"),
        ],
        &[
            ("Temperature Sensor", "rconn:1"),
            ("PS-Simulink Converter", "lconn:1"),
        ],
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
    if paths.is_empty() || paths.len() > 8 {
        return Err("Un à huit chemins thermiques attendus".into());
    }
    let body = *heater;
    if !integrated {
        // The separate heated mass was matched to this net above.
        terminals += 1;
    }
    let air = net("Temperature Source")?;
    let case = if let Some((id, _)) = housing {
        let pin = *pins
            .get(&endpoint(id, "lconn:1"))
            .ok_or("Boîtier non connecté")?;
        if !nets.insert(pin) {
            return Err("Nœud thermique du boîtier confondu avec un autre nœud".into());
        }
        terminals += 1;
        Some(pin)
    } else {
        None
    };
    let mut cooling = Cooling::default();
    let mut case_cooling = Cooling::default();
    let mut coupling = Cooling::default();
    for (typ, id, params) in paths {
        let pin = |port| {
            pins.get(&endpoint(id, port))
                .copied()
                .ok_or_else(|| format!("Chemin thermique incomplet · {id}"))
        };
        let a = pin("lconn:1")?;
        let b = pin("rconn:1")?;
        let between = |x, y| (a == x && b == y) || (a == y && b == x);
        let path = if between(body, air) {
            &mut cooling
        } else if case.is_some_and(|c| between(body, c)) {
            &mut coupling
        } else if case.is_some_and(|c| between(c, air)) {
            &mut case_cooling
        } else {
            return Err(format!(
                "Relier {id} entre la masse et le milieu, ou via le boîtier"
            ));
        };
        terminals += 2;
        match typ.as_str() {
            "Thermal Resistance" => {
                path.conductance += thermal::resistance(params, bind)?.recip();
            }
            "Conductive Heat Transfer" if thermal::tabulated(params) => {
                let mut table = thermal::Table::read(id, params, bind, pins)?;
                if a == air || b == body {
                    table.reverse();
                }
                path.tables.push(table);
            }
            "Conductive Heat Transfer" => {
                path.conductance += thermal::conduction(id, params, bind, pins)?.recip()
            }
            "Convective Heat Transfer" => {
                path.convection += thermal::convection(id, params, bind, pins)?.recip()
            }
            "Radiative Heat Transfer" => {
                path.radiation += thermal::radiation(id, params, bind, pins)?
            }
            _ => unreachable!(),
        }
    }
    if housing.is_some() && !coupling.active() {
        return Err("Relier les deux masses par un chemin thermique".into());
    }
    if !cooling.active() && !case_cooling.active() {
        return Err("Relier au moins une masse au milieu ambiant".into());
    }
    let (conv, c) = get("PS-Simulink Converter")?;
    let (scope, s) = get("Scope")?;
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
    if blocks.len() != 8 + usize::from(!integrated) + 2 * usize::from(controlled)
        || pins.len() != terminals
        || links.len() != 1 + usize::from(controlled)
        || !wired(conv, scope)
        || command.is_some_and(|(from, to)| !wired(from, to))
        || s["params"]["NumInputPorts"].as_str().unwrap_or("1") != "1"
    {
        return Err("Une mesure de température vers un oscilloscope est attendue".into());
    }
    let (unit, divisor, offset) = match c["params"]["Unit"].as_str() {
        None | Some("inherit" | "K") => ("K", 1., 0.),
        Some("degC" | "degF") if c["params"]["AffineConversion"] == "on" => {
            thermal::reading(&c["params"], true)?
        }
        _ => {
            return Err("Mesure absolue en K ou conversion affine en degC ou degF attendue".into())
        }
    };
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
    let case_mass = housing.map(|(_, b)| Mass::read(b, bind)).transpose()?;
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
        let direct = cooling.losses(temp, ambient);
        let (housing, internal) = if let Some(&tc) = y.get(1) {
            (
                case_cooling.losses(tc, ambient),
                coupling.losses(temp, tc).iter().sum::<f64>(),
            )
        } else {
            ([0.; 3], 0.)
        };
        if !power.is_finite()
            || !internal.is_finite()
            || !direct.iter().chain(&housing).all(|v| v.is_finite())
        {
            return Err("Puissance électrothermique non finie".into());
        }
        Ok(HeatRates {
            power,
            direct,
            housing,
            internal,
        })
    };
    // Constant DC power and passive linear paths give a constant thermal Jacobian.
    // Retain full rate and physical-domain checks at both implicit stages.
    let mut implicit =
        if alpha == 0. && cooling.linear() && case_cooling.linear() && coupling.linear() {
            let g = coupling.conductance + coupling.convection;
            let c = body_mass.capacity;
            let first = -(cooling.conductance + cooling.convection + g) / c;
            let matrix = if let Some(m) = &case_mass {
                let second = -(case_cooling.conductance + case_cooling.convection + g) / m.capacity;
                nalgebra::DMatrix::from_row_slice(2, 2, &[first, g / c, g / m.capacity, second])
            } else {
                nalgebra::DMatrix::from_element(1, 1, first)
            };
            matrix
                .iter()
                .all(|v| v.is_finite())
                .then(|| crate::stiff::Linear::new(matrix, true))
        } else {
            None
        };
    let mut evolve = |state: &mut [f64], a, b, drive| {
        if let Some(solver) = &mut implicit {
            return solver.step(state, a, b, |_, y, dx| {
                let q = rates(y, drive)?;
                dx[0] = (q.power - q.direct.iter().sum::<f64>() - q.internal) / body_mass.capacity;
                if let Some(m) = &case_mass {
                    dx[1] = (q.internal - q.housing.iter().sum::<f64>()) / m.capacity;
                }
                Ok(())
            });
        }
        crate::stiff::step_into(state, a, b, &mut |_, y, dx| {
            let q = rates(y, drive)?;
            dx[0] = (q.power - q.direct.iter().sum::<f64>() - q.internal) / body_mass.capacity;
            if let Some(m) = &case_mass {
                dx[1] = (q.internal - q.housing.iter().sum::<f64>()) / m.capacity;
            }
            Ok(())
        })
    };
    let adaptive = sys["solver"] == "adaptive";
    let mut integrator = crate::adaptive::Integrator::new(2);
    let mut state = vec![body_mass.initial];
    if let Some(m) = &case_mass {
        state.push(m.initial);
    }
    let mut values = Vec::with_capacity(time.len());
    let mut case_values = Vec::new();
    let mut transfers = Vec::new();
    let mut record = |t: f64, y: &[f64], drive, output: bool| -> Result<()> {
        let q = rates(y, drive)?;
        if let Some(observer) = &mut balance {
            let mut stored = body_mass.capacity * (y[0] - body_mass.initial);
            if let Some(m) = &case_mass {
                stored += m.capacity * (y[1] - m.initial);
                if output {
                    transfers.push(q.internal);
                }
            }
            // Internal transfers cancel across the two control volumes.
            let losses = std::array::from_fn(|i| q.direct[i] + q.housing[i]);
            observer.record(t, q.power, losses, stored, output)?;
        }
        if !output {
            return Ok(());
        }
        for (&temp, series) in y.iter().zip([&mut values, &mut case_values]) {
            let output = temp / divisor + offset;
            if !output.is_finite() {
                return Err("Température convertie non finie".into());
            }
            series.push(output);
        }
        Ok(())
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
    let label = get("Temperature Sensor")?.1["name"]
        .as_str()
        .unwrap_or("Température");
    let mut traces = vec![
        json!({"scope":s["name"],"port":1,"source":format!("{label} ({unit})"),"values":values}),
    ];
    if let Some((_, block)) = housing {
        let label = block["name"].as_str().unwrap_or("Boîtier");
        traces.push(json!({"scope":"État thermique","port":1,"source":format!("{label} ({unit})"),"values":case_values}));
    }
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
