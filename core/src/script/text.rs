//! Text scalars and cell arrays of character vectors. Text stays in UTF-8
//! internally but MATLAB character positions count UTF-16 code units.
use super::{Result, M, MAX, V};

fn transform(value: &V, f: impl Fn(&str) -> String) -> Result<V> {
    if let V::Cells(r, c, data) = value {
        let out = data
            .iter()
            .map(|item| Ok(V::Text(f(item.text()?))))
            .collect::<Result<Vec<_>>>()?;
        Ok(V::Cells(*r, *c, out))
    } else {
        Ok(V::Text(f(value.text()?)))
    }
}

fn measure(value: &V, logical: bool, f: impl Fn(&str) -> f64) -> Result<V> {
    let m = if let V::Cells(r, c, data) = value {
        let mut m = M::new(*r, *c, |_, _| 0.)?;
        for (z, item) in m.data.as_mut_slice().iter_mut().zip(data) {
            z.re = f(item.text()?);
        }
        m
    } else {
        M::scalar(f(value.text()?))
    };
    Ok(V::Num(m.typed(logical)))
}

// Prefix fallback finds overlapping occurrences in linear time, even when
// both strings consist entirely of the same repeated character.
fn occurrences(
    text: &str,
    pattern: &str,
    overlap: bool,
    mut visit: impl FnMut(usize) -> Result<()>,
) -> Result<()> {
    if pattern.is_empty() || pattern.len() > text.len() {
        return Ok(());
    }
    let p = pattern.as_bytes();
    let mut prefix = vec![0; p.len()];
    let mut j = 0;
    for i in 1..p.len() {
        while j > 0 && p[i] != p[j] {
            j = prefix[j - 1];
        }
        if p[i] == p[j] {
            j += 1;
        }
        prefix[i] = j;
    }
    j = 0;
    for (i, b) in text.bytes().enumerate() {
        while j > 0 && b != p[j] {
            j = prefix[j - 1];
        }
        if b == p[j] {
            j += 1;
        }
        if j == p.len() {
            visit(i + 1 - j)?;
            j = if overlap { prefix[j - 1] } else { 0 };
        }
    }
    Ok(())
}

fn find(text: &str, pattern: &str) -> Result<V> {
    let mut positions = Vec::new();
    let (mut cursor, mut index) = (0, 1);
    occurrences(text, pattern, true, |at| {
        if positions.len() >= MAX {
            return Err("Trop de correspondances".into());
        }
        index += text[cursor..at].encode_utf16().count();
        cursor = at;
        positions.push(index as f64);
        Ok(())
    })?;
    if positions.is_empty() {
        Ok(V::Empty)
    } else {
        Ok(V::Num(M::new(1, positions.len(), |_, j| positions[j])?))
    }
}

fn replace(text: &str, pattern: &str, replacement: &str, overlap: bool) -> Result<V> {
    let mut out = String::new();
    let mut append = |s: &str| {
        if out.len() + s.len() > 2 * MAX {
            return Err("Résultat texte trop long".to_string());
        }
        out.push_str(s);
        Ok(())
    };
    let mut cursor = 0;
    occurrences(text, pattern, overlap, |at| {
        if at > cursor {
            append(&text[cursor..at])?;
        }
        append(replacement)?;
        cursor = at + pattern.len();
        Ok(())
    })?;
    append(&text[cursor..])?;
    Ok(V::Text(out))
}

pub(super) fn call(name: &str, args: &[V]) -> Result<V> {
    match (name, args) {
        ("lower", [x]) => transform(x, str::to_lowercase),
        ("upper", [x]) => transform(x, str::to_uppercase),
        ("strtrim", [x]) => transform(x, |s| s.trim().to_owned()),
        ("strlength", [x]) => measure(x, false, |s| s.encode_utf16().count() as f64),
        ("strfind", [V::Text(s), V::Text(p)]) => find(s, p),
        ("strrep" | "replace", [V::Text(s), V::Text(p), V::Text(repl)])
            if name == "strrep" || !p.is_empty() =>
        {
            replace(s, p, repl, name == "strrep")
        }
        ("strcmp" | "strcmpi", [V::Text(pattern), V::Cells(..)]) => {
            compare(name, &args[1], pattern, name == "strcmpi")
        }
        ("strcmp" | "strcmpi", [x, V::Text(pattern)]) => {
            compare(name, x, pattern, name == "strcmpi")
        }
        ("contains" | "startsWith" | "endsWith", [x, V::Text(pattern), options @ ..]) => {
            let ignore = match options {
                [] => false,
                [V::Text(k), V::Num(m)] if k.eq_ignore_ascii_case("IgnoreCase") && m.logical => {
                    m.number()? != 0.
                }
                _ => return Err(format!("{name} attend l’option IgnoreCase avec un booléen")),
            };
            compare(name, x, pattern, ignore)
        }
        _ => Err(format!("Signature texte non prise en charge pour {name}")),
    }
}

fn compare(name: &str, value: &V, pattern: &str, ignore: bool) -> Result<V> {
    let needle = if ignore {
        pattern.to_lowercase()
    } else {
        pattern.to_owned()
    };
    measure(value, true, |s| {
        let normalized;
        let haystack = if ignore {
            normalized = s.to_lowercase();
            &normalized[..]
        } else {
            s
        };
        let found = match name {
            "contains" => haystack.contains(&needle),
            "startsWith" => haystack.starts_with(&needle),
            "endsWith" => haystack.ends_with(&needle),
            _ => haystack == needle,
        };
        f64::from(found)
    })
}
