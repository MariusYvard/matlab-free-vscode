//! Energy accounting on accepted states of a translated rotational network.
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
        let (mut kinetic, mut elastic, mut loss, mut input) = (0., 0., 0., 0.);
        for (i, branch) in branches.iter().enumerate() {
            match branch.kind {
                Element::Capacitor { c, .. } => kinetic += 0.5 * c * branch.state * branch.state,
                Element::Inductor { l, .. } => elastic += 0.5 * l * branch.state * branch.state,
                Element::Resistor(r) => loss += branch.voltage(solution).powi(2) / r,
                Element::Controlled { current: true, .. } => {
                    // Power delivered to the rotor is the negative of power
                    // absorbed by the ideal torque source (C -> R).
                    input -= branch.voltage(solution) * solution[nodes + i];
                }
                Element::Current | Element::Probe => {}
                _ => return Err("Composant incompatible avec le bilan de rotation".into()),
            }
        }
        let initial = *self.initial.get_or_insert(kinetic + elastic);
        if let Some((prev, loss0, input0)) = self.previous.replace((time, loss, input)) {
            let half = 0.5 * (time - prev);
            self.dissipated += half * (loss0 + loss);
            self.work += half * (input0 + input);
        }
        let residual = (kinetic + elastic - initial) + self.dissipated - self.work;
        if !loss.is_finite() || !input.is_finite() || !residual.is_finite() {
            return Err("Bilan de rotation non fini".into());
        }
        if record {
            let sample = [kinetic, elastic, self.dissipated, self.work, residual];
            for (series, value) in self.values.iter_mut().zip(sample) {
                series.push(value);
            }
        }
        Ok(())
    }

    pub(super) fn append(self, traces: &mut Vec<Value>) {
        for (index, (source, values)) in LABELS.into_iter().zip(self.values).enumerate() {
            traces.push(json!({"scope":"Bilan de rotation", "port":index + 1, "source":source, "values":values}));
        }
    }
}
