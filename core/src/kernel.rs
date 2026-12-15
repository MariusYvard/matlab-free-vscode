//! Small, total scalar expression evaluator shared by Fcn blocks and a
//! restricted C MEX gateway. No compiler, dynamic loader or foreign calls.
use crate::{value::Data as V, Result};

#[derive(Debug, Clone)]
pub(crate) enum Expr {
    Input(usize),
    Number(f64),
    Binary(char, Box<Self>, Box<Self>),
    Unary(String, Box<Self>),
}
impl Expr {
    pub fn fcn(text: &str) -> Result<Self> {
        let mut p = Parser::new(text, false)?;
        let e = p.expr(0, 0)?;
        p.done()?;
        Ok(e)
    }
    pub fn eval(&self, args: [f64; 2]) -> f64 {
        match self {
            Self::Input(i) => args[*i],
            Self::Number(v) => *v,
            Self::Binary(op, l, r) => {
                let (a, b) = (l.eval(args), r.eval(args));
                match op {
                    '+' => a + b,
                    '-' => a - b,
                    '*' => a * b,
                    '/' => a / b,
                    '^' => a.powf(b),
                    _ => unreachable!(),
                }
            }
            Self::Unary(op, x) => {
                let v = x.eval(args);
                match op.as_str() {
                    "-" => -v,
                    "sin" => v.sin(),
                    "cos" => v.cos(),
                    "tan" => v.tan(),
                    "exp" => v.exp(),
                    "log" => v.ln(),
                    "sqrt" => v.sqrt(),
                    "abs" | "fabs" => v.abs(),
                    "tanh" => v.tanh(),
                    "floor" => v.floor(),
                    "ceil" => v.ceil(),
                    _ => unreachable!(),
                }
            }
        }
    }
}

// A dedicated parameter mode accepts identifiers only as numeric bindings.
// Parsing never executes a workspace expression or calls user functions.
pub(crate) fn parameter(
    text: &str,
    bindings: Option<&serde_json::Value>,
) -> Result<(f64, Vec<String>)> {
    let mut p = Parser::new(text, false)?;
    p.parameters = true;
    p.bindings = bindings;
    let e = p.expr(0, 0)?;
    p.done()?;
    let result = e.eval([0.; 2]);
    if bindings.is_some() && !result.is_finite() {
        return Err("Paramètre non fini".into());
    }
    Ok((result, p.names))
}
struct Parser<'a> {
    parameters: bool,
    bindings: Option<&'a serde_json::Value>,
    names: Vec<String>,
    rest: &'a str,
    c: bool,
    inputs: Vec<&'a str>,
    index: Option<&'a str>,
    second_array: bool,
    left: usize,
}
impl<'a> Parser<'a> {
    fn new(text: &'a str, c: bool) -> Result<Self> {
        if text.len() > if c { 16384 } else { 256 } || !text.is_ascii() {
            return Err("Expression trop longue ou non ASCII".into());
        }
        Ok(Self {
            rest: text,
            parameters: false,
            bindings: None,
            names: Vec::new(),
            c,
            inputs: vec![],
            index: None,
            second_array: false,
            left: 96,
        })
    }
    fn eat(&mut self, token: &str) -> bool {
        self.rest = self.rest.trim_start();
        if let Some(after) = self.rest.strip_prefix(token) {
            if token.ends_with(|c: char| c.is_ascii_alphanumeric())
                && after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
            {
                return false;
            }
            self.rest = after;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, tokens: &str) -> Result<()> {
        for token in tokens.split_whitespace() {
            if !self.eat(token) {
                return Err(format!("Syntaxe non prise en charge, attendu « {token} »"));
            }
        }
        Ok(())
    }
    fn done(&self) -> Result<()> {
        if self.rest.trim().is_empty() {
            Ok(())
        } else {
            Err("Texte supplémentaire non pris en charge".into())
        }
    }
    fn name(&mut self) -> Result<&'a str> {
        let before = self.rest.trim_start();
        let rest = before.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_');
        let id = &before[..before.len() - rest.len()];
        if id.len() > 63 || !id.starts_with(|c: char| c.is_ascii_alphabetic()) {
            return Err("Identifiant invalide".into());
        }
        self.rest = rest;
        Ok(id)
    }
    fn number(&mut self) -> Result<f64> {
        let before = self.rest.trim_start();
        let digits = |c: char| c.is_ascii_digit();
        let mut rest = before.trim_start_matches(digits);
        if let Some(s) = rest.strip_prefix('.') {
            rest = s.trim_start_matches(digits)
        }
        if let Some(s) = rest.strip_prefix(['e', 'E']) {
            rest = s
                .strip_prefix(['+', '-'])
                .unwrap_or(s)
                .trim_start_matches(digits)
        }
        let s = &before[..before.len() - rest.len()];
        self.rest = rest;
        s.parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .ok_or_else(|| "Nombre invalide".into())
    }
    fn expr(&mut self, min: u8, depth: usize) -> Result<Expr> {
        if depth > 20 || self.left == 0 {
            return Err("Expression trop complexe".into());
        }
        self.left -= 1;
        let mut a = if self.eat("(") {
            let v = self.expr(0, depth + 1)?;
            self.expect(")")?;
            v
        } else if self.eat("-") {
            Expr::Unary("-".into(), Box::new(self.expr(3, depth + 1)?))
        } else if self
            .rest
            .starts_with(|c: char| c.is_ascii_digit() || c == '.')
        {
            Expr::Number(self.number()?)
        } else {
            let id = self.name()?;
            if self.parameters && id != "pi" && !self.rest.trim_start().starts_with('(') {
                if !crate::script::valid_name(id)
                    || matches!(id.to_ascii_lowercase().as_str(), "inf" | "nan")
                {
                    return Err("Paramètre invalide".into());
                }
                self.names.push(id.to_owned());
                let v = match self.bindings {
                    Some(map) => map[id]
                        .as_f64()
                        .filter(|v| v.is_finite())
                        .ok_or_else(|| format!("Renseignez le paramètre {id}"))?,
                    None => 1.,
                };
                Expr::Number(v)
            } else if !self.c && id == "u" {
                if self.eat("(") {
                    self.expect("1 )")?
                }
                Expr::Input(0)
            } else if let Some(i) = self.inputs.iter().position(|v| *v == id) {
                if let Some(idx) = self.index.filter(|_| i == 0 || self.second_array) {
                    self.expect("[")?;
                    self.expect(idx)?;
                    self.expect("]")?
                }
                Expr::Input(i)
            } else if !self.c && id == "pi" {
                Expr::Number(std::f64::consts::PI)
            } else {
                if !matches!(
                    id,
                    "sin"
                        | "cos"
                        | "tan"
                        | "sqrt"
                        | "exp"
                        | "log"
                        | "tanh"
                        | "floor"
                        | "ceil"
                        | "fabs"
                        | "abs"
                ) || self.c && id == "abs"
                {
                    return Err(format!("Fonction ou variable non admise · {id}"));
                }
                self.expect("(")?;
                let v = self.expr(0, depth + 1)?;
                self.expect(")")?;
                Expr::Unary(id.into(), Box::new(v))
            }
        };
        loop {
            self.rest = self.rest.trim_start();
            let Some(op) = self.rest.chars().next() else {
                break;
            };
            let prec = match op {
                '+' | '-' => 1,
                '*' | '/' => 2,
                '^' if !self.c => 3,
                _ => break,
            };
            if prec < min {
                break;
            }
            self.rest = &self.rest[1..];
            let b = self.expr(prec + 1, depth + 1)?;
            a = Expr::Binary(op, Box::new(a), Box::new(b));
        }
        Ok(a)
    }
}

#[derive(Clone)]
pub(crate) struct Mex {
    expr: Expr,
    inputs: usize,
    array: bool,
    second_array: bool,
}
impl Mex {
    pub fn parse(source: &str) -> Result<Self> {
        if source.len() > 16384 {
            return Err("Source MEX trop grande".into());
        }
        let mut body = String::new();
        for line in source.lines() {
            let line = line.split("//").next().unwrap().trim();
            if matches!(
                line,
                "#include \"mex.h\"" | "#include <mex.h>" | "#include <math.h>"
            ) {
                continue;
            }
            body.push_str(line);
            body.push('\n')
        }
        let mut p = Parser::new(&body, true)?;
        p.expect("void mexFunction ( int nlhs , mxArray * plhs [ ] , int nrhs , const mxArray * prhs [ ] ) {")?;
        p.eat("const");
        if !p.eat("mxDouble") {
            p.expect("double")?;
        }
        let array = p.eat("*");
        let x = p.name()?;
        p.inputs.push(x);
        p.expect("=")?;
        if array {
            let getter = p.name()?;
            if !matches!(getter, "mxGetPr" | "mxGetDoubles") {
                return Err("Accès réel double attendu".into());
            }
            p.expect("( prhs [ 0 ] ) ;")?;
            p.eat("const");
            if p.eat("double") || p.eat("mxDouble") {
                p.second_array = p.eat("*");
                let rhs = p.name()?;
                if rhs == x {
                    return Err("Variable MEX dupliquée".into());
                }
                p.inputs.push(rhs);
                p.expect("=")?;
                p.expect(if p.second_array {
                    getter
                } else {
                    "mxGetScalar"
                })?;
                p.expect("( prhs [ 1 ] ) ;")?;
                p.eat("const");
            }
            p.expect("mwSize")?;
            let n = p.name()?;
            p.expect("= mxGetNumberOfElements ( prhs [ 0 ] ) ; plhs [ 0 ] = mxCreateDoubleMatrix ( mxGetM ( prhs [ 0 ] ) , mxGetN ( prhs [ 0 ] ) , mxREAL ) ;")?;
            if !p.eat("mxDouble") {
                p.expect("double")?;
            }
            p.expect("*")?;
            let y = p.name()?;
            p.expect("=")?;
            p.expect(getter)?;
            p.expect("( plhs [ 0 ] ) ; for ( mwIndex")?;
            let i = p.name()?;
            if p.inputs
                .iter()
                .copied()
                .chain([n, y, i])
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != p.inputs.len() + 3
            {
                return Err("Variables MEX ambiguës".into());
            }
            p.index = Some(i);
            p.expect("= 0 ;")?;
            p.expect(i)?;
            p.expect("<")?;
            p.expect(n)?;
            p.expect(";")?;
            if p.eat("++") {
                p.expect(i)?
            } else {
                p.expect(i)?;
                p.expect("++")?
            }
            p.expect(") {")?;
            p.expect(y)?;
            p.expect("[")?;
            p.expect(i)?;
            p.expect("] =")?;
        } else {
            p.expect("mxGetScalar ( prhs [ 0 ] ) ;")?;
            p.eat("const");
            if p.eat("double") {
                let y = p.name()?;
                if x == y {
                    return Err("Variable MEX dupliquée".into());
                }
                p.inputs.push(y);
                p.expect("= mxGetScalar ( prhs [ 1 ] ) ;")?;
            }
            p.expect("plhs [ 0 ] = mxCreateDoubleScalar (")?;
        }
        let expr = p.expr(0, 0)?;
        p.expect(if array { "; } }" } else { ") ; }" })?;
        p.done()?;
        Ok(Self {
            expr,
            inputs: p.inputs.len(),
            array,
            second_array: p.second_array,
        })
    }
    pub fn call(&self, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        if args.len() != self.inputs || nout != 1 {
            return Err(format!(
                "MEX · {} entrée(s) et une sortie attendues",
                self.inputs
            ));
        }
        let mut args = args.into_iter();
        let mut m = args.next().unwrap().matrix()?;
        if m.logical || m.complex() || (!self.array && m.data.len() != 1) {
            return Err("MEX · double réel de taille compatible attendu".into());
        }
        let rhs = args.next().map(|v| v.matrix()).transpose()?;
        if let Some(s) = &rhs {
            if s.logical || s.complex() {
                return Err("Double réel attendu".into());
            }
            if self.second_array && (m.rows, m.cols) != (s.rows, s.cols) {
                return Err("MEX · deux matrices de même taille attendues".into());
            }
            if !self.second_array && s.data.len() != 1 {
                return Err("MEX · second argument scalaire attendu".into());
            }
        }
        for (i, value) in m.data.iter_mut().enumerate() {
            let b = rhs
                .as_ref()
                .map_or(0., |s| s.data[if self.second_array { i } else { 0 }].re);
            value.re = self.expr.eval([value.re, b]);
            if !value.re.is_finite() {
                return Err("MEX · résultat non fini".into());
            }
        }
        Ok(vec![V::Num(m)])
    }
}
