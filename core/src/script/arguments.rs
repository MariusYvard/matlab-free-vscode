//! Parse contracts once per definition. Defaults are token spans, evaluated in
//! declaration order in the callee's frame, only for omitted inputs.
use super::*;
use std::sync::Arc;

pub(super) struct Parameter<'a> {
    key: &'a str,
    owner: Option<&'a str>,
    contract: validation::Contract,
    default: Option<(usize, usize)>,
}

#[derive(Default)]
pub(super) struct Signature<'a> {
    pub(super) inputs: Vec<Parameter<'a>>,
    pub(super) options: Vec<&'a str>,
    named: Vec<Parameter<'a>>,
    pub(super) repeating: Vec<Parameter<'a>>,
    pub(super) outputs: Vec<Parameter<'a>>,
}

impl<'a> Parser<'a> {
    fn default_span(&mut self) -> Result<(usize, usize)> {
        let start = self.at;
        let mut close = Vec::new();
        loop {
            match self.peek() {
                "" => return Err("Expression par défaut incomplète".into()),
                ";" | "," | "\n" if close.is_empty() => break,
                "(" => close.push(")"),
                "[" => close.push("]"),
                "{" => close.push("}"),
                ")" | "]" | "}" if close.pop() != Some(self.peek()) => {
                    return Err("Délimiteur de valeur par défaut incorrect".into())
                }
                _ => {}
            }
            self.next();
        }
        if start == self.at {
            return Err("Valeur par défaut manquante".into());
        }
        Ok((start, self.at))
    }

    pub(super) fn signature(
        &mut self,
        inputs: &[&str],
        outputs: &[&str],
    ) -> Result<Option<Arc<Signature<'a>>>> {
        let mut sig = Signature::default();
        let mut seen = [false; 3];
        loop {
            let before = self.at;
            self.separators();
            if self.peek() != "arguments"
                || !matches!(self.t[self.at + 1].s, "\n" | ";" | "," | "(")
            {
                self.at = before;
                break;
            }
            self.next();
            let mut output = false;
            let mut repeating = false;
            if self.take("(") {
                output = self.take("Output");
                if !output && (!self.take("Input") || self.take(",")) {
                    self.expect("Repeating")?;
                    repeating = true;
                }
                self.expect(")")?;
            }
            if repeating && !sig.options.is_empty() {
                return Err("Options avec répétition non prises en charge".into());
            }
            let index = if output { 2 } else { usize::from(repeating) };
            if seen[index..].contains(&true) {
                return Err("Bloc arguments répété ou dans le désordre".into());
            }
            seen[index] = true;
            let (params, keys) = if output {
                (&mut sig.outputs, outputs)
            } else if repeating {
                (&mut sig.repeating, &inputs[sig.inputs.len()..])
            } else {
                (&mut sig.inputs, inputs)
            };
            let mut optional = false;
            loop {
                if !matches!(self.peek(), ";" | "," | "\n") {
                    return Err("Séparateur attendu dans arguments".into());
                }
                self.separators();
                if self.take("end") {
                    break;
                }
                let key = self.ident()?;
                let named = self.take(".");
                if named && sig.options.last() != Some(&key) {
                    if output
                        || repeating
                        || keys.get(params.len() + sig.options.len()) != Some(&key)
                    {
                        return Err("Groupe d’options hors signature".into());
                    }
                    sig.options.push(key);
                }
                if (!named && keys.get(params.len()) != Some(&key))
                    || matches!(key, "varargin" | "varargout")
                {
                    return Err(format!(
                        "Déclaration incompatible avec la signature · {key}"
                    ));
                }
                if named && (output || repeating || optional) {
                    return Err("Options attendues après les entrées obligatoires".into());
                }
                let key = if named {
                    let field = self.ident()?;
                    if sig.named.len() >= 256
                        || keys.contains(&field)
                        || sig.named.iter().any(|p| p.key.eq_ignore_ascii_case(field))
                    {
                        return Err(format!("Champ d’option dupliqué ou invalide · {field}"));
                    }
                    field
                } else {
                    if !output && !sig.options.is_empty() {
                        return Err("Option attendue".into());
                    }
                    key
                };
                let owner = if named {
                    sig.options.last().copied()
                } else {
                    None
                };
                let contract = self.field_contract(owner, key, !repeating)?;
                let default = if self.take("=") {
                    if output || repeating {
                        return Err(
                            "Valeur par défaut interdite en sortie ou pour un groupe répété".into(),
                        );
                    }
                    optional = !named;
                    Some(self.default_span()?)
                } else if optional {
                    return Err(format!(
                        "Argument obligatoire après un argument facultatif · {key}"
                    ));
                } else {
                    None
                };
                let dest = if named { &mut sig.named } else { &mut *params };
                dest.push(Parameter {
                    key,
                    contract,
                    owner,
                    default,
                });
            }
            if (params.is_empty() && (output || sig.named.is_empty()))
                || !matches!(self.peek(), ";" | "," | "\n")
            {
                return Err("Bloc arguments vide ou séparateur manquant".into());
            }
        }
        if ((seen[0] || seen[1])
            && sig.inputs.len() + sig.repeating.len() + sig.options.len() != inputs.len())
            || (seen[2] && sig.outputs.len() != outputs.len())
        {
            return Err("Bloc arguments incomplet".into());
        }
        Ok(seen.contains(&true).then(|| Arc::new(sig)))
    }

    pub(super) fn bind_options(&mut self, sig: &Signature<'a>) -> Result<()> {
        for &key in &sig.options {
            let Some(V::Record(mut fields)) = self.vars.remove(key) else {
                return Err("Structure d’options absente".into());
            };
            for param in sig.named.iter().filter(|p| p.owner == Some(key)) {
                let value = if let Some(v) = fields.remove(param.key) {
                    v
                } else if let Some((start, stop)) = param.default {
                    let resume = self.at;
                    self.at = start;
                    let v = self.expr(0, false)?;
                    if self.at != stop {
                        return Err(format!("Défaut d’option incorrect · {}", param.key));
                    }
                    self.at = resume;
                    v
                } else {
                    continue;
                };
                fields.insert(
                    param.key.into(),
                    param.contract.check_argument(self, value, param.key)?,
                );
            }
            self.vars.insert(key.into(), V::Record(fields));
        }
        check(self.vars)
    }

    pub(super) fn bind_arguments(&mut self, params: &[Parameter<'a>]) -> Result<()> {
        for param in params {
            let key = param.key;
            let value = if let Some(value) = self.vars.remove(key) {
                value
            } else if let Some((start, stop)) = param.default {
                let resume = self.at;
                self.at = start;
                let v = self.expr(0, false)?;
                if self.at != stop {
                    return Err(format!("Valeur par défaut incorrecte · {key}"));
                }
                self.at = resume;
                v
            } else {
                return Err(format!("Argument ou sortie manquant · {key}"));
            };
            let v = param.contract.check_argument(self, value, key)?;
            self.vars.insert(key.into(), v);
            check(self.vars)?;
        }
        Ok(())
    }
}

impl Signature<'_> {
    pub(super) fn local_validators(&self) -> impl Iterator<Item = &str> {
        self.inputs
            .iter()
            .chain(&self.outputs)
            .chain(&self.named)
            .flat_map(|p| p.contract.local_names())
    }

    pub(super) fn collect_options(
        &self,
        frame: &mut Workspace,
        mut args: std::vec::IntoIter<V>,
    ) -> Result<()> {
        for &key in &self.options {
            frame.insert(key.into(), V::Record(Workspace::new()));
        }
        while let Some(name) = args.next() {
            let name = name.text()?;
            if name.is_empty() {
                return Err("Nom d’option vide".into());
            }
            let mut candidates = self.named.iter().filter(|p| {
                p.key
                    .get(..name.len())
                    .is_some_and(|s| s.eq_ignore_ascii_case(name))
            });
            let p =
                if let Some(exact) = self.named.iter().find(|p| p.key.eq_ignore_ascii_case(name)) {
                    exact
                } else {
                    let Some(p) = candidates.next() else {
                        return Err(format!("Option inconnue · {name}"));
                    };
                    if candidates.next().is_some() {
                        return Err(format!("Option ambiguë · {name}"));
                    }
                    p
                };
            let Some(V::Record(fields)) = frame.get_mut(p.owner.unwrap()) else {
                return Err("Structure d’options absente".into());
            };
            fields.insert(p.key.into(), args.next().ok_or("Valeur d’option absente")?);
        }
        Ok(())
    }

    pub(super) fn group(&self, frame: &mut Workspace, args: std::vec::IntoIter<V>) -> Result<()> {
        let n = self.repeating.len();
        if !args.len().is_multiple_of(n) {
            return Err("Groupe d’arguments répétés incomplet".into());
        }
        let count = args.len() / n;
        if count > MAX_CELLS {
            return Err("Trop de répétitions".into());
        }
        let mut columns: Vec<Vec<V>> = (0..n).map(|_| Vec::with_capacity(count)).collect();
        for (i, v) in args.enumerate() {
            let param = &self.repeating[i % n];
            columns[i % n].push(param.contract.coerce(v, param.key, true)?);
        }
        for (param, values) in self.repeating.iter().zip(columns) {
            frame.insert(param.key.into(), V::Cells(1, count, values));
        }
        Ok(())
    }
}
