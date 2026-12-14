//! Read public source units and model bytes without installation or extraction.
use crate::{script::valid_name, Result};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};

pub fn read(bytes: &[u8]) -> Result<Value> {
    let mut zip =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "Archive de toolbox illisible")?;
    if zip.len() > 8192 {
        return Err("Trop de fichiers dans la toolbox".into());
    }
    let mut files = BTreeMap::new();
    let mut duplicates = BTreeSet::new();
    let mut models = BTreeMap::new();
    let mut skipped = 0;
    let mut budget = 12usize << 20;
    for i in 0..zip.len() {
        let mut item = zip.by_index(i).map_err(|e| e.to_string())?;
        if item.is_dir() {
            continue;
        }
        let path = item.name().to_owned();
        if path.len() > 512
            || path.contains(['\\', '\0', ':'])
            || path.split('/').any(|p| matches!(p, "" | ".." | "."))
        {
            return Err("Chemin interne invalide".into());
        }
        let (dir, file) = path.rsplit_once('/').unwrap_or(("", path.as_str()));
        let (name, ext) = file.rsplit_once('.').unwrap_or((file, ""));
        let model = matches!(ext, "mdl" | "slx");
        if !(model || ext == "m" && valid_name(name))
            || dir.split('/').any(|p| {
                p.starts_with(['.', '@', '+'])
                    || p.starts_with("%2B")
                    || p.starts_with("%40")
                    || matches!(
                        p,
                        "private" | "metadata" | "resources" | "__MACOSX" | "tests"
                    )
            })
            || matches!(
                name,
                "startup" | "finish" | "Contents" | "slblocks" | "sl_customization" | "pathdef"
            )
        {
            skipped += 1;
            continue;
        }
        let limit = budget.min(if model { 4 << 20 } else { 1 << 20 });
        if item.size() > limit as u64 {
            skipped += 1;
            continue;
        }
        let mut data = Vec::new();
        (&mut item)
            .take(limit as u64 + 1)
            .read_to_end(&mut data)
            .map_err(|e| e.to_string())?;
        budget = budget
            .checked_sub(data.len())
            .ok_or("Archive trop grande")?;
        if data.len() > limit {
            return Err("Taille de fichier non conforme".into());
        }
        if model {
            use std::fmt::Write;
            let mut hex = String::with_capacity(data.len() * 2);
            for b in data {
                write!(hex, "{b:02x}").unwrap()
            }
            if models.insert(path, hex).is_some() {
                return Err("Modèle dupliqué".into());
            }
        } else {
            let Ok(body) = String::from_utf8(data) else {
                skipped += 1;
                continue;
            };
            let first = body
                .trim_start_matches('\u{feff}')
                .lines()
                .map(str::trim)
                .find(|s| !s.is_empty() && !s.starts_with('%'))
                .unwrap_or("");
            if !first.starts_with("function ") && !first.starts_with("classdef ") {
                skipped += 1;
                continue;
            }
            if files.insert(name.to_string(), body).is_some() {
                duplicates.insert(name.to_string());
            }
        }
        if files.len() > 512 || models.len() > 128 {
            return Err("Limite de 512 fonctions et 128 modèles par archive".into());
        }
    }
    for key in &duplicates {
        files.remove(key);
    }
    Ok(json!({"files":files,"models":models,"duplicates":duplicates,"skipped":skipped}))
}
