//! Read numeric graphics data from the saved HG tree. No callbacks are evaluated.
use crate::{mat, matrix::Matrix, value::Data as V, Result, Workspace};
use serde_json::{json, Value};

fn numeric<'a>(p: &'a Workspace, key: &str) -> Option<&'a Matrix> {
    match p.get(key) {
        Some(V::Num(m))
            if m.data.len() <= 20000 && !m.complex() && m.data.iter().all(|z| z.is_finite()) =>
        {
            Some(m)
        }
        _ => None,
    }
}

fn text<'a>(p: &'a Workspace, key: &str) -> Option<&'a str> {
    match p.get(key) {
        Some(V::Text(s)) if !s.trim().is_empty() => Some(s),
        Some(V::Record(r)) => text(r, "String").or_else(|| text(r, "properties")),
        _ => None,
    }
}
fn decorate(plot: &mut Value, p: &Workspace) {
    if let Some(name) = text(p, "DisplayName").or_else(|| text(p, "Title")) {
        plot["title"] = json!(name.chars().take(256).collect::<String>());
    }
    if let Some(style) = text(p, "LineStyle").filter(|s| matches!(*s, "-" | "--" | ":" | "-.")) {
        plot["style"] = json!(style);
    }
    if let Some(w) = numeric(p, "LineWidth").filter(|v| v.data.len() == 1) {
        plot["width"] = json!((w.data[0].re * 4. / 3.).clamp(0.5, 10.));
    }
    if let Some(marker) =
        text(p, "Marker").filter(|s| matches!(*s, "o" | "." | "+" | "x" | "square" | "s"))
    {
        plot["marker"] = json!(marker);
        if let Some(m) = numeric(p, "MarkerSize").filter(|v| v.data.len() == 1) {
            plot["markerSize"] = json!((m.data[0].re * 2. / 3.).clamp(1., 12.));
        }
        if text(p, "LineStyle") == Some("none") && plot["kind"] == "plot" {
            plot["kind"] = json!("scatter")
        }
    }
    if let Some(rgb) = numeric(p, "Color").or_else(|| numeric(p, "FaceColor")) {
        if rgb.data.len() == 3 && rgb.data.iter().all(|v| (0.0..=1.0).contains(&v.re)) {
            let bytes = rgb
                .data
                .iter()
                .map(|v| format!("{:02x}", (v.re * 255.).round() as u8))
                .collect::<String>();
            plot["color"] = json!(format!("#{bytes}"));
        }
    }
}
pub(crate) fn intervals(y: &[f64], negative: &[f64], positive: &[f64]) -> Result<Value> {
    let edge = |delta: &[f64], sign: f64| -> Result<Vec<f64>> {
        if (delta.len() != 1 && delta.len() != y.len())
            || delta.iter().any(|e| !e.is_finite() || *e < 0.)
        {
            return Err(
                "Écarts positifs ou nuls de même longueur que Y ou scalaires attendus".into(),
            );
        }
        let v: Vec<_> = y
            .iter()
            .enumerate()
            .map(|(i, value)| value + sign * delta[i % delta.len()])
            .collect();
        if v.iter().any(|v| !v.is_finite()) {
            return Err("Borne non finie".into());
        }
        Ok(v)
    };
    Ok(json!({"lower":edge(negative,-1.)?,"upper":edge(positive,1.)?}))
}

pub(crate) fn quiver(
    x: Option<&Matrix>,
    y: Option<&Matrix>,
    u: &Matrix,
    v: &Matrix,
) -> Option<Value> {
    let n = u.data.len();
    let shape = |m: &Matrix| m.rows == u.rows && m.cols == u.cols;
    if n == 0 || n > 4096 || !shape(v) {
        return None;
    }
    let mut xs = Vec::with_capacity(n);
    let mut ys = Vec::with_capacity(n);
    let (a, b) = (u.real_data().ok()?, v.real_data().ok()?);
    for i in 0..n {
        let (col, row) = (i / u.rows, i % u.rows);
        let (px, py) = match (x, y) {
            (None, None) => ((col + 1) as f64, (row + 1) as f64),
            (Some(x), Some(y)) if !x.complex() && !y.complex() && shape(x) && shape(y) => {
                (x.data[i].re, y.data[i].re)
            }
            (Some(x), Some(y))
                if !x.complex()
                    && !y.complex()
                    && x.rows.min(x.cols) == 1
                    && y.rows.min(y.cols) == 1
                    && x.data.len() == u.cols
                    && y.data.len() == u.rows =>
            {
                (x.data[col].re, y.data[row].re)
            }
            _ => return None,
        };
        if !(px + a[i]).is_finite() || !(py + b[i]).is_finite() {
            return None;
        }
        xs.push(px);
        ys.push(py);
    }
    Some(json!({"kind":"quiver","x":xs,"y":ys,"u":a,"v":b}))
}

fn extract(kind: &str, p: &Workspace) -> Option<Value> {
    if kind.contains("quiver") {
        if numeric(p, "WData").is_some() {
            return None;
        }
        return quiver(
            numeric(p, "XData"),
            numeric(p, "YData"),
            numeric(p, "UData")?,
            numeric(p, "VData")?,
        );
    }
    if kind.contains("histogram") {
        let edges = numeric(p, "BinEdges")?.real_data().ok()?;
        let values = numeric(p, "BinCounts")
            .or_else(|| numeric(p, "Values"))?
            .real_data()
            .ok()?;
        if edges.len() != values.len() + 1 || edges.windows(2).any(|w| w[1] <= w[0]) {
            return None;
        }
        let centers: Vec<_> = edges.windows(2).map(|w| 0.5 * w[0] + 0.5 * w[1]).collect();
        return Some(json!({"kind":"histogram","x":centers,"y":values,"edges":edges}));
    }
    if let (Some(t), Some(r)) = (numeric(p, "ThetaData"), numeric(p, "RData")) {
        if t.data.len() != r.data.len() || t.cols.min(t.rows) != 1 {
            return None;
        }
        let (x, y): (Vec<_>, Vec<_>) = t
            .data
            .iter()
            .zip(&r.data)
            .map(|(a, r)| (a.re.cos() * r.re, a.re.sin() * r.re))
            .unzip();
        return Some(
            json!({"kind":if kind.contains("scatter"){"scatter"}else{"plot"},"x":x,"y":y,"polar":true,"theta":t.real_data().ok()?,"radius":r.real_data().ok()?}),
        );
    }
    let x = numeric(p, "XData");
    let y = numeric(p, "YData");
    let z = numeric(p, "ZData");
    if let Some(grid) = z
        .filter(|m| m.rows > 1 && m.cols > 1)
        .or_else(|| numeric(p, "CData").filter(|_| kind.contains("image")))
    {
        let (r, c) = (grid.rows, grid.cols);
        if r * c > 10000 {
            return None;
        }
        let axis = |m: Option<&Matrix>, is_x: bool| -> Vec<f64> {
            (0..r * c)
                .map(|i| {
                    let j = if is_x { i / r } else { i % r };
                    match m {
                        Some(m) if m.rows == r && m.cols == c => m.data[i].re,
                        Some(m) if m.data.len() == if is_x { c } else { r } => m.data[j].re,
                        _ => (j + 1) as f64,
                    }
                })
                .collect()
        };
        return Some(
            json!({"kind":if kind.contains("image"){"imagesc"}else if kind.contains("contour"){"contour"}else if kind.contains("mesh")||text(p,"FaceColor")==Some("none"){"mesh"}else{"surf"},"x":axis(x,true),"y":axis(y,false),"z":grid.real_data().ok()?,"rows":r,"cols":c}),
        );
    }
    let y = y?;
    if y.rows.min(y.cols) != 1 {
        return None;
    }
    let n = y.data.len();
    let xs = match x {
        Some(m) if m.data.len() == n => m.real_data().ok()?,
        None => (1..=n).map(|i| i as f64).collect(),
        _ => return None,
    };
    if kind.contains("errorbar") {
        let neg = numeric(p, "YNegativeDelta").or_else(|| numeric(p, "LData"))?;
        let pos = numeric(p, "YPositiveDelta").or_else(|| numeric(p, "UData"))?;
        let values = y.real_data().ok()?;
        let bars = intervals(&values, &neg.real_data().ok()?, &pos.real_data().ok()?).ok()?;
        return Some(json!({"kind":"plot","x":xs,"y":values,"intervals":bars,"marker":"o"}));
    }
    let mut chart = if kind.contains("scatter") {
        "scatter"
    } else if kind.contains("stem") {
        "stem"
    } else if kind.contains("stair") {
        "stairs"
    } else if kind.contains("area") {
        "area"
    } else if kind.contains("bar") {
        "bar"
    } else {
        "plot"
    };
    let zs = if let Some(z) = z.filter(|m| m.data.len() == n) {
        chart = if chart == "scatter" {
            "scatter3"
        } else {
            "plot3"
        };
        Some(z.real_data().ok()?)
    } else {
        None
    };
    Some(json!({"kind":chart,"x":xs,"y":y.real_data().ok()?,"z":zs}))
}

fn visit(v: &V, out: &mut Vec<Value>) {
    match v {
        V::Record(record) => node(record, out),
        V::Records(_, _, rows) => rows.iter().for_each(|r| node(r, out)),
        V::Cells(_, _, rows) => rows.iter().for_each(|r| visit(r, out)),
        _ => {}
    }
}
fn node(r: &Workspace, out: &mut Vec<Value>) {
    if out.len() >= 32 {
        return;
    }
    let kind = r
        .get("type")
        .and_then(|v| v.text().ok())
        .unwrap_or("")
        .to_lowercase();
    if kind.contains("scribe") || kind == "legend" {
        return;
    }
    let first = out.len();
    let props = r.get("properties");
    if let Some(V::Record(p)) = props {
        if let Some(mut item) = extract(&kind, p) {
            decorate(&mut item, p);
            out.push(item)
        } else if let Some(y) = numeric(p, "YData").filter(|y| y.rows > 1 && y.cols > 1) {
            // Graphics series may share XData or store an X column for each Y column.
            for j in 0..y.cols.min(32 - out.len()) {
                let mut series = Workspace::new();
                for key in [
                    "XData",
                    "YData",
                    "ZData",
                    "YNegativeDelta",
                    "YPositiveDelta",
                    "LData",
                    "UData",
                ] {
                    if let Some(m) = numeric(p, key) {
                        let data = if m.rows == y.rows && m.cols == y.cols {
                            Matrix::new(y.rows, 1, |i, _| m.data[j * y.rows + i]).ok()
                        } else if m.data.len() == y.rows {
                            Some(m.clone())
                        } else {
                            None
                        };
                        if let Some(m) = data {
                            series.insert(key.into(), V::Num(m));
                        }
                    }
                }
                if let Some(mut item) = extract(&kind, &series) {
                    decorate(&mut item, p);
                    let label = item["title"].as_str().unwrap_or("Série");
                    item["title"] = json!(format!("{label} · {}", j + 1));
                    out.push(item);
                }
            }
        }
    }
    if let Some(children) = r.get("children") {
        visit(children, out)
    }
    if kind.ends_with("axes") {
        if let Some(V::Record(p)) = props {
            for (key, field, expected) in [
                ("XScale", "logX", "log"),
                ("YScale", "logY", "log"),
                ("XDir", "reverseX", "reverse"),
                ("YDir", "reverseY", "reverse"),
            ] {
                if text(p, key) == Some(expected) {
                    for plot in &mut out[first..] {
                        plot[field] = json!(true);
                    }
                }
            }
            for (key, field) in [
                ("XLabel", "xlabel"),
                ("YLabel", "ylabel"),
                ("ZLabel", "zlabel"),
                ("Title", "title"),
            ] {
                if let Some(s) = text(p, key) {
                    for plot in &mut out[first..] {
                        if plot[field].is_null() {
                            plot[field] = json!(s.chars().take(256).collect::<String>())
                        }
                    }
                }
            }
        }
    }
}
pub fn figure(bytes: &[u8]) -> Result<Value> {
    let file = mat::read_mode(bytes, true)?;
    let mut plots = vec![];
    for (name, item) in &file.vars {
        if name.starts_with("hgS_") {
            visit(item, &mut plots)
        }
    }
    if plots.is_empty() {
        return Err("Aucune série HG lisible dans ce FIG. Les objets graphiques opaques ne sont pas décodés.".into());
    }
    Ok(json!({"plots":plots}))
}
