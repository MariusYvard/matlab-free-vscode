//! Small, guarded register program for scalar recurrences. Unsupported code
//! goes through the interpreter, including all observable calls and output.
use super::*;

enum Op {
    Copy(usize),
    Add(usize, usize),
    Sub(usize, usize),
    Mul(usize, usize),
}
struct Program<'a> {
    slots: BTreeMap<&'a str, usize>,
    regs: Vec<Z>,
    instructions: Vec<(usize, Op)>,
    stores: usize,
}

impl<'a> Program<'a> {
    fn push(&mut self, value: Z) -> usize {
        self.regs.push(value);
        self.regs.len() - 1
    }
    fn slot(&mut self, s: &'a str, vars: &Workspace) -> Option<usize> {
        if let Some(&i) = self.slots.get(s) {
            return Some(i);
        }
        if !valid_name(s)
            || matches!(
                s,
                "end"
                    | "break"
                    | "continue"
                    | "return"
                    | "clear"
                    | "while"
                    | "for"
                    | "if"
                    | "else"
                    | "function"
                    | "classdef"
                    | "try"
                    | "catch"
            )
        {
            return None;
        }
        let V::Num(m) = vars.get(s)? else { return None };
        if m.single || m.logical || m.data.len() != 1 {
            return None;
        }
        let i = self.push(m.data[0]);
        self.slots.insert(s, i);
        Some(i)
    }
    fn expr(
        &mut self,
        t: &[Token<'a>],
        at: &mut usize,
        vars: &Workspace,
        min: u8,
        depth: u8,
    ) -> Option<usize> {
        if depth > 24 {
            return None;
        }
        let s = t.get(*at)?.s;
        *at += 1;
        let mut a = if s == "(" {
            let r = self.expr(t, at, vars, 0, depth + 1)?;
            if t.get(*at)?.s != ")" {
                return None;
            }
            *at += 1;
            r
        } else if s.as_bytes().first()?.is_ascii_digit() {
            self.push(Z::from(s.parse::<f64>().ok()?))
        } else {
            self.slot(s, vars)?
        };
        loop {
            let op = t.get(*at)?.s;
            let prec = match op {
                "+" | "-" => 1,
                "*" | ".*" => 2,
                _ => break,
            };
            if prec < min {
                break;
            }
            *at += 1;
            let b = self.expr(t, at, vars, prec + 1, depth + 1)?;
            let inst = match op {
                "+" => Op::Add(a, b),
                "-" => Op::Sub(a, b),
                _ => Op::Mul(a, b),
            };
            a = self.push(Z::default());
            self.instructions.push((a, inst));
        }
        Some(a)
    }
    fn compile(id: &'a str, t: &[Token<'a>], vars: &Workspace) -> Option<Self> {
        if t.len() > 256 {
            return None;
        }
        let mut p = Self {
            slots: BTreeMap::from([(id, 0)]),
            regs: vec![Z::default()],
            instructions: vec![],
            stores: 0,
        };
        let mut at = 0;
        while at < t.len() {
            if matches!(t[at].s, "\n" | "," | ";") {
                at += 1;
                continue;
            }
            let dst = p.slot(t[at].s, vars)?;
            if dst == 0 || t.get(at + 1)?.s != "=" {
                return None;
            }
            at += 2;
            let a = p.expr(t, &mut at, vars, 0, 0)?;
            if t.get(at)?.s != ";" {
                return None;
            }
            p.instructions.push((dst, Op::Copy(a)));
            p.stores += 1;
        }
        (p.stores > 0).then_some(p)
    }
    fn run(mut self, data: &[Z], vars: &mut Workspace) {
        let r = &mut self.regs;
        for &x in data {
            r[0] = x;
            for &(dst, ref op) in &self.instructions {
                r[dst] = match *op {
                    Op::Copy(a) => r[a],
                    Op::Add(a, b) => r[a] + r[b],
                    Op::Sub(a, b) => r[a] - r[b],
                    Op::Mul(a, b) => r[a] * r[b],
                }
            }
        }
        for (s, i) in self.slots {
            vars.insert(s.to_owned(), V::scalar(r[i]));
        }
    }
}
impl<'a> Parser<'a> {
    pub(super) fn recurrence(
        &mut self,
        id: &'a str,
        range: &M,
        end: usize,
        depth: usize,
    ) -> Result<bool> {
        if depth >= 16
            || self.text.len() > 256_000
            || range.rows != 1
            || range.single
            || range.logical
            || range.cols < 16
        {
            return Ok(false);
        }
        let Some(p) = Program::compile(id, &self.t[self.at..end], self.vars) else {
            return Ok(false);
        };
        let work = p.stores * range.cols;
        if work + self.steps > 100_000 {
            return Ok(false);
        }
        // Every assignment preserves scalar size. Charge the ordinary workspace
        // and statement budgets before running even if the body is compiled.
        self.vars.insert(id.to_owned(), V::scalar(range.data[0]));
        check(self.vars)?;
        self.steps += work;
        p.run(&range.data, self.vars);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn register_guards() {
        let v = Workspace::from([("s".to_owned(), V::scalar(0.))]);
        let ok = |s| {
            let t = lex(s).unwrap();
            Program::compile("k", &t[..t.len() - 1], &v).is_some()
        };
        assert!(ok("s=s+2*(k-1);"));
        for s in [
            "s=s+k",
            "k=s;",
            "s=foo(k);",
            "s=s/k;",
            "s=s+unknown;",
            "s(1)=k;",
            "s=1;break;",
        ] {
            assert!(!ok(s), "{s}")
        }
    }
    #[test]
    fn sequential_and_fallback() {
        let mut s = crate::Session::default();
        s.run("a=0;b=2;for k=1:1000;a=a+k*b;b=b+1;end;assert(a==334334000);assert(k==1000);assert(b==1002);").unwrap();
        s.run("a=0;for k=100:-1:1;a=a+k;if k==98;break;end;end;assert(a==297);")
            .unwrap();
        s.run("a=1i;for k=1:20;a=a*(1+k);end;assert(real(a)==0);")
            .unwrap();
        assert!(s
            .run("for k=1:10000;a=a+k;a=a+k;a=a+k;a=a+k;a=a+k;a=a+k;a=a+k;a=a+k;a=a+k;a=a+k;end;")
            .is_err());
    }
    #[test]
    fn matrix_columns_and_types() {
        let mut s = crate::Session::default();
        s.run("a=0;for v=[1 2 3;4 5 6];a=a+v(1)*v(2);end;assert(a==32);assert(v(2)==6);")
            .unwrap();
        s.run("for v=single([1 2;3 4]);assert(isa(v,'single'));end;")
            .unwrap();
        s.run("for v={1 2;3 4};a=v{2};end;assert(a==4);").unwrap();
    }
}
