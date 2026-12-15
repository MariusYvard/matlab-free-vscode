//! Match complete two-terminal, linear Simscape component definitions.
//! Map only known constitutive equations and units, never by file name alone.
use crate::{script::valid_name, Result};
use serde_json::{json, Value};

pub fn compile(text: &str) -> Result<Value> {
    if text.len() > 65536 {
        return Err("Composant SSC supérieur à 64 Kio".into());
    }
    let mut lines = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(|l| l.split('%').next().unwrap().trim())
        .filter(|l| !l.is_empty());
    let mut header = lines.next().ok_or("Composant vide")?.split_whitespace();
    let token = header.next();
    let name = header.next().ok_or("Nom du composant absent")?;
    if token != Some("component") || !valid_name(name) || header.next().is_some() {
        return Err("En-tête component attendu".into());
    }
    let body: String = lines
        .flat_map(str::chars)
        .filter(|c| !c.is_whitespace())
        .collect();
    for (domain, across, through, variable, flow, key, unit, law, kind) in [
        (
            "electrical.electrical",
            "v",
            "i",
            "V",
            "A",
            "R",
            "Ohm",
            "v==R*i",
            "Resistor",
        ),
        (
            "electrical.electrical",
            "v",
            "i",
            "V",
            "A",
            "c",
            "F",
            "i==c*v.der",
            "Capacitor",
        ),
        (
            "electrical.electrical",
            "v",
            "i",
            "V",
            "A",
            "l",
            "H",
            "v==l*i.der",
            "Inductor",
        ),
        (
            "thermal.thermal",
            "T",
            "Q",
            "K",
            "W",
            "R",
            "K/W",
            "T==R*Q",
            "Thermal Resistance",
        ),
        (
            "mechanical.translational.translational",
            "v",
            "f",
            "m/s",
            "N",
            "D",
            "N/(m/s)",
            "f==D*v",
            "Translational Damper",
        ),
    ] {
        let prefix =
            format!("nodesp=foundation.{domain};n=foundation.{domain};endparameters{key}={{");
        let suffix=format!(",'{unit}'}};endvariables{across}={{0,'{variable}'}};{through}={{0,'{flow}'}};endbranches{through}:p.{through}->n.{through};endequations{across}==p.{across}-n.{across};{law};endend");
        if let Some(raw) = body
            .strip_prefix(&prefix)
            .and_then(|s| s.strip_suffix(&suffix))
        {
            let value = raw
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && *v > 0.)
                .ok_or("Paramètre SSC positif attendu")?;
            return Ok(json!({"name":name,"kind":kind,"key":key,"unit":unit,"value":value}));
        }
    }
    Err(format!(
        "{name} · équations, ports ou unités SSC non reconnus"
    ))
}
