//! Scalar Lookup_n-D subset. Parse once per model, search each axis separately.
use super::{scalar, vector, Result, Value};

enum Method {
    PointSlope,
    Lagrange,
    Flat,
    Nearest,
}

pub(super) struct Lookup {
    rows: Vec<f64>,
    columns: Vec<f64>,
    table: Vec<f64>,
    clip: bool,
    method: Method,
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

fn axis(v: Vec<f64>) -> Result<Vec<f64>> {
    if !(2..=256).contains(&v.len())
        || v.windows(2)
            .any(|p| p[0] >= p[1] || !(p[1] - p[0]).is_finite())
    {
        return Err("Axe de table strictement croissant de 2 à 256 points attendu".into());
    }
    Ok(v)
}

// Exact knots select their own entry. In nearest mode ties go to the
// higher index, independently on each axis. No interpolation or division.
fn select(axis: &[f64], x: f64, nearest: bool) -> usize {
    let right = axis.partition_point(|&v| v <= x);
    if right == 0 || right == axis.len() {
        return right.saturating_sub(1);
    }
    let left = right - 1;
    if nearest && x - axis[left] >= axis[right] - x {
        right
    } else {
        left
    }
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
        let method = match prop("InterpMethod").unwrap_or("Linear point-slope") {
            "Linear point-slope" => Method::PointSlope,
            "Linear Lagrange" => Method::Lagrange,
            "Flat" => Method::Flat,
            "Nearest" => Method::Nearest,
            _ => return Err("Interpolation de table non prise en charge".into()),
        };
        let stepped = matches!(method, Method::Flat | Method::Nearest);
        let clip = match prop("ExtrapMethod") {
            None => stepped,
            Some("Clip") => true,
            Some("Linear") if stepped => return Err("Flat et Nearest exigent Clip".into()),
            Some("Linear") => false,
            _ => return Err("Extrapolation de table Clip ou Linear attendue".into()),
        };
        let raw = data("Table")?;
        let (table, width) = if dims == 1 {
            (series(raw)?, 1)
        } else {
            // Workspace matrix bindings are serialized as bare rows with ';'.
            let body = if raw.starts_with('[') || raw.ends_with(']') {
                raw.strip_prefix('[')
                    .and_then(|s| s.strip_suffix(']'))
                    .ok_or("Matrice de table incomplète")?
            } else {
                raw
            };
            let mut lines = body.split(';');
            let mut cells = vector(lines.next().unwrap_or_default())?;
            let width = cells.len();
            if !(2..=256).contains(&width) {
                return Err("Nombre de colonnes de table incorrect".into());
            }
            for line in lines {
                let values = vector(line)?;
                if values.len() != width {
                    return Err("Nombre de colonnes de table incorrect".into());
                }
                cells.extend(values);
            }
            (cells, width)
        };
        let make_axis = |name: &str, count: usize| {
            if !(2..=256).contains(&count) {
                return Err("Table limitée à 2 à 256 points par axe".to_string());
            }
            let values = match prop("BreakpointsSpecification").unwrap_or("Explicit values") {
                "Explicit values" => series(data(name)?)?,
                "Even spacing" => {
                    let start =
                        scalar(prop(&format!("{name}FirstPoint")).unwrap_or("1"), bindings)?;
                    let step = scalar(prop(&format!("{name}Spacing")).unwrap_or("1"), bindings)?;
                    (0..count).map(|i| start + i as f64 * step).collect()
                }
                _ => return Err("Définition des axes de table inconnue".into()),
            };
            if values.len() != count {
                return Err("Dimensions de table incompatibles avec les axes".into());
            }
            axis(values)
        };
        let rows = make_axis("BreakpointsForDimension1", table.len() / width)?;
        let columns = if dims == 1 {
            vec![]
        } else {
            make_axis("BreakpointsForDimension2", width)?
        };
        Ok((
            Self {
                rows,
                columns,
                table,
                clip,
                method,
            },
            dims,
        ))
    }

    pub fn evaluate(&self, x: f64, y: f64) -> f64 {
        if matches!(self.method, Method::Flat | Method::Nearest) {
            let nearest = matches!(self.method, Method::Nearest);
            let r = select(&self.rows, x, nearest);
            if self.columns.is_empty() {
                return self.table[r];
            }
            return self.table[r * self.columns.len() + select(&self.columns, y, nearest)];
        }
        let mix = |a: f64, b: f64, f: f64| {
            if f == 0. {
                a
            } else if f == 1. {
                b
            } else if matches!(self.method, Method::Lagrange) {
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
