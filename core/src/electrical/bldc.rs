//! Open-circuit BLDC with a prescribed, constant shaft speed.
//! No current, torque dynamics or external load is inferred.
use super::{endpoint, json, kind, scalar, BTreeMap, BTreeSet, Result, Value};
use std::f64::consts::{PI, TAU};

fn trapezoid(angle: f64, ramp: f64) -> f64 {
    let t = angle.rem_euclid(TAU);
    let half = t.rem_euclid(PI);
    let slope = half.min(PI - half) / ramp;
    slope.min(1.) * if t < PI { -1. } else { 1. }
}

pub(super) fn simulate(
    sys: &Value,
    time: &[f64],
    pins: &BTreeMap<String, usize>,
    input: f64,
) -> Result<Value> {
    let mut ids = BTreeMap::new();
    let mut devices = BTreeMap::new();
    let mut electrical = BTreeSet::new();
    let mut rotational = BTreeSet::new();
    let mut open = BTreeSet::new();
    let net = |id: &str, port: &str| {
        pins.get(&endpoint(id, port))
            .copied()
            .ok_or_else(|| format!("Borne absente · {id}#{port}"))
    };
    for b in sys["blocks"].as_array().ok_or("Blocs absents")? {
        let id = b["id"].as_str().ok_or("Bloc sans identifiant")?;
        if devices.insert(id, b).is_some() {
            return Err("Bloc dupliqué".into());
        }
        let typ = kind(b);
        match typ.as_str() {
            "Open Circuit" => {
                open.insert(net(id, "lconn:1")?);
            }
            "Electrical Reference" => {
                electrical.insert(net(id, "lconn:1")?);
            }
            "Mechanical Rotational Reference" => {
                rotational.insert(net(id, "lconn:1")?);
            }
            "Solver Configuration" => {}
            "BLDC"
            | "Ideal Angular Velocity Source"
            | "Voltage Sensor"
            | "Constant"
            | "Inport"
            | "Simulink-PS Converter"
            | "PS-Simulink Converter"
            | "Scope"
            | "Outport" => {
                if ids.insert(typ, id).is_some() {
                    return Err("Composant BLDC dupliqué".into());
                }
            }
            _ => return Err(format!("Charge ou composant BLDC incompatible · {typ}")),
        }
    }
    let one = |key: &str| {
        ids.get(key)
            .copied()
            .ok_or_else(|| format!("Élément BLDC absent · {key}"))
    };
    let motor = one("BLDC")?;
    let speed = one("Ideal Angular Velocity Source")?;
    let sensor = one("Voltage Sensor")?;
    let drive = one("Simulink-PS Converter")?;
    let measure = one("PS-Simulink Converter")?;
    let source = one("Constant").or_else(|_| one("Inport"))?;
    let scope = one("Scope").or_else(|_| one("Outport"))?;
    let phases = [
        net(motor, "lconn:1")?,
        net(motor, "lconn:2")?,
        net(motor, "lconn:3")?,
    ];
    let neutral = net(motor, "lconn:4")?;
    let shaft = net(motor, "rconn:1")?;
    let positive = net(sensor, "lconn:1")?;
    let negative = net(sensor, "rconn:2")?;
    let command = net(drive, "rconn:1")?;
    let output = net(measure, "lconn:1")?;
    let wires = sys["links"]
        .as_array()
        .ok_or("Connexions absentes")?
        .iter()
        .filter(|l| l["physical"] != true)
        .collect::<Vec<_>>();
    let linked = |a: &str, b: &str| {
        wires
            .iter()
            .any(|l| l["from"] == endpoint(a, "out:1") && l["to"] == endpoint(b, "in:1"))
    };
    let isolated = phases
        .into_iter()
        .chain([shaft, command, output])
        .collect::<BTreeSet<_>>();
    if wires.len() != 2
        || !linked(source, drive)
        || !linked(measure, scope)
        || shaft != net(speed, "lconn:1")?
        || !rotational.contains(&net(motor, "rconn:2")?)
        || !rotational.contains(&net(speed, "rconn:2")?)
        || command != net(speed, "rconn:1")?
        || output != net(sensor, "rconn:1")?
        || !electrical.contains(&neutral)
        || isolated.len() != 6
        || !isolated.is_disjoint(&electrical)
        || !isolated.is_disjoint(&rotational)
        || !open.is_subset(&phases.into_iter().collect())
        || positive == negative
    {
        return Err("BLDC à vide avec vitesse imposée et neutre à la masse attendu".into());
    }
    let bindings = &sys["bindings"];
    let speed_input = if kind(devices[source]) == "Inport" {
        input
    } else {
        scalar(
            devices[source]["params"]["Value"].as_str().unwrap_or("1"),
            bindings,
        )?
    };
    let omega = speed_input
        * match devices[drive]["params"]["Unit"].as_str().unwrap_or("1") {
            "1" | "rad/s" | "inherit" => 1.,
            "rpm" => TAU / 60.,
            _ => return Err("Vitesse en rad/s ou rpm attendue".into()),
        };
    if !matches!(
        devices[measure]["params"]["Unit"].as_str(),
        None | Some("V" | "1" | "inherit")
    ) {
        return Err("Mesure en volts attendue".into());
    }
    let params = &devices[motor]["params"];
    let get = |key: &str| {
        params[key]
            .as_str()
            .ok_or_else(|| format!("Paramètre BLDC absent · {key}"))
    };
    let poles = scalar(get("nPolePairs")?, bindings)?;
    let flux = scalar(get("pm_flux_linkage")?, bindings)?;
    let angle = |key: &str| -> Result<f64> {
        let v = scalar(get(key)?, bindings)?;
        match params[format!("{key}_unit")].as_str() {
            Some("deg") => Ok(v.to_radians()),
            Some("rad") | None => Ok(v),
            _ => Err("Angle en degrés ou radians attendu".into()),
        }
    };
    let plateau = angle("theta_constant")? * poles;
    let ramp = (PI - plateau) / 2.;
    if !(1.0..=1024.).contains(&poles)
        || poles.fract() != 0.
        || flux <= 0.
        || !(0.0..PI).contains(&plateau)
        || get("rotor_param")? != "1"
        || !get("winding_type")?.ends_with(".wye")
        || get("pm_flux_linkage_unit")? != "Wb"
    {
        return Err(
            "BLDC étoile, profil trapézoïdal par flux maximal et angle mécanique valides attendus"
                .into(),
        );
    }
    let offset = match get("axes_param")? {
        "1" => 0.,
        "2" => -PI / 2.,
        _ => return Err("Axe rotor inconnu".into()),
    };
    let theta0 = if params["angular_position_specify"] == "on" {
        angle("angular_position")?
    } else {
        0.
    };
    let phase = |node| -> Result<Option<f64>> {
        if electrical.contains(&node) {
            return Ok(None);
        }
        let i = phases
            .iter()
            .position(|v| *v == node)
            .ok_or("Le capteur doit mesurer les phases ou le neutre")?;
        Ok(Some(offset - i as f64 * TAU / 3.))
    };
    let (a, b) = (phase(positive)?, phase(negative)?);
    let peak = 2. * flux * poles * omega / (plateau + ramp);
    let mut values = Vec::with_capacity(time.len());
    for &t in time {
        let theta = poles * (theta0 + omega * t);
        if !theta.is_finite() || !peak.is_finite() {
            return Err("Paramètres BLDC hors plage".into());
        }
        let volts = |x: Option<f64>| x.map_or(0., |p| peak * trapezoid(theta + p, ramp));
        let v = volts(a) - volts(b);
        if !v.is_finite() {
            return Err("Tension non finie".into());
        }
        values.push(v);
    }
    Ok(
        json!({"time":time,"states":0,"method":"BLDC à vide · vitesse imposée · profil trapézoïdal","traces":[{"source":"Force contre-électromotrice (V)","scope":devices[scope]["name"],"port":1,"values":values}]}),
    )
}
