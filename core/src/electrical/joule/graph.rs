//! One dynamic node per heat capacity. Each two-terminal path is kept
//! separate, including parallel paths, so that a probe sees only its branch.
use super::*;

pub(super) const MAX_MASSES: usize = 8;
const MAX_PATHS: usize = 24;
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
}
pub(super) struct HeatRates {
    pub power: f64,
    pub external: [f64; 3],
    pub internal: f64,
    pub net: [f64; MAX_MASSES],
    pub flux: [f64; MAX_PATHS],
}

impl<'a> Graph<'a> {
    pub fn compile(
        raw: Vec<(String, &'a str, &Value)>,
        pins: &BTreeMap<String, usize>,
        masses: &[usize],
        air: usize,
        bind: &Value,
    ) -> Result<Self> {
        if raw.is_empty() || raw.len() > MAX_PATHS {
            return Err(format!("Un à {MAX_PATHS} chemins thermiques attendus"));
        }
        let n = masses.len();
        let mut paths = Vec::new();
        for (typ, id, params) in raw {
            let pin = |port| {
                let net = pins
                    .get(&endpoint(id, port))
                    .ok_or_else(|| format!("Chemin thermique incomplet · {id}"))?;
                if *net == air {
                    return Ok(n);
                }
                masses.iter().position(|m| m == net).ok_or_else(|| {
                    format!("Relier {id} entre la masse et le milieu ou entre deux masses")
                })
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
        // Ambient temperature is imposed, so an air-only connection cannot
        // transmit any perturbation from the heater into a separate island.
        let mut seen = [false; MAX_MASSES];
        seen[0] = true;
        for _ in 1..n {
            for path in &paths {
                if path.a < n && path.b < n && (seen[path.a] || seen[path.b]) {
                    seen[path.a] = true;
                    seen[path.b] = true;
                }
            }
        }
        if seen[..n].contains(&false) {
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
        Ok(Self { paths, n })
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
        };
        let temp = |k| y.get(k).copied().unwrap_or(ambient);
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
                } else {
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
        let mut matrix = nalgebra::DMatrix::<f64>::zeros(self.n, self.n);
        for path in &self.paths {
            if !path.cooling.linear() {
                return None;
            }
            let g = path.cooling.conductance + path.cooling.convection;
            for (i, j) in [(path.a, path.b), (path.b, path.a)] {
                if i == self.n {
                    continue;
                }
                let rate = g / masses[i].capacity;
                matrix[(i, i)] -= rate;
                if j != self.n {
                    matrix[(i, j)] += rate;
                }
            }
        }
        matrix
            .iter()
            .all(|v| v.is_finite())
            .then(|| crate::stiff::Linear::new(matrix, true))
    }
}
