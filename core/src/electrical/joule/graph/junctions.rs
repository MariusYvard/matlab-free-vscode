//! Algebraic elimination for massless thermal contacts with imposed flows.
//! Inputs are trial temperatures, including rejected TR-BDF2 stages.
//! No solution is cached across trials and no fictitious storage is added.
use super::{Cooling, Graph, Result, MAX_JUNCTIONS};

type Nodes = [f64; MAX_JUNCTIONS];
const TOLERANCE: f64 = 64. * f64::EPSILON;

impl Cooling {
    // q = g(a,b) (a-b), [q, g, dq/da, dq/db]. Preserve A/B order for
    // cylindrical wall tables, whose mean is not necessarily symmetric.
    fn differential(&self, a: f64, b: f64) -> [f64; 4] {
        let mut g = self.conductance + self.convection;
        if let Some(table) = &self.table {
            let (value, slope) = table.value_slope(table.mean(a, b));
            g += value;
            let variation = slope * (a - b);
            return [
                g * (a - b),
                g,
                g + variation * table.mean(1., 0.),
                -g + variation * table.mean(0., 1.),
            ];
        }
        if self.radiation != 0. {
            // A path is one block. The factored form also retains small
            // differences when the two absolute temperatures nearly agree.
            let r = self.radiation;
            return [
                r * (a - b) * (a + b) * (a * a + b * b),
                r * (a + b) * (a * a + b * b),
                4. * r * a * a * a,
                -4. * r * b * b * b,
            ];
        }
        [g * (a - b), g, g, -g]
    }
}

// Fixed storage for the active m-by-m submatrix. Scale each equation
// separately so a very conductive contact cannot mask a weak one.
struct Balance {
    jac: [Nodes; MAX_JUNCTIONS],
    rhs: Nodes,
    norm: f64,
}

impl Balance {
    fn correction(mut self, m: usize) -> Option<Nodes> {
        for (row, rhs) in self.jac[..m].iter_mut().zip(&mut self.rhs) {
            let scale = row[..m].iter().fold(0.0_f64, |s, x| s.max(x.abs()));
            if scale == 0. || !scale.is_finite() {
                return None;
            }
            for entry in &mut row[..m] {
                *entry /= scale;
            }
            *rhs /= scale;
        }
        // A tabulated law makes the Jacobian nonsymmetric. Use scaled
        // partial pivoting rather than assuming a positive definite matrix.
        for k in 0..m {
            let pivot =
                (k..m).max_by(|&i, &j| self.jac[i][k].abs().total_cmp(&self.jac[j][k].abs()))?;
            self.jac.swap(k, pivot);
            self.rhs.swap(k, pivot);
            let diagonal = self.jac[k][k];
            if !diagonal.is_finite() || diagonal.abs() <= TOLERANCE {
                return None;
            }
            for i in k + 1..m {
                let factor = self.jac[i][k] / diagonal;
                for j in k + 1..m {
                    self.jac[i][j] -= factor * self.jac[k][j];
                }
                self.rhs[i] -= factor * self.rhs[k];
            }
        }
        for i in (0..m).rev() {
            for j in i + 1..m {
                self.rhs[i] -= self.jac[i][j] * self.rhs[j];
            }
            self.rhs[i] /= self.jac[i][i];
            if !self.rhs[i].is_finite() {
                return None;
            }
        }
        Some(self.rhs)
    }
}

impl Graph<'_> {
    fn balance(
        &self,
        y: &[f64],
        air: f64,
        x: &Nodes,
        charges: &Nodes,
        frozen: bool,
    ) -> Result<Balance> {
        let mut system = Balance {
            jac: [[0.; MAX_JUNCTIONS]; MAX_JUNCTIONS],
            rhs: *charges,
            norm: 0.,
        };
        let mut scale = charges.map(f64::abs);
        let first = self.n + 1;
        let temperature = |i: usize| {
            if i < self.n {
                y[i]
            } else if i == self.n {
                air
            } else {
                x[i - first]
            }
        };
        for edge in &self.paths {
            if edge.a < first && edge.b < first {
                continue;
            }
            let (a, b) = (temperature(edge.a), temperature(edge.b));
            let [q, g, da, db] = edge.cooling.differential(a, b);
            if !q.is_finite() || !g.is_finite() || g < 0. {
                return Err(format!("Flux thermique de jonction non fini · {}", edge.id));
            }
            let (da, db) = if frozen { (g, -g) } else { (da, db) };
            for (node, sign) in [(edge.a, 1.), (edge.b, -1.)] {
                if node < first {
                    continue;
                }
                let r = node - first;
                system.rhs[r] -= sign * q;
                scale[r] += g * (a + b);
                if edge.a >= first {
                    system.jac[r][edge.a - first] += sign * da;
                }
                if edge.b >= first {
                    system.jac[r][edge.b - first] += sign * db;
                }
            }
        }
        for (r, s) in scale[..self.junctions.len()].iter().enumerate() {
            if !s.is_finite() || !system.rhs[r].is_finite() {
                return Err("Bilan thermique de jonction non fini".into());
            }
            if system.rhs[r] != 0. {
                system.norm = system.norm.max(system.rhs[r].abs() / s);
            }
        }
        Ok(system)
    }

    pub(super) fn equilibrate(
        &self,
        y: &[f64],
        air: f64,
        charges: &Nodes,
        x: &mut Nodes,
    ) -> Result<()> {
        let m = self.junctions.len();
        let (mut low, mut high) = (air, air);
        for &t in y {
            if !t.is_finite() || t < 0. {
                return Err("Température absolue invalide sur le réseau de jonctions".into());
            }
            low = low.min(t);
            high = high.max(t);
        }
        x[..m].fill(low + (high - low) * 0.5);
        // Imposed heating permits maxima above the hottest mass. Extraction
        // permits lower temperatures but never negative absolute values.
        if charges[..m].iter().any(|&q| q > 0.) {
            high = f64::MAX;
        }
        if charges[..m].iter().any(|&q| q < 0.) {
            low = 0.;
        }
        let mut system = self.balance(y, air, x, charges, false)?;
        for _ in 0..32 {
            if system.norm <= TOLERANCE {
                return Ok(());
            }
            let previous = system.norm;
            let mut accepted = None;
            // A table knot or a vanishing radiation derivative can defeat
            // Newton. A frozen-conductance correction is a second direction,
            // still evaluated against the exact nonlinear balance.
            for direction in [Some(system), None] {
                let step = match direction {
                    Some(newton) => newton,
                    None => self.balance(y, air, x, charges, true)?,
                };
                let Some(step) = step.correction(m) else {
                    continue;
                };
                let mut damping = 1.;
                for _ in 0..12 {
                    let mut trial = *x;
                    for i in 0..m {
                        trial[i] = (x[i] + damping * step[i]).clamp(low, high);
                    }
                    let next = self.balance(y, air, &trial, charges, false)?;
                    if next.norm < previous {
                        *x = trial;
                        accepted = Some(next);
                        break;
                    }
                    damping *= 0.5;
                }
                if accepted.is_some() {
                    break;
                }
            }
            system = accepted.ok_or("Jonctions thermiques singulières ou sans convergence")?;
        }
        Err("Équilibre thermique non atteint en 32 itérations".into())
    }
}
