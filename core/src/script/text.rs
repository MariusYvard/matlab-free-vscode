//! Text scalars and cell arrays of character vectors. Text stays in UTF-8
//! internally but MATLAB character positions count UTF-16 code units.
use super::{Result, M, MAX, V};

pub(super) fn join_literal(a: V, b: V, vertical: bool) -> Result<V> {
    if a.object() || b.object() {
        return a.join_objects(b, vertical);
    }
    match (a, b) {
        (V::Empty, x @ (V::Num(_) | V::EmptyRow | V::Empty))
        | (x @ (V::Num(_) | V::EmptyRow), V::Empty) => Ok(x),
        (V::EmptyRow, x @ V::Num(_)) | (x @ V::Num(_), V::EmptyRow)
            if !vertical && x.shape().0 == 1 =>
        {
            Ok(x)
        }
        (V::EmptyRow, V::EmptyRow) if !vertical => Ok(V::EmptyRow),
        (a @ V::Strings(..), V::Missing) => {
            join_literal(a, V::Strings(1, 1, vec![V::Missing]), vertical)
        }
        (V::Missing, b @ V::Strings(..)) => {
            join_literal(V::Strings(1, 1, vec![V::Missing]), b, vertical)
        }
        (V::Strings(r, c, mut x), V::Strings(h, w, y)) => {
            if x.len() + y.len() > crate::value::MAX_CELLS
                || x.iter()
                    .chain(&y)
                    .map(|v| v.text().map_or(0, str::len))
                    .sum::<usize>()
                    > 2 * MAX
            {
                return Err("Trop de chaînes".into());
            }
            if !vertical && r == h {
                x.extend(y);
                Ok(V::Strings(r, c + w, x))
            } else if vertical && c == w {
                let mut out = Vec::with_capacity(x.len() + y.len());
                let (mut left, mut right) = (x.into_iter(), y.into_iter());
                for _ in 0..c {
                    out.extend(left.by_ref().take(r));
                    out.extend(right.by_ref().take(h));
                }
                Ok(V::Strings(r + h, c, out))
            } else {
                Err("Dimensions de chaînes incompatibles".into())
            }
        }
        (a, b) => Ok(V::Num(M::join(a.matrix()?, b.matrix()?, vertical)?)),
    }
}

// MATLAB char vectors compare UTF-16 code units element by element,
// whereas string scalars compare the entire string.
pub(super) fn compare_chars(a: &str, op: &str, b: &str) -> Result<V> {
    let x: Vec<_> = a.encode_utf16().collect();
    let y: Vec<_> = b.encode_utf16().collect();
    let n = if x.len() == 1 {
        y.len()
    } else if y.len() == 1 || x.len() == y.len() {
        x.len()
    } else {
        return Err("Dimensions de caractères incompatibles".into());
    };
    if n == 0 {
        return V::vacant(1, 0, "logical");
    }
    Ok(V::Num(
        M::new(1, n, |_, i| {
            let (l, r) = (x[i % x.len()], y[i % y.len()]);
            f64::from(match op {
                "==" => l == r,
                "~=" => l != r,
                "<" => l < r,
                ">" => l > r,
                "<=" => l <= r,
                ">=" => l >= r,
                _ => unreachable!(),
            })
        })?
        .typed(true),
    ))
}

pub(super) fn binary(a: V, op: &str, b: V) -> Result<V> {
    let parts = |v: V| match v {
        V::Strings(r, c, v) => Ok((r, c, v)),
        v @ (V::Text(_) | V::Missing) => Ok((1, 1, vec![v])),
        _ => Err("Chaîne attendue"),
    };
    let (r, c, x) = parts(a)?;
    let (h, w, y) = parts(b)?;
    let shape = if x.len() == 1 {
        (h, w)
    } else if y.len() == 1 || (r, c) == (h, w) {
        (r, c)
    } else {
        return Err("Dimensions de chaînes incompatibles".into());
    };
    if matches!(op, "==" | "~=") {
        let mut result = M::new(shape.0, shape.1, |_, _| 0.)?;
        for (i, z) in result.data.as_mut_slice().iter_mut().enumerate() {
            let same = matches!((&x[i%x.len()],&y[i%y.len()]), (V::Text(l),V::Text(r)) if l==r);
            z.re = f64::from(same == (op == "=="));
        }
        return Ok(V::Num(result.typed(true)));
    }
    if op != "+" {
        return Err("Opérateur string non pris en charge".into());
    }
    let mut budget = 2 * MAX;
    let mut out = Vec::with_capacity(shape.0 * shape.1);
    for i in 0..shape.0 * shape.1 {
        if matches!(x[i % x.len()], V::Missing) || matches!(y[i % y.len()], V::Missing) {
            out.push(V::Missing);
            continue;
        }
        let l = x[i % x.len()].text()?;
        let r = y[i % y.len()].text()?;
        budget = budget
            .checked_sub(l.len() + r.len())
            .ok_or("Traitement texte trop long")?;
        out.push(V::Text(format!("{l}{r}")));
    }
    Ok(V::Strings(shape.0, shape.1, out))
}

fn transform(value: &V, f: impl Fn(&str) -> String) -> Result<V> {
    if let V::Strings(r, c, data) | V::Cells(r, c, data) = value {
        let out = data
            .iter()
            .map(|item| {
                if matches!(value, V::Strings(..)) && matches!(item, V::Missing) {
                    Ok(V::Missing)
                } else {
                    Ok(V::Text(f(item.text()?)))
                }
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(if matches!(value, V::Strings(..)) {
            V::Strings(*r, *c, out)
        } else {
            V::Cells(*r, *c, out)
        })
    } else {
        Ok(V::Text(f(value.text()?)))
    }
}

fn measure(value: &V, logical: bool, f: impl Fn(&str) -> f64) -> Result<V> {
    let m = if let V::Strings(r, c, data) | V::Cells(r, c, data) = value {
        let mut m = M::new(*r, *c, |_, _| 0.)?;
        for (z, item) in m.data.as_mut_slice().iter_mut().zip(data) {
            z.re = if matches!(value, V::Strings(..)) && matches!(item, V::Missing) {
                if logical {
                    0.
                } else {
                    f64::NAN
                }
            } else {
                f(item.text()?)
            };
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
    if name == "strcat" && args.iter().any(|a| matches!(a, V::Strings(..))) {
        let mut data = args.to_vec();
        for arg in &mut data {
            if let V::Strings(r, c, v) = arg {
                *arg = V::Cells(*r, *c, std::mem::take(v));
            }
        }
        let V::Cells(r, c, v) = concatenate(&data)? else {
            unreachable!()
        };
        return Ok(V::Strings(r, c, v));
    }
    let string = matches!(args.first(), Some(V::Strings(..)));
    let mut normalized;
    let args = if args.iter().any(|x| matches!(x, V::Strings(1, 1, _))) {
        normalized = args.to_vec();
        for (i, arg) in normalized.iter_mut().enumerate() {
            if i > 0 || matches!(name, "split" | "sprintf" | "strfind" | "replace" | "strrep") {
                arg.as_char_option();
            }
        }
        &normalized[..]
    } else {
        args
    };
    let value = call_text(name, args)?;
    Ok(match (string, name, value) {
        (true, "split", V::Cells(r, c, v)) => V::Strings(r, c, v),
        (true, "join" | "strjoin" | "sprintf" | "strrep" | "replace", v @ V::Text(_)) => {
            V::Strings(1, 1, vec![v])
        }
        (_, _, v) => v,
    })
}

fn call_text(name: &str, args: &[V]) -> Result<V> {
    match (name, args) {
        ("extractBefore" | "extractAfter", [x, V::Text(sep)]) if !sep.is_empty() => {
            transform(x, |s| {
                s.split_once(sep.as_str())
                    .map_or_else(String::new, |(before, after)| {
                        if name == "extractBefore" {
                            before.to_owned()
                        } else {
                            after.to_owned()
                        }
                    })
            })
        }
        ("strcat", _) => concatenate(args),
        ("str2double", [x]) => measure(x, false, |s| s.trim().parse::<f64>().unwrap_or(f64::NAN)),
        ("strjoin" | "join", [V::Strings(r, c, items) | V::Cells(r, c, items), tail @ ..])
            if *r == 1 || *c == 1 =>
        {
            let delim = match tail {
                [] => " ",
                [V::Text(s)] => s,
                _ => return Err("Séparateur texte attendu".into()),
            };
            let mut out = String::new();
            for (i, item) in items.iter().enumerate() {
                let s = item.text()?;
                let sep = if i == 0 { "" } else { delim };
                if out.len() + s.len() + sep.len() > 2 * MAX {
                    return Err("Texte trop long".into());
                }
                out.push_str(sep);
                out.push_str(s);
            }
            let value = V::Text(out);
            Ok(if name == "join" && matches!(args[0], V::Cells(..)) {
                V::Cells(1, 1, vec![value])
            } else {
                value
            })
        }
        ("split", [V::Text(_), V::Text(_)]) => {
            let mut params = args.to_vec();
            params.push(V::Text("CollapseDelimiters".into()));
            params.push(V::Num(M::scalar(0.).typed(true)));
            let mut result = split(&params, 1)?;
            let V::Cells(_, n, parts) = result.remove(0) else {
                unreachable!()
            };
            Ok(V::Cells(n, 1, parts))
        }
        ("sprintf", [V::Text(fmt), values @ ..]) => format_text(fmt, values),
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
        ("strcmp" | "strcmpi", [pattern, V::Cells(..) | V::Strings(..)]) => {
            compare(name, &args[1], pattern.text()?, name == "strcmpi")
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

// Character vectors are trimmed before concatenation. Elements inside cell
// arrays preserve their trailing whitespace, including scalar cell expansion.
fn concatenate(args: &[V]) -> Result<V> {
    if args.is_empty() {
        return Err("strcat attend au moins un texte".into());
    }
    let mut shape = None;
    let mut cells = false;
    for arg in args {
        match arg {
            V::Text(_) => (),
            V::Cells(r, c, data) => {
                cells = true;
                if data.len() != 1 {
                    if shape.is_some_and(|s| s != (*r, *c)) {
                        return Err("strcat : dimensions incompatibles".into());
                    }
                    shape = Some((*r, *c));
                }
            }
            _ => return Err("strcat : texte ou cellules de texte attendus".into()),
        }
    }
    let (r, c) = shape.unwrap_or((1, 1));
    let mut budget = 2 * MAX;
    let mut join = |i: usize| -> Result<V> {
        let mut text = String::new();
        for arg in args {
            let part = match arg {
                V::Text(s) => s.trim_end_matches([' ', '\n', '\r', '\t', '\x0b', '\x0c']),
                V::Cells(_, _, entries) => {
                    entries[if entries.len() == 1 { 0 } else { i }].text()?
                }
                _ => unreachable!(),
            };
            budget = budget
                .checked_sub(part.len())
                .ok_or("strcat : texte trop long")?;
            text.push_str(part);
        }
        Ok(V::Text(text))
    };
    if !cells {
        return join(0);
    }
    if r * c > crate::value::MAX_CELLS || (r * c).saturating_mul(args.len()) > MAX {
        return Err("strcat : trop de cellules".into());
    }
    Ok(V::Cells(r, c, (0..r * c).map(join).collect::<Result<_>>()?))
}

pub(super) fn split(args: &[V], nout: usize) -> Result<Vec<V>> {
    let Some((V::Text(text), rest)) = args.split_first() else {
        return Err("strsplit attend un vecteur de caractères".into());
    };
    if !(1..=2).contains(&nout) {
        return Err("strsplit : une ou deux sorties".into());
    }
    let mut separators = Vec::new();
    let options = match rest {
        [] => rest,
        [V::Text(s), tail @ ..] => {
            separators.push(s.as_str());
            tail
        }
        [V::Cells(_, _, data), tail @ ..] if !data.is_empty() => {
            for v in data {
                separators.push(v.text()?);
            }
            tail
        }
        _ => return Err("strsplit : délimiteur texte attendu".into()),
    };
    if separators.len() > 64 || separators.iter().any(|s| s.is_empty()) {
        return Err("strsplit : fournir de 1 à 64 délimiteurs non vides".into());
    }
    let mut collapse = true;
    for pair in options.chunks(2) {
        match pair {
            [V::Text(key), V::Num(m)]
                if key.eq_ignore_ascii_case("CollapseDelimiters") && m.logical =>
            {
                collapse = m.number()? != 0.
            }
            [V::Text(key), V::Text(s)]
                if key.eq_ignore_ascii_case("DelimiterType")
                    && s.eq_ignore_ascii_case("Simple") => {}
            _ => return Err("strsplit : option non prise en charge".into()),
        }
    }
    let mut fields = Vec::new();
    let mut hits = Vec::new();
    let mut at = 0;
    let mut cursor = 0;
    let mut last = None;
    let mut budget = 16 * MAX;
    while at < text.len() {
        let tail = &text[at..];
        let first = tail.chars().next().unwrap();
        let mut width = 0;
        if separators.is_empty() {
            if first.is_whitespace() {
                width = first.len_utf8();
            }
        } else {
            for s in &separators {
                if tail.as_bytes()[0] != s.as_bytes()[0] {
                    continue;
                }
                budget = budget
                    .checked_sub(s.len())
                    .ok_or("strsplit : recherche trop longue")?;
                if tail.starts_with(s) {
                    width = s.len();
                    break;
                }
            }
        }
        if width == 0 {
            at += first.len_utf8();
            continue;
        }
        if !(collapse && last.is_some() && cursor == at) {
            if fields.len() + 1 >= crate::value::MAX_CELLS {
                return Err("strsplit : trop de champs".into());
            }
            if let Some(start) = last {
                if nout == 2 {
                    hits.push(V::Text(text[start..cursor].to_owned()));
                }
            }
            fields.push(V::Text(text[cursor..at].to_owned()));
            last = Some(at);
        }
        at += width;
        cursor = at;
    }
    fields.push(V::Text(text[cursor..].to_owned()));
    let mut result = vec![V::Cells(1, fields.len(), fields)];
    if nout == 2 {
        if let Some(start) = last {
            hits.push(V::Text(text[start..cursor].to_owned()));
        }
        result.push(V::Cells(1, hits.len(), hits));
    }
    Ok(result)
}

// Deliberately bounded subset. Never interpret a user format as a native
// format string or cast non-integral values for a decimal conversion.
pub(super) fn format_text(fmt: &str, values: &[V]) -> Result<V> {
    let mut args = values.iter();
    let mut out = String::new();
    let mut chars = fmt.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push(match chars.next() {
                Some('n') => '\n',
                Some('t') => '\t',
                Some('r') => '\r',
                Some('\\') => '\\',
                _ => return Err("Échappement non pris en charge".into()),
            }),
            '%' if chars.peek() == Some(&'%') => {
                chars.next();
                out.push('%');
            }
            '%' => {
                let mut precision = None;
                if chars.peek() == Some(&'.') {
                    chars.next();
                    let mut n = chars
                        .next()
                        .and_then(|x| x.to_digit(10))
                        .ok_or("Précision attendue")?;
                    while let Some(d) = chars.peek().and_then(|x| x.to_digit(10)) {
                        n = 10 * n + d;
                        if n > 16 {
                            return Err("Précision maximale 16".into());
                        }
                        chars.next();
                    }
                    precision = Some(n as usize);
                }
                let arg = args.next().ok_or("Valeur manquante pour sprintf")?;
                match chars.next() {
                    Some('s') if precision.is_none() => out.push_str(arg.text()?),
                    Some('d') if precision.is_none() => {
                        let x = arg.clone().number()?;
                        if x.fract() != 0. {
                            return Err("Entier attendu pour %d".into());
                        }
                        out.push_str(&format!("{:.0}", x + 0.));
                    }
                    Some('f') => {
                        let x = arg.clone().number()?;
                        if !x.is_finite() {
                            return Err("Nombre fini attendu".into());
                        }
                        out.push_str(&format!("{:.*}", precision.unwrap_or(6), x));
                    }
                    _ => return Err("Format sprintf non pris en charge".into()),
                }
            }
            _ => out.push(c),
        }
        if out.len() > 2 * MAX {
            return Err("Texte trop long".into());
        }
    }
    if args.next().is_some() {
        return Err("Répétition de format non prise en charge".into());
    }
    Ok(V::Text(out))
}
