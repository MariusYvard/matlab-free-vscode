//! Script commands are scoped to this execution and its active workspace.
use super::*;
use std::collections::BTreeSet;

impl Parser<'_> {
    pub(super) fn session_command(&mut self) -> Result<bool> {
        let cmd = self.peek();
        if !matches!(
            cmd,
            "rng" | "clearvars" | "clc" | "close" | "narginchk" | "nargoutchk"
        ) || self.vars.contains_key(cmd)
            || self.functions.contains_key(cmd)
            || self.t[self.at + 1].s == "="
        {
            return Ok(false);
        }
        let next = self.t[self.at + 1].s;
        if cmd == "close" && !matches!(next, "all" | "(") {
            return Ok(false);
        }
        self.next();
        match cmd {
            "rng" => {
                let args = if self.take("(") {
                    self.args()?
                } else {
                    self.expect("default")?;
                    vec![V::Text("default".into())]
                };
                self.references.random = Some(uniform::configure(&args)?);
            }
            "clearvars" => self.clear_variables()?,
            "clc" => {
                if self.take("(") {
                    self.expect(")")?;
                }
                self.text.clear();
            }
            "close" => {
                if self.take("(") {
                    if !matches!(self.next(), "'all'" | "\"all\"") {
                        return Err("Seule la forme close all est disponible".into());
                    }
                    self.expect(")")?;
                } else {
                    self.expect("all")?;
                }
                self.plots.clear();
                self.layout = None;
            }
            _ => {
                self.expect("(")?;
                let args = self.args()?;
                if self.calls == 0 || args.len() != 2 {
                    return Err(format!("{cmd} attend deux bornes dans une fonction"));
                }
                let mut args = args.into_iter();
                let min = args.next().unwrap().number()?;
                let max = args.next().unwrap().number()?;
                if min < 0.
                    || min.fract() != 0.
                    || max < min
                    || (max != f64::INFINITY && max.fract() != 0.)
                {
                    return Err(format!("Bornes incorrectes pour {cmd}"));
                }
                let count = if cmd == "narginchk" {
                    self.arity.0
                } else {
                    self.arity.1
                };
                if !(min..=max).contains(&(count as f64)) {
                    return Err(format!(
                        "{cmd} — {count} hors de l’intervalle [{min}, {max}]"
                    ));
                }
            }
        }
        Ok(true)
    }

    fn clear_variables(&mut self) -> Result<()> {
        let mut targets = BTreeSet::new();
        let mut keep = BTreeSet::new();
        let mut except = false;
        let parens = self.take("(");
        while !matches!(self.peek(), "" | "," | ";" | "\n" | ")") {
            if targets.len() + keep.len() >= 256 {
                return Err("clearvars — 256 noms maximum".into());
            }
            let token = if parens {
                let arg = self.next();
                if !arg.starts_with(['\'', '"']) {
                    return Err("clearvars attend des noms littéraux".into());
                }
                &arg[1..arg.len() - 1]
            } else if self.take("-") {
                self.expect("except")?;
                "-except"
            } else {
                self.next()
            };
            if token == "-except" && !except {
                except = true;
            } else if valid_name(token) {
                if except {
                    keep.insert(token);
                } else {
                    targets.insert(token);
                }
            } else {
                return Err(format!(
                    "Nom ou option clearvars non pris en charge · {token}"
                ));
            }
            if parens && !self.take(",") {
                break;
            }
        }
        if parens {
            self.expect(")")?;
        }
        if except && keep.is_empty() {
            return Err("clearvars -except attend des noms".into());
        }
        let in_function = self.calls != 0;
        self.vars.retain(|name, _| {
            in_function && matches!(name.as_str(), "nargin" | "nargout")
                || keep.contains(name.as_str())
                || !targets.is_empty() && !targets.contains(name.as_str())
        });
        Ok(())
    }
}
