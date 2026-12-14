//! Sampled exclusive state machines. State changes are committed once per
//! base tick, never during an intermediate solver evaluation.
use super::{operators::Cmp, Result, Value};
use std::collections::BTreeMap;
enum Guard {
    Rise,
    Fall,
    After(usize),
    Compare(Cmp, f64),
    Always,
}
struct State {
    value: f64,
    parent: Option<usize>,
    default: Option<usize>,
    entered: usize,
    edges: Vec<(Guard, usize)>,
}
pub(super) struct Machine {
    states: Vec<State>,
    active: usize,
    last: f64,
}
impl Machine {
    pub fn parse(b: &Value) -> Result<Self> {
        let table = &b["machine"];
        let raw = table["states"]
            .as_array()
            .filter(|v| !v.is_empty() && v.len() <= 32)
            .ok_or("Table des états invalide")?;
        let input = table["input"].as_str().ok_or("Entrée de machine absente")?;
        let mut ids = BTreeMap::new();
        let mut states = Vec::new();
        for row in raw {
            let id = row["id"].as_str().ok_or("État sans numéro")?;
            if id.is_empty() || ids.insert(id, states.len()).is_some() {
                return Err("État en double".into());
            }
            states.push(State {
                value: if row["default"].is_string() {
                    0.
                } else {
                    row["value"].as_f64().ok_or("Sortie scalaire attendue")?
                },
                parent: None,
                default: None,
                entered: 0,
                edges: vec![],
            })
        }
        let lookup = |key: &Value| {
            ids.get(key.as_str().unwrap_or(""))
                .copied()
                .ok_or("Transition vers un état inconnu")
        };
        let mut active = lookup(&table["initial"])?;
        for (i, row) in raw.iter().enumerate() {
            if row["parent"].as_str().is_some_and(|p| !p.is_empty()) {
                states[i].parent = Some(lookup(&row["parent"])?)
            }
            if !row["default"].is_null() {
                states[i].default = Some(lookup(&row["default"])?)
            }
        }
        for (i, state) in states.iter().enumerate() {
            if state.default.is_some_and(|j| states[j].parent != Some(i))
                || state.parent.is_some_and(|j| states[j].default.is_none())
            {
                return Err("Hiérarchie Stateflow incohérente".into());
            }
            let mut cursor = state.parent;
            for _ in 0..8 {
                cursor = cursor.and_then(|j| states[j].parent)
            }
            if cursor.is_some() {
                return Err("Hiérarchie cyclique ou trop profonde".into());
            }
        }
        if states[active].parent.is_some() {
            return Err("État initial hors racine".into());
        }
        while let Some(next) = states[active].default {
            active = next
        }
        for edge in table["edges"]
            .as_array()
            .filter(|v| v.len() <= 128)
            .ok_or("Transitions absentes")?
        {
            let label = edge["guard"].as_str().ok_or("Condition absente")?;
            let s = label.split_whitespace().collect::<String>();
            let guard = if s.is_empty() {
                Guard::Always
            } else if s == format!("rise({input})") {
                Guard::Rise
            } else if s == format!("fall({input})") {
                Guard::Fall
            } else if let Some(t) = s
                .strip_prefix("after(")
                .and_then(|v| v.strip_suffix(",tick)"))
            {
                Guard::After(
                    t.parse::<usize>()
                        .ok()
                        .filter(|v| *v > 0)
                        .ok_or("Nombre de ticks attendu")?,
                )
            } else {
                let cond = s
                    .strip_prefix(input)
                    .ok_or("Entrée de condition inconnue")?;
                let op = ["<=", ">=", "==", "~=", "<", ">"]
                    .into_iter()
                    .find(|x| cond.starts_with(x))
                    .ok_or("Comparateur attendu")?;
                Guard::Compare(Cmp::parse(op)?, super::number(&cond[op.len()..])?)
            };
            let (src, dst) = (lookup(&edge["src"])?, lookup(&edge["dst"])?);
            if states[src].parent != states[dst].parent {
                return Err("Transition entre niveaux non prise en charge".into());
            }
            states[src].edges.push((guard, dst))
        }
        Ok(Self {
            states,
            active,
            last: 0.,
        })
    }
    fn transition(&self, x: f64, tick: usize) -> Option<usize> {
        if tick == 0 {
            return None;
        }
        self.choose(self.active, x, tick)
    }
    fn choose(&self, index: usize, x: f64, tick: usize) -> Option<usize> {
        let state = &self.states[index];
        // An outgoing transition of an enclosing state preempts its children.
        if let Some(dst) = state.parent.and_then(|p| self.choose(p, x, tick)) {
            return Some(dst);
        }
        state.edges.iter().find_map(|(g, dst)| {
            let pass = match g {
                Guard::Rise => self.last <= 0. && x > 0.,
                Guard::Fall => self.last > 0. && x <= 0.,
                Guard::After(n) => tick.saturating_sub(state.entered) >= *n,
                Guard::Compare(op, c) => op.test(x, *c),
                Guard::Always => true,
            };
            pass.then_some(*dst)
        })
    }
    pub fn output(&self, x: f64, tick: Option<usize>) -> f64 {
        let mut index = tick
            .and_then(|k| self.transition(x, k))
            .unwrap_or(self.active);
        while let Some(next) = self.states[index].default {
            index = next
        }
        self.states[index].value
    }
    pub fn latch(&mut self, x: f64, tick: usize) {
        if let Some(next) = self.transition(x, tick) {
            let mut cursor = Some(next);
            while let Some(i) = cursor {
                self.states[i].entered = tick;
                self.active = i;
                cursor = self.states[i].default
            }
        }
        self.last = x
    }
}
