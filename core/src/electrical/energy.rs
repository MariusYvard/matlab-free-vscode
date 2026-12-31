//! Energy accounting on linear RLC networks and translated mechanical networks.
//! Samples at the same time replace the power after a discontinuity. They
//! never add work, and adaptive trial steps never reach this observer.
use super::{json, Branch, DVector, Element, Result, Value};

const LABELS: [&str; 5] = [
    "Énergie cinétique (J)",
    "Énergie élastique (J)",
    "Dissipation cumulée (J)",
    "Travail reçu (J)",
    "Résidu énergétique (J)",
];
const ELECTRICAL: [&str; 5] = [
    "Énergie électrique (J)",
    "Énergie magnétique (J)",
    "Dissipation cumulée (J)",
    "Travail reçu (J)",
    "Résidu énergétique (J)",
];

#[derive(Default)]
pub(super) struct Balance {
    initial: Option<f64>,
    previous: Option<(f64, f64, f64)>,
    dissipated: f64,
    work: f64,
    values: [Vec<f64>; LABELS.len()],
}

impl Balance {
    pub(super) const COUNT: usize = LABELS.len();

    pub(super) fn observe(
        &mut self,
        time: f64,
        branches: &[Branch],
        solution: &DVector<f64>,
        record: bool,
    ) -> Result<()> {
        let nodes = solution.len() - branches.len();
        let (mut capacitive, mut inductive, mut loss, mut input) = (0., 0., 0., 0.);
        for (i, branch) in branches.iter().enumerate() {
            let current = solution[nodes + i];
            match branch.kind {
                Element::Capacitor { c, r, g } => {
                    // Leakage sees the internal capacitor voltage, not the
                    // branch voltage including the drop across its ESR.
                    capacitive += 0.5 * c * branch.state * branch.state;
                    loss += r * current * current + g * branch.state * branch.state;
                }
                Element::Inductor { l, r } => {
                    inductive += 0.5 * l * branch.state * branch.state;
                    loss += r * current * current;
                }
                Element::Damper { .. } => loss += branch.voltage(solution) * current,
                Element::Resistor(r) => loss += branch.voltage(solution).powi(2) / r,
                Element::Controlled { .. }
                | Element::FixedVoltage(_)
                | Element::FixedCurrent(_)
                | Element::Ac { .. } => {
                    // A source receiving power contributes negative work.
                    input -= branch.voltage(solution) * current;
                }
                Element::Current | Element::Probe => {}
                _ => return Err("Composant incompatible avec le bilan énergétique".into()),
            }
        }
        let initial = *self.initial.get_or_insert(capacitive + inductive);
        if let Some((prev, loss0, input0)) = self.previous.replace((time, loss, input)) {
            let half = 0.5 * (time - prev);
            self.dissipated += half * (loss0 + loss);
            self.work += half * (input0 + input);
        }
        let residual = (capacitive + inductive - initial) + self.dissipated - self.work;
        if !loss.is_finite() || !input.is_finite() || !residual.is_finite() {
            return Err("Bilan énergétique non fini".into());
        }
        if record {
            let sample = [capacitive, inductive, self.dissipated, self.work, residual];
            for (series, value) in self.values.iter_mut().zip(sample) {
                series.push(value);
            }
        }
        Ok(())
    }

    pub(super) fn append(self, traces: &mut Vec<Value>, electrical: bool) {
        let (scope, labels) = if electrical {
            ("Bilan électrique", ELECTRICAL)
        } else {
            ("Bilan de rotation", LABELS)
        };
        for (index, (source, values)) in labels.into_iter().zip(self.values).enumerate() {
            traces.push(json!({"scope":scope, "port":index + 1, "source":source, "values":values}));
        }
    }
}
