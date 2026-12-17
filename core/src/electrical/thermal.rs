//! Unit conversions stay at the boundary. All nodal temperatures are kelvins.
use super::{foundation::number, BTreeMap, Result, Value};

pub(super) fn absolute(p: &Value, key: &str, bindings: &Value) -> Result<f64> {
    let temp = match p[format!("{key}_unit")].as_str() {
        Some("degC") => number(p, key, "degC", bindings)? + 273.15,
        Some("degF") => (number(p, key, "degF", bindings)? + 459.67) / 1.8,
        _ => number(p, key, "K", bindings)?,
    };
    if temp < 0. || !temp.is_finite() {
        return Err("Température absolue négative ou non finie".into());
    }
    Ok(temp)
}

fn area(p: &Value, bindings: &Value) -> Result<f64> {
    match p["area_unit"].as_str() {
        Some("cm^2") => Ok(number(p, "area", "cm^2", bindings)? * 1e-4),
        Some("mm^2") => Ok(number(p, "area", "mm^2", bindings)? * 1e-6),
        _ => number(p, "area", "m^2", bindings),
    }
}

fn extra_port(id: &str, pins: &BTreeMap<String, usize>) -> bool {
    let prefix = format!("{id}#");
    pins.keys()
        .filter_map(|pin| pin.strip_prefix(&prefix))
        .any(|port| !matches!(port, "lconn:1" | "rconn:1"))
}

// Keep geometry and unit conversion identical in thermal and Joule networks.
pub(super) fn conduction(
    id: &str,
    p: &Value,
    bindings: &Value,
    pins: &BTreeMap<String, usize>,
) -> Result<f64> {
    if extra_port(id, pins)
        || !matches!(
            p["thermal_type"].as_str().unwrap_or("Constant"),
            "Constant" | "foundation.enum.ConstantVariableTabulated.Constant"
        )
    {
        return Err("Seule la conduction constante à deux bornes est prise en charge".into());
    }
    let length = |key: &str| -> Result<f64> {
        let value = match p[format!("{key}_unit")].as_str() {
            Some("mm") => number(p, key, "mm", bindings)? * 1e-3,
            Some("cm") => number(p, key, "cm", bindings)? * 1e-2,
            _ => number(p, key, "m", bindings)?,
        };
        if value <= 0. || !value.is_finite() {
            return Err(format!("Longueur positive et finie attendue · {key}"));
        }
        Ok(value)
    };
    let k = match p["th_cond_unit"].as_str() {
        Some("W/(K*m)") => number(p, "th_cond", "W/(K*m)", bindings)?,
        _ => number(p, "th_cond", "W/(m*K)", bindings)?,
    };
    if k <= 0. || !k.is_finite() {
        return Err("Conductivité positive et finie attendue".into());
    }
    let resistance = match p["wall_geometry"].as_str().unwrap_or("Planar") {
        "Planar" | "foundation.enum.ConductionWallGeometry.Planar" => {
            length("thickness")? / (area(p, bindings)? * k)
        }
        "Cylindrical" | "foundation.enum.ConductionWallGeometry.Cylindrical" => {
            let inner = length("d_in")?;
            let outer = length("d_out")?;
            if outer <= inner {
                return Err("Diamètre extérieur supérieur au diamètre intérieur requis".into());
            }
            // Avoid losing the thickness in a rounded outer/inner ratio.
            ((outer - inner) / inner).ln_1p() / (std::f64::consts::TAU * k * length("L")?)
        }
        _ => return Err("Géométrie de paroi inconnue".into()),
    };
    if resistance <= 0. || !resistance.is_finite() || !resistance.recip().is_finite() {
        return Err("Surface et résistance de conduction positives et finies requises".into());
    }
    Ok(resistance)
}

pub(super) fn radiation(
    id: &str,
    p: &Value,
    bindings: &Value,
    pins: &BTreeMap<String, usize>,
) -> Result<f64> {
    if extra_port(id, pins) {
        return Err("Échange radiatif à deux bornes attendu".into());
    }
    let area = area(p, bindings)?;
    let coefficient = match p["rad_tr_coeff_unit"].as_str() {
        Some("W/(m^2*K^4)") => number(p, "rad_tr_coeff", "W/(m^2*K^4)", bindings)?,
        _ => number(p, "rad_tr_coeff", "W/m^2/K^4", bindings)?,
    };
    let gain = area * coefficient;
    if area <= 0. || coefficient <= 0. || gain <= 0. || !(gain * 4. * 300f64.powi(3)).is_finite() {
        return Err("Surface et coefficient de rayonnement positifs et finis requis".into());
    }
    Ok(gain)
}

pub(super) fn convection(
    id: &str,
    p: &Value,
    bindings: &Value,
    pins: &BTreeMap<String, usize>,
) -> Result<f64> {
    let mode = p["thermal_type"].as_str().unwrap_or("Constant");
    if !matches!(
        mode,
        "Constant" | "foundation.enum.constant_variable.constant"
    ) || extra_port(id, pins)
    {
        return Err("Seule la convection constante à deux bornes est prise en charge".into());
    }
    let area = area(p, bindings)?;
    let coefficient = match p["heat_tr_coeff_unit"].as_str() {
        Some("W/(m^2*K)") => number(p, "heat_tr_coeff", "W/(m^2*K)", bindings)?,
        _ => number(p, "heat_tr_coeff", "W/(K*m^2)", bindings)?,
    };
    let resistance = (area * coefficient).recip();
    if area <= 0. || coefficient <= 0. || !resistance.is_finite() || resistance <= 0. {
        return Err("Surface et coefficient de convection positifs et finis requis".into());
    }
    Ok(resistance)
}

// Output = kelvin reading / divisor + offset. A difference carries no offset.
pub(super) fn reading(p: &Value, grounded: bool) -> Result<(&'static str, f64, f64)> {
    let absolute = match p.get("AffineConversion") {
        None => false,
        Some(value) if value == "off" => false,
        Some(value) if value == "on" => true,
        _ => return Err("AffineConversion attend on ou off".into()),
    };
    if absolute && !grounded {
        return Err(
            "La conversion affine requiert un capteur relié à la référence thermique".into(),
        );
    }
    match (p["Unit"].as_str(), absolute) {
        (Some("degC"), true) => Ok(("°C", 1., -273.15)),
        (Some("degF"), true) => Ok(("°F", 1. / 1.8, -459.67)),
        (Some("degC"), false) => Ok(("Δ°C", 1., 0.)),
        (Some("degF"), false) => Ok(("Δ°F", 1. / 1.8, 0.)),
        _ => Err("Unité de température attendue".into()),
    }
}
