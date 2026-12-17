//! The linearized network is solved once per Newton iteration by changing
//! only the radiation and tabulated conduction rows. Their columns of the inverse form an exact basis
//! for updates that leave every other nodal and branch equation unchanged.
use super::{thermal, Branch, DMatrix, DVector, Element, Pin, Result};

enum Exchange {
    Radiation(f64),
    Wall(thermal::Table),
}

struct Row {
    a: Pin,
    b: Pin,
    exchange: Exchange,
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
            let exchange = match &branch.kind {
                Element::Radiation(gain) => Exchange::Radiation(*gain),
                Element::Wall(table) => Exchange::Wall(table.clone()),
                _ => continue,
            };
            rows.push(Row {
                a: branch.p,
                b: branch.n,
                exchange,
                flow: nodes + i,
            });
        }
        if rows.is_empty() {
            return Ok(None);
        }
        if rows.len() > 8 {
            return Err("Huit échanges non linéaires au maximum par réseau thermique".into());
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
                let flux = match &r.exchange {
                    // Avoid subtracting nearly equal fourth powers at equilibrium.
                    Exchange::Radiation(gain) => gain * (a - b) * (a + b) * (a * a + b * b),
                    Exchange::Wall(table) => table.value_slope(table.mean(a, b)).0 * (a - b),
                };
                flux - x[r.flow]
            }),
        )
    }

    pub(super) fn solve(&self, mut x: DVector<f64>) -> Result<DVector<f64>> {
        let n = self.rows.len();
        let mut residual = self.residual(&x);
        for _ in 0..32 {
            if !x.iter().chain(residual.iter()).all(|v| v.is_finite()) {
                return Err("Échange thermique non fini".into());
            }
            if self
                .rows
                .iter()
                .zip(residual.iter())
                .all(|(r, e)| e.abs() <= 1e-10 + 1e-11 * x[r.flow].abs())
            {
                if x.rows(0, self.nodes).iter().any(|&v| v < -1e-10) {
                    return Err(
                        "Température sous le zéro absolu, vérifier le réseau et le pas".into(),
                    );
                }
                return Ok(x);
            }
            let jac = DMatrix::from_fn(n, n, |i, j| {
                let r = &self.rows[i];
                let state = |pin: Pin| pin.map_or((0., 0.), |k| (x[k], self.basis[(k, j)]));
                let ((a, da), (b, db)) = (state(r.a), state(r.b));
                let derivative = match &r.exchange {
                    Exchange::Radiation(gain) => 4. * gain * (a.powi(3) * da - b.powi(3) * db),
                    Exchange::Wall(table) => {
                        let (g, slope) = table.value_slope(table.mean(a, b));
                        g * (da - db) + slope * (a - b) * table.mean(da, db)
                    }
                };
                derivative - self.basis[(r.flow, j)]
            });
            let step = jac
                .lu()
                .solve(&residual)
                .ok_or("Matrice jacobienne du réseau thermique singulière")?;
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
        Err("Échange thermique non convergent, vérifier les paramètres et réduire le pas".into())
    }
}
