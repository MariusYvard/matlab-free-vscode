//! A single DC resistive load with a thermal port and a lumped ambient path.
//! Validate every net before eliminating the algebraic voltage and current.
use super::{endpoint, foundation::number, json, kind, BTreeMap, BTreeSet, Result, Value};

pub(super) fn simulate(sys: &Value, time: &[f64], pins: &BTreeMap<String, usize>) -> Result<Value> {
    let mut ids = BTreeSet::new();
    let mut blocks = BTreeMap::new();
    for b in sys["blocks"].as_array().ok_or("Blocs absents")? {
        let id = b["id"].as_str().ok_or("Identifiant absent")?;
        if !ids.insert(id) || blocks.insert(kind(b), (id, b)).is_some() {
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
            ("Thermal Resistance", "rconn:1"),
            ("Temperature Sensor", "lconn:1"),
        ],
        &[
            ("Thermal Resistance", "lconn:1"),
            ("Temperature Source", "lconn:1"),
        ],
        &[
            ("Temperature Source", "rconn:1"),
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
    let (conv, c) = get("PS-Simulink Converter")?;
    let (scope, s) = get("Scope")?;
    let links: Vec<_> = sys["links"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["physical"] != true)
        .collect();
    if blocks.len() != 10
        || pins.len() != terminals
        || links.len() != 1
        || links[0]["from"] != endpoint(conv, "out:1")
        || links[0]["to"] != endpoint(scope, "in:1")
        || s["params"]["NumInputPorts"].as_str().unwrap_or("1") != "1"
        || !matches!(c["params"]["Unit"].as_str(), None | Some("inherit" | "K"))
    {
        return Err(
            "Une mesure de température en kelvins vers un oscilloscope est attendue".into(),
        );
    }
    let read = |k, key, unit| number(&get(k)?.1["params"], key, unit, &sys["bindings"]);
    let r = read("Resistor", "R", "Ohm")?;
    let rt = read("Thermal Resistance", "R", "K/W")?;
    let mass = read("Thermal Mass", "mass", "kg")?;
    let specific = read("Thermal Mass", "sp_heat", "J/(kg*K)")?;
    let t0 = read("Thermal Mass", "T", "K")?;
    let ambient = read("Temperature Source", "temperature", "K")?;
    let p = &get("Resistor")?.1["params"];
    let alpha = if p["alpha"].is_null() {
        0.
    } else {
        read("Resistor", "alpha", "1/K")?
    };
    let reference = if p["T_ref"].is_null() {
        293.15
    } else {
        read("Resistor", "T_ref", "K")?
    };
    let voltage = source == "DC Voltage Source";
    let drive = if voltage {
        read(source, "v0", "V")?
    } else {
        read(source, "i0", "A")?
    };
    if [mass, specific, r, rt, mass * specific]
        .iter()
        .any(|x| *x <= 0. || !x.is_finite())
        || t0 < 0.
        || ambient < 0.
        || reference < 0.
    {
        return Err("Propriétés électrothermiques non physiques".into());
    }
    let evolve = |state: &mut [f64], a, b| {
        crate::stiff::step(state, a, b, &mut |_, y| {
            let resistance = r * (1. + alpha * (y[0] - reference));
            if y[0] < 0. || resistance <= 0. || !resistance.is_finite() {
                return Err("Température ou résistance hors domaine".into());
            }
            let power = drive.powi(2) * if voltage { 1. / resistance } else { resistance };
            Ok(vec![(power - (y[0] - ambient) / rt) / (mass * specific)])
        })
    };
    let adaptive = sys["solver"] == "adaptive";
    let mut integrator = crate::adaptive::Integrator::new(2);
    let mut state = [t0];
    let mut values = vec![t0];
    for pair in time.windows(2) {
        if adaptive {
            integrator.advance(&mut state, pair[0], pair[1], evolve, |x| *x)?
        } else {
            evolve(&mut state, pair[0], pair[1])?
        }
        values.push(state[0]);
    }
    let label = get("Temperature Sensor")?.1["name"]
        .as_str()
        .unwrap_or("Température");
    Ok(
        json!({"states":1,"substeps":integrator.accepted,"time":time,
        "method":if adaptive{"Électrothermique · TR-BDF2 adaptatif"}else{"Électrothermique · TR-BDF2"},
        "traces":[{"scope":s["name"],"port":1,"source":format!("{label} (K)"),"values":values}]}),
    )
}
