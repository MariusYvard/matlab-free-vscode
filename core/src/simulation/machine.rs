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
    edges: Vec<(Guard, usize)>,
}
pub(super) struct Machine {
    states: Vec<State>,
    active: usize,
    entered: usize,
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
                value: row["value"].as_f64().ok_or("Sortie scalaire attendue")?,
                edges: vec![],
            })
        }
        let lookup = |key: &Value| {
            ids.get(key.as_str().unwrap_or(""))
                .copied()
                .ok_or("Transition vers un état inconnu")
        };
        let active = lookup(&table["initial"])?;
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
            states[lookup(&edge["src"])?]
                .edges
                .push((guard, lookup(&edge["dst"])?))
        }
        Ok(Self {
            states,
            active,
            entered: 0,
            last: 0.,
        })
    }
    fn transition(&self, x: f64, tick: usize) -> Option<usize> {
        if tick == 0 {
            return None;
        }
        self.states[self.active].edges.iter().find_map(|(g, dst)| {
            let pass = match g {
                Guard::Rise => self.last <= 0. && x > 0.,
                Guard::Fall => self.last > 0. && x <= 0.,
                Guard::After(n) => tick - self.entered >= *n,
                Guard::Compare(op, c) => op.test(x, *c),
                Guard::Always => true,
            };
            pass.then_some(*dst)
        })
    }
    pub fn output(&self, x: f64, tick: Option<usize>) -> f64 {
        let index = tick
            .and_then(|k| self.transition(x, k))
            .unwrap_or(self.active);
        self.states[index].value
    }
    pub fn latch(&mut self, x: f64, tick: usize) {
        if let Some(next) = self.transition(x, tick) {
            self.entered = tick;
            self.active = next
        }
        self.last = x
    }
}
