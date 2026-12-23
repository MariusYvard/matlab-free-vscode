//! Direct-form II coefficient ports and sampled external reset.
use super::*;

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
    gain: Option<usize>,
    reset: Reset,
    coefficients: usize,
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
        let mut gain = None;
        let id = b["id"].as_str().ok_or("Filtre sans identifiant")?;
        for key in ["Numerator", "Denominator"] {
            let source = format!("{key}Source");
            if p[&source] != "Input port" {
                continue;
            }
            if key == "Denominator" && p["a0EqualsOne"] != "on" {
                return Err("Le dénominateur sur port exige a0EqualsOne activé".into());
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
                let raw = driver["params"]["Value"].as_str().unwrap_or("1");
                if key == "Denominator" {
                    let mut a = coefficients(raw, &sys["bindings"])?;
                    // This port discards a0, unlike a denominator from the dialog.
                    *a.first_mut().ok_or("Dénominateur vide")? = 1.;
                    p[key] = json!(format!("{a:?}"));
                } else {
                    p[key] = json!(raw);
                }
            } else if key == "Numerator" {
                p[key] = json!("1");
                gain = Some(count);
            } else {
                return Err("Vecteur Constant attendu sur le port de dénominateur".into());
            }
            p[source] = json!("Dialog");
            count += 1;
        }
        Ok(Self {
            count: count + usize::from(reset != Reset::None),
            reset,
            gain,
            coefficients: count - 1,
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
        (1..=self.ports.coefficients).contains(&pin) && self.ports.gain != Some(pin)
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
    pub fn output(&self, inputs: &[usize], v: &[f64], x: &[f64], tick: Option<usize>) -> f64 {
        if !tick.is_some_and(|k| k.is_multiple_of(self.stride)) {
            return self.held;
        }
        let state = if self.reset(self.reset_value(inputs, v)) {
            &self.initial[..]
        } else {
            &x[self.start..]
        };
        let gain = self.ports.gain.map_or(1., |i| v[inputs[i]]);
        gain * self.sys.output(state, v[inputs[0]])
    }
    pub fn update(&mut self, inputs: &[usize], v: &[f64], x: &mut [f64], output: f64) {
        let command = self.reset_value(inputs, v);
        let state = &mut x[self.start..self.start + self.initial.len()];
        if self.reset(command) {
            state.copy_from_slice(&self.initial)
        }
        self.last = command;
        self.held = output;
        let mut next = [0.; 16];
        self.sys.derivative(state, v[inputs[0]], &mut next);
        state.copy_from_slice(&next[..self.sys.order()]);
    }
}
