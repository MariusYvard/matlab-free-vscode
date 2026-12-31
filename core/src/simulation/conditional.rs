//! Grid-sampled control. Trial evaluations never consume an edge.
use super::{scalar, BTreeMap, Block, Op, Result, Value};

enum Mode {
    Enable,
    Rising,
    Falling,
    Either,
}
pub(super) struct Gate {
    mode: Mode,
    previous: f64,
    zero_edge: i8,
    reset: bool,
    pub active: bool,
    pub frozen: bool,
    pub restarting: bool,
}
impl Gate {
    pub fn prepare(&mut self, frozen: bool, restart: bool) {
        self.frozen = frozen;
        self.restarting = restart;
        self.active = false;
        if restart {
            self.previous = 0.;
            self.zero_edge = 0;
        }
    }
    pub fn sample(&mut self, v: f64) {
        let p = self.previous;
        let up = (p < 0. && v >= 0.) || (p == 0. && v > 0. && self.zero_edge != 1);
        let down = (p > 0. && v <= 0.) || (p == 0. && v < 0. && self.zero_edge != -1);
        self.active = match self.mode {
            Mode::Enable => v > 0.,
            Mode::Rising => up,
            Mode::Falling => down,
            Mode::Either => up || down,
        };
        self.restarting |=
            self.reset && matches!(self.mode, Mode::Enable) && self.active && p <= 0.;
    }
    pub fn commit(&mut self, v: f64) {
        if self.frozen {
            return;
        }
        if v != 0. {
            self.zero_edge = 0;
        } else if self.previous != 0. {
            self.zero_edge = if self.previous < 0. { 1 } else { -1 };
        }
        self.previous = v;
    }
}
pub(super) struct Controls {
    pub gates: Vec<Option<Gate>>,
    pub owner: Vec<Option<usize>>,
    pub held: Vec<f64>,
    pub initial_output: Vec<f64>,
    pub reset_output: Vec<bool>,
    pub initial_state: Vec<f64>,
}
impl Controls {
    pub fn compile(
        raw: &[Value],
        ids: &BTreeMap<&str, usize>,
        blocks: &[Block],
        state: &[f64],
        bindings: &Value,
        successors: &mut [Vec<usize>],
        degree: &mut [usize],
    ) -> Result<Option<Self>> {
        if !raw
            .iter()
            .any(|b| b["condition"].is_object() || b["conditionId"].is_string())
        {
            return Ok(None);
        }
        let n = raw.len();
        let mut c = Self {
            gates: (0..n).map(|_| None).collect(),
            owner: vec![None; n],
            held: vec![0.; n],
            initial_output: vec![0.; n],
            reset_output: vec![false; n],
            initial_state: state.to_vec(),
        };
        for (i, b) in raw.iter().enumerate() {
            let spec = &b["condition"];
            if spec.is_object() {
                let mode = match spec["mode"].as_str() {
                    Some("enable") => Mode::Enable,
                    Some("rising") => Mode::Rising,
                    Some("falling") => Mode::Falling,
                    Some("either") => Mode::Either,
                    _ => return Err("Mode de déclenchement non pris en charge".into()),
                };
                c.gates[i] = Some(Gate {
                    mode,
                    previous: 0.,
                    zero_edge: 0,
                    reset: spec["reset"] == true,
                    active: false,
                    frozen: false,
                    restarting: false,
                });
            }
        }
        for (i, b) in raw.iter().enumerate() {
            let Some(id) = b["conditionId"].as_str() else {
                continue;
            };
            let k = *ids.get(id).ok_or("Commande absente")?;
            if c.gates[k].is_none()
                || k == i
                || (c.gates[i].is_some() && !matches!(blocks[i].op, Op::Gain(_)))
            {
                return Err("Commande invalide".into());
            }
            // The global sample clock runs even while an enable is low.
            // Filter / Dynamic / Detector already test their own hits both
            // before evaluating and before committing. A triggered owner has
            // no periodic clock and cannot inherit this schedule.
            let gate = c.gates[k].as_ref().unwrap();
            let held_enable =
                matches!(gate.mode, Mode::Enable) && !gate.reset && raw[k]["conditionId"].is_null();
            match blocks[i].op {
                Op::Filter(ref f) if f.stride == 1 || held_enable => {}
                Op::Detector(ref d) if d.stride <= 1 || held_enable => {}
                Op::Dynamic { stride, .. } if stride == 1 || (stride > 0 && held_enable) => {}
                Op::DigitalClock(..) | Op::SampledSource(..) if held_enable => {}
                Op::Gain(_)
                | Op::Vector(_)
                | Op::Constant(_)
                | Op::Sum(_)
                | Op::Saturate(..)
                | Op::DeadZone(..)
                | Op::Formula(_)
                | Op::Sink => {}
                _ => {
                    return Err(format!(
                        "{} · bloc non pris en charge dans un sous-système conditionnel",
                        blocks[i].name
                    ))
                }
            }
            if let Some(s) = b["disabledValue"]
                .as_str()
                .filter(|s| !matches!(s.trim(), "" | "[]"))
            {
                c.initial_output[i] = scalar(s, bindings)?;
                c.held[i] = c.initial_output[i];
            }
            c.reset_output[i] = match b["disableMode"].as_str().unwrap_or("held") {
                "held" => false,
                "reset" => true,
                _ => return Err("Sortie désactivée inconnue".into()),
            };
            c.owner[i] = Some(k);
            successors[k].push(i);
            degree[i] += 1;
        }
        Ok(Some(c))
    }
}
