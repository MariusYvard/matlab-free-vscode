//! Single-session API shared by the CLI and the WebAssembly worker.
mod adaptive;
mod arrays;
mod binary;
mod cache;
mod control;
mod dae;
mod dsp;
mod electrical;
mod exchange;
mod figures;
mod fourier;
mod hierarchy;
mod imaging;
mod kernel;
mod linalg;
mod linear;
mod mat;
mod matrix;
mod mlx;
mod nonlinear;
mod plot_frame;
mod script;
mod signal;
mod simulation;
mod simulink;
pub mod ssc;
mod stiff;
pub use simulation::simulate;
mod tables;
pub mod toolbox;
pub use figures::figure;
pub use simulink::{diagram, diagram_project, save_slx};
mod sparse;
mod value;
pub use script::analysis::analyze;

use serde_json::{json, Value};
use std::collections::BTreeMap;
type Workspace = BTreeMap<String, value::Data>;
type Result<T> = std::result::Result<T, String>;

#[derive(Default)]
pub struct Session {
    vars: Workspace,
    cache: cache::Cache,
}

// Keep the workspace borrowed while serializing the response. The WASM
// worker needs bytes, not a second map of owned keys for each variable.
#[derive(serde::Serialize)]
struct Variable<'a> {
    name: &'a str,
    size: std::borrow::Cow<'static, str>,
    class: &'a str,
    bytes: usize,
}

#[derive(serde::Serialize)]
#[serde(untagged)]
enum Reply<'a> {
    Complete {
        text: String,
        plots: Vec<plot_frame::Plot>,
        vars: Vec<Variable<'a>>,
    },
    Missing {
        missing: String,
        error: String,
    },
}

impl Session {
    pub fn run(&mut self, code: &str) -> Result<Value> {
        serde_json::to_value(self.execute(code, &BTreeMap::new(), false)?)
            .map_err(|e| e.to_string())
    }
    pub fn project(&mut self, code: &str, files: &BTreeMap<String, String>) -> Result<Value> {
        serde_json::to_value(self.execute(code, files, true)?).map_err(|e| e.to_string())
    }
    fn execute(
        &mut self,
        code: &str,
        files: &BTreeMap<String, String>,
        resolve: bool,
    ) -> Result<Reply<'_>> {
        // The scoped resolver metadata is not one of the source files.
        if files.len() > 16 + usize::from(script::scoped(files)) {
            return Err("Limite de 16 fichiers de fonctions".into());
        }
        // A failed selection never commits its partial assignments.
        let mut next = self.vars.clone();
        match script::run(code, &mut next, files, &mut self.cache)? {
            script::Output::Missing { missing, error } if resolve => {
                Ok(Reply::Missing { missing, error })
            }
            script::Output::Missing { error, .. } => Err(error),
            script::Output::Complete { text, plots } => {
                self.vars = next;
                Ok(Reply::Complete {
                    text,
                    plots,
                    vars: variables(&self.vars),
                })
            }
        }
    }

    pub fn open(&mut self, bytes: &[u8], import: bool) -> Result<Value> {
        let file = mat::read(bytes)?;
        if import {
            if file.vars.is_empty() {
                return Err("Aucune variable compatible à importer".into());
            }
            value::check(&file.vars)?;
            self.vars = file.vars;
            self.cache = Default::default();
        }
        Ok(json!({"entries":file.info,"vars":summary(&self.vars)}))
    }
    // Only compact the recovery log when the MAT round-trip is lossless.
    // This is an in-memory operation, with no path or filesystem access.
    fn checkpoint(&self) -> Option<Vec<u8>> {
        use value::Data;
        let mut budget = 65536usize;
        if self.vars.len() > 128 {
            return None;
        }
        for item in self.vars.values() {
            let Data::Num(m) = item else {
                return None;
            };
            budget = budget.checked_sub(m.data.len())?;
        }
        let bytes = self.save().ok()?;
        let copy = mat::read(&bytes).ok()?.vars;
        if copy.len() != self.vars.len() {
            return None;
        }
        for (name, item) in &self.vars {
            let (Data::Num(a), Data::Num(b)) = (item, copy.get(name)?) else {
                return None;
            };
            if (a.rows, a.cols, a.logical) != (b.rows, b.cols, b.logical)
                || a.data.len() != b.data.len()
                || !a.data.iter().zip(&b.data).all(|(x, y)| {
                    x.re.to_bits() == y.re.to_bits() && x.im.to_bits() == y.im.to_bits()
                })
            {
                return None;
            }
        }
        Some(bytes)
    }

    pub fn save(&self) -> Result<Vec<u8>> {
        if self.vars.is_empty() {
            return Err("Aucune variable à enregistrer".into());
        }
        mat::write(&self.vars)
    }
}

fn variables(vars: &Workspace) -> Vec<Variable<'_>> {
    vars.iter()
        .map(|(name, v)| {
            let size = if let value::Data::Tensor(dims, _) = v {
                dims.iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(" × ")
                    .into()
            } else {
                let (r, c) = v.shape();
                if (r, c) == (1, 1) {
                    "1 × 1".into()
                } else {
                    format!("{r} × {c}").into()
                }
            };
            Variable {
                name,
                size,
                class: v.kind(),
                bytes: v.bytes(),
            }
        })
        .collect()
}
fn summary(vars: &Workspace) -> Value {
    json!(variables(vars))
}

pub fn extract(bytes: &[u8]) -> Result<String> {
    mlx::extract(bytes)
}

// Keep possible split delimiters even when no complete marker has arrived.
pub fn frames(input: &str) -> Value {
    const MARK: &str = "__MFV__";
    let mut messages = vec![];
    let mut rest = input;
    let mut text = String::new();
    while let Some((before, after)) = rest.split_once(MARK) {
        text.push_str(before);
        let Some((body, tail)) = after.split_once(MARK) else {
            return json!({"text":text,"messages":messages,"tail":format!("{MARK}{after}")});
        };
        if let Ok(msg) = serde_json::from_str::<Value>(body) {
            if msg["type"].is_string() {
                messages.push(msg)
            }
        }
        rest = tail
    }
    let keep = (1..MARK.len())
        .rev()
        .find(|&n| rest.ends_with(&MARK[..n]))
        .unwrap_or(0);
    text.push_str(&rest[..rest.len() - keep]);
    json!({"text":text,"messages":messages,"tail":&rest[rest.len()-keep..]})
}

// Only the request and its final results cross the worker boundary. Each
// request owns its workspace, including when a native request falls back to WASM.
fn project_simulation(bytes: &[u8], columns: Option<&mut Vec<Vec<f64>>>) -> Result<Value> {
    let cut = bytes
        .iter()
        .position(|&b| b == 0)
        .ok_or("En-tête de simulation absent")?;
    let (code, duration, step, input): (Option<String>, f64, f64, f64) =
        serde_json::from_slice(&bytes[..cut]).map_err(|e| e.to_string())?;
    let mut doc = diagram(&bytes[cut + 1..])?;
    let system = doc["systems"].get_mut(0).ok_or("Modèle absent")?;
    let Some(code) = code else {
        return simulation::simulate_into(system, duration, step, input, columns);
    };
    let mut local = Session::default();
    local.execute(&code, &BTreeMap::new(), false)?;
    let names: Vec<String> = match system.get("parameters") {
        None | Some(Value::Null) => Vec::new(),
        Some(params) => serde_json::from_value(params.clone()).map_err(|e| e.to_string())?,
    };
    system["bindings"] = local.model_bindings(&names)?;
    let result = simulate(system, duration, step, input)?;
    let mut reply = json!({"bindings":system["bindings"].take()});
    if result["traces"]
        .as_array()
        .is_some_and(|traces| traces.iter().any(|t| t["variable"].is_string()))
    {
        reply["variables"] = local.import_traces(&result)?["vars"].take();
    }
    reply["result"] = result;
    Ok(reply)
}

fn isolated_batch(bytes: &[u8]) -> Result<Vec<u8>> {
    if bytes.len() > 1024 * 1024 {
        return Err("Lot limité à 1 Mio".into());
    }
    let sources: Vec<String> = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if !(1..=32).contains(&sources.len()) {
        return Err("Lot de 1 à 32 scripts attendu".into());
    }
    let mut out = vec![b'['];
    for (i, src) in sources.iter().enumerate() {
        if i > 0 {
            out.push(b',')
        }
        let mut local = Session::default();
        match local.execute(src, &BTreeMap::new(), false) {
            Ok(reply) => serde_json::to_writer(&mut out, &reply),
            Err(error) => serde_json::to_writer(&mut out, &json!({"error":error})),
        }
        .map_err(|e| e.to_string())?;
        if out.len() > 8 * 1024 * 1024 {
            return Err("Résultats du lot supérieurs à 8 Mio".into());
        }
    }
    out.push(b']');
    Ok(out)
}

// One transaction, one workspace summary, separate script scopes and errors.
// Frame boundaries preserve local function definitions and trailing comments.
fn sequence(session: &mut Session, mut frame: &[u8]) -> Result<Vec<u8>> {
    const LIMIT: usize = 8 * 1024 * 1024;
    if frame.is_empty() || frame.len() > 1024 * 1024 {
        return Err("Séquence vide ou supérieure à 1 Mio".into());
    }
    let mut next = session.vars.clone();
    // Reserve enough for the step headers in a short batch, without
    // retaining a second megabyte when the source contains long comments.
    let mut out = Vec::with_capacity(128 + frame.len().min(2048) * 2);
    out.extend_from_slice(br#"{"steps":["#);
    let mut count = 0;
    let files = BTreeMap::new();
    while !frame.is_empty() {
        count += 1;
        if count > 32 {
            return Err("32 scripts maximum".into());
        }
        let (header, rest) = frame.split_first_chunk::<4>().ok_or("En-tête incomplet")?;
        let len = u32::from_le_bytes(*header) as usize;
        let (code, rest) = rest.split_at_checked(len).ok_or("Script incomplet")?;
        frame = rest;
        let src = std::str::from_utf8(code).map_err(|e| e.to_string())?;
        let fail = |e: String| format!("Script {count} — {e}");
        let (text, plots) =
            match script::run(src, &mut next, &files, &mut session.cache).map_err(fail)? {
                script::Output::Complete { text, plots } => (text, plots),
                script::Output::Missing { error, .. } => return Err(fail(error)),
            };
        #[derive(serde::Serialize)]
        struct Step {
            text: String,
            plots: Vec<plot_frame::Plot>,
        }
        if count > 1 {
            out.push(b',');
        }
        serde_json::to_writer(&mut out, &Step { text, plots }).map_err(|e| e.to_string())?;
        if out.len() > LIMIT {
            return Err("Résultats supérieurs à 8 Mio".into());
        }
    }
    out.extend_from_slice(br#"],"vars":"#);
    serde_json::to_writer(&mut out, &variables(&next)).map_err(|e| e.to_string())?;
    out.push(b'}');
    if out.len() > LIMIT {
        return Err("Résultats supérieurs à 8 Mio".into());
    }
    session.vars = next;
    Ok(out)
}

/// Path-free operations shared by the standalone worker and WebAssembly.
pub fn handle(session: &mut Session, op: u32, bytes: &[u8]) -> Result<Vec<u8>> {
    let text = || std::str::from_utf8(bytes).map_err(|e| e.to_string());
    let reply = match op {
        24 => project_simulation(bytes, None)?,
        28 => {
            let mut columns = vec![];
            let report = project_simulation(bytes, Some(&mut columns))?;
            return binary::traces(report, columns);
        }
        29 => return binary::put(session, bytes),
        30 => return binary::get(session, text()?),
        31 => session.import_binary(bytes)?,
        32 => return plot_frame::project(session.execute(text()?, &BTreeMap::new(), true)?),
        33 => {
            let (code, files): (String, BTreeMap<String, String>) =
                serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            return plot_frame::project(session.execute(&code, &files, true)?);
        }
        34 => return plot_frame::figure(figure(bytes)?),
        25 => return isolated_batch(bytes),
        26 => return sequence(session, bytes),
        0 | 23 => {
            return serde_json::to_vec(&session.execute(text()?, &BTreeMap::new(), op == 23)?)
                .map_err(|e| e.to_string())
        }
        // Restore only a complete numeric session exported by this engine.
        // Leave the active state untouched on every validation failure.
        35 => {
            if !session.vars.is_empty() {
                return Err("MFV_NOT_EMPTY".into());
            }
            if !(128..=2 * 1024 * 1024).contains(&bytes.len()) {
                return Err("MFV_INVALID_CHECKPOINT".into());
            }
            let mut candidate = Session::default();
            let response = candidate.open(bytes, true)?;
            if candidate.checkpoint().as_deref() != Some(bytes) {
                return Err("MFV_INVALID_CHECKPOINT".into());
            }
            *session = candidate;
            response
        }
        1 | 2 => session.open(bytes, op == 2)?,
        3 if bytes == b"checkpoint-v1" => {
            return Ok(session.checkpoint().unwrap_or_else(|| vec![0]))
        }
        3 => return session.save(),
        4 => json!({"code":extract(bytes)?}),
        5 => frames(text()?),
        6 => {
            let (code, files): (String, BTreeMap<String, String>) =
                serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            return serde_json::to_vec(&session.execute(&code, &files, true)?)
                .map_err(|e| e.to_string());
        }
        7 | 8 => {
            let split = bytes.iter().position(|&b| b == 0).ok_or("Nom absent")?;
            let name = std::str::from_utf8(&bytes[..split]).map_err(|e| e.to_string())?;
            session.import_table(name, &bytes[split + 1..], op == 8)?
        }
        9 | 10 => return session.export_table(text()?, op == 10),
        12 => diagram(bytes)?,
        15 => simulink::bundle(bytes)?,
        16 => return save_slx(bytes),
        17 => toolbox::read(bytes)?,
        18 => ssc::compile(text()?)?,
        20 => session.model_bindings(
            &serde_json::from_slice::<Vec<String>>(bytes).map_err(|e| e.to_string())?,
        )?,
        21 => session.import_traces(&serde_json::from_slice(bytes).map_err(|e| e.to_string())?)?,
        22 => {
            let (src, keys): (String, Vec<String>) =
                serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            session.action(&src, &keys)?
        }
        19 => {
            crate::kernel::Mex::parse(text()?)?;
            json!(true)
        }
        13 => figure(bytes)?,
        14 | 27 => {
            let (system, duration, step, input): (Value, f64, f64, f64) =
                serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            if op == 27 {
                let mut columns = vec![];
                let report =
                    simulation::simulate_into(&system, duration, step, input, Some(&mut columns))?;
                return binary::traces(report, columns);
            }
            simulate(&system, duration, step, input)?
        }
        11 => script::analysis::analyze(text()?),
        _ => return Err("Opération inconnue".into()),
    };
    Ok(reply.to_string().into_bytes())
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;
    use std::cell::RefCell;
    thread_local! {
        static ENGINE:RefCell<Session>=RefCell::default();
        static BUFFER:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};
    }
    // The host copies in/out between calls. No imports, host paths or raw pointer reads.
    #[no_mangle]
    pub extern "C" fn reserve(n: usize) -> *mut u8 {
        BUFFER.with_borrow_mut(|b| {
            b.resize(n, 0);
            b.as_mut_ptr()
        })
    }
    #[no_mangle]
    pub extern "C" fn output() -> *const u8 {
        BUFFER.with_borrow(|b| b.as_ptr())
    }
    #[no_mangle]
    pub extern "C" fn process(op: u32) -> i32 {
        BUFFER.with_borrow_mut(|b| match ENGINE.with_borrow_mut(|s| handle(s, op, b)) {
            Ok(result) => {
                *b = result;
                b.len() as i32
            }
            Err(e) => {
                *b = e.into_bytes();
                -(b.len() as i32)
            }
        })
    }
}
