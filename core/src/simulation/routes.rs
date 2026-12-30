//! Resolve virtual scalar channels before scheduling the numerical graph.
use super::{endpoint, BTreeMap, Result, Value};
use serde_json::json;
use std::collections::BTreeSet;
#[path = "bus.rs"]
mod bus;

fn width(b: &Value, key: &str) -> Result<usize> {
    let key = if b["type"] == "Concatenate" {
        "NumInputs"
    } else {
        key
    };
    b["params"][key]
        .as_str()
        .unwrap_or("2")
        .parse()
        .ok()
        .filter(|n| (1..=32).contains(n))
        .ok_or_else(|| "Largeur de groupe attendue entre 1 et 32".into())
}
pub(super) fn expand(system: &Value) -> Result<Option<Value>> {
    let blocks = system["blocks"].as_array().ok_or("Blocs absents")?;
    // Resolve named channels first. A selected leaf can itself carry lanes.
    let mixed = blocks.iter().any(super::vectors::candidate)
        && !blocks.iter().any(super::filter::is_filter)
        && blocks.iter().any(|b| {
            matches!(
                b["type"].as_str(),
                Some("BusCreator" | "BusSelector" | "From" | "Goto" | "GotoTagVisibility")
            )
        });
    let virtual_kind = |b: &Value| {
        if mixed && matches!(b["type"].as_str(), Some("Mux" | "Concatenate" | "Demux")) {
            return false;
        }
        matches!(
            b["type"].as_str(),
            Some(
                "Mux"
                    | "Concatenate"
                    | "Demux"
                    | "BusCreator"
                    | "BusSelector"
                    | "From"
                    | "Goto"
                    | "GotoTagVisibility"
            )
        )
    };
    if blocks.iter().any(super::vectors::candidate)
        && !blocks.iter().any(|b| {
            matches!(
                b["type"].as_str(),
                Some("BusCreator" | "BusSelector" | "Goto" | "From" | "GotoTagVisibility")
            ) || super::filter::is_filter(b)
        })
    {
        return super::vectors::expand(system);
    }
    if !blocks.iter().any(virtual_kind) {
        return Ok(None);
    }
    let links = system["links"].as_array().ok_or("Fils absents")?;
    if blocks.len() > 256 || links.len() > 1024 {
        return Err("Réseau vectoriel trop grand".into());
    }
    let mut ids = BTreeMap::new();
    let mut inputs = BTreeMap::new();
    for b in blocks {
        let id = b["id"].as_str().ok_or("Identifiant absent")?;
        if ids.insert(id, b).is_some() {
            return Err("Identifiant dupliqué".into());
        }
        if b["params"]["NonVirtualBus"] == "on" {
            return Err("Seuls les bus virtuels sont admis".into());
        }
    }
    for l in links {
        let dst = endpoint(l["to"].as_str().ok_or("Destination absente")?, "in:")?;
        let src = endpoint(l["from"].as_str().ok_or("Source absente")?, "out:")?;
        if !ids.contains_key(src.0)
            || !ids.contains_key(dst.0)
            || inputs.insert(dst, (src, l)).is_some()
        {
            return Err("Raccordement ambigu ou incomplet".into());
        }
    }
    // Resolve virtual channels inside their model or atomic domain.
    // A scoped tag is visible below its nearest visibility declaration.
    fn tag(b: &Value) -> Result<(u64, &str, &str)> {
        let text = b["params"]["GotoTag"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("Étiquette Goto absente")?;
        Ok((
            b["tagDomain"].as_u64().unwrap_or(0),
            b["tagScope"].as_str().unwrap_or(""),
            text,
        ))
    }
    let mut markers = BTreeSet::new();
    for (&id, b) in &ids {
        if b["type"] == "GotoTagVisibility"
            && (!markers.insert(tag(b)?)
                || inputs
                    .iter()
                    .any(|(dst, (src, _))| dst.0 == id || src.0 == id))
        {
            return Err("Visibilité Goto dupliquée ou raccordée".into());
        }
    }
    type Route<'a> = (u64, &'a str, &'a str, bool, (&'a str, usize));
    let mut tags: Vec<Route> = Vec::new();
    for (&id, b) in &ids {
        if b["type"] == "Goto" {
            if inputs.keys().filter(|k| k.0 == id).count() != 1 {
                return Err("Un Goto doit avoir une entrée".into());
            }
            let source = inputs.get(&(id, 0)).ok_or("Goto non relié")?.0;
            let (domain, path, text) = tag(b)?;
            let (root, local) = match b["params"]["TagVisibility"].as_str().unwrap_or("local") {
                "local" => (path, true),
                "global" => ("", false),
                "scoped" => {
                    let root = markers
                        .iter()
                        .filter(|(d, p, t)| *d == domain && *t == text && path.starts_with(*p))
                        .map(|&(_, p, _)| p)
                        .max_by_key(|p| p.len())
                        .ok_or("Bloc GotoTagVisibility absent")?;
                    (root, false)
                }
                _ => return Err("Visibilité Goto inconnue".into()),
            };
            for &(other, label, prefix, exact, _) in &tags {
                if other == domain
                    && label == text
                    && ((root == prefix)
                        || (!local && prefix.starts_with(root))
                        || (!exact && root.starts_with(prefix)))
                {
                    return Err(format!("Étiquette Goto ambiguë · {text}"));
                }
            }
            tags.push((domain, text, root, local, source));
        }
        if b["type"] == "From" && inputs.keys().any(|k| k.0 == id) {
            return Err("From ne prend aucune entrée".into());
        }
    }
    for (source, _) in inputs.values_mut() {
        let mut seen = BTreeSet::new();
        while ids[source.0]["type"] == "From" {
            if source.1 != 0 || !seen.insert(source.0) {
                return Err("Routage From invalide ou cyclique".into());
            }
            let (domain, path, text) = tag(ids[source.0])?;
            *source = tags
                .iter()
                .find(|(d, label, root, local, _)| {
                    *d == domain
                        && *label == text
                        && (path == *root || (!local && path.starts_with(*root)))
                })
                .map(|v| v.4)
                .ok_or_else(|| format!("Aucun Goto visible · {text}"))?;
        }
        if ids[source.0]["type"] == "Goto" {
            return Err("Goto ne possède aucune sortie".into());
        }
    }
    bus::validate(&ids, &inputs)?;
    let mut groups = BTreeMap::new();
    let mut projections = BTreeMap::new();
    for (&id, b) in &ids {
        if bus::projected(b) {
            let &((src, port), _) = inputs.get(&(id, 0)).ok_or("Signal groupé absent")?;
            if port != 0
                || !bus::producer(ids[src])
                || inputs.keys().filter(|k| k.0 == id).count() != 1
            {
                return Err("Entrée de projection de bus invalide".into());
            }
            projections.insert(id, src);
            continue;
        }
        if mixed && b["type"] != "BusCreator" {
            continue;
        }
        if !matches!(
            b["type"].as_str(),
            Some("BusCreator" | "Mux" | "Concatenate")
        ) {
            continue;
        }
        if b["type"] == "Concatenate" && b["params"]["Mode"].as_str().is_some_and(|s| s != "Vector")
        {
            return Err("Concaténation vectorielle attendue".into());
        }
        let n = width(b, "Inputs")?;
        let names = b["params"]["InputSignalNames"]
            .as_str()
            .map(|s| s.split(',').map(str::trim).collect::<Vec<_>>());
        if names.as_ref().is_some_and(|s| s.len() != n)
            || inputs.keys().filter(|k| k.0 == id).count() != n
        {
            return Err("Nombre d’entrées du groupe incorrect".into());
        }
        let mut channels = vec![];
        for i in 0..n {
            let &(src, l) = inputs.get(&(id, i)).ok_or("Entrée de groupe non reliée")?;
            let label = names
                .as_ref()
                .map(|v| v[i])
                .or_else(|| l["signal"].as_str().filter(|s| !s.is_empty()))
                .or_else(|| ids[src.0]["name"].as_str())
                .unwrap_or("");
            if b["type"] == "BusCreator"
                && (label.is_empty()
                    || label.contains(['.', ','])
                    || label.len() > 256
                    || channels.iter().any(|&(s, _)| s == label))
            {
                return Err("Noms de bus absents ou dupliqués".into());
            }
            channels.push((label, src));
        }
        groups.insert(id, channels);
    }
    // Resolve every virtual group once, regardless of block order. Each pass
    // consumes one nesting level. Bound the number of expanded scalar leaves.
    let mut leaves: BTreeMap<&str, bus::Channels<'_>> = BTreeMap::new();
    let mut redirect = BTreeMap::new();
    for _ in 0..8 {
        let mut ready = Vec::new();
        let mut singles = Vec::new();
        for (&id, &src) in &projections {
            if leaves.contains_key(id) || redirect.contains_key(&(id, 0)) {
                continue;
            }
            if let Some(signals) = leaves.get(src) {
                match bus::project(ids[id], signals)? {
                    bus::Projection::Leaf(pin) => singles.push(((id, 0), pin)),
                    bus::Projection::Group(list) => ready.push((id, list)),
                }
            }
        }
        for (&id, group) in &groups {
            if leaves.contains_key(id) {
                continue;
            }
            let mut list = Vec::new();
            for &(label, source) in group {
                if let Some(&pin) = redirect.get(&source) {
                    list.push((label.to_string(), pin));
                } else if groups.contains_key(source.0) || projections.contains_key(source.0) {
                    if source.1 != 0 || bus::producer(ids[id]) != bus::producer(ids[source.0]) {
                        return Err("Impossible de combiner bus et vecteurs".into());
                    }
                    let Some(child) = leaves.get(source.0) else {
                        list.clear();
                        break;
                    };
                    for (suffix, src) in child {
                        if list.len() >= 32 || label.len() + suffix.len() + 1 > 256 {
                            return Err("Bus imbriqué trop large ou nom trop long".into());
                        }
                        list.push((format!("{label}.{suffix}"), *src));
                    }
                } else {
                    list.push((label.to_string(), source))
                }
            }
            if list.len() > 32 {
                return Err("32 voies par groupe maximum".into());
            }
            if !list.is_empty() {
                ready.push((id, list));
            }
        }
        if ready.is_empty() && singles.is_empty() {
            break;
        }
        leaves.extend(ready);
        redirect.extend(singles);
    }
    if groups.len() + projections.len() != leaves.len() + redirect.len() {
        return Err("Bus cyclique ou trop profond".into());
    }
    let groups = leaves;
    for (&id, b) in &ids {
        if (mixed && b["type"] == "Demux")
            || projections.contains_key(id)
            || !matches!(b["type"].as_str(), Some("BusSelector" | "Demux"))
        {
            continue;
        }
        let &((src, port), _) = inputs.get(&(id, 0)).ok_or("Signal groupé absent")?;
        if port != 0 || inputs.keys().filter(|k| k.0 == id).count() != 1 {
            return Err("Entrée de sélection invalide".into());
        }
        let signals = groups
            .get(src)
            .ok_or("Reliez directement le sélecteur au groupe")?;
        if b["type"] == "Demux" {
            if bus::producer(ids[src]) || width(b, "Outputs")? != signals.len() {
                return Err("Largeurs Mux et Demux différentes".into());
            }
            for (i, &(_, pin)) in signals.iter().enumerate() {
                redirect.insert((id, i), pin);
            }
        } else {
            if !bus::producer(ids[src]) {
                return Err("BusCreator attendu".into());
            }
            let keys = b["params"]["OutputSignals"]
                .as_str()
                .ok_or("Noms de sortie du bus absents")?;
            for (i, key) in keys.split(',').enumerate() {
                if i >= 32 {
                    return Err("32 sorties de bus maximum".into());
                }
                let pin = signals
                    .iter()
                    .find(|(k, _)| k == key.trim())
                    .ok_or_else(|| format!("Signal de bus inconnu · {key}"))?
                    .1;
                redirect.insert((id, i), pin);
            }
        }
    }
    let mut flat = vec![];
    let mut scalar = blocks
        .iter()
        .filter(|b| !virtual_kind(b))
        .cloned()
        .collect::<Vec<_>>();
    // inputs is ordered by destination and pin. Expanding one coefficient
    // vector shifts the next vector and external reset by its extra lanes.
    let mut offsets = BTreeMap::<&str, usize>::new();
    for (&(dst, pin), &(source, _)) in &inputs {
        if virtual_kind(ids[dst]) {
            continue;
        }
        let start = pin
            .checked_add(*offsets.get(dst).unwrap_or(&0))
            .filter(|&p| p < 1024)
            .ok_or("Port de destination invalide")?;
        let channels = if let Some(group) = groups.get(source.0) {
            if let Some(key) = super::filter::coefficient_key(ids[dst], pin) {
                if source.1 != 0 || bus::producer(ids[source.0]) || !(1..=17).contains(&group.len())
                {
                    return Err("Vecteur de 1 à 17 coefficients attendu".into());
                }
                let filter = scalar
                    .iter_mut()
                    .find(|b| b["id"] == dst)
                    .ok_or("Filtre absent")?;
                filter["filterWidths"][key] = json!(group.len());
                *offsets.entry(dst).or_default() += group.len() - 1;
            } else {
                if source.1 != 0
                    || !matches!(
                        ids[dst]["type"].as_str(),
                        Some("Scope" | "ToWorkspace" | "Outport")
                    )
                    || pin != 0
                    || ids[dst]["params"]["NumInputPorts"]
                        .as_str()
                        .is_some_and(|n| n != "1")
                    || group.len() > 16
                {
                    return Err(
                        "Groupe attendu sur un oscilloscope à une entrée ou un séparateur".into(),
                    );
                }
                let scope = scalar
                    .iter_mut()
                    .find(|b| b["id"] == dst)
                    .ok_or("Oscilloscope absent")?;
                scope["params"]["NumInputPorts"] = json!(group.len().to_string());
            }
            group.iter().map(|c| c.1).collect()
        } else {
            vec![source]
        };
        for (i, mut port) in channels.into_iter().enumerate() {
            let mut seen = BTreeSet::new();
            while virtual_kind(ids[port.0]) {
                if !seen.insert(port) {
                    return Err("Boucle de routage virtuelle".into());
                }
                port = *redirect
                    .get(&port)
                    .ok_or("Port de groupe non pris en charge")?;
            }
            flat.push(json!({"from":format!("{}#out:{}",port.0,port.1+1),"to":format!("{dst}#in:{}",start+i+1)}));
        }
    }
    let mut result = system.clone();
    result["blocks"] = Value::Array(scalar);
    result["links"] = Value::Array(flat);
    Ok(Some(result))
}
