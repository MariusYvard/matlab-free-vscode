//! Direct-form II coefficient ports and sampled external reset.
use super::*;
use std::ops::Range;

pub(super) fn is_filter(b: &Value) -> bool {
    b["type"] == "DiscreteFilter"
        || (b["type"] == "Reference"
            && b["params"]["SourceBlock"].as_str().is_some_and(|s| {
                s.split_whitespace().collect::<String>() == "simulink/Discrete/DiscreteFilter"
            }))
}

pub(super) fn coefficient_key(b: &Value, pin: usize) -> Option<&'static str> {
    if !is_filter(b) || pin == 0 {
        return None;
    }
    ["Numerator", "Denominator"]
        .into_iter()
        .filter(|key| b["params"][format!("{key}Source")] == "Input port")
        .nth(pin - 1)
}

#[derive(Clone, Copy, PartialEq)]
enum Reset {
    None,
    Rising,
    Falling,
    Either,
    Level,
    Hold,
}

pub(super) struct Ports {
    pub count: usize,
    live: [Option<Range<usize>>; 2],
    reset: Reset,
    constants: [Option<usize>; 2],
}

impl Ports {
    pub fn parse(b: &Value, sys: &Value, p: &mut Value) -> Result<Self> {
        let reset = match p["ExternalReset"]
            .as_str()
            .unwrap_or("None")
            .to_ascii_lowercase()
            .as_str()
        {
            "none" => Reset::None,
            "rising" => Reset::Rising,
            "falling" => Reset::Falling,
            "either" => Reset::Either,
            "level" => Reset::Level,
            "level hold" => Reset::Hold,
            _ => return Err("Mode de réinitialisation de filtre inconnu".into()),
        };
        let mut count = 1;
        let mut live = [None, None];
        let mut constants = [None, None];
        let id = b["id"].as_str().ok_or("Filtre sans identifiant")?;
        for (i, key) in ["Numerator", "Denominator"].into_iter().enumerate() {
            let source = format!("{key}Source");
            if p[&source] != "Input port" {
                continue;
            }
            if key == "Denominator" && p["a0EqualsOne"] != "on" {
                return Err("Le dénominateur sur port exige a0EqualsOne activé".into());
            }
            if let Some(width) = b["filterWidths"][key].as_u64() {
                if !(1..=17).contains(&width) {
                    return Err("Largeur de polynôme incorrecte".into());
                }
                // The identity polynomial fixes the order of the delay line.
                // Its coefficients are replaced by scalar inputs at each hit.
                let mut identity = vec![0.; width as usize];
                identity[0] = 1.;
                p[key] = json!(format!("{identity:?}"));
                p[source] = json!("Dialog");
                live[i] = Some(count..count + identity.len());
                count += identity.len();
                continue;
            }
            let target = format!("{id}#in:{}", count + 1);
            let input = sys["links"]
                .as_array()
                .and_then(|links| links.iter().find(|link| link["to"] == target))
                .ok_or_else(|| format!("Port de coefficients non connecté · {key}"))?;
            let (src, _) = endpoint(
                input["from"].as_str().ok_or("Source sans identifiant")?,
                "out:",
            )?;
            let driver = sys["blocks"]
                .as_array()
                .and_then(|raw| raw.iter().find(|x| x["id"] == src))
                .ok_or("Source de coefficients absente")?;
            // Constant vectors can be resolved once, before allocating the
            // delay line. A scalar numerator can instead be sampled live.
            if driver["type"] == "Constant" {
                constants[i] = Some(count);
                let raw = driver["params"]["Value"].as_str().unwrap_or("1");
                if key == "Denominator" {
                    let mut a = coefficients(raw, &sys["bindings"])?;
                    // This port discards a0, unlike a denominator from the dialog.
                    *a.first_mut().ok_or("Dénominateur vide")? = 1.;
                    p[key] = json!(format!("{a:?}"));
                } else {
                    p[key] = json!(raw);
                }
            } else {
                p[key] = json!("1");
                live[i] = Some(count..count + 1);
            }
            p[source] = json!("Dialog");
            count += 1;
        }
        Ok(Self {
            count: count + usize::from(reset != Reset::None),
            reset,
            live,
            constants,
        })
    }
}

pub(super) struct Filter {
    ports: Ports,
    pub stride: usize,
    start: usize,
    sys: State,
    initial: Vec<f64>,
    last: f64,
    held: f64,
}
impl Filter {
    pub fn new(ports: Ports, stride: usize, start: usize, sys: State, initial: &[f64]) -> Self {
        Self {
            ports,
            stride,
            start,
            sys,
            initial: initial.to_vec(),
            last: 0.,
            held: 0.,
        }
    }
    pub fn vector_port(&self, pin: usize) -> bool {
        self.ports.constants.contains(&Some(pin))
    }
    fn reset_value(&self, inputs: &[usize], v: &[f64]) -> f64 {
        if self.ports.reset == Reset::None {
            0.
        } else {
            v[inputs[self.ports.count - 1]]
        }
    }
    fn reset(&self, value: f64) -> bool {
        let rising = self.last <= 0. && value > 0.;
        let falling = self.last > 0. && value <= 0.;
        match self.ports.reset {
            Reset::None => false,
            Reset::Rising => rising,
            Reset::Falling => falling,
            Reset::Either => rising || falling,
            Reset::Level => value != 0. || self.last != 0.,
            Reset::Hold => value != 0.,
        }
    }
    fn delay_input(&self, inputs: &[usize], v: &[f64], state: &[f64]) -> f64 {
        let u = v[inputs[0]];
        if let Some(a) = &self.ports.live[1] {
            // The input port always assumes a0=1, including on reset.
            return inputs[a.clone()]
                .iter()
                .skip(1)
                .zip(state)
                .fold(u, |acc, (&j, &x)| acc - v[j] * x);
        }
        if self.sys.order() == 0 {
            // Only a live numerator with unity placeholder can reach this branch.
            return self.sys.direct * u;
        }
        (0..self.sys.order()).fold(self.sys.b[0] * u, |acc, i| {
            acc + self.sys.a[(0, i)] * state[i]
        })
    }
    pub fn output(&self, inputs: &[usize], v: &[f64], x: &[f64], tick: Option<usize>) -> f64 {
        if !tick.is_some_and(|k| k.is_multiple_of(self.stride)) {
            return self.held;
        }
        let state = if self.reset(self.reset_value(inputs, v)) {
            &self.initial[..]
        } else {
            &x[self.start..]
        };
        if let Some(b) = &self.ports.live[0] {
            let w = self.delay_input(inputs, v, state);
            inputs[b.clone()]
                .iter()
                .zip(std::iter::once(w).chain(state.iter().copied()))
                .map(|(&j, x)| v[j] * x)
                .sum()
        } else if self.ports.live[1].is_some() {
            // The placeholder denominator is unity, so c holds b1..bn.
            let w = self.delay_input(inputs, v, state);
            self.sys.output(state, w)
        } else {
            self.sys.output(state, v[inputs[0]])
        }
    }
    pub fn update(&mut self, inputs: &[usize], v: &[f64], x: &mut [f64], output: f64) {
        let command = self.reset_value(inputs, v);
        let state = &mut x[self.start..self.start + self.initial.len()];
        if self.reset(command) {
            state.copy_from_slice(&self.initial)
        }
        self.last = command;
        self.held = output;
        if self.ports.live[1].is_some() {
            if !state.is_empty() {
                let w = self.delay_input(inputs, v, state);
                state.rotate_right(1);
                state[0] = w;
            }
            return;
        }
        let mut next = [0.; 16];
        self.sys.derivative(state, v[inputs[0]], &mut next);
        state.copy_from_slice(&next[..self.sys.order()]);
    }
}
