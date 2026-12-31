pub(crate) mod analysis;
mod arguments;
mod bytecode;
mod charts;
mod classes;
mod commands;
mod functions;
mod handles;
mod object_arrays;
pub(crate) mod prepared;
mod reductions;
pub(crate) mod references;
mod reorder;
mod science;
mod selection;
mod sorting;
mod switch;
mod text;
pub(crate) mod uniform;
mod validation;
use crate::{
    matrix::{self, Matrix as M, MAX, Z},
    value::{self, check, Data as V, MAX_CELLS},
    Result, Workspace,
};
use classes::Class;
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
struct Token<'a> {
    s: &'a str,
    line: usize,
    space: bool,
}

fn lex(mut src: &str) -> Result<Vec<Token<'_>>> {
    let original = src;
    // One allocation for small selections. Keep the reservation bounded for
    // large scripts, including mostly comments and multiline string data.
    let mut out: Vec<Token> = Vec::with_capacity(src.len().min(64));
    let mut line = 1;
    let mut space = false;
    while !src.is_empty() {
        let x = src.as_bytes();
        let c = x[0];
        let mut n = 1;
        if matches!(c, b' ' | b'\t' | b'\r') {
            space = true;
            src = &src[1..];
            continue;
        }
        if src.starts_with("%{")
            && src.split('\n').next().unwrap().trim_end() == "%{"
            && original[..original.len() - src.len()]
                .rsplit('\n')
                .next()
                .unwrap()
                .trim()
                .is_empty()
        {
            // Delimiters must be alone on their physical line. Do not tokenize
            // disabled code, including unmatched quotes and block keywords.
            let opening = line;
            let mut depth = 1;
            loop {
                let newline = src
                    .find('\n')
                    .ok_or_else(|| format!("Ligne {opening} — commentaire de bloc non terminé"))?;
                src = &src[newline + 1..];
                line += 1;
                let row = src.split('\n').next().unwrap();
                match row.trim() {
                    "%{" => depth += 1,
                    "%}" => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    src = &src[row.len()..];
                    break;
                }
            }
            continue;
        }
        if c == b'%' || src.starts_with("...") {
            let continuation = c != b'%';
            src = &src[src.find('\n').unwrap_or(src.len())..];
            if continuation && !src.is_empty() {
                src = &src[1..];
                line += 1;
                space = true
            }
            continue;
        }
        let quote = c == b'"'
            || c == b'\''
                && (space
                    || out.last().is_none_or(|t| {
                        matches!(
                            t.s,
                            "(" | "{"
                                | "["
                                | ","
                                | ";"
                                | "="
                                | "\n"
                                | "=="
                                | "~="
                                | "<"
                                | ">"
                                | "<="
                                | ">="
                        )
                    }));
        if quote {
            loop {
                if n == x.len() || x[n] == b'\n' {
                    return Err(format!("Ligne {line} — texte non terminé"));
                }
                if x[n] == c {
                    n += 1;
                    if x.get(n) != Some(&c) {
                        break;
                    }
                }
                n += 1
            }
        } else if c.is_ascii_alphabetic() {
            while n < x.len() && (x[n].is_ascii_alphanumeric() || x[n] == b'_') {
                n += 1
            }
        } else if c.is_ascii_digit() || c == b'.' && x.get(1).is_some_and(u8::is_ascii_digit) {
            while n < x.len() && x[n].is_ascii_digit() {
                n += 1
            }
            if c != b'.'
                && x.get(n) == Some(&b'.')
                && !matches!(x.get(n + 1), Some(b'*' | b'/' | b'^' | b'\'' | b'\\'))
            {
                n += 1;
                while n < x.len() && x[n].is_ascii_digit() {
                    n += 1
                }
            }
            if matches!(x.get(n), Some(b'e' | b'E')) {
                n += 1;
                if matches!(x.get(n), Some(b'+' | b'-')) {
                    n += 1
                }
                while n < x.len() && x[n].is_ascii_digit() {
                    n += 1
                }
            }
            if matches!(x.get(n), Some(b'i' | b'j')) {
                n += 1
            }
        } else if matches!(
            src.get(..2),
            Some("&&" | "||" | ".*" | "./" | ".\\" | ".^" | ".'" | "==" | "~=" | "<=" | ">=")
        ) {
            n = 2
        } else if !b"\n'+-*/\\^:()[]{}.;,=<>~&|@?".contains(&c) {
            return Err(format!(
                "Ligne {line} — caractère non pris en charge : {}",
                src.chars().next().unwrap()
            ));
        }
        out.push(Token {
            s: &src[..n],
            line,
            space,
        });
        if out.len() > 100_000 {
            return Err("Script trop long".into());
        }
        space = false;
        if c == b'\n' {
            line += 1
        }
        src = &src[n..]
    }
    out.push(Token {
        s: "",
        line,
        space: false,
    });
    Ok(out)
}

#[derive(Clone)]
struct Function<'a> {
    name: &'a str,
    owner: Option<&'a str>,
    accessor: Option<(&'a str, bool)>,
    inputs: Vec<&'a str>,
    outputs: Vec<&'a str>,
    contracts: Option<std::sync::Arc<arguments::Signature<'a>>>,
    start: usize,
    stop: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum LoopFlow {
    Break,
    Continue,
}

struct Parser<'a> {
    record_call: Option<usize>,
    method: Option<&'a str>,
    grants: Vec<Vec<String>>,
    references: &'a mut references::Store,
    owner: Option<&'a str>,
    accessor: Option<(&'a str, bool)>,
    // Loaded file token spans. Only the VS Code resolver opts into private scopes.
    sources: Vec<(usize, usize, &'a str)>,
    public_routes: Option<&'a str>,
    imports: Vec<String>,
    cache: &'a mut crate::cache::Cache,
    classes: BTreeMap<&'a str, Class<'a>>,
    loops: usize,
    flow: Option<LoopFlow>,
    functions: BTreeMap<&'a str, Function<'a>>,
    mex: BTreeMap<String, crate::kernel::Mex>,
    missing: Option<String>,
    calls: usize,
    arity: (usize, usize),
    returning: bool,
    t: Vec<Token<'a>>,
    at: usize,
    depth: usize,
    end: Option<usize>,
    steps: usize,
    vars: &'a mut Workspace,
    text: String,
    plots: Vec<crate::plot_frame::Plot>,
    layout: Option<[usize; 3]>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a str {
        self.t[self.at].s
    }
    fn next(&mut self) -> &'a str {
        let s = self.peek();
        if !s.is_empty() {
            self.at += 1
        }
        s
    }
    fn take(&mut self, s: &str) -> bool {
        if self.peek() == s {
            self.next();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, s: &str) -> Result<()> {
        if self.take(s) {
            Ok(())
        } else {
            Err(format!("« {s} » attendu près de « {} »", self.peek()))
        }
    }
    fn args(&mut self) -> Result<Vec<V>> {
        let mut args = vec![];
        if self.take(")") {
            return Ok(args);
        }
        let mut named = false;
        loop {
            if valid_name(self.peek()) && self.t[self.at + 1].s == "=" {
                if args.len() > 62 {
                    return Err("64 arguments maximum".into());
                }
                named = true;
                args.push(V::Text(self.next().to_string()));
                self.expect("=")?;
                args.push(self.expr(0, false)?);
            } else if named {
                return Err("Option nom=valeur attendue après la première option nommée".into());
            } else if let Some(value) = self.expression(0, false, false, Some((64, &mut args)))? {
                if args.len() == 64 {
                    return Err("64 arguments maximum".into());
                }
                args.push(value);
            }
            if !self.take(",") {
                break;
            }
        }
        self.expect(")")?;
        Ok(args)
    }
    fn indices_with_append(
        &mut self,
        n: usize,
        append: bool,
    ) -> Result<(Vec<usize>, usize, usize)> {
        self.indices_with_limit(n, if append { MAX_CELLS } else { n })
    }
    fn indices_with_limit(&mut self, n: usize, limit: usize) -> Result<(Vec<usize>, usize, usize)> {
        if self.take(":") {
            if n > MAX {
                return Err("Trop d’indices".into());
            }
            return Ok(((0..n).collect(), n, 1));
        }
        let old = self.end.replace(n);
        let ix = self.expr(0, false)?.matrix()?;
        self.end = old;
        if ix.logical {
            let ids: Vec<_> = ix
                .data
                .iter()
                .enumerate()
                .filter_map(|(i, z)| (*z != Z::default()).then_some(i))
                .collect();
            if ids.last().is_some_and(|&i| i >= n) {
                return Err("Masque logique hors limites".into());
            }
            return Ok((ids, 0, 0));
        }
        let ids = ix
            .data
            .iter()
            .map(|&v| {
                if v.im != 0. {
                    return Err("Indice complexe interdit".into());
                }
                if v.re.fract() != 0. || v.re < 1. {
                    return Err("Indice entier positif attendu".into());
                }
                let k = v.re as usize;
                if k > limit {
                    Err(format!("Indice {k} hors limites (1 à {n})"))
                } else {
                    Ok(k - 1)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((ids, ix.rows, ix.cols))
    }
    fn list_end(&self, block: bool) -> Result<()> {
        if matches!(self.peek(), "," | ")" | "}" | "]" | ";" | "\n")
            || block && self.t[self.at].space
        {
            Ok(())
        } else {
            Err("Une liste doit occuper une position d’argument entière".into())
        }
    }

    fn cell_list_indices(&mut self, r: usize, c: usize) -> Result<Vec<usize>> {
        if (r == 0 || c == 0) && self.take(":") {
            self.expect("}")?;
            return Ok(vec![]);
        }
        Ok(self.offsets(r, c, true, None)?.2)
    }

    fn index(&mut self, a: V, brace: bool) -> Result<V> {
        if let V::Integer(k, v) = a {
            return k.wrap(self.index(*v, brace)?);
        }
        if let V::Tensor(d, m) = a {
            if brace {
                return Err("Accolades réservées aux cellules".into());
            }
            return self.selection(&d)?.read(m);
        }
        if !brace {
            if let V::Num(m) = a {
                return self.selection(&[m.rows, m.cols])?.read(m);
            }
        }
        let (r, c) = a.shape();
        let (rows, cols, ids) = self.offsets(r, c, brace, None)?;
        if a.object() && !brace {
            return a.select_objects(rows, cols, &ids);
        }
        match a {
            V::Record(_) if !brace && ids.len() == 1 => Ok(a),
            V::Records(_, _, records) if !brace && !ids.is_empty() && ids.len() <= MAX_CELLS => {
                if ids.len() == 1 {
                    return Ok(V::Record(records[ids[0]].clone()));
                }
                let mut items = vec![];
                let mut weight = 0;
                for i in ids {
                    let rec = &records[i];
                    for v in rec.values() {
                        weight += 8 + v.weight(0)?
                    }
                    if weight > 2 * MAX {
                        return Err("Sélection trop grande".into());
                    }
                    items.push(rec.clone())
                }
                Ok(V::Records(rows, cols, items))
            }
            V::Sparse(s) if !brace && !ids.is_empty() => crate::sparse::make(
                "sparse",
                vec![V::Num(
                    M::new(rows, cols, |i, j| s.get(ids[i + j * rows]))?.typed(s.logical),
                )],
            ),
            V::Sparse(_) if !brace && ids.is_empty() => Ok(V::Empty),
            V::Cells(_, _, cells) | V::Strings(_, _, cells) if brace && ids.len() == 1 => {
                Ok(cells[ids[0]].clone())
            }
            V::Strings(_, _, ref cells) | V::Cells(_, _, ref cells)
                if !brace && ids.len() <= MAX_CELLS =>
            {
                let string = matches!(a, V::Strings(..));
                let mut weight = 0;
                let mut result = Vec::new();
                for i in ids {
                    weight += cells[i].weight(0)?;
                    if weight > 2 * MAX {
                        return Err("Sélection trop grande".into());
                    }
                    result.push(cells[i].clone())
                }
                Ok(if string {
                    V::Strings(rows, cols, result)
                } else {
                    V::Cells(rows, cols, result)
                })
            }
            _ => Err("Indexation incompatible. Les accolades extraient une cellule.".into()),
        }
    }

    fn offsets(
        &mut self,
        rows: usize,
        cols: usize,
        brace: bool,
        growth: Option<&mut (usize, usize)>,
    ) -> Result<(usize, usize, Vec<usize>)> {
        let mut level = 0;
        let empty = rows == 0 || cols == 0;
        if empty && !(brace && growth.is_some()) {
            return Err("Tableau vide".into());
        }
        let mut two = false;
        for token in &self.t[self.at..] {
            match token.s {
                "(" | "[" | "{" => level += 1,
                ")" | "}" if level == 0 => break,
                ")" | "]" | "}" => level -= 1,
                "," if level == 0 => {
                    two = true;
                    break;
                }
                _ => {}
            }
        }
        let colon = self.peek() == ":";
        let (r, mut nr, mut nc) = self.indices_with_append(
            if two { rows } else { rows * cols },
            growth.is_some() && (two || empty || rows == 1 || cols == 1),
        )?;
        let out = if two {
            self.expect(",")?;
            let (c, _, _) = self.indices_with_append(cols, growth.is_some())?;
            let stride = if let Some(shape) = growth {
                shape.0 = rows.max(r.iter().max().map_or(0, |i| i + 1));
                shape.1 = cols.max(c.iter().max().map_or(0, |i| i + 1));
                if shape.0.saturating_mul(shape.1) > MAX_CELLS {
                    return Err("Tableau trop grand".into());
                }
                shape.0
            } else {
                rows
            };
            if r.len().saturating_mul(c.len()) > MAX {
                return Err("Trop d’indices".into());
            }
            let ids = c
                .iter()
                .flat_map(|j| r.iter().map(move |i| j * stride + i))
                .collect();
            (r.len(), c.len(), ids)
        } else {
            if let Some(shape) = growth {
                let count = r.iter().max().map_or(0, |i| i + 1);
                if empty {
                    *shape = (1, count);
                } else if rows == 1 {
                    shape.1 = cols.max(count)
                } else if cols == 1 {
                    shape.0 = rows.max(count)
                }
            }
            if nr == 0 && nc == 0 {
                nr = r.len();
                nc = 1;
            }
            if !colon && (nr == 1 || nc == 1) {
                if rows == 1 {
                    nr = 1;
                    nc = r.len()
                } else if cols == 1 {
                    nr = r.len();
                    nc = 1
                }
            }
            (nr, nc, r)
        };
        self.expect(if brace { "}" } else { ")" })?;
        Ok(out)
    }
    // Read a rectangular literal in one pass. On expressions, signed terms
    // or ambiguous separators, the normal parser still owns the entire block.
    fn numeric_literal(&self) -> Option<(M, usize)> {
        let mut i = self.at;
        let mut values = Vec::new();
        let mut cols = 0;
        let mut row_start = 0;
        loop {
            let item = self.t.get(i)?.s;
            if !matches!(item.as_bytes().first(), Some(b'0'..=b'9' | b'.')) {
                return None;
            }
            let number = match item.as_bytes() {
                &[digit @ b'0'..=b'9'] => f64::from(digit - b'0'),
                _ => item.parse::<f64>().ok()?,
            };
            values.push(number);
            if values.len() > MAX {
                return None;
            }
            i += 1;
            let separator = self.t.get(i)?;
            match separator.s {
                "," => i += 1,
                ";" | "\n" | "]" => {
                    let width = values.len() - row_start;
                    if cols == 0 {
                        cols = width;
                    }
                    if width != cols {
                        return None;
                    }
                    if separator.s == "]" {
                        let m =
                            M::new(values.len() / cols, cols, |r, c| values[r * cols + c]).ok()?;
                        return Some((m, i + 1));
                    }
                    row_start = values.len();
                    i += 1;
                }
                _ if separator.space => {}
                _ => return None,
            }
        }
    }

    fn literal(&mut self) -> Result<V> {
        if let Some((matrix, end)) = self.numeric_literal() {
            self.at = end;
            return Ok(V::Num(matrix));
        }
        let mut all = None;
        loop {
            let mut row = self.expr(0, true)?;
            while self.take(",")
                || self.t[self.at].space && !matches!(self.peek(), "" | "]" | ";" | "\n")
            {
                row = text::join_literal(row, self.expr(0, true)?, false)?;
            }
            all = Some(if let Some(prev) = all {
                text::join_literal(prev, row, true)?
            } else {
                row
            });
            if self.take("]") {
                break;
            }
            if !self.take(";") {
                self.expect("\n")?
            }
            while self.take("\n") {}
            if self.take("]") {
                break;
            }
        }
        Ok(all.unwrap())
    }
    fn cells(&mut self) -> Result<V> {
        let mut items = Vec::new();
        let mut rows = 0;
        let mut cols = 0;
        let mut weight = 0;
        if self.take("}") {
            return Ok(V::Cells(0, 0, items));
        }
        loop {
            let before = items.len();
            loop {
                let offset = items.len();
                if let Some(item) =
                    self.expression(0, true, false, Some((MAX_CELLS, &mut items)))?
                {
                    items.push(item);
                }
                for item in &items[offset..] {
                    weight += item.weight(0)?;
                }
                if items.len() > MAX_CELLS || weight > 2 * MAX {
                    return Err("Tableau de cellules trop grand".into());
                }
                if !self.take(",")
                    && (!self.t[self.at].space || matches!(self.peek(), ";" | "\n" | "}"))
                {
                    break;
                }
            }
            if rows == 0 {
                cols = items.len()
            }
            if items.len() - before != cols {
                return Err("Lignes de cellules incompatibles".into());
            }
            rows += 1;
            if self.take("}") {
                break;
            }
            if !self.take(";") {
                self.expect("\n")?
            }
            while self.take("\n") {}
        }
        let mut column_major = vec![V::Empty; items.len()];
        for (i, v) in items.into_iter().enumerate() {
            column_major[(i % cols) * rows + i / cols] = v
        }
        Ok(V::Cells(rows, cols, column_major))
    }

    fn qualified(&mut self, first: &str) -> Result<String> {
        let mut name = first.to_owned();
        let mut depth = 0;
        while self.take(".") {
            depth += 1;
            if depth > 4 {
                return Err("Quatre niveaux de package maximum".into());
            }
            name.push('.');
            name.push_str(self.ident()?);
        }
        Ok(name)
    }

    fn leading_imports(&mut self) -> Result<usize> {
        while self.take("\n") {}
        while self.peek() == "import"
            && self
                .t
                .get(self.at + 1)
                .is_some_and(|t| t.space && valid_name(t.s))
        {
            self.next();
            let first = self.ident()?;
            let mut full = self.qualified(first)?;
            let wildcard = self.take(".*");
            if wildcard {
                if full.split('.').count() > 4
                    || self.imports.iter().filter(|s| s.ends_with(".*")).count() >= 8
                {
                    return Err("Limite de huit imports génériques sur quatre niveaux".into());
                }
                full.push_str(".*");
            } else if !full.contains('.') {
                return Err("Un nom de fonction qualifié est attendu".into());
            }
            let leaf = full.rsplit('.').next();
            if self.imports.len() >= 32
                || self
                    .imports
                    .iter()
                    .any(|s| s == &full || (!wildcard && s.rsplit('.').next() == leaf))
            {
                return Err("Import ambigu ou limite de 32 imports atteinte".into());
            }
            self.imports.push(full);
            self.take(";");
            if self.peek() != "" && self.peek() != "\n" {
                return Err("Un import explicite par ligne est attendu".into());
            }
            while self.take("\n") {}
        }
        Ok(self.at)
    }

    // VS Code enumerates names only, in a trusted project. Store the inventory
    // in the project frame so replay uses the original binding decisions.
    fn expand_imports(&mut self) -> Result<Option<Output>> {
        let packages: Vec<_> = self
            .imports
            .iter()
            .filter_map(|s| s.strip_suffix(".*"))
            .collect();
        if packages.is_empty() {
            return Ok(None);
        }
        let Some(routes) = self.public_routes else {
            return Ok(Some(Output::Missing {
                missing: format!("*{}", packages.join(",")),
                error: "Import générique réservé aux projets locaux de confiance".into(),
            }));
        };
        let mut expanded = Vec::new();
        for full in routes.lines().filter_map(|s| s.strip_prefix('*')) {
            let Some((package, leaf)) = full.rsplit_once('.') else {
                return Err("Import générique invalide".into());
            };
            if !packages.contains(&package) || !valid_name(leaf) || expanded.len() >= 256 {
                return Err("Inventaire d’imports invalide ou trop grand".into());
            }
            if !self
                .imports
                .iter()
                .any(|s| s.rsplit('.').next() == Some(leaf))
            {
                expanded.push(full.to_owned());
            }
        }
        self.imports.retain(|s| !s.ends_with(".*"));
        self.imports.extend(expanded);
        Ok(None)
    }

    fn expr(&mut self, min: u8, block: bool) -> Result<V> {
        self.expression(min, block, false, None)?
            .ok_or_else(|| "Valeur attendue".into())
    }

    // Only a standalone call may omit the result. Resolve the receiver once,
    // including subscripts and getters with possible side effects.
    fn expression(
        &mut self,
        min: u8,
        block: bool,
        statement: bool,
        mut expansion: Option<(usize, &mut Vec<V>)>,
    ) -> Result<Option<V>> {
        self.depth += 1;
        if self.depth > 64 {
            return Err("Expression trop imbriquée".into());
        }
        let s = self.next();
        let mut a = match s {
            "(" => {
                let v = self.expr(0, false)?;
                self.expect(")")?;
                v
            }
            "[" if self.take("]") => V::Empty,
            "[" => self.literal()?,
            "{" => self.cells()?,
            "@" => self.handle()?,
            "~" => {
                let arg = self.expr(10, block)?;
                if arg.object() {
                    self.operator("not", vec![arg])?
                } else {
                    value::call("not", vec![arg])?
                }
            }
            "-" => {
                let arg = self.expr(10, block)?;
                if arg.object() {
                    self.operator("uminus", vec![arg])?
                } else if matches!(arg, V::Sparse(_)) {
                    arg.binary("*", V::scalar(-1.))?
                } else {
                    let mut m = arg.matrix()?;
                    for v in &mut m.data {
                        *v = -*v;
                    }
                    V::Num(m.typed(false))
                }
            }
            "+" => {
                let arg = self.expr(10, block)?;
                if arg.object() {
                    self.operator("uplus", vec![arg])?
                } else {
                    arg
                }
            }
            "end" if self.end.is_some() => V::scalar(self.end.unwrap() as f64),
            _ if s.len() >= 2 && s.starts_with(['\'', '"']) => V::quoted(s),
            _ if valid_name(s) && self.peek() == "@" => {
                let mut values = self.super_method(s, (!statement).then_some(1))?;
                if values.is_empty() {
                    self.depth -= 1;
                    return Ok(None);
                }
                values.remove(0)
            }
            _ if self.vars.contains_key(s) => self.vars[s].clone(),
            _ if self.peek() == "." && valid_name(s) => {
                let name = self.qualified(s)?;
                if self.take("(") {
                    let args = self.args()?;
                    self.invoke(&name, args, 1)?.remove(0)
                } else {
                    self.constant(&name)?
                }
            }
            _ if valid_name(s) && self.take("(") => {
                let direct = self.at == 4 && self.depth == 1;
                let args = self.args()?;
                if direct {
                    if let Some(slot) = self.record_call {
                        self.prepare_call(slot, &args);
                    }
                }
                // A standalone variadic call sees nargout == 0. Only an
                // actually assigned first output may replace ans. In a
                // larger expression (f(x)+1, for example), request one.
                if statement
                    && matches!(self.peek(), "" | ";" | "," | "\n")
                    && self
                        .functions
                        .get(s)
                        .is_some_and(|f| f.outputs.last() == Some(&"varargout"))
                {
                    let result = self.invoke(s, args, 0)?.into_iter().next();
                    self.depth -= 1;
                    return Ok(result);
                }
                if statement {
                    if let Some(obj) = args
                        .first()
                        .filter(|v| v.object() && self.classes.contains_key(v.kind()))
                    {
                        if let Some(method) = self
                            .lookup_method(obj.kind(), s, false)?
                            .filter(|m| m.outputs.is_empty())
                        {
                            self.check_instance(obj)?;
                            self.execute_function(s, method, args, 0, None)?;
                            self.depth -= 1;
                            return Ok(None);
                        }
                    }
                }
                self.invoke(s, args, 1)?.remove(0)
            }
            "rand" if !self.functions.contains_key("rand") => {
                self.invoke("rand", vec![], 1)?.remove(0)
            }
            "missing" => V::Missing,
            "pi" => V::scalar(std::f64::consts::PI),
            "eps" => V::scalar(f64::EPSILON),
            "true" => V::boolean(true),
            "false" => V::boolean(false),
            "NaN" | "nan" => V::scalar(f64::NAN),
            "Inf" | "inf" => V::scalar(f64::INFINITY),
            "i" | "j" => V::scalar(Z::i()),
            _ if s.ends_with(['i', 'j']) && s.len() > 1 => V::scalar(Z::new(
                0.,
                s[..s.len() - 1]
                    .parse()
                    .map_err(|_| format!("Variable inconnue : {s}"))?,
            )),
            _ => V::scalar(
                s.parse::<f64>()
                    .map_err(|_| format!("Expression ou variable inconnue : « {s} »"))?,
            ),
        };
        loop {
            let op = self.peek();
            if self.take(".") {
                let name = self.next();
                if a.object() {
                    a = if name != "isvalid" && self.has_property(&a, name)? {
                        match a {
                            V::Objects(_, _, items) if expansion.is_some() => {
                                let (limit, out) = expansion.unwrap();
                                self.list_end(block)?;
                                if items.len() + out.len() > limit {
                                    return Err(format!("Limite de {limit} valeurs après développement de la liste de propriétés"));
                                }
                                let mut weight = 0;
                                for item in items {
                                    let v = self.read_property(item, name)?;
                                    weight += v.weight(0)?;
                                    if weight > 2 * MAX {
                                        return Err("Liste de propriétés trop grande".into());
                                    }
                                    out.push(v);
                                }
                                self.depth -= 1;
                                return Ok(None);
                            }
                            V::Objects(_, _, items) if block => self.object_list(items, name)?,
                            V::Objects(..) => {
                                return Err(format!(
                                "Encadrez la liste de propriétés par des crochets · [obj.{name}]"
                            ))
                            }
                            _ => self.read_property(a, name)?,
                        }
                    } else {
                        let mut values = self.call_member(a, name, (!statement).then_some(1))?;
                        if values.is_empty() {
                            self.depth -= 1;
                            return Ok(None);
                        }
                        values.remove(0)
                    };
                    continue;
                }
                a = a.field(name)?.clone();
                continue;
            }
            if matches!(op, "(" | "{") && !(block && self.t[self.at].space) {
                self.next();
                a = match a {
                    V::Cells(r, c, items) if op == "{" && (expansion.is_some() || block) => {
                        let ids = self.cell_list_indices(r, c)?;
                        if ids.len() == 1 {
                            items[ids[0]].clone()
                        } else {
                            self.list_end(block)?;
                            let mut values = Vec::new();
                            let (limit, out) = if let Some((limit, out)) = expansion.as_mut() {
                                (*limit, &mut **out)
                            } else {
                                (MAX_CELLS, &mut values)
                            };
                            if ids.len() + out.len() > limit {
                                return Err(format!("Limite de {limit} valeurs après développement de la liste de cellules"));
                            }
                            let mut weight = 0;
                            for i in ids {
                                let v = &items[i];
                                weight += v.weight(0)?;
                                if weight > 2 * MAX {
                                    return Err("Liste de cellules trop grande".into());
                                }
                                out.push(v.clone());
                            }
                            if expansion.is_some() {
                                self.depth -= 1;
                                return Ok(None);
                            }
                            Self::combine_list(values)?
                        }
                    }
                    V::Handle(h) if op == "(" => {
                        let args = self.args()?;
                        self.apply(&h, args)?
                    }
                    _ => self.index(a, op == "{")?,
                };
                continue;
            }
            let prec = match op {
                "||" => 1,
                "&&" => 2,
                "|" => 3,
                "&" => 4,
                "==" | "~=" | "<" | ">" | "<=" | ">=" => 5,
                ":" => 6,
                "+" | "-" => 8,
                "*" | "/" | "\\" | ".*" | "./" | ".\\" => 9,
                "^" | ".^" => 11,
                "'" | ".'" => 12,
                _ => break,
            };
            if prec < min
                || block
                    && self.t[self.at].space
                    && matches!(op, "+" | "-")
                    && !self.t[self.at + 1].space
            {
                break;
            }
            self.next();
            if prec == 12 {
                let key = if op == "'" { "ctranspose" } else { "transpose" };
                a = if a.object() {
                    self.operator(key, vec![a])?
                } else {
                    value::call(key, vec![a])?
                };
                continue;
            }
            if matches!(op, "&&" | "||") {
                let left = a.number()? != 0.;
                if left == (op == "||") {
                    self.skip_operand(op)?;
                    a = V::boolean(left);
                } else {
                    a = V::boolean(self.expr(prec + 1, block)?.number()? != 0.);
                }
                continue;
            }
            let b = self.expr(prec + 1, block)?;
            if op == ":" {
                let x = a.number()?;
                let (step, y) = if self.take(":") {
                    (b.number()?, self.expr(7, block)?.number()?)
                } else {
                    (1., b.number()?)
                };
                let len = (y - x) / step;
                if !len.is_finite() || len >= MAX as f64 || !step.is_finite() {
                    return Err("Intervalle invalide ou trop grand".into());
                }
                if len < 0. {
                    a = V::EmptyRow;
                    continue;
                }
                let n = (len + 4. * f64::EPSILON * len).floor() as usize + 1;
                a = V::Num(self.cache.grid(x, step, n)?);
            } else {
                a = if a.object() || b.object() {
                    self.operator(op, vec![a, b])?
                } else if matches!(a, V::Strings(..)) || matches!(b, V::Strings(..)) {
                    text::binary(a, op, b)?
                } else if matches!((&a, &b), (V::Text(_), V::Text(_)))
                    && matches!(op, "==" | "~=" | "<" | ">" | "<=" | ">=")
                {
                    text::compare_chars(a.text()?, op, b.text()?)?
                } else if matches!(op, "/" | "\\") {
                    self.division(a, op, b)?
                } else {
                    self.cache.binary(a, op, b)?
                }
            }
        }
        self.depth -= 1;
        Ok(Some(a))
    }

    fn division(&mut self, a: V, op: &str, b: V) -> Result<V> {
        let right = op == "/";
        let (V::Num(x), V::Num(y)) = (&a, &b) else {
            return self.cache.binary(a, op, b);
        };
        let coeff = if right { y } else { x };
        if coeff.rows != coeff.cols || coeff.rows <= 1 {
            return self.cache.binary(a, op, b);
        }
        // A singular factor is never cached. Replay that rare path with
        // explicit IEEE substitution and emit the warning on every call.
        if !right && crate::cache::Cache::cacheable_system(x, y) {
            match self.cache.binary(a.clone(), op, b.clone()) {
                Err(e) if e == "Matrice singulière" => {}
                Ok(value) => {
                    if let Some(id) = self.cache.division_warning() {
                        self.text.push_str(&format!("Warning: {id}\n"));
                    }
                    return Ok(value);
                }
                Err(e) => return Err(e),
            }
        }
        let (coeff, rhs) = if right { (b, a) } else { (a, b) };
        let (answer, warning) = coeff.matrix()?.square_division(rhs.matrix()?, right)?;
        if let Some(id) = warning {
            self.text.push_str(&format!("Warning: {id}\n"));
        }
        Ok(V::Num(answer))
    }

    // A skipped short-circuit operand must not resolve variables or call functions.
    fn skip_operand(&mut self, op: &str) -> Result<()> {
        let start = self.at;
        let mut closing = vec![];
        loop {
            let t = self.peek();
            if t.is_empty()
                || closing.is_empty()
                    && (matches!(t, ";" | "," | "\n" | ")" | "]" | "}" | "||")
                        || t == "&&" && op == "&&")
            {
                break;
            }
            match t {
                "(" => closing.push(")"),
                "[" => closing.push("]"),
                "{" => closing.push("}"),
                ")" | "]" | "}" if closing.pop() != Some(t) => {
                    return Err("Délimiteur inattendu".into())
                }
                _ => {}
            }
            self.next();
        }
        if self.at == start || !closing.is_empty() {
            return Err("Opérande logique incomplet".into());
        }
        Ok(())
    }

    fn assignment(&self) -> bool {
        if !valid_name(self.peek()) && self.peek() != "[" {
            return false;
        }
        let mut depth = 0;
        for token in &self.t[self.at..] {
            match token.s {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                "=" if depth == 0 => return true,
                "" | "\n" | ";" | "," if depth == 0 => break,
                _ => {}
            }
        }
        false
    }

    fn record_set(&mut self, slot: &mut V, depth: usize) -> Result<()> {
        let (r, c) = slot.shape();
        let old = self.end.replace(r * c);
        let mut i = matrix::count(self.expr(0, false)?.number()?)? - 1;
        self.end = old;
        let mut initial = (1, i + 1);
        let mut two = false;
        if self.take(",") {
            two = true;
            let j = matrix::count(self.expr(0, false)?.number()?)? - 1;
            if matches!(slot, V::Empty) {
                if i + 1 > MAX_CELLS / (j + 1) {
                    return Err("Tableau d’objets trop grand".into());
                }
                initial = (i + 1, j + 1);
                i = initial.0 * initial.1 - 1;
            } else if i >= r || j >= c {
                return Err("Indice hors tableau de structures".into());
            } else {
                i += r * j;
            }
        }
        self.expect(")")?;
        if i >= MAX_CELLS || r > 1 && i >= r * c {
            return Err("Indice de structure hors limites".into());
        }
        let mut records = match std::mem::replace(slot, V::Empty) {
            V::Empty => vec![],
            V::Record(rec) => vec![rec],
            V::Records(_, _, rows) => rows,
            _ => unreachable!(),
        };
        let mut item = V::Record(records.get(i).cloned().unwrap_or_default());
        self.set(&mut item, depth + 1)?;
        if item.object() && records.is_empty() && !matches!(item, V::Objects(..)) {
            let mut items = vec![V::Empty; i];
            items.push(item);
            *slot = self.fill_objects(initial, items)?;
            return Ok(());
        }
        if records.is_empty() {
            // First indexed write to a previously undefined numeric variable.
            // RHS is evaluated once, before committing the new array.
            if let V::Num(ref x) = item {
                if x.data.len() != 1 {
                    return Err("Affectation scalaire attendue".into());
                }
                let mut m = M::new(initial.0, initial.1, |_, _| 0.)?.typed(x.logical);
                m.single = x.single;
                m.data.as_mut_slice()[i] = x.data[0];
                *slot = V::Num(m);
                return Ok(());
            }
            if two {
                return Err("Indice hors tableau de structures".into());
            }
        }
        let V::Record(mut item) = item else {
            return Err("Structure attendue".into());
        };
        let count = records.len().max(i + 1);
        let mut keys = std::collections::BTreeSet::new();
        if let Some(first) = records.first() {
            keys.extend(first.keys().cloned())
        }
        keys.extend(item.keys().cloned());
        if keys.len() > 256 || count * keys.len() > 2 * MAX / 8 {
            return Err("Trop de champs".into());
        }
        records.resize_with(count, Workspace::new);
        for key in keys {
            item.entry(key.clone()).or_insert(V::Empty);
            for rec in &mut records {
                rec.entry(key.clone()).or_insert(V::Empty);
            }
        }
        records[i] = item;
        *slot = if count == 1 {
            V::Record(records.remove(0))
        } else {
            V::Records(r.max(1), count / r.max(1), records)
        };
        Ok(())
    }

    // Both scalar and list assignments prepare a private copy. The caller
    // only commits it after all indices and RHS values have been checked.
    fn cell_targets(&mut self, slot: &mut V, limit: usize) -> Result<Vec<usize>> {
        let (r, c) = slot.shape();
        let mut shape = (r, c);
        let (_, _, ids) = self.offsets(r, c, true, Some(&mut shape))?;
        if ids.is_empty() || ids.len() > limit {
            return Err(format!(
                "Entre 1 et {limit} cellules attendues entre accolades"
            ));
        }
        let (rows, cols) = shape;
        let len = rows.saturating_mul(cols);
        if len > MAX_CELLS || ids.iter().any(|&i| i >= len) {
            return Err("Indice de cellule hors limites".into());
        }
        if matches!(slot, V::Empty) {
            *slot = V::Cells(0, 0, vec![]);
        }
        let V::Cells(height, width, cells) = slot else {
            return Err("Tableau de cellules attendu".into());
        };
        if len > cells.len() {
            cells.resize(len, V::Empty);
            // Growing the leading dimension changes every subsequent
            // column offset. Move backwards to preserve unread values.
            if rows > r && r != 0 {
                for j in (1..c).rev() {
                    for i in (0..r).rev() {
                        cells.swap(j * r + i, j * rows + i);
                    }
                }
            }
            (*height, *width) = shape;
        }
        Ok(ids)
    }

    fn set(&mut self, slot: &mut V, depth: usize) -> Result<()> {
        if depth > 16 {
            return Err("Affectation trop imbriquée".into());
        }
        if self.take("=") {
            *slot = self.expr(0, false)?;
            return Ok(());
        }
        if self.take(".") {
            let name = self.ident()?;
            if matches!(slot, V::Empty) {
                *slot = V::Record(Workspace::new())
            }
            if matches!(slot, V::Object(..) | V::Reference(..)) {
                return self.write_property(slot, name, depth + 1);
            }
            let V::Record(map) = slot else {
                return Err("Structure attendue".into());
            };
            return self.set(map.entry(name.into()).or_insert(V::Empty), depth + 1);
        }
        let brace = self.take("{");
        if !brace {
            self.expect("(")?
        }
        if !brace {
            if slot.object() {
                return self.object_set(slot, depth);
            }
            if let V::Num(m) = slot {
                let (selection, rhs) = self.numeric_update(&[m.rows, m.cols], m.logical)?;
                selection.apply(m, rhs);
                return Ok(());
            }
            if let V::Tensor(d, m) = slot {
                let (selection, rhs) = self.numeric_update(d, m.logical)?;
                selection.apply(m, rhs);
                return Ok(());
            }
            if matches!(slot, V::Empty | V::Record(_) | V::Records(..)) {
                return self.record_set(slot, depth);
            }
        }
        let (r, c) = slot.shape();
        if brace {
            let index = self.cell_targets(slot, 1)?[0];
            let V::Cells(.., cells) = slot else {
                unreachable!()
            };
            return self.set(&mut cells[index], depth + 1);
        }
        let (_, _, ix) = self.offsets(r, c, brace, None)?;
        match slot {
            V::Strings(_, _, items) if !brace && ix.len() == 1 => {
                self.expect("=")?;
                let value = self.expr(0, false)?;
                items[ix[0]] = match value {
                    V::Missing => V::Missing,
                    V::Strings(1, 1, mut v) => v.remove(0),
                    v => V::Text(v.text()?.into()),
                };
                Ok(())
            }
            V::Cells(_, _, cells) if !brace => {
                self.expect("=")?;
                let V::Cells(_, _, values) = self.expr(0, false)? else {
                    return Err("Cellules attendues".into());
                };
                if values.len() != ix.len() {
                    return Err("Nombre de cellules incompatible".into());
                }
                for (i, v) in ix.into_iter().zip(values) {
                    cells[i] = v
                }
                Ok(())
            }
            _ => Err("Cible d’affectation incompatible".into()),
        }
    }

    // Only structural keywords outside expressions delimit control flow.
    fn bounds(&self) -> Result<(Option<usize>, usize)> {
        self.block_bounds(false)
    }

    fn block_bounds(&self, file_function: bool) -> Result<(Option<usize>, usize)> {
        let mut nested = 0;
        let mut brackets = 0;
        let mut alternative: Option<usize> = None;
        for (i, token) in self.t.iter().enumerate().skip(self.at) {
            match token.s {
                "" if file_function && nested == 0 && brackets == 0 => return Ok((alternative, i)),
                "" => break,
                "(" | "[" | "{" => brackets += 1,
                ")" | "]" | "}" => brackets -= 1,
                _ if brackets != 0 => continue,
                "if" | "for" | "while" | "switch" => nested += 1,
                "function" => return Err("Fonction imbriquée ou end manquant".into()),
                "end" if nested == 0 => return Ok((alternative, i)),
                "end" => nested -= 1,
                "else" | "elseif" if nested == 0 => {
                    if let Some(first) = alternative {
                        if self.t[first].s == "else" {
                            return Err("Branche après else".into());
                        }
                    } else {
                        alternative = Some(i)
                    }
                }
                _ => {}
            }
        }
        Err("end manquant".into())
    }

    fn conditional(&mut self, keyword: &str, depth: usize) -> Result<()> {
        let start = self.at;
        let (alt, end) = self.bounds()?;
        if keyword == "while" && alt.is_some() {
            return Err("else inattendu".into());
        }
        for _ in 0..10_000 {
            self.at = start;
            let cond = self.expr(0, false)?.number()?;
            if !matches!(self.peek(), "\n" | ";" | ",") {
                return Err("Séparateur attendu après la condition".into());
            }
            if cond != 0.0 {
                if keyword == "while" {
                    if self.loop_body(depth, end)? {
                        continue;
                    }
                } else {
                    self.block(depth + 1, alt.unwrap_or(end))?;
                }
            } else if let Some(i) = alt {
                self.at = i + 1;
                if self.t[i].s == "elseif" {
                    if depth >= 16 {
                        return Err("Trop de branches elseif".into());
                    }
                    return self.conditional("if", depth + 1);
                }
                self.block(depth + 1, end)?;
            }
            self.at = end + 1;
            return Ok(());
        }
        Err("Limite de 10 000 tours de boucle atteinte".into())
    }

    // A branch propagates loop control. Only the nearest loop consumes it.
    fn loop_body(&mut self, depth: usize, end: usize) -> Result<bool> {
        self.loops += 1;
        let result = self.block(depth + 1, end);
        self.loops -= 1;
        result?;
        Ok(self.flow.take() != Some(LoopFlow::Break) && !self.returning)
    }

    fn block(&mut self, depth: usize, stop: usize) -> Result<()> {
        if depth > 16 {
            return Err("Trop de boucles imbriquées".into());
        }
        loop {
            while matches!(self.peek(), ";" | "," | "\n") {
                self.next();
            }
            if self.at == stop || self.returning || self.flow.is_some() {
                return Ok(());
            }
            if self.at > stop || self.peek().is_empty() {
                return Err("Bloc incorrect".into());
            }
            self.steps += 1;
            if self.steps > 100_000 || self.text.len() > 256_000 {
                return Err("Budget de calcul ou de sortie dépassé".into());
            }
            if matches!(self.peek(), "break" | "continue") {
                if self.loops == 0 {
                    return Err(format!("{} hors boucle", self.peek()));
                }
                self.flow = Some(if self.next() == "break" {
                    LoopFlow::Break
                } else {
                    LoopFlow::Continue
                });
                return Ok(());
            }
            if self.take("return") {
                if !matches!(self.peek(), "" | ";" | "," | "\n") {
                    return Err("Séparateur attendu après return".into());
                }
                self.returning = true;
                return Ok(());
            }
            if matches!(self.peek(), "if" | "while") {
                let keyword = self.next();
                self.conditional(keyword, depth)?;
            } else if self.take("switch") {
                self.switch_block(depth, stop)?;
            } else if matches!(self.peek(), "case" | "otherwise") {
                return Err(format!("{} hors switch", self.peek()));
            } else if self.take("for") {
                let id = self.next();
                if !valid_name(id) {
                    return Err("Nom de boucle invalide".into());
                }
                self.expect("=")?;
                let range = self.expr(0, false)?;
                let (rows, cols) = range.shape();
                if cols > 10_000 || !matches!(self.peek(), "\n" | "," | ";") {
                    return Err("Boucle de 10 000 colonnes maximum attendue".into());
                }
                let start = self.at;
                let (alt, end) = self.bounds()?;
                if alt.is_some() {
                    return Err("else inattendu".into());
                }
                if let V::Num(m) = &range {
                    if self.recurrence(id, m, end, depth)? {
                        self.at = end + 1;
                        continue;
                    }
                }
                let run_column = |parser: &mut Self, value: V| -> Result<bool> {
                    parser.at = start;
                    parser.vars.insert(id.to_string(), value);
                    check(parser.vars)?;
                    parser.loop_body(depth, end)
                };
                if range.object() {
                    for column in range.objects().chunks(rows) {
                        if !run_column(self, V::object_array(rows, 1, column.to_vec())?)? {
                            break;
                        }
                    }
                } else if let V::Text(text) = range {
                    for ch in text.chars() {
                        if !run_column(self, V::Text(ch.into()))? {
                            break;
                        }
                    }
                } else {
                    for k in 0..cols {
                        let span = k * rows..(k + 1) * rows;
                        let column = match &range {
                            V::Num(m) | V::Tensor(_, m) => {
                                let col = if rows == 1 {
                                    M::scalar(m.data[k])
                                } else {
                                    M::new(rows, 1, |r, _| m.data[k * rows + r])?
                                };
                                V::Num(col.typed(m.logical).precision(m.single))
                            }
                            V::Cells(.., v) => V::Cells(rows, 1, v[span].to_vec()),
                            V::Strings(.., v) => V::Strings(rows, 1, v[span].to_vec()),
                            V::Records(.., v) if rows == 1 => V::Record(v[k].clone()),
                            V::Records(.., v) => V::Records(rows, 1, v[span].to_vec()),
                            V::Record(_) | V::Handle(_) | V::Missing => range.clone(),
                            _ => return Err("Type de colonne non pris en charge dans for".into()),
                        };
                        if !run_column(self, column)? {
                            break;
                        }
                    }
                }
                self.at = end + 1;
            } else if self.session_command()? {
                // A command consumes its operands but leaves the separator.
            } else if self.take("clear") {
                if self.take("all") || !valid_name(self.peek()) {
                    *self.cache = Default::default();
                    self.vars.clear()
                } else {
                    while valid_name(self.peek()) {
                        let name = self.next();
                        self.vars.remove(name);
                    }
                }
            } else if self.peek() == "assert"
                && self.t[self.at + 1].s == "("
                && !self.vars.contains_key("assert")
                && !self.functions.contains_key("assert")
            {
                self.next();
                self.next();
                let args = self.args()?;
                let (condition, message) = match args.as_slice() {
                    [condition] => (condition, "Échec de l’assertion".to_string()),
                    [condition, message] => (condition, message.text()?.to_owned()),
                    [condition, id, message, values @ ..]
                        if id.text()?.contains(':') && !id.text()?.contains('%') =>
                    {
                        let description = if values.is_empty() {
                            message.text()?.to_owned()
                        } else {
                            text::format_text(message.text()?, values)?
                                .text()?
                                .to_owned()
                        };
                        (condition, format!("{} — {}", id.text()?, description))
                    }
                    [condition, message, values @ ..] => (
                        condition,
                        text::format_text(message.text()?, values)?
                            .text()?
                            .to_owned(),
                    ),
                    _ => return Err("assert attend une condition et un message facultatif".into()),
                };
                let V::Num(m) = condition else {
                    return Err("Condition logique scalaire attendue".into());
                };
                if !m.logical || m.data.len() != 1 {
                    return Err("Condition logique scalaire attendue".into());
                }
                if m.data[0].re == 0. {
                    return Err(message);
                }
            } else if matches!(self.peek(), "bode" | "nyquist")
                && !self.functions.contains_key(self.peek())
                && self.t[self.at + 1].s == "("
            {
                let cmd = self.next();
                self.next();
                let args = self.args()?;
                let plots = crate::control::plots(cmd, args)?;
                if self.plots.len() + plots.len() > 8 {
                    return Err("Huit figures maximum".into());
                }
                self.plots
                    .extend(plots.into_iter().map(crate::plot_frame::Plot::from));
            } else if matches!(self.peek(), "step" | "impulse" | "lsim")
                && !self.functions.contains_key(self.peek())
                && self.t[self.at + 1].s == "("
            {
                let cmd = self.next();
                self.next();
                let args = self.args()?;
                if crate::control::multi(args.first()) {
                    let plots = crate::control::plots(cmd, args)?;
                    if self.plots.len() + plots.len() > 8 {
                        return Err("Huit figures maximum".into());
                    }
                    self.plots
                        .extend(plots.into_iter().map(crate::plot_frame::Plot::from));
                    continue;
                }
                let sampled = matches!(args.first(),Some(V::Record(r)) if r.get("Ts").is_some_and(|v|v.clone().number().unwrap_or(0.)>0.));
                let mut out = crate::control::call(cmd, args, 2)?;
                out.reverse();
                self.chart(if sampled { "stairs" } else { "plot" }, out)?;
                self.chart("xlabel", vec![V::Text("Temps (s)".into())])?;
            } else if matches!(
                self.peek(),
                "disp"
                    | "plot"
                    | "scatter"
                    | "mesh"
                    | "surf"
                    | "subplot"
                    | "quiver"
                    | "plot3"
                    | "scatter3"
                    | "bar"
                    | "stem"
                    | "errorbar"
                    | "stairs"
                    | "area"
                    | "histogram"
                    | "imagesc"
                    | "heatmap"
                    | "contour"
                    | "title"
                    | "xlabel"
                    | "ylabel"
                    | "zlabel"
            ) && self.t[self.at + 1].s == "("
            {
                let cmd = self.next();
                self.next();
                let args = self.args()?;
                if cmd == "disp" && args.len() == 1 {
                    self.text.push_str(&args[0].display())
                } else {
                    self.chart(cmd, args)?
                }
            } else if self
                .functions
                .get(self.peek())
                .is_some_and(|f| f.outputs.is_empty())
                && self.t[self.at + 1].s == "("
            {
                let name = self.next();
                self.next();
                let args = self.args()?;
                self.invoke(name, args, 0)?;
            } else if self.peek() == "delete"
                && self.t[self.at + 1].s == "("
                && !self.vars.contains_key("delete")
            {
                self.at += 2;
                let object = self.expr(0, false)?;
                self.expect(")")?;
                self.references.delete(&object)?;
            } else if self.assignment() {
                if self.peek() == "[" {
                    self.multi()?;
                } else {
                    let id = self.ident()?;
                    if let ("(", Some(value @ (V::Num(m) | V::Tensor(_, m)))) =
                        (self.peek(), self.vars.get(id))
                    {
                        // Resolve indices and RHS before borrowing the target
                        // mutably. Existing aliases detach once on first write.
                        let (dims, logical) = (value.dims(), m.logical);
                        self.next();
                        let (selection, rhs) = self.numeric_update(&dims, logical)?;
                        let Some(V::Num(m) | V::Tensor(_, m)) = self.vars.get_mut(id) else {
                            return Err("Cible d’affectation incompatible".into());
                        };
                        if selection.single_cell() {
                            self.cache.prepare_scalar_edit(m);
                        }
                        selection.apply(m, rhs);
                    } else {
                        let mut value = if self.peek() == "=" {
                            V::Empty
                        } else {
                            self.vars.get(id).cloned().unwrap_or(V::Empty)
                        };
                        self.set(&mut value, 0)?;
                        self.vars.insert(id.to_string(), value);
                    }
                    if self.peek() != ";" {
                        self.text
                            .push_str(&format!("{id} =\n{}", self.vars[id].display()))
                    }
                    check(self.vars)?;
                }
            } else if let Some(value) = self.expression(0, false, true, None)? {
                if self.peek() != ";" {
                    self.text.push_str(&format!("ans =\n{}", value.display()))
                }
                self.vars.insert("ans".into(), value);
                check(self.vars)?;
            }
            if !matches!(self.peek(), "" | ";" | "," | "\n") {
                return Err(format!("Séparateur attendu près de « {} »", self.peek()));
            }
        }
    }
}

pub fn valid_name(s: &str) -> bool {
    s.len() <= 63
        && s.starts_with(|c: char| c.is_ascii_alphabetic())
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
pub(crate) enum Output {
    Complete {
        text: String,
        plots: Vec<crate::plot_frame::Plot>,
    },
    Missing {
        missing: String,
        error: String,
    },
}
pub(crate) fn scoped(files: &BTreeMap<String, String>) -> bool {
    files
        .get(":")
        .is_some_and(|s| s.is_empty() || (s.len() <= 65536 && s.starts_with("v2\n")))
}

pub(crate) fn run(
    src: &str,
    vars: &mut Workspace,
    files: &BTreeMap<String, String>,
    cache: &mut crate::cache::Cache,
    references: &mut references::Store,
) -> Result<Output> {
    let (plan, record_call) = if files.is_empty() {
        cache.calls.lookup(src, vars)
    } else {
        (None, None)
    };
    let mut p = Parser {
        record_call,
        method: None,
        grants: Vec::new(),
        references,
        owner: None,
        accessor: None,
        sources: Vec::new(),
        public_routes: files.get(":").and_then(|s| s.strip_prefix("v2\n")),
        imports: Vec::new(),
        cache,
        t: if plan.is_some() {
            Vec::new()
        } else {
            lex(src.trim_start_matches('\u{feff}'))?
        },
        functions: BTreeMap::new(),
        classes: BTreeMap::new(),
        mex: BTreeMap::new(),
        missing: None,
        calls: 0,
        arity: (0, 0),
        loops: 0,
        flow: None,
        returning: false,
        at: 0,
        depth: 0,
        end: None,
        steps: 0,
        vars,
        text: String::new(),
        plots: Vec::new(),
        layout: None,
    };
    if let Some((call, args)) = plan {
        return p.run_prepared(&call, args);
    }
    let stop = p.definitions()?;
    let start_script = p.leading_imports()?;
    if !p.imports.is_empty() && !p.functions.is_empty() {
        return Err("Import dans un script avec fonctions locales non pris en charge".into());
    }
    if !p.imports.is_empty() {
        if let Some(request) = p.expand_imports()? {
            return Ok(request);
        }
    }
    // Append only validated function bodies. Their token indices share the same
    // table as local functions, but script execution still stops at the original boundary.
    let scoped = scoped(files);
    if scoped {
        p.sources.push((0, p.t.len(), ""));
    }
    for (name, src) in files {
        if scoped && name == ":" {
            continue;
        }
        if let Some(c) = src.strip_prefix("#mfv-mex-c\n") {
            if !valid_name(name) {
                return Err("Nom de passerelle invalide".into());
            }
            p.mex.insert(
                name.clone(),
                crate::kernel::Mex::parse(c).map_err(|e| format!("{name}.c · {e}"))?,
            );
            continue;
        }
        let mut tokens = lex(src.trim_start_matches('\u{feff}'))?;
        let initial = tokens.iter().position(|t| t.s != "\n").unwrap_or(0);
        let qualified = if scoped {
            name.rsplit_once(':')
                .map_or(name.as_str(), |(_, leaf)| leaf)
        } else {
            name.as_str()
        };
        let leaf = qualified.rsplit('.').next().unwrap();
        if !matches!(tokens[initial].s, "function" | "classdef")
            || qualified.split('.').count() > 5
            || !qualified.split('.').all(valid_name)
            || (qualified != name && tokens[initial].s == "classdef")
        {
            return Err(format!("{name}.m : fichier de fonction attendu"));
        }
        if p.t.len() + tokens.len() > 100_000 {
            return Err("Projet trop grand".into());
        }
        let start = p.t.len();
        p.t.append(&mut tokens);
        if scoped {
            p.sources.push((start, p.t.len(), name));
        }
        if p.t[start + initial].s == "classdef" {
            p.at = start + initial + 1;
            p.read_class(name).map_err(|e| format!("{name}.m — {e}"))?;
            continue;
        }
        // A qualified file never publishes its unqualified name. Two packages
        // may each contain gain.m, as may the caller's own directory.
        if leaf != name {
            let outer = std::mem::take(&mut p.functions);
            p.read_definitions(start + initial, true)
                .map_err(|e| format!("{name}.m — {e}"))?;
            let Some(f) = p.functions.remove(leaf) else {
                return Err(format!("Fonction {leaf} absente de {name}.m"));
            };
            if !p.functions.is_empty() {
                return Err(format!("{name}.m — fonction unique attendue"));
            }
            p.functions = outer;
            p.functions.insert(name, f);
            continue;
        }
        p.read_definitions(start + initial, true)
            .map_err(|e| format!("{name}.m — {e}"))?;
        if !p
            .functions
            .get(name.as_str())
            .is_some_and(|f| f.start >= start)
        {
            return Err(format!("Fonction {name} absente de {name}.m"));
        }
    }
    p.at = start_script;
    if let Err(e) = p.update_handles().and_then(|_| p.block(0, stop)) {
        if let Some(name) = p.missing {
            return Ok(Output::Missing {
                missing: name,
                error: format!("Ligne {} — {e}", p.t[p.at.saturating_sub(1)].line),
            });
        }
        return Err(format!("Ligne {} — {e}", p.t[p.at.saturating_sub(1)].line));
    }
    Ok(Output::Complete {
        text: p.text,
        plots: p.plots,
    })
}

// MATLAB find always enumerates nonzero elements in column order.
fn find(mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if !(1..=3).contains(&args.len()) || !(1..=3).contains(&nout) {
        return Err("Signature incorrecte pour find".into());
    }
    let last = if args.len() == 3 {
        match args[2].text()? {
            "first" => false,
            "last" => true,
            _ => return Err("Direction first ou last attendue".into()),
        }
    } else {
        false
    };
    let limit = if args.len() > 1 {
        let n = args[1].clone().number()?;
        if n == 0. {
            0
        } else {
            matrix::count(n)?
        }
    } else {
        MAX
    };
    if matches!(args[0], V::Empty) {
        return Ok(vec![V::Empty; nout]);
    }
    let m = args.remove(0);
    let rows = m.shape().0;
    let mut ids: Vec<_> = match &m {
        V::Sparse(s) => s.entries().map(|(i, j, _)| i + j * rows).collect(),
        V::Num(m) | V::Tensor(_, m) => m
            .data
            .iter()
            .enumerate()
            .filter_map(|(i, v)| (*v != Z::default()).then_some(i))
            .collect(),
        _ => return Err("Matrice numérique attendue".into()),
    };
    let logical = m.kind() == "logical";
    if last {
        ids.drain(..ids.len().saturating_sub(limit));
    } else {
        ids.truncate(limit)
    }
    if ids.is_empty() {
        return Ok(vec![V::Empty; nout]);
    }
    let (r, c) = if rows == 1 && !matches!(m, V::Tensor(..)) {
        (1, ids.len())
    } else {
        (ids.len(), 1)
    };
    (0..nout)
        .map(|k| {
            let result = M::new(r, c, |i, j| {
                let idx = ids[i + j * r];
                match k {
                    0 if nout == 1 => Z::from((idx + 1) as f64),
                    0 => Z::from((idx % rows + 1) as f64),
                    1 => Z::from((idx / rows + 1) as f64),
                    _ => match &m {
                        V::Sparse(s) => s.get(idx),
                        V::Num(m) | V::Tensor(_, m) => m.data[idx],
                        _ => unreachable!(),
                    },
                }
            })?;
            Ok(V::Num(result.typed(k == 2 && logical)))
        })
        .collect()
}
