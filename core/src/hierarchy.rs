//! Flatten virtual subsystem interfaces without leaking local block IDs.
use crate::Result;
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Default)]
struct Ports {
    control: Option<(&'static str, usize)>,
    sources: BTreeMap<usize, usize>,
    sinks: BTreeMap<usize, usize>,
}
#[derive(Default)]
struct Graph {
    blocks: Vec<Value>,
    links: Vec<Value>,
    visits: usize,
}
impl Graph {
    fn expand(
        &mut self,
        systems: &[Value],
        idx: usize,
        path: &str,
        depth: usize,
        scope: &str,
        domain: usize,
    ) -> Result<Ports> {
        self.visits += 1;
        if depth > 16 || self.visits > 256 || path.len() > 1024 {
            return Err("Hiérarchie trop profonde ou cyclique".into());
        }
        let sys = &systems[idx];
        let first = self.blocks.len();
        let mut map = BTreeMap::new();
        let mut interface = Ports::default();
        for b in sys["blocks"].as_array().unwrap() {
            let id = b["id"].as_str().unwrap();
            let kind = b["type"].as_str().unwrap();
            let name = format!("{path}{}", b["name"].as_str().unwrap());
            let mut ports = Ports::default();
            if matches!(kind, "SubSystem" | "ModelReference") {
                if kind == "ModelReference" && !b["ref"].is_string() {
                    return Err(format!("{name} · modèle référencé indisponible. Vérifiez le nom, le dossier et la confiance de l’espace de travail"));
                }
                let target = b["ref"]
                    .as_str()
                    .filter(|v| !v.is_empty())
                    .unwrap_or_default();
                let mut matches = systems
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s["name"] == target);
                let child = matches
                    .next()
                    .ok_or_else(|| format!("{name} · système introuvable"))?
                    .0;
                if matches.next().is_some() {
                    return Err(format!("{name} · référence ambiguë"));
                }
                // Use instance IDs, not user names (names may contain slashes).
                // Referenced models and atomic subsystems start a fresh routing domain.
                let instance = self.visits + 1;
                let isolated = kind == "ModelReference"
                    || b["params"]["TreatAsAtomicUnit"] == "on"
                    || systems[child]["blocks"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|b| matches!(b["type"].as_str(), Some("EnablePort" | "TriggerPort")));
                let child_scope = if isolated {
                    String::new()
                } else {
                    format!("{scope}{instance}/")
                };
                ports = self.expand(
                    systems,
                    child,
                    &format!("{name}/"),
                    depth + 1,
                    &child_scope,
                    if isolated { instance } else { domain },
                )?;
            } else {
                let index = self.blocks.len();
                if index >= 256 || name.len() > 2048 || b.to_string().len() > 16384 {
                    return Err("Sous-système trop grand".into());
                }
                let mut block = b.clone();
                block["name"] = json!(name);
                if matches!(
                    block["type"].as_str(),
                    Some("Goto" | "From" | "GotoTagVisibility")
                ) {
                    block["tagScope"] = json!(scope);
                    block["tagDomain"] = json!(domain);
                }
                block["id"] = json!(index.to_string());
                if depth > 0 && matches!(kind, "EnablePort" | "TriggerPort") {
                    let mode = if kind == "EnablePort" {
                        "enable"
                    } else {
                        "trigger"
                    };
                    if interface.control.replace((mode, index)).is_some() {
                        return Err("Commande combinée non prise en charge".into());
                    }
                    block["type"] = json!("Gain");
                    block["params"] = json!({"Gain":"1"});
                    block["condition"] = json!({
                        "mode":if mode=="enable"{"enable"}else{b["params"]["TriggerType"].as_str().unwrap_or("rising")},
                        "reset":b["params"]["StatesWhenEnabling"]=="reset"
                    });
                }
                if depth > 0 && matches!(kind, "Inport" | "Outport") {
                    let pin = b["params"]["Port"]
                        .as_str()
                        .unwrap_or("1")
                        .parse::<usize>()
                        .map_err(|_| "Port de sous-système invalide")?;
                    let target = if kind == "Inport" {
                        &mut interface.sinks
                    } else {
                        &mut interface.sources
                    };
                    if pin == 0 || target.insert(pin, index).is_some() {
                        return Err("Numéro de port nul ou dupliqué".into());
                    }
                    if kind == "Outport" {
                        block["disableMode"] =
                            json!(b["params"]["OutputWhenDisabled"].as_str().unwrap_or("held"));
                        block["disabledValue"] = b["params"]["InitialOutput"].clone();
                    }
                    block["type"] = json!("Gain");
                    block["params"] = json!({"Gain":"1"});
                }
                self.blocks.push(block);
                ports.sources.insert(0, index);
                ports.sinks.insert(0, index);
            }
            if map.insert(id, ports).is_some() {
                return Err("Identifiant de bloc dupliqué".into());
            }
        }
        if let Some((_, control)) = interface.control {
            for (i, b) in self.blocks.iter_mut().enumerate().skip(first) {
                if i == control {
                    continue;
                }
                // Keep the nearest owner. An inner gate itself belongs to
                // this parent and orders the complete descendant subtree.
                if b["conditionId"].is_string() {
                    continue;
                }
                b["conditionId"] = json!(control.to_string());
            }
        }
        let translate = |s: &Value, src: bool| -> Result<String> {
            let raw = s.as_str().ok_or("Extrémité absente")?;
            if !src {
                if let Some((id, suffix)) = raw.rsplit_once('#') {
                    let mode = match suffix {
                        "in:enable" | "enable:1" | "enable" => Some("enable"),
                        "in:trigger" | "trigger:1" | "trigger" => Some("trigger"),
                        _ => None,
                    };
                    if let Some(mode) = mode {
                        let (_, index) = map
                            .get(id)
                            .and_then(|b| b.control)
                            .filter(|(k, _)| *k == mode)
                            .ok_or("Commande sans port correspondant")?;
                        return Ok(format!("{index}#in:1"));
                    }
                }
            }
            let dir = if src { "out:" } else { "in:" };
            let (id, port) = crate::simulation::endpoint(raw, dir)?;
            let ports = map.get(id).ok_or("Bloc de sous-système inconnu")?;
            let pins = if src { &ports.sources } else { &ports.sinks };
            if let Some(i) = pins.get(&0) {
                return Ok(format!("{i}#{dir}{}", port + 1));
            }
            pins.get(&(port + 1))
                .map(|i| format!("{i}#{dir}1"))
                .ok_or_else(|| format!("Port de sous-système non résolu · {raw}"))
        };
        for link in sys["links"].as_array().unwrap() {
            if self.links.len() >= 1024 || link["physical"] == true {
                return Err("Hiérarchie physique ou trop de connexions".into());
            }
            self.links.push(json!({"from":translate(&link["from"],true)?,"to":translate(&link["to"],false)?,"physical":false,"signal":link["signal"]}));
        }
        Ok(interface)
    }
}
pub fn prepare(systems: &mut [Value]) {
    let mut budget = 8 * 1024 * 1024;
    for i in 0..systems.len() {
        if !systems[i]["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["type"] == "SubSystem" || b["type"] == "ModelReference")
        {
            continue;
        }
        let mut g = Graph::default();
        match g.expand(systems, i, "", 0, "", 0) {
            Ok(_) => {
                let size = g.blocks.iter().map(|b| b.to_string().len()).sum::<usize>()
                    + g.links.len() * 100;
                if size > budget {
                    systems[i]["expansionError"] = json!("Hiérarchie trop grande");
                    continue;
                }
                budget -= size;
                systems[i]["parameters"] = json!(crate::simulation::parameters(&g.blocks));
                systems[i]["expanded"] = json!({"blocks":g.blocks,"links":g.links});
            }
            Err(error) => systems[i]["expansionError"] = json!(error),
        }
    }
}
