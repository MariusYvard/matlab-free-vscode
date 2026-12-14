mod functions;
use crate::{
    matrix::{self, Matrix as M, MAX, Z},
    value::{self, check, Data as V, MAX_CELLS},
    Result, Workspace,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Debug)]
struct Token<'a> {
    s: &'a str,
    line: usize,
    space: bool,
}

fn lex(mut src: &str) -> Result<Vec<Token<'_>>> {
    let mut out: Vec<Token> = vec![];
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
                    || out
                        .last()
                        .is_none_or(|t| matches!(t.s, "(" | "{" | "[" | "," | ";" | "=" | "\n")));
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
            Some(".*" | "./" | ".\\" | ".^" | ".'" | "==" | "~=" | "<=" | ">=")
        ) {
            n = 2
        } else if !b"\n'+-*/\\^:()[]{}.;,=<>".contains(&c) {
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
    inputs: Vec<&'a str>,
    outputs: Vec<&'a str>,
    start: usize,
    stop: usize,
}

struct Parser<'a> {
    functions: BTreeMap<&'a str, Function<'a>>,
    missing: Option<String>,
    calls: usize,
    returning: bool,
    t: Vec<Token<'a>>,
    at: usize,
    depth: usize,
    end: Option<usize>,
    steps: usize,
    vars: &'a mut Workspace,
    text: String,
    plots: Vec<Value>,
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
        loop {
            if args.len() == 64 {
                return Err("64 arguments maximum".into());
            }
            args.push(self.expr(0, false)?);
            if !self.take(",") {
                break;
            }
        }
        self.expect(")")?;
        Ok(args)
    }
    fn indices(&mut self, n: usize) -> Result<(Vec<usize>, usize, usize)> {
        if self.take(":") {
            return Ok(((0..n).collect(), n, 1));
        }
        let old = self.end.replace(n);
        let ix = self.expr(0, false)?.matrix()?;
        self.end = old;
        let ids = ix
            .data
            .iter()
            .map(|&v| {
                if v.im != 0. {
                    return Err("Indice complexe interdit".into());
                }
                let k = matrix::count(v.re)?;
                if k > n {
                    Err(format!("Indice {k} hors limites (1 à {n})"))
                } else {
                    Ok(k - 1)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((ids, ix.rows, ix.cols))
    }
    fn index(&mut self, a: V, brace: bool) -> Result<V> {
        let (r, c) = a.shape();
        let (rows, cols, ids) = self.offsets(r, c, brace)?;
        match a {
            V::Num(m) if !brace => Ok(V::Num(M::new(rows, cols, |r, c| {
                m.data[ids[c * rows + r]]
            })?)),
            V::Cells(_, _, cells) if brace && ids.len() == 1 => Ok(cells[ids[0]].clone()),
            V::Cells(_, _, cells) if !brace && ids.len() <= MAX_CELLS => {
                let mut weight = 0;
                let mut result = Vec::new();
                for i in ids {
                    weight += cells[i].weight(0)?;
                    if weight > 2 * MAX {
                        return Err("Sélection trop grande".into());
                    }
                    result.push(cells[i].clone())
                }
                Ok(V::Cells(rows, cols, result))
            }
            _ => Err("Indexation incompatible. Les accolades extraient une cellule.".into()),
        }
    }

    fn offsets(
        &mut self,
        rows: usize,
        cols: usize,
        brace: bool,
    ) -> Result<(usize, usize, Vec<usize>)> {
        let mut level = 0;
        if rows == 0 || cols == 0 {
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
        let (r, mut nr, mut nc) = self.indices(if two { rows } else { rows * cols })?;
        let out = if two {
            self.expect(",")?;
            let (c, _, _) = self.indices(cols)?;
            if r.len() > MAX / c.len() {
                return Err("Trop d’indices".into());
            }
            let ids = c
                .iter()
                .flat_map(|j| r.iter().map(move |i| j * rows + i))
                .collect();
            (r.len(), c.len(), ids)
        } else {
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
    fn literal(&mut self) -> Result<M> {
        let mut all = None;
        loop {
            let mut row = self.expr(0, true)?.matrix()?;
            while self.take(",")
                || self.t[self.at].space && !matches!(self.peek(), "" | "]" | ";" | "\n")
            {
                row = M::join(row, self.expr(0, true)?.matrix()?, false)?;
            }
            all = Some(if let Some(prev) = all {
                M::join(prev, row, true)?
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
                let item = self.expr(0, true)?;
                weight += item.weight(0)?;
                if items.len() >= MAX_CELLS || weight > 2 * MAX {
                    return Err("Tableau de cellules trop grand".into());
                }
                items.push(item);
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

    fn expr(&mut self, min: u8, block: bool) -> Result<V> {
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
            "[" => V::Num(self.literal()?),
            "{" => self.cells()?,
            "-" => V::scalar(-1.).binary(".*", self.expr(6, block)?)?,
            "+" => self.expr(6, block)?,
            "end" if self.end.is_some() => V::scalar(self.end.unwrap() as f64),
            _ if s.len() >= 2 && s.starts_with(['\'', '"']) => {
                let quote = &s[..1];
                V::Text(s[1..s.len() - 1].replace(&quote.repeat(2), quote))
            }
            _ if self.vars.contains_key(s) => self.vars[s].clone(),
            _ if valid_name(s) && self.take("(") => {
                let args = self.args()?;
                self.invoke(s, args, 1)?.remove(0)
            }
            "pi" => V::scalar(std::f64::consts::PI),
            "true" => V::scalar(1.),
            "false" => V::scalar(0.),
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
                a = a.field(name)?.clone();
                continue;
            }
            if matches!(op, "(" | "{") && !(block && self.t[self.at].space) {
                self.next();
                a = self.index(a, op == "{")?;
                continue;
            }
            let prec = match op {
                "==" | "~=" | "<" | ">" | "<=" | ">=" => 1,
                ":" => 2,
                "+" | "-" => 4,
                "*" | "/" | "\\" | ".*" | "./" | ".\\" => 5,
                "^" | ".^" => 7,
                "'" | ".'" => 8,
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
            if prec == 8 {
                a = value::call(if op == "'" { "ctranspose" } else { "transpose" }, vec![a])?;
                continue;
            }
            let b = self.expr(prec + 1, block)?;
            if op == ":" {
                let x = a.number()?;
                let (step, y) = if self.take(":") {
                    (b.number()?, self.expr(3, block)?.number()?)
                } else {
                    (1., b.number()?)
                };
                let len = (y - x) / step;
                if !len.is_finite() || !(0.0..MAX as f64).contains(&len) {
                    return Err("Intervalle vide, invalide ou trop grand".into());
                }
                let n = (len + 4. * f64::EPSILON * len).floor() as usize + 1;
                a = V::Num(M::new(1, n, |_, j| x + j as f64 * step)?);
            } else {
                a = a.binary(op, b)?
            }
        }
        self.depth -= 1;
        Ok(a)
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
            let V::Record(map) = slot else {
                return Err("Structure attendue".into());
            };
            return self.set(map.entry(name.into()).or_insert(V::Empty), depth + 1);
        }
        let brace = self.take("{");
        if !brace {
            self.expect("(")?
        }
        let (r, c) = slot.shape();
        let (nr, nc, ix) = self.offsets(r, c, brace)?;
        match slot {
            V::Cells(_, _, cells) if brace && ix.len() == 1 => {
                self.set(&mut cells[ix[0]], depth + 1)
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
            V::Num(m) if !brace => {
                self.expect("=")?;
                let value = self.expr(0, false)?.matrix()?;
                if value.data.len() != 1
                    && (value.data.len() != ix.len()
                        || (nr > 1 && nc > 1 && (value.rows != nr || value.cols != nc)))
                {
                    return Err("Dimensions incompatibles pour l’affectation".into());
                }
                for (i, pos) in ix.into_iter().enumerate() {
                    m.data[pos] = value.data[i % value.data.len()]
                }
                Ok(())
            }
            _ => Err("Cible d’affectation incompatible".into()),
        }
    }

    // Only structural keywords outside expressions delimit control flow.
    fn bounds(&self) -> Result<(Option<usize>, usize)> {
        let mut nested = 0;
        let mut brackets = 0;
        let mut alternative: Option<usize> = None;
        for (i, token) in self.t.iter().enumerate().skip(self.at) {
            match token.s {
                "(" | "[" | "{" => brackets += 1,
                ")" | "]" | "}" => brackets -= 1,
                _ if brackets != 0 => continue,
                "if" | "for" | "while" => nested += 1,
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
                self.block(depth + 1, alt.unwrap_or(end))?;
                if keyword == "while" && !self.returning {
                    continue;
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

    fn block(&mut self, depth: usize, stop: usize) -> Result<()> {
        if depth > 16 {
            return Err("Trop de boucles imbriquées".into());
        }
        loop {
            while matches!(self.peek(), ";" | "," | "\n") {
                self.next();
            }
            if self.at == stop || self.returning {
                return Ok(());
            }
            if self.at > stop || self.peek().is_empty() {
                return Err("Bloc incorrect".into());
            }
            self.steps += 1;
            if self.steps > 100_000 || self.text.len() > 256_000 {
                return Err("Budget de calcul ou de sortie dépassé".into());
            }
            if self.calls > 0 && self.take("return") {
                self.returning = true;
                return Ok(());
            }
            if matches!(self.peek(), "if" | "while") {
                let keyword = self.next();
                self.conditional(keyword, depth)?;
            } else if self.take("for") {
                let id = self.next();
                if !valid_name(id) {
                    return Err("Nom de boucle invalide".into());
                }
                self.expect("=")?;
                let range = self.expr(0, false)?.matrix()?;
                if range.rows != 1
                    || range.cols > 10_000
                    || !matches!(self.peek(), "\n" | "," | ";")
                {
                    return Err(
                        "Boucle sur un vecteur ligne de 10 000 valeurs maximum attendue".into(),
                    );
                }
                let start = self.at;
                let (alt, end) = self.bounds()?;
                if alt.is_some() {
                    return Err("else inattendu".into());
                }
                for x in range.data {
                    self.at = start;
                    self.vars.insert(id.to_string(), V::scalar(x));
                    check(self.vars)?;
                    self.block(depth + 1, end)?;
                    if self.returning {
                        break;
                    }
                }
                self.at = end + 1;
            } else if self.take("clear") {
                self.take("all");
                self.vars.clear()
            } else if matches!(self.peek(), "disp" | "plot") && self.t[self.at + 1].s == "(" {
                let cmd = self.next();
                self.next();
                let mut args = self.args()?;
                match (cmd, args.len()) {
                    ("disp", 1) => self.text.push_str(&args[0].display()),
                    ("plot", 1 | 2) => {
                        let y = args.pop().unwrap().matrix()?;
                        let x = if args.is_empty() {
                            M::new(1, y.data.len(), |_, j| (j + 1) as f64)?
                        } else {
                            args.remove(0).matrix()?
                        };
                        if self.plots.len() >= 8
                            || x.data.len() != y.data.len()
                            || x.data.len() > 20000
                            || x.rows.min(x.cols) != 1
                            || y.rows.min(y.cols) != 1
                            || x.data
                                .iter()
                                .chain(&y.data)
                                .any(|v| !v.is_finite() || v.im != 0.)
                        {
                            return Err("plot attend des vecteurs finis de même longueur (20 000 points, 8 figures maximum)".into());
                        }
                        self.plots
                            .push(json!({"x":x.real_data()?,"y":y.real_data()?}));
                    }
                    _ => return Err(format!("Arguments de {cmd} non pris en charge")),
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
            } else if self.assignment() {
                if self.peek() == "[" {
                    self.multi()?;
                } else {
                    let id = self.ident()?;
                    let mut value = if self.peek() == "=" {
                        V::Empty
                    } else {
                        self.vars.get(id).cloned().unwrap_or(V::Empty)
                    };
                    self.set(&mut value, 0)?;
                    if self.peek() != ";" {
                        self.text.push_str(&format!("{id} =\n{}", value.display()))
                    }
                    self.vars.insert(id.to_string(), value);
                    check(self.vars)?;
                }
            } else {
                let value = self.expr(0, false)?;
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
pub fn run(src: &str, vars: &mut Workspace, files: &BTreeMap<String, String>) -> Result<Value> {
    let mut p = Parser {
        t: lex(src.trim_start_matches('\u{feff}'))?,
        functions: BTreeMap::new(),
        missing: None,
        calls: 0,
        returning: false,
        at: 0,
        depth: 0,
        end: None,
        steps: 0,
        vars,
        text: String::new(),
        plots: Vec::new(),
    };
    let stop = p.definitions()?;
    // Append only validated function bodies. Their token indices share the same
    // table as local functions, but script execution still stops at the original boundary.
    for (name, src) in files {
        let mut tokens = lex(src.trim_start_matches('\u{feff}'))?;
        let initial = tokens.iter().position(|t| t.s != "\n").unwrap_or(0);
        if tokens[initial].s != "function" || !valid_name(name) {
            return Err(format!("{name}.m : fichier de fonction attendu"));
        }
        if p.t.len() + tokens.len() > 100_000 {
            return Err("Projet trop grand".into());
        }
        let start = p.t.len();
        p.t.append(&mut tokens);
        p.read_definitions(start + initial)
            .map_err(|e| format!("{name}.m — {e}"))?;
        if !p
            .functions
            .get(name.as_str())
            .is_some_and(|f| f.start >= start)
        {
            return Err(format!("Fonction {name} absente de {name}.m"));
        }
    }
    p.at = 0;
    if let Err(e) = p.block(0, stop) {
        if let Some(name) = p.missing {
            return Ok(
                json!({"missing":name,"error":format!("Ligne {} — {e}",p.t[p.at.saturating_sub(1)].line)}),
            );
        }
        return Err(format!("Ligne {} — {e}", p.t[p.at.saturating_sub(1)].line));
    }
    Ok(json!({"text":p.text,"plots":p.plots}))
}
