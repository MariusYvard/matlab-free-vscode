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
    let mut apps = BTreeMap::new();
    let mut opaque = Vec::new();
    let mut components = BTreeMap::new();
    let mut app_budget = 12usize << 20;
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
        let app = ext == "mlapp";
        let binary = matches!(ext, "p" | "mexw64" | "mexa64" | "mexmaci64" | "mexmaca64");
        if !(model || app || (binary || matches!(ext, "c" | "m" | "ssc")) && valid_name(name))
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
        if binary {
            if opaque.len() >= 512 {
                return Err("Trop de fichiers compilés".into());
            }
            opaque.push(path);
            continue;
        }
        let remaining = if app { &mut app_budget } else { &mut budget };
        let limit = (*remaining).min(if model || app { 4 << 20 } else { 1 << 20 });
        if item.size() > limit as u64 {
            skipped += 1;
            continue;
        }
        let mut data = Vec::new();
        (&mut item)
            .take(limit as u64 + 1)
            .read_to_end(&mut data)
            .map_err(|e| e.to_string())?;
        *remaining = remaining
            .checked_sub(data.len())
            .ok_or("Archive trop grande")?;
        if data.len() > limit {
            return Err("Taille de fichier non conforme".into());
        }
        if model || app {
            use std::fmt::Write;
            let mut hex = String::with_capacity(data.len() * 2);
            for b in data {
                write!(hex, "{b:02x}").unwrap()
            }
            if (if app { &mut apps } else { &mut models })
                .insert(path, hex)
                .is_some()
            {
                return Err("Modèle dupliqué".into());
            }
        } else {
            let Ok(body) = String::from_utf8(data) else {
                skipped += 1;
                continue;
            };
            if ext == "ssc" {
                match crate::ssc::compile(&body) {
                    Ok(c) if c["name"] == name => {
                        if components.len() >= 128
                            || components.insert(name.to_string(), c).is_some()
                        {
                            return Err("Composant SSC dupliqué ou limite atteinte".into());
                        }
                    }
                    _ => skipped += 1,
                }
                continue;
            }
            let first = body
                .trim_start_matches('\u{feff}')
                .lines()
                .map(str::trim)
                .find(|s| !s.is_empty() && !s.starts_with('%'))
                .unwrap_or("");
            let body = if ext == "c" {
                if crate::kernel::Mex::parse(&body).is_err() {
                    skipped += 1;
                    continue;
                }
                format!("#mfv-mex-c\n{body}")
            } else if !first.starts_with("function ") && !first.starts_with("classdef ") {
                skipped += 1;
                continue;
            } else {
                body
            };
            if files.insert(name.to_string(), body).is_some() {
                duplicates.insert(name.to_string());
            }
        }
        if files.len() > 512 || apps.len() > 128 || models.len() > 128 {
            return Err("Limite de 512 fonctions et 128 modèles par archive".into());
        }
    }
    for key in &duplicates {
        files.remove(key);
    }
    Ok(
        json!({"files":files,"models":models,"apps":apps,"opaque":opaque,"components":components,"duplicates":duplicates,"skipped":skipped}),
    )
}
