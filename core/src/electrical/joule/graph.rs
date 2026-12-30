//! One dynamic node per heat capacity. Each two-terminal path is kept
//! separate, including parallel paths, so that a probe sees only its branch.
use super::*;
mod junctions;

pub(super) const MAX_MASSES: usize = 8;
const MAX_PATHS: usize = 24;
const MAX_JUNCTIONS: usize = 16;
pub(super) fn path_kind(typ: &str) -> bool {
    matches!(
        typ,
        "Thermal Resistance"
            | "Conductive Heat Transfer"
            | "Convective Heat Transfer"
            | "Radiative Heat Transfer"
    )
}

struct Path<'a> {
    id: &'a str,
    a: usize,
    b: usize,
    cooling: Cooling,
}

pub(super) struct Graph<'a> {
    paths: Vec<Path<'a>>,
    n: usize,
    pub junctions: Vec<usize>,
    // Constant contacts: T_j = T_air + W (T_mass - T_air). When even
    // one contact is nonlinear, solve all coupled balances at each stage.
    weights: Option<nalgebra::DMatrix<f64>>,
}
pub(super) struct HeatRates {
    pub power: f64,
    pub external: [f64; 3],
    pub internal: f64,
    pub net: [f64; MAX_MASSES],
    pub flux: [f64; MAX_PATHS],
    pub junctions: [f64; MAX_JUNCTIONS],
}

impl<'a> Graph<'a> {
    pub fn compile(
        raw: Vec<(String, &'a str, &Value)>,
        pins: &BTreeMap<String, usize>,
        masses: &[usize],
        air: usize,
        occupied: &BTreeSet<usize>,
        bind: &Value,
    ) -> Result<Self> {
        if raw.is_empty() || raw.len() > MAX_PATHS {
            return Err(format!("Un à {MAX_PATHS} chemins thermiques attendus"));
        }
        let n = masses.len();
        let mut paths = Vec::new();
        let mut junctions = Vec::new();
        for (typ, id, params) in raw {
            let mut pin = |port| -> Result<usize> {
                let net = pins
                    .get(&endpoint(id, port))
                    .ok_or_else(|| format!("Chemin thermique incomplet · {id}"))?;
                if *net == air {
                    return Ok(n);
                }
                if let Some(i) = masses.iter().position(|m| m == net) {
                    return Ok(i);
                }
                // A reference, electrical terminal or command is not a floating thermal junction.
                if occupied.contains(net) {
                    return Err(format!(
                        "Relier {id} entre la masse et le milieu ou entre deux masses"
                    ));
                }
                if let Some(i) = junctions.iter().position(|m| m == net) {
                    return Ok(n + 1 + i);
                }
                if junctions.len() == MAX_JUNCTIONS {
                    return Err("Seize jonctions thermiques sans masse au maximum".into());
                }
                junctions.push(*net);
                Ok(n + junctions.len())
            };
            let a = pin("lconn:1")?;
            let b = pin("rconn:1")?;
            if a == b {
                return Err(format!("Chemin thermique court-circuité · {id}"));
            }
            let mut cooling = Cooling::default();
            match typ.as_str() {
                "Thermal Resistance" => {
                    cooling.conductance = thermal::resistance(params, bind)?.recip()
                }
                "Conductive Heat Transfer" if thermal::tabulated(params) => {
                    cooling.table = Some(thermal::Table::read(id, params, bind, pins)?)
                }
                "Conductive Heat Transfer" => {
                    cooling.conductance = thermal::conduction(id, params, bind, pins)?.recip()
                }
                "Convective Heat Transfer" => {
                    cooling.convection = thermal::convection(id, params, bind, pins)?.recip()
                }
                "Radiative Heat Transfer" => {
                    cooling.radiation = thermal::radiation(id, params, bind, pins)?
                }
                _ => unreachable!(),
            }
            paths.push(Path { id, a, b, cooling });
        }
        // A massless contact satisfies sum_i G_ji (T_j - T_i) = 0.
        // Retain every original edge so flux probes preserve orientation.
        let m = junctions.len();
        let mut lhs = nalgebra::DMatrix::<f64>::zeros(m, m);
        let mut rhs = nalgebra::DMatrix::<f64>::zeros(m, n);
        let mut degree = vec![0; m];
        let mut nonlinear = false;
        for e in &paths {
            for (i, j) in [(e.a, e.b), (e.b, e.a)] {
                if i <= n {
                    continue;
                }
                let row = i - n - 1;
                degree[row] += 1;
                if !e.cooling.linear() {
                    nonlinear = true;
                    continue;
                }
                let g = e.cooling.conductance + e.cooling.convection;
                if !g.is_finite() || g <= 0. {
                    return Err("Conductance de jonction positive et finie attendue".into());
                }
                lhs[(row, row)] += g;
                if j < n {
                    rhs[(row, j)] += g;
                }
                if j > n {
                    lhs[(row, j - n - 1)] -= g;
                }
            }
        }
        if degree.iter().any(|&count| count < 2) {
            return Err("Branche thermique sans terminaison".into());
        }
        // Ambient temperature is imposed, so an air-only connection cannot
        // transmit any perturbation from the heater into a separate island.
        let mut seen = vec![false; n + 1 + m];
        seen[0] = true;
        for _ in 1..n + m {
            for path in &paths {
                if path.a != n && path.b != n && (seen[path.a] || seen[path.b]) {
                    seen[path.a] = true;
                    seen[path.b] = true;
                }
            }
        }
        seen[n] = true;
        if seen.contains(&false) {
            return Err(if n == 2 {
                "Relier les deux masses par un chemin thermique"
            } else {
                "Relier chaque masse au chauffage par des chemins thermiques"
            }
            .into());
        }
        if !paths.iter().any(|e| e.a == n || e.b == n) {
            return Err("Relier au moins une masse au milieu ambiant".into());
        }
        let weights = if nonlinear {
            None
        } else if m == 0 {
            Some(rhs)
        } else {
            let w = lhs
                .clone()
                .cholesky()
                .ok_or("Jonction thermique singulière")?
                .solve(&rhs);
            let residual = &lhs * &w - &rhs;
            for r in 0..m {
                if !lhs[(r, r)].is_finite()
                    || w.row(r).iter().any(|v| !v.is_finite() || *v < -1e-10)
                    || w.row(r).sum() > 1. + 1e-10
                    || residual.row(r).amax() > 1e-10 * lhs[(r, r)]
                {
                    return Err("Mauvais conditionnement des jonctions thermiques".into());
                }
            }
            Some(w)
        };
        Ok(Self {
            paths,
            n,
            junctions,
            weights,
        })
    }
    pub fn branch(&self, id: &str) -> Result<usize> {
        self.paths
            .iter()
            .position(|path| path.id == id)
            .ok_or_else(|| format!("Branche thermique absente · {id}"))
    }
    pub fn rates(&self, y: &[f64], ambient: f64, power: [f64; MAX_MASSES]) -> Result<HeatRates> {
        let mut rates = HeatRates {
            power: power.iter().sum(),
            external: [0.; 3],
            internal: 0.,
            net: power,
            flux: [0.; MAX_PATHS],
            junctions: [0.; MAX_JUNCTIONS],
        };
        if let Some(weights) = &self.weights {
            for (i, row) in weights.row_iter().enumerate() {
                rates.junctions[i] = ambient
                    + row
                        .iter()
                        .zip(y)
                        .map(|(w, t)| w * (t - ambient))
                        .sum::<f64>();
            }
        } else {
            self.equilibrate(y, ambient, &mut rates.junctions)?;
        }
        let temp = |k: usize| {
            if k < self.n {
                y[k]
            } else if k == self.n {
                ambient
            } else {
                rates.junctions[k - self.n - 1]
            }
        };
        for (k, path) in self.paths.iter().enumerate() {
            let losses = path.cooling.losses(temp(path.a), temp(path.b));
            let flux = losses.iter().sum::<f64>();
            rates.flux[k] = flux;
            // Keep the original A -> B orientation for tabulated laws and
            // sensor signs. Subtract the same wattage that the other end gets.
            for (i, sign) in [(path.a, -1.), (path.b, 1.)] {
                if i == self.n {
                    for (dst, loss) in rates.external.iter_mut().zip(losses) {
                        *dst += sign * loss;
                    }
                } else if i < self.n {
                    rates.net[i] += sign * flux;
                    if i == 0 && path.a != self.n && path.b != self.n {
                        rates.internal -= sign * flux;
                    }
                }
            }
        }
        if !rates
            .net
            .iter()
            .chain(&rates.external)
            .all(|x| x.is_finite())
            || !rates.power.is_finite()
            || !rates.internal.is_finite()
        {
            return Err("Puissance électrothermique non finie".into());
        }
        Ok(rates)
    }
    pub fn linear(&self, masses: &[Mass]) -> Option<crate::stiff::Linear> {
        let weights = self.weights.as_ref()?;
        let mut matrix = nalgebra::DMatrix::<f64>::zeros(self.n, self.n);
        for path in &self.paths {
            if !path.cooling.linear() {
                return None;
            }
            let g = path.cooling.conductance + path.cooling.convection;
            for (i, j) in [(path.a, path.b), (path.b, path.a)] {
                if i >= self.n {
                    continue;
                }
                let rate = g / masses[i].capacity;
                matrix[(i, i)] -= rate;
                if j < self.n {
                    matrix[(i, j)] += rate;
                } else if j > self.n {
                    for k in 0..self.n {
                        matrix[(i, k)] += rate * weights[(j - self.n - 1, k)];
                    }
                }
            }
        }
        matrix
            .iter()
            .all(|v| v.is_finite())
            .then(|| crate::stiff::Linear::new(matrix, true))
    }
}
