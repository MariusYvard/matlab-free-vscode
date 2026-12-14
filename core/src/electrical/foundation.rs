//! Linear translational and thermal networks. Across/through variables are
//! velocity/force or temperature/heat flow. Reuse the nodal equations of the
//! electrical solver after validating the domain and translating units.
use super::{endpoint, json, kind, scalar, BTreeMap, Result, Value};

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
    thermal: bool,
) -> Result<Value> {
    let mut model = sys.clone();
    let mut links = vec![];
    let mut root = None;
    let bind = &sys["bindings"];
    let mut units = BTreeMap::new();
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
        let (target, params) = match (thermal, kind(b).as_str()) {
            (true, "Thermal Reference") | (false, "Mechanical Translational Reference") => {
                root = Some(terminal.clone());
                ("Electrical Reference", json!({}))
            }
            (true, "Thermal Mass") => {
                let cap = pos("mass", "kg")? * pos("sp_heat", "J/(kg*K)")?;
                let temp = get("T", "K")?;
                if temp < 0. {
                    return Err("Température absolue négative".into());
                }
                single = true;
                (
                    "Capacitor",
                    json!({"c":cap.to_string(),"vc":temp.to_string()}),
                )
            }
            (true, "Thermal Resistance") => ("Resistor", json!({"R":pos("R","K/W")?.to_string()})),
            (true, "Conductive Heat Transfer") => {
                let r = pos("thickness", "m")? / (pos("area", "m^2")? * pos("th_cond", "W/(m*K)")?);
                ("Resistor", json!({"R":r.to_string()}))
            }
            (true, "Temperature Source") => {
                let t = get("temperature", "K")?;
                if t < 0. {
                    return Err("Température absolue négative".into());
                }
                ("DC Voltage Source", json!({"v0":t.to_string()}))
            }
            (true, "Heat Flow Rate Source") => (
                "DC Current Source",
                json!({"i0":get("heat_flow","W")?.to_string()}),
            ),
            (true, "Controlled Heat Flow Rate Source") | (false, "Ideal Force Source") => {
                ("Controlled Current Source", json!({}))
            }
            (false, "Mass") => {
                single = true;
                (
                    "Capacitor",
                    json!({"c":pos("mass","kg")?.to_string(),"vc":initial("v","m/s")?.to_string()}),
                )
            }
            (false, "Translational Damper") => (
                "Resistor",
                json!({"R":pos("D","N*s/m")?.recip().to_string()}),
            ),
            (false, "Translational Spring") => {
                let k = pos("spr_rate", "N/m")?;
                (
                    "Inductor",
                    json!({"l":k.recip().to_string(),"i_L":(k*initial("x","m")?).to_string()}),
                )
            }
            (true, "Temperature Sensor") | (false, "Ideal Translational Motion Sensor") => {
                if pins.contains_key(&endpoint(&id, "rconn:3")) {
                    return Err("Seule la sortie vitesse est prise en charge".into());
                }
                units.insert(
                    pins.get(&signal).ok_or("Sortie de capteur absente")?,
                    if thermal { "K" } else { "m/s" },
                );
                ("Voltage Sensor", json!({}))
            }
            (true, "Heat Flow Rate Sensor") | (false, "Ideal Force Sensor") => {
                units.insert(
                    pins.get(&signal).ok_or("Sortie de capteur absente")?,
                    if thermal { "W" } else { "N" },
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
            if pins.contains_key(&signal) {
                return Err("Masse à un seul port attendue".into());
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
                if thermal {
                    "W"
                } else {
                    "N"
                }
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
    let mut result = super::simulate(&model, time, h, input)?;
    let domain = if thermal { "Thermique" } else { "Translation" };
    result["method"] = json!(result["method"]
        .as_str()
        .unwrap()
        .replace("Électrique", domain));
    for trace in result["traces"].as_array_mut().unwrap() {
        let name = trace["source"].as_str().unwrap();
        let (label, unit) = if let Some(label) = name.strip_suffix(" (V)") {
            (label, if thermal { "K" } else { "m/s" })
        } else {
            (
                name.trim_end_matches(" (A)"),
                if thermal { "W" } else { "N" },
            )
        };
        trace["source"] = json!(format!("{label} ({unit})"));
    }
    Ok(result)
}
