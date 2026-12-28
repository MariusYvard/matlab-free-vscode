//! Scalar sampled comparisons. The previous observation changes only on a
//! committed sample hit, never at an intermediate solver evaluation.
use super::{scalar, Result, Value};

#[derive(Clone, Copy)]
enum Kind {
    Changed,
    Increased,
    Decreased,
    Enter(fn(f64) -> bool),
}

pub(super) struct Detector {
    kind: Kind,
    initial: f64,
    previous: f64,
    held: f64,
    pub stride: usize,
}

impl Detector {
    pub fn parse(name: &str, p: &Value, bindings: &Value, stride: usize) -> Result<Self> {
        if p["InputProcessing"]
            .as_str()
            .is_some_and(|s| s != "Elements as channels (sample based)")
        {
            return Err("Détection sur échantillons scalaires attendue".into());
        }
        let kind = match name {
            "DetectChange" => Kind::Changed,
            "DetectIncrease" => Kind::Increased,
            "DetectDecrease" => Kind::Decreased,
            "DetectRisePositive" => Kind::Enter(|x| x > 0.),
            "DetectRiseNonnegative" => Kind::Enter(|x| x >= 0.),
            "DetectFallNegative" => Kind::Enter(|x| x < 0.),
            "DetectFallNonpositive" => Kind::Enter(|x| x <= 0.),
            _ => return Err(format!("Détecteur inconnu · {name}")),
        };
        let initial = scalar(p["vinit"].as_str().unwrap_or("0"), bindings)?;
        if matches!(kind, Kind::Enter(_)) && !matches!(initial, 0. | 1.) {
            return Err("État logique initial du détecteur attendu".into());
        }
        Ok(Self {
            kind,
            initial,
            previous: initial,
            held: 0.,
            stride,
        })
    }
    pub fn output(&self, u: f64, tick: Option<usize>, restart: bool) -> f64 {
        if !tick.is_some_and(|k| k.is_multiple_of(self.stride)) {
            return self.held;
        }
        let prev = if restart { self.initial } else { self.previous };
        let detected = match self.kind {
            Kind::Changed => u != prev,
            Kind::Increased => u > prev,
            Kind::Decreased => u < prev,
            Kind::Enter(test) => test(u) && prev == 0.,
        };
        u8::from(detected) as f64
    }
    pub fn commit(&mut self, u: f64, y: f64, tick: usize) {
        if tick.is_multiple_of(self.stride) {
            self.held = y;
            self.previous = match self.kind {
                Kind::Enter(test) => u8::from(test(u)) as f64,
                _ => u,
            };
        }
    }
}
