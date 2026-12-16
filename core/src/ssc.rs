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
    // Resolve local identifiers from declarations rather than prescribing p,n,v,i.
    // The branch fixes orientation, independently of declaration order.
    let bad = || format!("{name} · équations, ports ou unités SSC non reconnus");
    let (nodes, rest) = body
        .strip_prefix("nodes")
        .and_then(|b| b.split_once(";endparameters"))
        .ok_or_else(bad)?;
    let (parameter, rest) = rest.split_once(";endvariables").ok_or_else(bad)?;
    let (variables, rest) = rest.split_once(";endbranches").ok_or_else(bad)?;
    let (branch, eqs) = rest.split_once(";endequations").ok_or_else(bad)?;
    let (first, second) = eqs
        .strip_suffix(";endend")
        .and_then(|e| e.split_once(';'))
        .ok_or_else(bad)?;
    let (flow_name, ports) = branch.split_once(':').ok_or_else(bad)?;
    let (from, to) = ports.split_once("->").ok_or_else(bad)?;
    let (p, through_attr) = from.split_once('.').ok_or_else(bad)?;
    let (n, _) = to
        .split_once('.')
        .filter(|(_, attr)| *attr == through_attr)
        .ok_or_else(bad)?;
    let (v1, v2) = variables.split_once(';').ok_or_else(bad)?;
    let (a, _) = v1.split_once('=').ok_or_else(bad)?;
    let (b, _) = v2.split_once('=').ok_or_else(bad)?;
    let potential = if a == flow_name { b } else { a };
    let (param, literal) = parameter.split_once('=').ok_or_else(bad)?;
    let mut ids = std::collections::BTreeSet::new();
    if ![p, n, flow_name, potential, param]
        .into_iter()
        .all(|id| valid_name(id) && ids.insert(id))
    {
        return Err(bad());
    }
    let pair = |left: &str, right: &str, x: String, y: String| {
        (left == x && right == y) || (left == y && right == x)
    };
    let (node1, node2) = nodes.split_once(';').ok_or_else(bad)?;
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
        (
            "mechanical.rotational.rotational",
            "w",
            "t",
            "rad/s",
            "N*m",
            "D",
            "N*m/(rad/s)",
            "t==D*w",
            "Rotational Damper",
        ),
    ] {
        if through_attr != through
            || !pair(
                node1,
                node2,
                format!("{p}=foundation.{domain}"),
                format!("{n}=foundation.{domain}"),
            )
            || !pair(
                v1,
                v2,
                format!("{potential}={{0,'{variable}'}}"),
                format!("{flow_name}={{0,'{flow}'}}"),
            )
        {
            continue;
        }
        let inverse = param == "G" && matches!(kind, "Resistor" | "Thermal Resistance");
        if !inverse && param != key {
            continue;
        }
        let declared = if inverse {
            if kind == "Resistor" {
                "S"
            } else {
                "W/K"
            }
        } else {
            unit
        };
        let Some(raw) = literal
            .strip_prefix('{')
            .and_then(|v| v.strip_suffix(&format!(",'{declared}'}}")))
        else {
            continue;
        };
        let value = raw
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v > 0.)
            .ok_or("Paramètre SSC positif attendu")?;
        let delta = format!("{p}.{across}-{n}.{across}");
        let relation =
            |eq: &str, l: &str, r: &str| eq == format!("{l}=={r}") || eq == format!("{r}=={l}");
        let other = if relation(first, potential, &delta) {
            second
        } else if relation(second, potential, &delta) {
            first
        } else {
            continue;
        };
        let (lhs, rhs) = if inverse || law.starts_with(through) {
            (flow_name, potential)
        } else {
            (potential, flow_name)
        };
        let terms = if law.ends_with(".der") {
            vec![format!("{rhs}.der"), format!("der({rhs})")]
        } else {
            vec![rhs.to_owned()]
        };
        if !terms.iter().any(|v| {
            relation(other, lhs, &format!("{param}*{v}"))
                || relation(other, lhs, &format!("{v}*{param}"))
        }) {
            continue;
        }
        let effective = if inverse { value.recip() } else { value };
        if !effective.is_finite() {
            return Err(bad());
        }
        return Ok(
            json!({"name":name,"kind":kind,"key":key,"unit":unit,"value":effective,"parameter":param,"parameterUnit":declared,"inverse":inverse}),
        );
    }
    Err(format!(
        "{name} · équations, ports ou unités SSC non reconnus"
    ))
}
