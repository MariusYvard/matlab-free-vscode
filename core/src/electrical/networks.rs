//! Partition by physical connections, never by display names, geometry or file.
//! A Simulink generator can drive several otherwise independent networks.
//! A shared scope collects their samples but does not couple their equations.
use super::{json, kind, simulate_inner, BTreeMap, BTreeSet, Observation, Result, Value};
use crate::binary::MAX_TRACES;

#[derive(Default)]
struct Network {
    members: BTreeSet<usize>,
    links: Vec<Value>,
    // Original scope input numbers, in order of local connection.
    channels: BTreeMap<usize, Vec<usize>>,
}

pub(super) fn simulate(sys: &Value, time: &[f64], h: f64, input: f64) -> Result<Value> {
    let blocks = sys["blocks"].as_array().ok_or("Blocs absents")?;
    let links = sys["links"].as_array().ok_or("Connexions absentes")?;
    if blocks.len() > 512 || links.len() > 1024 {
        return Err("Ensemble de réseaux physiques trop grand".into());
    }
    let mut ids = BTreeMap::new();
    for (i, b) in blocks.iter().enumerate() {
        let id = b["id"].as_str().ok_or("Identifiant physique absent")?;
        if ids.insert(id, i).is_some() {
            return Err("Identifiant physique dupliqué".into());
        }
    }
    let resolve = |s: &Value| -> Result<usize> {
        s.as_str()
            .and_then(|v| v.rsplit_once('#'))
            .and_then(|(id, _)| ids.get(id))
            .copied()
            .ok_or("Extrémité de connexion physique inconnue".into())
    };
    let mut adj = vec![vec![]; blocks.len()];
    for link in links.iter().filter(|l| l["physical"] == true) {
        let (a, b) = (resolve(&link["from"])?, resolve(&link["to"])?);
        adj[a].push(b);
        adj[b].push(a);
    }
    let mut owner = vec![None; blocks.len()];
    let mut nets = Vec::new();
    for (i, edges) in adj.iter().enumerate() {
        if edges.is_empty() || owner[i].is_some() {
            continue;
        }
        let mut stack = vec![i];
        let mut net = Network::default();
        owner[i] = Some(nets.len());
        while let Some(k) = stack.pop() {
            net.members.insert(k);
            for &j in &adj[k] {
                if owner[j].is_none() {
                    owner[j] = owner[i];
                    stack.push(j);
                }
            }
        }
        nets.push(net);
    }
    if nets.len() <= 1 {
        return simulate_inner(sys, time, h, input, Observation::Plain);
    }
    if nets.len() > 8 {
        return Err("Huit réseaux physiques indépendants au maximum".into());
    }

    let mut attached = BTreeSet::new();
    let mut ports = BTreeSet::new();
    let mut output_order = BTreeMap::new();
    let mut destinations = BTreeSet::new();
    for link in links {
        let (a, b) = (resolve(&link["from"])?, resolve(&link["to"])?);
        if link["physical"] == true {
            nets[owner[a].unwrap()].links.push(link.clone());
            continue;
        }
        let dest = link["to"].as_str().unwrap();
        if !destinations.insert(dest) {
            return Err("Entrée de signal à plusieurs pilotes".into());
        }
        match (owner[a], owner[b]) {
            (None, Some(idx)) if kind(&blocks[b]) == "Simulink-PS Converter" => {
                let net = &mut nets[idx];
                net.links.push(link.clone());
                net.members.insert(a);
                attached.insert(a);
            }
            (Some(idx), None) if kind(&blocks[a]) == "PS-Simulink Converter" => {
                let net = &mut nets[idx];
                let block = &blocks[b];
                let sink = kind(block);
                if !matches!(sink.as_str(), "Scope" | "Outport") {
                    return Err("Scope ou Outport attendu en sortie de convertisseur".into());
                }
                let port = dest
                    .rsplit_once("#in:")
                    .and_then(|(_, p)| p.parse::<usize>().ok())
                    .ok_or("Entrée de mesure invalide")?;
                let count = block["params"]["NumInputPorts"]
                    .as_str()
                    .unwrap_or("1")
                    .parse::<usize>()
                    .map_err(|_| "Nombre de voies invalide")?;
                if !(1..=MAX_TRACES).contains(&count)
                    || !(1..=count).contains(&port)
                    || (sink == "Outport" && count != 1)
                    || !ports.insert((b, port))
                {
                    return Err("Voie de mesure invalide ou dupliquée".into());
                }
                if sink == "Outport" {
                    let order = block["params"]["Port"]
                        .as_str()
                        .unwrap_or("1")
                        .parse::<usize>()
                        .map_err(|_| "Numéro de sortie invalide")?;
                    if order == 0 || output_order.insert(order, b).is_some() {
                        return Err("Numéro de sortie absent ou dupliqué".into());
                    }
                }
                let channels = net.channels.entry(b).or_default();
                channels.push(port);
                let mut wire = link.clone();
                wire["to"] = json!(format!(
                    "{}#in:{}",
                    block["id"].as_str().unwrap(),
                    channels.len()
                ));
                net.links.push(wire);
                net.members.insert(b);
                attached.insert(b);
            }
            _ => return Err("Couplage Simulink entre réseaux non pris en charge".into()),
        }
    }
    if ports.len() > MAX_TRACES {
        return Err("Plus de 64 voies physiques".into());
    }
    for (i, b) in blocks.iter().enumerate() {
        if owner[i].is_none() && !attached.contains(&i) {
            return Err(format!("Bloc hors des réseaux physiques · {}", b["id"]));
        }
        if kind(b) == "Scope" {
            let count = b["params"]["NumInputPorts"]
                .as_str()
                .unwrap_or("1")
                .parse::<usize>()
                .map_err(|_| "Nombre de voies invalide")?;
            if count != ports.range((i, 0)..=(i, MAX_TRACES)).count() {
                return Err("Voie de Scope non reliée".into());
            }
        }
    }
    let mut traces = Vec::new();
    let mut summaries = Vec::new();
    let mut states = 0u64;
    let mut substeps = 0u64;
    for (i, net) in nets.into_iter().enumerate() {
        let number = i + 1;
        let mut parts = Vec::new();
        let mut configs = 0;
        for &idx in &net.members {
            let mut b = blocks[idx].clone();
            if kind(&b) == "Solver Configuration" {
                configs += 1;
            }
            if let Some(channels) = net.channels.get(&idx) {
                // Use a private key to restore the public name and port even
                // for identically named sinks in different subsystems.
                b["name"] = json!(format!("@{idx}"));
                b["params"]["NumInputPorts"] = json!(channels.len().to_string());
            }
            parts.push(b);
        }
        if configs != 1 {
            return Err(format!(
                "Réseau {number} · un bloc Solver Configuration requis"
            ));
        }
        let mut model = json!({"solver":sys["solver"],"bindings":sys["bindings"]});
        model["blocks"] = Value::Array(parts);
        model["links"] = Value::Array(net.links);
        let mut out = simulate_inner(&model, time, h, input, Observation::Plain)
            .map_err(|e| format!("Réseau {number} · {e}"))?;
        states += out["states"].as_u64().unwrap_or_default();
        substeps += out["substeps"].as_u64().unwrap_or_default();
        summaries.push(json!({"network":number,"method":out["method"],"states":out["states"],"substeps":out["substeps"]}));
        for mut tr in out["traces"]
            .as_array_mut()
            .ok_or("Traces physiques absentes")?
            .drain(..)
        {
            if traces.len() >= MAX_TRACES {
                return Err("Bilan inclus, 64 voies physiques au maximum".into());
            }
            tr["network"] = json!(number);
            let mut key = (2, i, 0);
            let index = tr["scope"]
                .as_str()
                .and_then(|s| s.strip_prefix('@'))
                .and_then(|s| s.parse::<usize>().ok());
            if let Some(idx) = index {
                let port = tr["port"].as_u64().ok_or("Port du Scope absent")? as usize;
                let original = net.channels[&idx][port - 1];
                let label = blocks[idx]["name"]
                    .as_str()
                    .or_else(|| blocks[idx]["id"].as_str())
                    .unwrap();
                tr["scope"] = json!(label);
                tr["port"] = json!(original);
                key = if let Some((&order, _)) = output_order.iter().find(|(_, id)| **id == idx) {
                    (1, order, original)
                } else {
                    (0, idx, original)
                };
            } else {
                tr["scope"] = json!(format!(
                    "Réseau {number} · {}",
                    tr["scope"].as_str().unwrap_or("Bilan")
                ));
            }
            traces.push((key, tr));
        }
    }
    traces.sort_by_key(|(key, _)| *key);
    let mut report = json!({"time":time,"method":format!("{} réseaux physiques indépendants",summaries.len()),
        "states":states,"substeps":substeps,"networks":summaries});
    report["traces"] = Value::Array(traces.into_iter().map(|(_, tr)| tr).collect());
    Ok(report)
}
