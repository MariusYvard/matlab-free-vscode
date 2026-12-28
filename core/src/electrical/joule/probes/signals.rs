//! A directed, non-loading physical measurement chain. Compile the fan-out
//! once. Keep intermediate values in SI until the final PS-Simulink converter.
use super::{kind, pin, BTreeMap, Pins, Result, Value};
use crate::simulation::scalar;

#[derive(Clone, Copy)]
pub(super) enum Stage {
    Gain(f64),
    Abs,
    Bias(f64),
    Limit(f64, f64),
}

impl Stage {
    pub fn apply(&self, x: f64) -> Result<f64> {
        let y = match *self {
            Self::Gain(k) => k * x,
            Self::Abs => x.abs(),
            Self::Bias(b) => b + x,
            Self::Limit(lo, hi) => x.clamp(lo, hi),
        };
        if !y.is_finite() {
            return Err("Signal physique non fini".into());
        }
        Ok(y)
    }
    fn parse(block: &Value, unit: &str, bind: &Value) -> Result<Self> {
        let p = &block["params"];
        let read = |name: &str, base: &str| -> Result<f64> {
            let v = scalar(
                p[name]
                    .as_str()
                    .ok_or_else(|| format!("Paramètre physique absent · {name}"))?,
                bind,
            )?;
            let raw = p[format!("{name}_unit")].as_str().unwrap_or("1");
            let factor = if raw == base {
                1.
            } else if base != "1" && base != "K" {
                match raw.strip_suffix(base) {
                    Some("m") => 1e-3,
                    Some("u" | "µ") => 1e-6,
                    Some("k") => 1e3,
                    _ => return Err(format!("Unité incompatible · {raw} pour {name}")),
                }
            } else {
                return Err(format!("Unité incompatible · {raw} pour {name}"));
            };
            if !(factor * v).is_finite() {
                return Err("Paramètre hors plage".into());
            }
            Ok(v * factor)
        };
        Ok(match kind(block).as_str() {
            "PS Gain" => Self::Gain(read("gain", "1")?),
            "PS Abs" => Self::Abs,
            "PS Bias" => Self::Bias(read("bias", unit)?),
            "PS Saturation" => {
                let (lo, hi) = (read("lower_limit", unit)?, read("upper_limit", unit)?);
                if lo > hi {
                    return Err("Bornes de saturation physique inversées".into());
                }
                Self::Limit(lo, hi)
            }
            _ => return Err("Opérateur physique non pris en charge".into()),
        })
    }
}

type Path<'a> = (&'a str, &'a Value, Vec<Stage>);
type Receiver<'a> = (&'a str, &'a Value);
#[derive(Default)]
pub(super) struct Lines<'a>(BTreeMap<usize, Vec<Receiver<'a>>>);
impl<'a> Lines<'a> {
    pub fn add(&mut self, net: usize, id: &'a str, block: &'a Value) {
        self.0.entry(net).or_default().push((id, block));
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn take(
        &mut self,
        source: usize,
        unit: &str,
        pins: &Pins,
        bind: &Value,
    ) -> Result<Vec<Path<'a>>> {
        let mut paths = Vec::new();
        let mut pending = vec![(source, Vec::new())];
        while let Some((net, stages)) = pending.pop() {
            let receivers = self
                .0
                .remove(&net)
                .ok_or("Convertisseur de mesure absent")?;
            if pins.values().filter(|&&v| v == net).count() != receivers.len() + 1 {
                return Err("Connexion de mesure physique ambiguë".into());
            }
            for (id, b) in receivers {
                if kind(b) == "PS-Simulink Converter" {
                    paths.push((id, b, stages.clone()));
                } else {
                    if stages.len() >= 16 {
                        return Err("Seize opérations physiques en série au maximum".into());
                    }
                    let mut next = stages.clone();
                    next.push(Stage::parse(b, unit, bind)?);
                    pending.push((pin(pins, id, "rconn:1")?, next));
                }
            }
        }
        Ok(paths)
    }
}
