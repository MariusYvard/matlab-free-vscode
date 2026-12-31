//! Session-local, guarded plans for one silent assignment of a function call.
//! The regular parser must first consume the complete argument list. Only
//! closed numeric literals and direct reads of live numeric variables qualify.
//! A hit skips syntax and constant construction, never the outer operation.
use super::*;
use std::sync::Arc;

const CASTS: [&str; 5] = ["single", "double", "logical", "reshape", "complex"];

enum Arguments {
    Constant(Vec<V>),
    Variables(Vec<String>),
    Mixed(Vec<Argument>),
}
enum Argument {
    Read(String),
    Number(V),
}
pub(super) struct Call {
    target: String,
    name: String,
    arguments: Arguments,
}
#[derive(Default)]
struct Entry {
    source: String,
    call: Option<Arc<Call>>,
}

#[derive(Default)]
pub(crate) struct Plans {
    entries: [Entry; 4],
    victim: usize,
}

type Hit = (Arc<Call>, Vec<V>);
fn numeric(v: &V) -> bool {
    matches!(v, V::Num(_) | V::Tensor(..) | V::Empty)
}

impl Plans {
    // Defer preparing the arguments until a second encounter. A unique
    // command only replaces the bounded source key in an existing slot.
    pub(super) fn lookup(&mut self, src: &str, vars: &Workspace) -> (Option<Hit>, Option<usize>) {
        if src.len() > 512 || !src.trim_end().ends_with(");") || src.contains('\n') {
            return (None, None);
        }
        for (i, entry) in self.entries.iter().enumerate() {
            if entry.source != src {
                continue;
            }
            let Some(call) = &entry.call else {
                return (None, Some(i));
            };
            if vars.contains_key(&call.name) {
                return (None, None);
            }
            let args = match &call.arguments {
                Arguments::Constant(values) => {
                    if CASTS.iter().any(|&s| vars.contains_key(s)) {
                        return (None, None);
                    }
                    values.clone()
                }
                Arguments::Variables(names) => {
                    let mut values = Vec::with_capacity(names.len());
                    for name in names {
                        let Some(value) = vars.get(name).filter(|v| numeric(v)) else {
                            return (None, None);
                        };
                        values.push(value.clone());
                    }
                    values
                }
                Arguments::Mixed(parts) => {
                    let mut values = Vec::with_capacity(parts.len());
                    for part in parts {
                        match part {
                            Argument::Read(name) => {
                                let Some(value) = vars.get(name).filter(|v| numeric(v)) else {
                                    return (None, None);
                                };
                                values.push(value.clone());
                            }
                            Argument::Number(value) => values.push(value.clone()),
                        }
                    }
                    values
                }
            };
            return (Some((Arc::clone(call), args)), None);
        }
        let entry = &mut self.entries[self.victim];
        self.victim = (self.victim + 1) % 4;
        entry.call = None;
        entry.source.clear();
        entry.source.push_str(src);
        (None, None)
    }
}

impl Parser<'_> {
    pub(super) fn prepare_call(&mut self, slot: usize, args: &[V]) {
        if self.at + 2 != self.t.len()
            || self.peek() != ";"
            || self.t[1].s != "="
            || !valid_name(self.t[0].s)
            || args.is_empty()
            || args.len() > 8
            || !args.iter().all(numeric)
        {
            return;
        }
        let body = &self.t[4..self.at - 1];
        let direct =
            body.len() == 2 * args.len() - 1 && body.iter().skip(1).step_by(2).all(|t| t.s == ",");
        let reads = |name: &str| valid_name(name) && self.vars.contains_key(name);
        let arguments = if direct && body.iter().step_by(2).all(|t| reads(t.s)) {
            Arguments::Variables(body.iter().step_by(2).map(|t| t.s.to_owned()).collect())
        } else if direct && body.iter().step_by(2).any(|t| reads(t.s)) {
            // A dimension or bound may be constant even when the operand
            // changes. Never fold a free name, indexing or a subexpression.
            let mut parts = Vec::with_capacity(args.len());
            for (token, value) in body.iter().step_by(2).zip(args) {
                if reads(token.s) {
                    parts.push(Argument::Read(token.s.to_owned()));
                } else if token.s.as_bytes().first().is_some_and(u8::is_ascii_digit)
                    && value.weight(0).ok() == Some(1)
                {
                    parts.push(Argument::Number(value.clone()));
                } else {
                    return;
                }
            }
            Arguments::Mixed(parts)
        } else {
            // No dynamic dispatch, variable reads, division warnings, random
            // draws or clock calls inside folded argument expressions. Only
            // unshadowed constructors and literal arithmetic may be folded.
            if CASTS.iter().any(|&s| self.vars.contains_key(s))
                || !body.iter().all(|t| {
                    matches!(t.s, "[" | "]" | "(" | ")" | "," | ";" | ":" | "+" | "-")
                        || t.s.as_bytes().first().is_some_and(u8::is_ascii_digit)
                        || CASTS.contains(&t.s)
                })
                || args.iter().any(|v| v.weight(0).unwrap_or(usize::MAX) > 128)
            {
                return;
            }
            Arguments::Constant(args.to_owned())
        };
        self.cache.calls.entries[slot].call = Some(Arc::new(Call {
            target: self.t[0].s.to_owned(),
            name: self.t[2].s.to_owned(),
            arguments,
        }));
    }

    pub(super) fn run_prepared(&mut self, call: &Call, args: Vec<V>) -> Result<Output> {
        // Like block() this runs inside the caller's transaction. Keep
        // normal overload lookup, numerical kernels, diagnostics and limits.
        self.steps = 1;
        let mut values = match self.invoke(&call.name, args, 1) {
            Ok(values) => values,
            Err(error) => {
                let error = format!("Ligne 1 — {error}");
                return match self.missing.take() {
                    Some(missing) => Ok(Output::Missing { missing, error }),
                    None => Err(error),
                };
            }
        };
        let value = values.remove(0);
        if let Some(slot) = self.vars.get_mut(&call.target) {
            *slot = value;
        } else {
            self.vars.insert(call.target.clone(), value);
        }
        check(self.vars).map_err(|error| format!("Ligne 1 — {error}"))?;
        Ok(Output::Complete {
            text: std::mem::take(&mut self.text),
            plots: std::mem::take(&mut self.plots),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::Session;
    use std::collections::BTreeMap;

    fn warm(s: &mut Session, code: &str) {
        for _ in 0..3 {
            s.run(code).unwrap();
        }
        assert!(s
            .cache
            .calls
            .entries
            .iter()
            .any(|e| e.source == code && e.call.is_some()));
    }

    #[test]
    fn constructor_and_function_shadowing_fall_back_to_indexing() {
        let mut s = Session::default();
        let code = "y=abs(single(1));";
        warm(&mut s, code);
        s.run("single=[2 3];").unwrap();
        s.run(code).unwrap();
        s.run("assert(y==2);abs=[4 5];").unwrap();
        s.run(code).unwrap();
        s.run("assert(y==5);clear abs single;").unwrap();
        s.run(code).unwrap();
        s.run("assert(y==1);").unwrap();
    }

    #[test]
    fn live_values_change_shape_precision_and_error_without_stale_writes() {
        let mut s = Session::default();
        let code = "y=sum(x);";
        s.run("x=[1 2];").unwrap();
        warm(&mut s, code);
        s.run("x=single([1 2;3 4]);").unwrap();
        s.run(code).unwrap();
        s.run("assert(isa(y,'single'));assert(y(2)==6);clear x;")
            .unwrap();
        assert!(s.run(code).is_err());
        s.run("assert(y(1)==4);").unwrap();
        s.run("clear;").unwrap();
        assert!(s.cache.calls.entries.iter().all(|e| e.call.is_none()));
    }

    #[test]
    fn no_plan_crosses_project_resolution_or_freezes_dynamic_arguments() {
        let mut s = Session::default();
        let code = "y=abs(2);";
        warm(&mut s, code);
        let files = BTreeMap::from([(
            "abs".to_owned(),
            "function v=abs(x)\nv=x+40;\nend".to_owned(),
        )]);
        s.project(code, &files).unwrap();
        s.run("assert(y==42);").unwrap();
        s.run(code).unwrap();
        s.run("assert(y==2);").unwrap();
        s.run("x=[1 2 3];").unwrap();
        for src in ["y=sum(x(1,3));", "y=sum([1 2])+abs(3);", "y=sum(1/2);"] {
            for _ in 0..3 {
                s.run(src).unwrap();
            }
            assert!(!s
                .cache
                .calls
                .entries
                .iter()
                .any(|e| e.source == src && e.call.is_some()));
        }
    }

    #[test]
    fn hot_dispatch_errors_are_transactional_and_keep_diagnostics() {
        let mut s = Session::default();
        let code = "y=inv(x);";
        s.run("x=eye(2);").unwrap();
        warm(&mut s, code);
        s.run("x=[1 2 3];").unwrap();
        let expected = s.run("y=inv(x); % ordinary path").unwrap_err();
        assert_eq!(s.run(code).unwrap_err(), expected);
        s.run("assert(isequal(y,eye(2)));").unwrap();
    }

    #[test]
    fn mixed_reads_keep_literal_dimensions_but_refresh_live_values() {
        let mut s = Session::default();
        let code = "y=reshape(x,2,2);";
        s.run("x=1:4;").unwrap();
        warm(&mut s, code);
        s.run("x=single(5:8);").unwrap();
        s.run(code).unwrap();
        s.run("assert(isa(y,'single'));assert(y(1,2)==7);x=1:3;")
            .unwrap();
        assert!(s.run(code).is_err());
        s.run("assert(y(2,2)==8);clear x;").unwrap();
        assert!(s.run(code).is_err());
    }

    #[test]
    fn literal_storage_is_not_mutated_by_aliases() {
        let mut s = Session::default();
        let code = "y=double([1 2 3]);";
        warm(&mut s, code);
        s.run("y(2)=9;z=y;").unwrap();
        s.run(code).unwrap();
        s.run("assert(y(2)==2);assert(z(2)==9);").unwrap();
    }
}
