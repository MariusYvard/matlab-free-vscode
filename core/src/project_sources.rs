//! CLI resolution under the script directory. No path supplied by MATLAB
//! code is accepted and no package or class directory link is followed.
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

fn source(path: &Path) -> Option<String> {
    let m = fs::symlink_metadata(path).ok()?;
    if !m.is_file() || m.len() > 1024 * 1024 {
        return None;
    }
    fs::read_to_string(path).ok()
}

fn directory(root: &Path, child: String) -> Option<PathBuf> {
    let dir = root.join(child);
    fs::symlink_metadata(&dir).ok()?.is_dir().then_some(dir)
}

fn candidate(root: &Path, name: &str, member: Option<&str>) -> Option<String> {
    let mut parts = name.split('.');
    let class = parts.next_back()?;
    let mut dir = root.to_owned();
    for pkg in parts {
        dir = directory(&dir, format!("+{pkg}"))?;
    }
    if member.is_none() {
        if let Some(text) = source(&dir.join(format!("{class}.m"))) {
            return Some(text);
        }
    }
    let folder = directory(&dir, format!("@{class}"))?;
    let leaf = member.unwrap_or(class);
    source(&folder.join(format!("{leaf}.m")))
}

pub fn resolve(
    script: &Path,
    name: &str,
    loaded: &BTreeMap<String, String>,
) -> Option<(String, String)> {
    if name.split('.').count() > 5
        || !name.split('.').all(|part| {
            part.len() <= 63
                && part.starts_with(|c: char| c.is_ascii_alphabetic())
                && part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        })
        || loaded.contains_key(name)
    {
        return None;
    }
    let root = script.parent()?;
    if let Some(text) = candidate(root, name, None) {
        return Some((name.into(), text));
    }
    let (class, member) = name.rsplit_once('.')?;
    if loaded.contains_key(class) {
        let body = candidate(root, class, Some(member))?;
        return Some((name.into(), body));
    }
    let body = candidate(root, class, None)?;
    if !body
        .lines()
        .any(|line| line.split_whitespace().next() == Some("classdef"))
    {
        return None;
    }
    Some((class.into(), body))
}
