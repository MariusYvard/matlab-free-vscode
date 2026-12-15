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

struct Parser<'a> {
    rest: &'a str,
    c: bool,
    inputs: Vec<&'a str>,
    index: Option<&'a str>,
    left: usize,
}
impl<'a> Parser<'a> {
    fn new(text: &'a str, c: bool) -> Result<Self> {
        if text.len() > if c { 16384 } else { 256 } || !text.is_ascii() {
            return Err("Expression trop longue ou non ASCII".into());
        }
        Ok(Self {
            rest: text,
            c,
            inputs: vec![],
            index: None,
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
            if !self.c && id == "u" {
                if self.eat("(") {
                    self.expect("1 )")?
                }
                Expr::Input(0)
            } else if let Some(i) = self.inputs.iter().position(|v| *v == id) {
                if let Some(idx) = self.index {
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
        p.expect("double")?;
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
            p.expect("mwSize")?;
            let n = p.name()?;
            p.expect("= mxGetNumberOfElements ( prhs [ 0 ] ) ; plhs [ 0 ] = mxCreateDoubleMatrix ( mxGetM ( prhs [ 0 ] ) , mxGetN ( prhs [ 0 ] ) , mxREAL ) ; double *")?;
            let y = p.name()?;
            p.expect("=")?;
            p.expect(getter)?;
            p.expect("( plhs [ 0 ] ) ; for ( mwIndex")?;
            let i = p.name()?;
            if [x, n, y, i]
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != 4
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
        let b = if let Some(v) = args.next() {
            let s = v.matrix()?;
            if s.logical {
                return Err("Double réel attendu".into());
            }
            s.number()?
        } else {
            0.
        };
        for value in &mut m.data {
            value.re = self.expr.eval([value.re, b]);
            if !value.re.is_finite() {
                return Err("MEX · résultat non fini".into());
            }
        }
        Ok(vec![V::Num(m)])
    }
}
