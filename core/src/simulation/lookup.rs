//! Scalar Lookup_n-D subset. Parse once per model, search each axis separately.
use super::{vector, Result, Value};

pub(super) struct Lookup {
    rows: Vec<f64>,
    columns: Vec<f64>,
    table: Vec<f64>,
    clip: bool,
    lagrange: bool,
}

fn series(text: &str) -> Result<Vec<f64>> {
    let text = text.trim();
    let body = text
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(text);
    if body.contains(':') {
        let parts = body
            .split(':')
            .map(|s| s.trim().parse::<i32>())
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|_| "Plage de table entière attendue")?;
        let (start, step, end) = match *parts.as_slice() {
            [a, b] => (a, 1, b),
            [a, s, b] if s != 0 => (a, s, b),
            _ => return Err("Plage de table invalide".into()),
        };
        let count = (f64::from(end) - f64::from(start)) / f64::from(step);
        if !(0.0..256.0).contains(&count) {
            return Err("Plage de table limitée à 256 points".into());
        }
        return Ok((0..=count as usize)
            .map(|i| f64::from(start) + i as f64 * f64::from(step))
            .collect());
    }
    if body.contains(';') {
        return body.split(';').map(super::number).collect();
    }
    vector(text)
}

fn axis(text: &str) -> Result<Vec<f64>> {
    let v = series(text)?;
    if !(2..=256).contains(&v.len())
        || v.windows(2)
            .any(|p| p[0] >= p[1] || !(p[1] - p[0]).is_finite())
    {
        return Err("Axe de table strictement croissant de 2 à 256 points attendu".into());
    }
    Ok(v)
}

fn bracket(axis: &[f64], x: f64, clip: bool) -> (usize, f64) {
    let i = axis.partition_point(|&v| v <= x).clamp(1, axis.len() - 1) - 1;
    let f = (x - axis[i]) / (axis[i + 1] - axis[i]);
    (i, if clip { f.clamp(0., 1.) } else { f })
}

impl Lookup {
    pub fn parse(p: &Value, bindings: &Value) -> Result<(Self, usize)> {
        let prop = |k: &str| p[k].as_str();
        let data = |k: &str| {
            let raw = prop(k)
                .ok_or_else(|| format!("Table incomplète · {k}"))?
                .trim();
            let value = if crate::script::valid_name(raw) {
                bindings[format!("Matrix:{raw}")]
                    .as_str()
                    .ok_or_else(|| format!("Renseignez Matrix:{raw}"))?
            } else {
                raw
            };
            if value.len() > 8192 {
                return Err("Table trop volumineuse".to_owned());
            }
            Ok(value.trim())
        };
        for (k, expected) in [
            ("DataSpecification", "Table and breakpoints"),
            ("BreakpointsSpecification", "Explicit values"),
            ("TableSource", "Dialog"),
            ("BreakpointsForDimension1Source", "Dialog"),
            ("BreakpointsForDimension2Source", "Dialog"),
            ("UseOneInputPortForAllInputData", "off"),
            ("DiagnosticForOutOfRangeInput", "None"),
            ("SupportTunableSize", "off"),
        ] {
            if prop(k).is_some_and(|s| s != expected) {
                return Err(format!("Option de table non prise en charge · {k}"));
            }
        }
        let dims = match prop("NumberOfTableDimensions") {
            Some("1") => 1,
            Some("2") => 2,
            _ => return Err("Nombre de dimensions de table explicite requis · 1 ou 2".into()),
        };
        let lagrange = match prop("InterpMethod").unwrap_or("Linear point-slope") {
            "Linear point-slope" => false,
            "Linear Lagrange" => true,
            _ => return Err("Interpolation linéaire de table attendue".into()),
        };
        let clip = match prop("ExtrapMethod").unwrap_or("Linear") {
            "Clip" => true,
            "Linear" => false,
            _ => return Err("Extrapolation de table Clip ou Linear attendue".into()),
        };
        let rows = axis(data("BreakpointsForDimension1")?)?;
        let raw = data("Table")?;
        let mut columns = vec![];
        let table = if dims == 1 {
            series(raw)?
        } else {
            columns = axis(data("BreakpointsForDimension2")?)?;
            // Workspace matrix bindings are serialized as bare rows with ';'.
            let body = if raw.starts_with('[') || raw.ends_with(']') {
                raw.strip_prefix('[')
                    .and_then(|s| s.strip_suffix(']'))
                    .ok_or("Matrice de table incomplète")?
            } else {
                raw
            };
            let mut cells = Vec::new();
            for line in body.split(';') {
                let values = vector(line)?;
                if values.len() != columns.len() {
                    return Err("Nombre de colonnes de table incorrect".into());
                }
                cells.extend(values);
            }
            cells
        };
        if table.len() != rows.len() * columns.len().max(1) {
            return Err("Dimensions de table incompatibles avec les axes".into());
        }
        Ok((
            Self {
                rows,
                columns,
                table,
                clip,
                lagrange,
            },
            dims,
        ))
    }

    pub fn evaluate(&self, x: f64, y: f64) -> f64 {
        let mix = |a: f64, b: f64, f: f64| {
            if f == 0. {
                a
            } else if f == 1. {
                b
            } else if self.lagrange {
                a * (1. - f) + b * f
            } else {
                a + (b - a) * f
            }
        };
        let (r, u) = bracket(&self.rows, x, self.clip);
        let n = self.columns.len();
        if n == 0 {
            return mix(self.table[r], self.table[r + 1], u);
        }
        let (c, v) = bracket(&self.columns, y, self.clip);
        let column = |j| mix(self.table[r * n + j], self.table[(r + 1) * n + j], u);
        mix(column(c), column(c + 1), v)
    }
}
