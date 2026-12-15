//! Explicit numeric exchange between a script session and the block solver.
//! Read only parameter names declared by a model. Import a completed set of
//! traces atomically; malformed or duplicate destinations never replace data.
use crate::{
    matrix::Matrix,
    script::valid_name,
    summary,
    value::{self, Data},
    Result, Session,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn vector(v: &Data) -> Option<String> {
    let Data::Num(m) = v else { return None };
    if m.rows.min(m.cols) != 1 || m.data.len() > 17 {
        return None;
    }
    let values = m.real_data().ok()?;
    values.iter().all(|v| v.is_finite()).then(|| {
        values
            .iter()
            .map(f64::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    })
}

impl Session {
    pub fn model_bindings(&self, names: &[String]) -> Result<Value> {
        if names.len() > 512 {
            return Err("Trop de paramètres".into());
        }
        let mut bindings = json!({});
        for key in names {
            let (kind, name) = key.split_once(':').unwrap_or(("", key));
            if !valid_name(name) {
                continue;
            }
            let Some(v) = self.vars.get(name) else {
                continue;
            };
            match (kind, v) {
                ("Signal", Data::Num(m)) if m.cols == 2 && (1..=1024).contains(&m.rows) => {
                    let a = m.real_data()?;
                    if !a.iter().all(|x| x.is_finite()) {
                        return Err(format!("Série non finie · {name}"));
                    }
                    let signal = (0..m.rows)
                        .map(|i| format!("{}:{}", a[i], a[i + m.rows]))
                        .collect::<Vec<_>>()
                        .join(" ");
                    if signal.len() > 16384 {
                        return Err("Série temporelle trop longue".into());
                    }
                    bindings[key] = json!(signal)
                }
                ("Matrix", Data::Num(m)) if m.rows <= 16 && m.cols <= 16 => {
                    let data = m.real_data()?;
                    if data.iter().all(|v| v.is_finite()) {
                        let text = (0..m.rows)
                            .map(|i| {
                                (0..m.cols)
                                    .map(|j| data[i + j * m.rows].to_string())
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            })
                            .collect::<Vec<_>>()
                            .join(";");
                        if text.len() <= 8192 {
                            bindings[key] = json!(text)
                        }
                    }
                }
                ("Coeffs", v) => {
                    if let Some(row) = vector(v) {
                        bindings[key] = json!(row)
                    }
                }
                ("LTI", Data::Record(obj)) => {
                    if let (Some(a), Some(b), Some(Data::Num(ts))) = (
                        obj.get("Numerator").and_then(vector),
                        obj.get("Denominator").and_then(vector),
                        obj.get("Ts"),
                    ) {
                        if ts.number()? == 0. {
                            bindings[key] = json!(format!("{a};{b}"))
                        }
                    }
                }
                ("", Data::Num(m)) if m.data.len() == 1 => {
                    let v = m.number()?;
                    if v.is_finite() {
                        bindings[key] = json!(v)
                    }
                }
                _ => {}
            }
        }
        Ok(bindings)
    }
    pub fn import_traces(&mut self, report: &Value) -> Result<Value> {
        let times = report["time"].as_array().ok_or("Temps absents")?;
        let traces = report["traces"].as_array().ok_or("Signaux absents")?;
        if times.is_empty() || times.len() > 20001 || traces.len() > 16 {
            return Err("Résultat hors limites".into());
        }
        let mut groups: BTreeMap<&str, Vec<&Vec<Value>>> = BTreeMap::new();
        let mut rates = BTreeMap::new();
        for tr in traces {
            let Some(key) = tr["variable"].as_str() else {
                continue;
            };
            if !valid_name(key) {
                return Err("Nom de variable de sortie incorrect".into());
            }
            if self.vars.contains_key(key) {
                return Err(format!(
                    "{key} existe déjà. Utilisez clear {key} avant l’import."
                ));
            }
            let data = tr["values"].as_array().ok_or("Valeurs absentes")?;
            let stride = tr["stride"].as_u64().unwrap_or(1);
            let step = tr["gridStep"].as_f64().unwrap_or(0.);
            if !(1..=20001).contains(&stride)
                || stride > 1 && step <= 0.
                || rates
                    .insert(key, (stride, step))
                    .is_some_and(|s| s != (stride, step))
            {
                return Err("Période de sortie invalide".into());
            }
            let cols = groups.entry(key).or_insert_with(|| vec![times]);
            if data.len() != times.len() || tr["port"].as_u64() != Some(cols.len() as u64) {
                return Err("Destination dupliquée ou voie absente".into());
            }
            cols.push(data)
        }
        if groups.is_empty() {
            return Err("Aucun bloc To Workspace".into());
        }
        let mut next = self.vars.clone();
        for (name, cols) in groups {
            if cols
                .iter()
                .any(|c| c.iter().any(|n| !n.as_f64().is_some_and(f64::is_finite)))
            {
                return Err("Série non numérique".into());
            }
            let (rate, step) = rates[name];
            let rows = (0..times.len())
                .step_by(rate as usize)
                .filter(|i| {
                    rate == 1 || (times[*i].as_f64().unwrap() / step - *i as f64).abs() < 1e-8
                })
                .collect::<Vec<_>>();
            let m = Matrix::new(rows.len(), cols.len(), |i, j| {
                cols[j][rows[i]].as_f64().unwrap()
            })?;
            next.insert(name.to_owned(), Data::Num(m));
        }
        value::check(&next)?;
        self.vars = next;
        Ok(json!({"vars":summary(&self.vars)}))
    }
    pub fn action(&self, source: &str, keys: &[String]) -> Result<Value> {
        if keys.len() > 256 {
            return Err("Trop de contrôles".into());
        }
        let mut isolated = Session::default();
        let mut result = isolated.run(source)?;
        let mut outputs = Vec::new();
        for name in keys {
            let Some(Data::Num(m)) = isolated.vars.get(name) else {
                return Err("Sortie scalaire absente".into());
            };
            let v = m.number()?;
            if !v.is_finite() {
                return Err("Sortie non finie".into());
            }
            outputs.push(v)
        }
        result["outputs"] = json!(outputs);
        Ok(result)
    }
}
