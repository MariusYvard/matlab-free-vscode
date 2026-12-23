//! Unit conversions stay at the boundary. All nodal temperatures are kelvins.
use super::{foundation::number, BTreeMap, Result, Value};

pub(super) fn resistance(p: &Value, bind: &Value) -> Result<f64> {
    let key = if p.get("resistance").is_some() {
        if p.get("R").is_some() {
            return Err("Indiquer une seule résistance thermique (resistance ou R)".into());
        }
        "resistance"
    } else {
        "R"
    };
    let r = match p[format!("{key}_unit")].as_str() {
        Some(unit @ ("K/kW" | "mK/W")) => number(p, key, unit, bind)? * 1e-3,
        Some("K/mW") => number(p, key, "K/mW", bind)? * 1e3,
        _ => number(p, key, "K/W", bind)?,
    };
    if r <= 0. || !r.is_finite() || !r.recip().is_finite() {
        return Err("Résistance thermique positive et finie attendue".into());
    }
    Ok(r)
}

pub(super) fn heat_flow(p: &Value, bind: &Value) -> Result<f64> {
    let watts = match p["heat_flow_unit"].as_str() {
        Some("mW") => number(p, "heat_flow", "mW", bind)? * 1e-3,
        Some("kW") => number(p, "heat_flow", "kW", bind)? * 1e3,
        _ => number(p, "heat_flow", "W", bind)?,
    };
    if !watts.is_finite() {
        return Err("Puissance thermique finie requise".into());
    }
    Ok(watts)
}

pub(super) fn capacity(p: &Value, bind: &Value) -> Result<f64> {
    let m = match p["mass_unit"].as_str() {
        Some("g") => number(p, "mass", "g", bind)? * 1e-3,
        Some("mg") => number(p, "mass", "mg", bind)? * 1e-6,
        _ => number(p, "mass", "kg", bind)?,
    };
    let c = match p["sp_heat_unit"].as_str() {
        Some("J/(K*kg)") => number(p, "sp_heat", "J/(K*kg)", bind)?,
        Some(unit @ ("kJ/(kg*K)" | "J/(g*K)")) => number(p, "sp_heat", unit, bind)? * 1e3,
        _ => number(p, "sp_heat", "J/(kg*K)", bind)?,
    };
    let cap = m * c;
    if m <= 0. || c <= 0. || cap <= 0. || !cap.is_finite() {
        return Err("Masse et capacité thermique positives et finies requises".into());
    }
    Ok(cap)
}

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

pub(super) fn extra_port(id: &str, pins: &BTreeMap<String, usize>) -> bool {
    let prefix = format!("{id}#");
    pins.keys()
        .filter_map(|pin| pin.strip_prefix(&prefix))
        .any(|port| !matches!(port, "lconn:1" | "rconn:1"))
}

pub(super) fn tabulated(p: &Value) -> bool {
    matches!(
        p["thermal_type"].as_str(),
        Some("Tabulated data" | "foundation.enum.ConstantVariableTabulated.Tabulated")
    )
}

// Constant outside the table, linear between adjacent knots. Store W/K directly.
#[derive(Clone)]
pub(super) struct Table {
    points: std::sync::Arc<[(f64, f64)]>,
    outer_weight: f64,
}

impl Table {
    pub(super) fn read(
        id: &str,
        p: &Value,
        bind: &Value,
        pins: &BTreeMap<String, usize>,
    ) -> Result<Self> {
        if extra_port(id, pins) {
            return Err("La conduction tabulée exige une paroi à deux bornes".into());
        }
        let axis = crate::simulation::vector(
            p["temp_TLU"]
                .as_str()
                .ok_or("Températures temp_TLU attendues pour une conductivité non constante")?,
        )?;
        let conductivities = crate::simulation::vector(
            p["th_cond_TLU"]
                .as_str()
                .ok_or("Conductivités th_cond_TLU attendues")?,
        )?;
        if !(2..=256).contains(&axis.len()) || axis.len() != conductivities.len() {
            return Err("Deux vecteurs de même longueur, de 2 à 256 points, attendus".into());
        }
        if !matches!(
            p["th_cond_TLU_unit"].as_str().unwrap_or("W/(m*K)"),
            "W/(m*K)" | "W/(K*m)"
        ) {
            return Err("Conductivités tabulées attendues en W/(m*K)".into());
        }
        let (factor, outer_weight) = match p["wall_geometry"].as_str().unwrap_or("Planar") {
            "Planar" | "foundation.enum.ConductionWallGeometry.Planar" => {
                (area(p, bind)? / length(p, "thickness", bind)?, 0.5)
            }
            "Cylindrical" | "foundation.enum.ConductionWallGeometry.Cylindrical" => {
                let inner = length(p, "d_in", bind)?;
                let outer = length(p, "d_out", bind)?;
                if outer <= inner {
                    return Err("Diamètre extérieur supérieur au diamètre intérieur requis".into());
                }
                let s = ((outer - inner) / inner).ln_1p();
                // 1/(1-exp(-s)) - 1/s loses all precision for thin walls.
                let weight = if s < 0.01 {
                    0.5 + s * (1. / 12. - s * s / 720.)
                } else {
                    outer / (outer - inner) - s.recip()
                };
                (std::f64::consts::TAU * length(p, "L", bind)? / s, weight)
            }
            _ => return Err("Géométrie de paroi inconnue".into()),
        };
        let mut points: Vec<(f64, f64)> = Vec::with_capacity(axis.len());
        for (t, k) in axis.into_iter().zip(conductivities) {
            let t = match p["temp_TLU_unit"].as_str().unwrap_or("K") {
                "degC" => t + 273.15,
                "degF" => (t + 459.67) / 1.8,
                "K" => t,
                _ => return Err("Températures tabulées attendues en K, degC ou degF".into()),
            };
            let g = k * factor;
            if t < 0. || !t.is_finite() || k <= 0. || g <= 0. || !g.is_finite() {
                return Err("Température absolue et conductivité de paroi invalides".into());
            }
            if let Some(&(last, prev)) = points.last() {
                if t <= last || !((g - prev) / (t - last)).is_finite() {
                    return Err(
                        "Températures strictement croissantes et pente finie attendues".into(),
                    );
                }
            }
            points.push((t, g));
        }
        Ok(Self {
            points: points.into(),
            outer_weight,
        })
    }

    // Joule networks store the hot body first, regardless of component orientation.
    pub(super) fn reverse(&mut self) {
        self.outer_weight = 1. - self.outer_weight;
    }

    pub(super) fn mean(&self, a: f64, b: f64) -> f64 {
        self.outer_weight * a + (1. - self.outer_weight) * b
    }

    pub(super) fn value_slope(&self, t: f64) -> (f64, f64) {
        let points = &self.points;
        let i = points.partition_point(|&(x, _)| x <= t);
        if i == 0 || i == points.len() {
            return (points[i.saturating_sub(1)].1, 0.);
        }
        let (x, g) = points[i - 1];
        let (next, h) = points[i];
        let slope = (h - g) / (next - x);
        (g + (t - x) * slope, slope)
    }
}

fn length(p: &Value, key: &str, bindings: &Value) -> Result<f64> {
    let value = match p[format!("{key}_unit")].as_str() {
        Some("mm") => number(p, key, "mm", bindings)? * 1e-3,
        Some("cm") => number(p, key, "cm", bindings)? * 1e-2,
        _ => number(p, key, "m", bindings)?,
    };
    if value <= 0. || !value.is_finite() {
        return Err(format!("Longueur positive et finie attendue · {key}"));
    }
    Ok(value)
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
    let length = |key: &str| length(p, key, bindings);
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
