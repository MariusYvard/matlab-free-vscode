//! Single-session API shared by the CLI and the WebAssembly worker.
mod mat;
mod matrix;
mod mlx;
mod script;

use serde_json::{json, Value};
use std::collections::BTreeMap;
type Workspace = BTreeMap<String, matrix::Matrix>;
type Result<T> = std::result::Result<T, String>;

#[derive(Default)]
pub struct Session {
    vars: Workspace,
}

impl Session {
    pub fn run(&mut self, code: &str) -> Result<Value> {
        // A failed selection never commits its partial assignments.
        let mut next = self.vars.clone();
        let mut report = script::run(code, &mut next)?;
        report["vars"] = summary(&next);
        self.vars = next;
        Ok(report)
    }

    pub fn open(&mut self, bytes: &[u8], import: bool) -> Result<Value> {
        let file = mat::read(bytes)?;
        if import {
            if file.vars.is_empty() {
                return Err("Aucune matrice numérique réelle importable".into());
            }
            script::check(&file.vars)?;
            self.vars = file.vars;
        }
        Ok(json!({"entries":file.info,"vars":summary(&self.vars)}))
    }
    pub fn save(&self) -> Result<Vec<u8>> {
        if self.vars.is_empty() {
            return Err("Aucune variable à enregistrer".into());
        }
        Ok(mat::write(&self.vars))
    }
}

fn summary(vars: &Workspace) -> Value {
    Value::Array(vars.iter().map(|(name,m)|json!({"name":name,"size":format!("{} × {}",m.rows,m.cols),"class":"double","bytes":m.data.len()*8})).collect())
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
    fn handle(session: &mut Session, op: u32, bytes: &[u8]) -> Result<Vec<u8>> {
        let text = || std::str::from_utf8(bytes).map_err(|e| e.to_string());
        let reply = match op {
            0 => session.run(text()?)?,
            1 | 2 => session.open(bytes, op == 2)?,
            3 => return session.save(),
            4 => json!({"code":extract(bytes)?}),
            5 => frames(text()?),
            _ => return Err("Opération inconnue".into()),
        };
        Ok(reply.to_string().into_bytes())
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
