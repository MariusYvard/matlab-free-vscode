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
            let m = Matrix::new(times.len(), cols.len(), |i, j| cols[j][i].as_f64().unwrap())?;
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
