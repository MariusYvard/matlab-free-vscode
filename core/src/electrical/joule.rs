//! A single DC resistive load with a thermal port and parallel ambient paths.
//! Validate every net before eliminating the algebraic voltage and current.
use super::{endpoint, foundation::number, json, kind, thermal, BTreeMap, BTreeSet, Result, Value};

#[derive(Default)]
struct Cooling {
    conductance: f64,
    convection: f64,
    radiation: f64,
}

impl Cooling {
    fn losses(&self, t: f64, ambient: f64) -> [f64; 3] {
        let delta = t - ambient;
        let emitted = if self.radiation == 0. {
            0.
        } else {
            self.radiation * delta * (t + ambient) * (t * t + ambient * ambient)
        };
        [self.conductance * delta, self.convection * delta, emitted]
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
    fn record(&mut self, time: f64, power: f64, losses: [f64; 3], stored: f64) -> Result<()> {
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
    for b in sys["blocks"].as_array().ok_or("Blocs absents")? {
        let id = b["id"].as_str().ok_or("Identifiant absent")?;
        if !ids.insert(id) {
            return Err("Identifiant électrothermique dupliqué".into());
        }
        let typ = kind(b);
        if matches!(
            typ.as_str(),
            "Thermal Resistance" | "Convective Heat Transfer" | "Radiative Heat Transfer"
        ) {
            paths.push((typ, id, &b["params"]));
        } else if blocks.insert(typ, (id, b)).is_some() {
            return Err("Un exemplaire de chaque composant électrothermique attendu".into());
        }
    }
    let source = if blocks.contains_key("DC Voltage Source") {
        "DC Voltage Source"
    } else {
        "DC Current Source"
    };
    let get = |k: &str| {
        blocks
            .get(k)
            .copied()
            .ok_or_else(|| format!("Composant manquant · {k}"))
    };
    let mut nets = BTreeSet::new();
    let mut terminals = 0;
    for group in [
        &[(source, "lconn:1"), ("Resistor", "lconn:1")][..],
        &[
            (source, "rconn:1"),
            ("Resistor", "rconn:1"),
            ("Electrical Reference", "lconn:1"),
        ],
        &[
            ("Resistor", "rconn:2"),
            ("Thermal Mass", "lconn:1"),
            ("Temperature Sensor", "lconn:1"),
        ],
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
    let net = |name| -> Result<usize> { Ok(pins[&endpoint(get(name)?.0, "lconn:1")]) };
    if let Some(pin) = pins.get(&endpoint(get("Temperature Source")?.0, "rconn:1")) {
        if *pin != net("Thermal Reference")? {
            return Err("Relier la source de température à la référence thermique".into());
        }
        terminals += 1;
    }
    if paths.is_empty() || paths.len() > 8 {
        return Err("Un à huit chemins de refroidissement parallèles attendus".into());
    }
    let body = net("Thermal Mass")?;
    let air = net("Temperature Source")?;
    let mut cooling = Cooling::default();
    for (typ, id, params) in paths {
        let a = pins.get(&endpoint(id, "lconn:1")).copied();
        let b = pins.get(&endpoint(id, "rconn:1")).copied();
        if !((a == Some(body) && b == Some(air)) || (a == Some(air) && b == Some(body))) {
            return Err(format!(
                "Relier {id} entre la masse et la source de température"
            ));
        }
        terminals += 2;
        match typ.as_str() {
            "Thermal Resistance" => {
                let r = number(params, "R", "K/W", bind)?;
                if r <= 0. || !r.recip().is_finite() {
                    return Err("Résistance thermique positive et finie attendue".into());
                }
                cooling.conductance += r.recip();
            }
            "Convective Heat Transfer" => {
                cooling.convection += thermal::convection(id, params, bind, pins)?.recip()
            }
            "Radiative Heat Transfer" => {
                cooling.radiation += thermal::radiation(id, params, bind, pins)?
            }
            _ => unreachable!(),
        }
    }
    let (conv, c) = get("PS-Simulink Converter")?;
    let (scope, s) = get("Scope")?;
    let links: Vec<_> = sys["links"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["physical"] != true)
        .collect();
    if blocks.len() != 9
        || pins.len() != terminals
        || links.len() != 1
        || links[0]["from"] != endpoint(conv, "out:1")
        || links[0]["to"] != endpoint(scope, "in:1")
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
    let r = read("Resistor", "R", "Ohm")?;
    let mass = read("Thermal Mass", "mass", "kg")?;
    let specific = read("Thermal Mass", "sp_heat", "J/(kg*K)")?;
    let t0 = thermal::absolute(&get("Thermal Mass")?.1["params"], "T", bind)?;
    let ambient = thermal::absolute(&get("Temperature Source")?.1["params"], "temperature", bind)?;
    let p = &get("Resistor")?.1["params"];
    let alpha = if p["alpha"].is_null() {
        0.
    } else {
        read("Resistor", "alpha", "1/K")?
    };
    let reference = if p["T_ref"].is_null() {
        293.15
    } else {
        thermal::absolute(p, "T_ref", bind)?
    };
    let voltage = source == "DC Voltage Source";
    let drive = if voltage {
        read(source, "v0", "V")?
    } else {
        read(source, "i0", "A")?
    };
    let capacity = mass * specific;
    if [mass, specific, r, capacity]
        .iter()
        .any(|x| *x <= 0. || !x.is_finite())
    {
        return Err("Propriétés électrothermiques non physiques".into());
    }
    let rates = |temp: f64| -> Result<(f64, [f64; 3])> {
        let resistance = r * (1. + alpha * (temp - reference));
        if temp < 0. || resistance <= 0. || !resistance.is_finite() {
            return Err("Température ou résistance hors domaine".into());
        }
        let power = drive.powi(2) * if voltage { 1. / resistance } else { resistance };
        let losses = cooling.losses(temp, ambient);
        if !power.is_finite() || !losses.iter().all(|v| v.is_finite()) {
            return Err("Puissance électrothermique non finie".into());
        }
        Ok((power, losses))
    };
    let evolve = |state: &mut [f64], a, b| {
        crate::stiff::step(state, a, b, &mut |_, y| {
            let (power, losses) = rates(y[0])?;
            Ok(vec![(power - losses.iter().sum::<f64>()) / capacity])
        })
    };
    let adaptive = sys["solver"] == "adaptive";
    let mut integrator = crate::adaptive::Integrator::new(2);
    let mut state = [t0];
    let mut values = Vec::with_capacity(time.len());
    let mut record = |t: f64, temp: f64| -> Result<()> {
        let (power, losses) = rates(temp)?;
        if let Some(observer) = &mut balance {
            observer.record(t, power, losses, capacity * (temp - t0))?;
        }
        let output = temp / divisor + offset;
        if !output.is_finite() {
            return Err("Température convertie non finie".into());
        }
        values.push(output);
        Ok(())
    };
    record(time[0], t0)?;
    for pair in time.windows(2) {
        if adaptive {
            integrator.advance(&mut state, pair[0], pair[1], evolve, |x| *x)?
        } else {
            evolve(&mut state, pair[0], pair[1])?
        }
        record(pair[1], state[0])?;
    }
    let label = get("Temperature Sensor")?.1["name"]
        .as_str()
        .unwrap_or("Température");
    let mut traces = vec![
        json!({"scope":s["name"],"port":1,"source":format!("{label} ({unit})"),"values":values}),
    ];
    if let Some(observer) = balance {
        for (i, (name, series)) in LABELS.into_iter().zip(observer.traces).enumerate() {
            traces.push(
                json!({"scope":"Bilan électrothermique","port":i+1,"source":name,"values":series}),
            );
        }
    }
    Ok(
        json!({"states":1,"substeps":integrator.accepted,"time":time,
        "method":if adaptive{"Électrothermique · TR-BDF2 adaptatif"}else{"Électrothermique · TR-BDF2"},
        "traces":traces}),
    )
}
