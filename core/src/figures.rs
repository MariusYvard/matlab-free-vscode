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

fn extract(kind: &str, p: &Workspace) -> Option<Value> {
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
            json!({"kind":if kind.contains("image"){"imagesc"}else{"surf"},"x":axis(x,true),"y":axis(y,false),"z":grid.real_data().ok()?,"rows":r,"cols":c}),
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
    let mut chart = if kind.contains("scatter") {
        "scatter"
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
    if let Some(V::Record(props)) = r.get("properties") {
        if let Some(p) = extract(&kind, props) {
            out.push(p)
        }
    }
    if let Some(children) = r.get("children") {
        visit(children, out)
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
