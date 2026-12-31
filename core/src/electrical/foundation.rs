//! Mechanical and thermal networks. Across/through variables are
//! speed/force, angular speed/torque or temperature/heat flow. Reuse the nodal equations of the
//! electrical solver after validating the domain and translating units.
use super::{endpoint, json, kind, scalar, thermal, BTreeMap, Observation, Result, Value};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Domain {
    Thermal,
    Translation,
    Rotation,
}

pub(super) fn number(p: &Value, key: &str, unit: &str, bindings: &Value) -> Result<f64> {
    let s = p[key]
        .as_str()
        .ok_or_else(|| format!("Paramètre physique requis · {key}"))?;
    let actual = p[format!("{key}_unit")].as_str().unwrap_or(unit);
    if actual != unit {
        return Err(format!("Unité attendue pour {key} · {unit}"));
    }
    scalar(s, bindings)
}
pub(super) fn simulate(
    sys: &Value,
    time: &[f64],
    h: f64,
    input: f64,
    pins: &BTreeMap<String, usize>,
    domain: Domain,
) -> Result<Value> {
    use Domain::*;
    let (label, across, through) = match domain {
        Thermal => ("Thermique", "K", "W"),
        Translation => ("Translation", "m/s", "N"),
        Rotation => ("Rotation", "rad/s", "N*m"),
    };
    let mut damping = BTreeMap::new();
    let mut audit = false;
    let mut model = sys.clone();
    let mut links = vec![];
    let mut root = None;
    let bind = &sys["bindings"];
    let mut units = BTreeMap::new();
    // Both graphical terminals of a constant Thermal Mass are the same
    // physical node. Reserve rconn:1 for the equivalent capacitor's ground.
    if domain == Thermal {
        let mut aliases = BTreeMap::new();
        for b in model["blocks"].as_array().ok_or("Blocs absents")? {
            if kind(b) != "Thermal Mass" {
                continue;
            }
            let id = b["id"].as_str().ok_or("Identifiant absent")?;
            if thermal::extra_port(id, pins) {
                return Err("Masse thermique variable non prise en charge".into());
            }
            aliases.insert(endpoint(id, "rconn:1"), endpoint(id, "lconn:1"));
        }
        for link in model["links"].as_array_mut().ok_or("Connexions absentes")? {
            if link["physical"] == true {
                for key in ["from", "to"] {
                    if let Some(pin) = link[key].as_str().and_then(|pin| aliases.get(pin)) {
                        link[key] = json!(pin);
                    }
                }
            }
        }
    }
    let blocks = model["blocks"].as_array_mut().ok_or("Blocs absents")?;
    for b in blocks.iter_mut() {
        let id = b["id"].as_str().ok_or("Identifiant absent")?.to_owned();
        let p = &b["params"];
        let get = |key, unit| number(p, key, unit, bind);
        let pos = |key, unit| -> Result<f64> {
            let v = get(key, unit)?;
            if v <= 0. {
                return Err(format!("Valeur positive requise · {key}"));
            }
            Ok(v)
        };
        let initial = |key: &str, unit| {
            if p[key].is_string() {
                number(p, key, unit, bind)
            } else {
                Ok(0.)
            }
        };
        let signal = endpoint(&id, "rconn:1");
        let terminal = endpoint(&id, "lconn:1");
        let mut single = false;
        let (target, params) = match (domain, kind(b).as_str()) {
            (Thermal, "Thermal Reference")
            | (Translation, "Mechanical Translational Reference")
            | (Rotation, "Mechanical Rotational Reference") => {
                if domain == Rotation && !pins.contains_key(&terminal) {
                    return Err("Référence mécanique de rotation non reliée".into());
                }
                if domain != Thermal {
                    match p.get("EnergyBalance") {
                        Some(value) if value == "on" => audit = true,
                        Some(value) if value != "off" => {
                            return Err("EnergyBalance attend on ou off".into())
                        }
                        _ => {}
                    }
                }
                root = Some(terminal.clone());
                ("Electrical Reference", json!({}))
            }
            (Thermal, "Thermal Mass") => {
                let cap = thermal::capacity(p, bind)?;
                let temp = thermal::absolute(p, "T", bind)?;
                single = true;
                (
                    "Capacitor",
                    json!({"c":cap.to_string(),"vc":temp.to_string()}),
                )
            }
            (Thermal, "Thermal Resistance") => (
                "Resistor",
                json!({"R":thermal::resistance(p, bind)?.to_string()}),
            ),
            (Thermal, "Conductive Heat Transfer") if thermal::tabulated(p) => continue,
            (Thermal, "Conductive Heat Transfer") => {
                let r = thermal::conduction(&id, p, bind, pins)?;
                ("Resistor", json!({"R":r.to_string()}))
            }
            (Thermal, "Convective Heat Transfer") => {
                let resistance = thermal::convection(&id, p, bind, pins)?;
                ("Resistor", json!({"R":resistance.to_string()}))
            }
            (Thermal, "Radiative Heat Transfer") => continue,
            (Thermal, "Temperature Source") => {
                let t = thermal::absolute(p, "temperature", bind)?;
                single = !pins.contains_key(&signal);
                ("DC Voltage Source", json!({"v0":t.to_string()}))
            }
            (Thermal, "Heat Flow Rate Source") => (
                "DC Current Source",
                json!({"i0":thermal::heat_flow(p, bind)?.to_string()}),
            ),
            (Thermal, "Controlled Heat Flow Rate Source")
            | (Translation, "Ideal Force Source")
            | (Rotation, "Ideal Torque Source") => ("Controlled Current Source", json!({})),
            (
                Thermal,
                "Ramp" | "SineWave" | "Sin" | "PulseGenerator" | "DiscretePulseGenerator",
            ) => continue,
            (Rotation, "Inertia") => {
                single = true;
                let inertia = pos("inertia", "kg*m^2")?;
                let speed = match p["InitialSpeed_unit"].as_str() {
                    Some("rpm") => initial("InitialSpeed", "rpm")? * (std::f64::consts::TAU / 60.),
                    _ => initial("InitialSpeed", "rad/s")?,
                };
                (
                    "Capacitor",
                    json!({"c":inertia.to_string(),"vc":speed.to_string()}),
                )
            }
            (Translation, "Variable Translational Damper")
            | (Rotation, "Variable Rotational Damper") => {
                let unit = if domain == Rotation {
                    "N*m/(rad/s)"
                } else {
                    "N*s/m"
                };
                let port = *pins
                    .get(&signal)
                    .ok_or("Commande de l’amortisseur absente")?;
                damping.insert(port, unit);
                let min = initial("B_min", unit)?;
                if min < 0. {
                    return Err("B_min doit être positif ou nul".into());
                }
                ("Damping port", json!({"B_min":min.to_string()}))
            }
            (Rotation, "Rotational Damper") => (
                "Resistor",
                json!({"R":pos("D","N*m/(rad/s)")?.recip().to_string()}),
            ),
            (Rotation, "Rotational Spring") => {
                let k = pos("spr_rate", "N*m/rad")?;
                let angle = match p["InitialAngle_unit"].as_str() {
                    Some("deg") => initial("InitialAngle", "deg")?.to_radians(),
                    _ => initial("InitialAngle", "rad")?,
                };
                (
                    "Inductor",
                    json!({"l":k.recip().to_string(),"i_L":(k*angle).to_string()}),
                )
            }
            (Translation, "Mass") => {
                single = true;
                (
                    "Capacitor",
                    json!({"c":pos("mass","kg")?.to_string(),"vc":initial("v","m/s")?.to_string()}),
                )
            }
            (Translation, "Translational Damper") => (
                "Resistor",
                json!({"R":pos("D","N*s/m")?.recip().to_string()}),
            ),
            (Translation, "Translational Spring") => {
                let k = pos("spr_rate", "N/m")?;
                (
                    "Inductor",
                    json!({"l":k.recip().to_string(),"i_L":(k*initial("x","m")?).to_string()}),
                )
            }
            (Thermal, "Temperature Sensor")
            | (Translation, "Ideal Translational Motion Sensor")
            | (Rotation, "Ideal Rotational Motion Sensor") => {
                if pins.contains_key(&endpoint(&id, "rconn:3")) {
                    return Err("Seule la sortie vitesse est prise en charge".into());
                }
                units.insert(
                    pins.get(&signal).ok_or("Sortie de capteur absente")?,
                    across,
                );
                ("Voltage Sensor", json!({}))
            }
            (Thermal, "Heat Flow Rate Sensor")
            | (Translation, "Ideal Force Sensor")
            | (Rotation, "Ideal Torque Sensor") => {
                units.insert(
                    pins.get(&signal).ok_or("Sortie de capteur absente")?,
                    through,
                );
                ("Current Sensor", json!({}))
            }
            (
                _,
                "PS-Simulink Converter"
                | "Simulink-PS Converter"
                | "Solver Configuration"
                | "Scope"
                | "Outport"
                | "Step"
                | "Constant"
                | "Inport"
                | "Terminator",
            ) => continue,
            (_, other) => return Err(format!("Composant incompatible avec ce domaine · {other}")),
        };
        if single {
            if pins.contains_key(&signal) && domain != Thermal {
                return Err("Masse ou inertie à un seul port attendue".into());
            }
            links.push(signal);
        }
        b["type"] = json!("Reference");
        b["params"] = params;
        b["params"]["SourceType"] = json!(target);
    }
    let root = root.ok_or("Référence du domaine physique manquante")?;
    for b in blocks {
        let expected = match kind(b).as_str() {
            "Simulink-PS Converter" => {
                let port = pins.get(&endpoint(b["id"].as_str().unwrap(), "rconn:1"));
                port.and_then(|k| damping.get(k))
                    .copied()
                    .unwrap_or(through)
            }
            "PS-Simulink Converter" => {
                let pin = pins
                    .get(&endpoint(b["id"].as_str().unwrap(), "lconn:1"))
                    .ok_or("Convertisseur non relié")?;
                *units.get(pin).ok_or("Capteur requis")?
            }
            _ => continue,
        };
        let u = b["params"]["Unit"].as_str().unwrap_or("inherit");
        if expected == "K" && matches!(u, "degC" | "degF") {
            continue;
        }
        if !matches!(u, "inherit" | "1") && u != expected {
            return Err(format!("Unité du convertisseur attendue · {expected}"));
        }
        b["params"]["Unit"] = json!("inherit")
    }
    for pin in links {
        model["links"]
            .as_array_mut()
            .unwrap()
            .push(json!({"from":pin,"to":root,"physical":true}))
    }
    let observation = match domain {
        Thermal => Observation::Thermal,
        Rotation if audit => Observation::RotationBalance,
        Translation if audit => Observation::TranslationBalance,
        _ => Observation::Mechanical,
    };
    let mut result = super::simulate_inner(&model, time, h, input, observation).map_err(
        |error| match domain {
            Rotation => error.replace("électrique", "mécanique en rotation"),
            Thermal => error.replace("électrique", "thermique"),
            Translation => error.replace("électrique", "mécanique en translation"),
        },
    )?;
    result["method"] = json!(result["method"]
        .as_str()
        .unwrap()
        .replace("Électrique", label));
    for trace in result["traces"].as_array_mut().unwrap() {
        if domain == Translation && trace["scope"] == "Bilan de rotation" {
            trace["scope"] = json!("Bilan de translation");
        }
        let name = trace["source"].as_str().unwrap();
        let (label, unit) = if let Some(label) = name.strip_suffix(" (V)") {
            (label, across)
        } else if let Some(label) = name.strip_suffix(" (A)") {
            (label, through)
        } else {
            continue;
        };
        trace["source"] = json!(format!("{label} ({unit})"));
    }
    Ok(result)
}
