use crate::{
    matrix::{self, Matrix as M, MAX},
    Result, Workspace,
};
use serde_json::{json, Value};

#[derive(Debug)]
struct Token<'a> {
    s: &'a str,
    line: usize,
    space: bool,
}

fn lex(mut src: &str) -> Result<Vec<Token<'_>>> {
    let mut out = vec![];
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
        if c.is_ascii_alphabetic() {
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
        } else if matches!(
            src.get(..2),
            Some(".*" | "./" | ".\\" | ".^" | ".'" | "==" | "~=" | "<=" | ">=")
        ) {
            n = 2
        } else if !b"\n'+-*/\\^:()[];,=<>".contains(&c) {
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

struct Parser<'a> {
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
    fn args(&mut self) -> Result<Vec<M>> {
        let mut args = vec![];
        loop {
            if args.len() == 3 {
                return Err("Trois arguments maximum".into());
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
        let ix = self.expr(0, false)?;
        self.end = old;
        let ids = ix
            .data
            .iter()
            .map(|&v| {
                let k = matrix::count(v)?;
                if k > n {
                    Err(format!("Indice {k} hors limites (1 à {n})"))
                } else {
                    Ok(k - 1)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((ids, ix.rows, ix.cols))
    }
    fn index(&mut self, a: M) -> Result<M> {
        let (rows, cols, ids) = self.offsets(a.rows, a.cols)?;
        M::new(rows, cols, |r, c| a.data[ids[c * rows + r]])
    }

    fn offsets(&mut self, rows: usize, cols: usize) -> Result<(usize, usize, Vec<usize>)> {
        let mut level = 0;
        let mut two = false;
        for token in &self.t[self.at..] {
            match token.s {
                "(" | "[" => level += 1,
                ")" if level == 0 => break,
                ")" | "]" => level -= 1,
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
        self.expect(")")?;
        Ok(out)
    }
    fn literal(&mut self) -> Result<M> {
        let mut all = None;
        loop {
            let mut row = self.expr(0, true)?;
            while self.take(",")
                || self.t[self.at].space && !matches!(self.peek(), "" | "]" | ";" | "\n")
            {
                row = M::join(row, self.expr(0, true)?, false)?;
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
    fn expr(&mut self, min: u8, block: bool) -> Result<M> {
        self.depth += 1;
        if self.depth > 64 {
            return Err("Expression trop imbriquée".into());
        }
        let s = self.next();
        let mut a = match s {
            "(" => {
                let m = self.expr(0, false)?;
                self.expect(")")?;
                m
            }
            "[" => self.literal()?,
            "-" => M::scalar(-1.).binary(".*", self.expr(6, block)?)?,
            "+" => self.expr(6, block)?,
            "end" if self.end.is_some() => M::scalar(self.end.unwrap() as f64),
            _ if self.take("(") => {
                if let Some(var) = self.vars.get(s) {
                    self.index(var.clone())?
                } else {
                    matrix::call(s, self.args()?)?
                }
            }
            _ if self.vars.contains_key(s) => self.vars[s].clone(),
            "pi" => M::scalar(std::f64::consts::PI),
            "true" => M::scalar(1.),
            "false" => M::scalar(0.),
            _ => M::scalar(
                s.parse()
                    .map_err(|_| format!("Expression ou variable inconnue : « {s} »"))?,
            ),
        };
        loop {
            let op = self.peek();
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
                a = a.transpose()?;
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
                a = M::new(1, n, |_, j| x + j as f64 * step)?;
            } else {
                a = a.binary(op, b)?
            }
        }
        self.depth -= 1;
        Ok(a)
    }

    fn assignment(&self) -> bool {
        if self.t[self.at + 1].s != "(" {
            return false;
        }
        let mut depth = 0;
        for i in self.at + 1..self.t.len() {
            match self.t[i].s {
                "(" => depth += 1,
                ")" => {
                    depth -= 1;
                    if depth == 0 {
                        return self.t[i + 1].s == "=";
                    }
                }
                "\n" | "" => break,
                _ => {}
            }
        }
        false
    }

    // Only structural keywords outside expressions delimit control flow.
    fn bounds(&self) -> Result<(Option<usize>, usize)> {
        let mut nested = 0;
        let mut brackets = 0;
        let mut alternative = None;
        for (i, token) in self.t.iter().enumerate().skip(self.at) {
            match token.s {
                "(" | "[" => brackets += 1,
                ")" | "]" => brackets -= 1,
                _ if brackets != 0 => continue,
                "if" | "for" | "while" => nested += 1,
                "end" if nested == 0 => return Ok((alternative, i)),
                "end" => nested -= 1,
                "else" if nested == 0 && alternative.is_none() => alternative = Some(i),
                "else" if nested == 0 => return Err("else dupliqué".into()),
                "elseif" => return Err("Utiliser un if imbriqué, elseif non pris en charge".into()),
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
                if keyword == "while" {
                    continue;
                }
            } else if let Some(i) = alt {
                self.at = i + 1;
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
            if self.at == stop {
                return Ok(());
            }
            if self.at > stop || self.peek().is_empty() {
                return Err("Bloc incorrect".into());
            }
            self.steps += 1;
            if self.steps > 100_000 || self.text.len() > 256_000 {
                return Err("Budget de calcul ou de sortie dépassé".into());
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
                let range = self.expr(0, false)?;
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
                    self.vars.insert(id.to_string(), M::scalar(x));
                    check(self.vars)?;
                    self.block(depth + 1, end)?;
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
                        let y = args.pop().unwrap();
                        let x = if args.is_empty() {
                            M::new(1, y.data.len(), |_, j| (j + 1) as f64)?
                        } else {
                            args.remove(0)
                        };
                        if self.plots.len() >= 8
                            || x.data.len() != y.data.len()
                            || x.data.len() > 20000
                            || x.rows.min(x.cols) != 1
                            || y.rows.min(y.cols) != 1
                            || x.data.iter().chain(&y.data).any(|v| !v.is_finite())
                        {
                            return Err("plot attend des vecteurs finis de même longueur (20 000 points, 8 figures maximum)".into());
                        }
                        self.plots.push(json!({"x":x.data,"y":y.data}));
                    }
                    _ => return Err(format!("Arguments de {cmd} non pris en charge")),
                }
            } else if self.assignment() {
                let name = self.next();
                self.expect("(")?;
                let a = self
                    .vars
                    .get(name)
                    .ok_or("Initialiser la matrice avant affectation")?;
                let (nr, nc, ix) = self.offsets(a.rows, a.cols)?;
                self.expect("=")?;
                let value = self.expr(0, false)?;
                if value.data.len() != 1
                    && (value.data.len() != ix.len()
                        || (nr > 1 && nc > 1 && (value.rows != nr || value.cols != nc)))
                {
                    return Err("Dimensions incompatibles pour l’affectation".into());
                }
                let target = self.vars.get_mut(name).unwrap();
                for (i, pos) in ix.into_iter().enumerate() {
                    target.data[pos] = value.data[i % value.data.len()]
                }
                if self.t[self.at].s != ";" {
                    self.text
                        .push_str(&format!("{name} =\n{}", target.display()))
                }
            } else {
                let name = if self.t[self.at + 1].s == "=" {
                    let id = self.next();
                    self.next();
                    if !valid_name(id) {
                        return Err("Nom de variable invalide".into());
                    }
                    id
                } else {
                    "ans"
                };
                let m = self.expr(0, false)?;
                if self.peek() != ";" {
                    self.text.push_str(&format!("{name} =\n{}", m.display()))
                }
                self.vars.insert(name.to_string(), m);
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
pub fn check(vars: &Workspace) -> Result<()> {
    if vars.len() > 256 || vars.values().map(|m| m.data.len()).sum::<usize>() > 2 * MAX {
        Err("Espace limité à 256 variables et deux millions de nombres".into())
    } else {
        Ok(())
    }
}

pub fn run(src: &str, vars: &mut Workspace) -> Result<Value> {
    let mut p = Parser {
        t: lex(src.trim_start_matches('\u{feff}'))?,
        at: 0,
        depth: 0,
        end: None,
        steps: 0,
        vars,
        text: String::new(),
        plots: Vec::new(),
    };
    if let Err(e) = p.block(0, p.t.len() - 1) {
        return Err(format!("Ligne {} — {e}", p.t[p.at.saturating_sub(1)].line));
    }
    Ok(json!({"text":p.text,"plots":p.plots}))
}
