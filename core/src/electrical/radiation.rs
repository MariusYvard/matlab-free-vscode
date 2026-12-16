//! The linearized network is solved once per Newton iteration by changing
//! only the radiation rows. Their columns of the inverse form an exact basis
//! for updates that leave every other nodal and branch equation unchanged.
use super::{Branch, DMatrix, DVector, Element, Pin, Result};

struct Row {
    a: Pin,
    b: Pin,
    gain: f64,
    flow: usize,
}

pub(super) struct Radiation {
    rows: Vec<Row>,
    basis: DMatrix<f64>,
    nodes: usize,
}

impl Radiation {
    pub(super) fn build(
        branches: &[Branch],
        nodes: usize,
        inv: &DMatrix<f64>,
    ) -> Result<Option<Self>> {
        let mut rows = Vec::new();
        for (i, branch) in branches.iter().enumerate() {
            if let Element::Radiation(gain) = branch.kind {
                rows.push(Row {
                    a: branch.p,
                    b: branch.n,
                    gain,
                    flow: nodes + i,
                });
            }
        }
        if rows.is_empty() {
            return Ok(None);
        }
        if rows.len() > 8 {
            return Err("Huit échanges radiatifs au maximum par réseau".into());
        }
        let basis = DMatrix::from_fn(inv.nrows(), rows.len(), |i, j| inv[(i, rows[j].flow)]);
        Ok(Some(Self { rows, basis, nodes }))
    }

    fn residual(&self, x: &DVector<f64>) -> DVector<f64> {
        DVector::from_iterator(
            self.rows.len(),
            self.rows.iter().map(|r| {
                let a = r.a.map_or(0., |i| x[i]);
                let b = r.b.map_or(0., |i| x[i]);
                // Avoid subtracting nearly equal fourth powers at equilibrium.
                r.gain * (a - b) * (a + b) * (a * a + b * b) - x[r.flow]
            }),
        )
    }

    pub(super) fn solve(&self, mut x: DVector<f64>) -> Result<DVector<f64>> {
        let n = self.rows.len();
        let mut residual = self.residual(&x);
        for _ in 0..32 {
            if !x.iter().chain(residual.iter()).all(|v| v.is_finite()) {
                return Err("Échange radiatif non fini".into());
            }
            if self
                .rows
                .iter()
                .zip(residual.iter())
                .all(|(r, e)| e.abs() <= 1e-10 + 1e-11 * x[r.flow].abs())
            {
                if x.rows(0, self.nodes).iter().any(|&v| v < -1e-10) {
                    return Err(
                        "Rayonnement sous le zéro absolu, vérifier le réseau et le pas".into(),
                    );
                }
                return Ok(x);
            }
            let jac = DMatrix::from_fn(n, n, |i, j| {
                let r = &self.rows[i];
                let derivative = |pin: Pin| pin.map_or(0., |k| x[k].powi(3) * self.basis[(k, j)]);
                4. * r.gain * (derivative(r.a) - derivative(r.b)) - self.basis[(r.flow, j)]
            });
            let step = jac
                .lu()
                .solve(&residual)
                .ok_or("Matrice jacobienne du réseau radiatif singulière")?;
            let correction = &self.basis * step;
            let mut damping = 1.;
            let norm = residual.amax();
            let mut accepted = false;
            for _ in 0..16 {
                let mut next = x.clone();
                next.axpy(-damping, &correction, 1.);
                let trial = self.residual(&next);
                if trial.iter().all(|v| v.is_finite()) && trial.amax() < norm {
                    x = next;
                    residual = trial;
                    accepted = true;
                    break;
                }
                damping *= 0.5;
            }
            if !accepted {
                break;
            }
        }
        Err("Échange radiatif non convergent, vérifier les paramètres et réduire le pas".into())
    }
}
