use super::*;
use crate::value::Handle;

impl Parser<'_> {
    pub(super) fn handle(&mut self) -> Result<V> {
        if !self.take("(") {
            return Ok(V::Handle(Handle::Named(self.ident()?.into()).into()));
        }
        let inputs: Vec<String> = self.names(")")?.into_iter().map(String::from).collect();
        let mut captured = Workspace::new();
        let mut body = String::new();
        let mut closing = vec![];
        let mut previous = "";
        loop {
            let t = self.peek();
            if t.is_empty() || closing.is_empty() && matches!(t, "," | ";" | "\n" | ")" | "]" | "}")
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
                "=" | "function" => return Err("Expression unique attendue après @".into()),
                _ => {}
            }
            if previous != "." && !inputs.iter().any(|id| id == t) {
                if let Some(value) = self.vars.get(t) {
                    captured
                        .entry(t.to_string())
                        .or_insert_with(|| value.clone());
                }
            }
            if self.t[self.at].space && !body.is_empty() {
                body.push(' ')
            }
            body.push_str(self.next());
            previous = t;
        }
        if body.is_empty() || !closing.is_empty() {
            return Err("Fonction anonyme incomplète".into());
        }
        let result = V::Handle(
            Handle::Anonymous {
                inputs,
                body,
                captured,
            }
            .into(),
        );
        result.weight(0)?;
        Ok(result)
    }

    pub(super) fn apply(&mut self, h: &Handle, args: Vec<V>) -> Result<V> {
        if self.calls >= 24 || self.steps >= 100_000 {
            return Err("Limite d’appels atteinte".into());
        }
        self.steps += 1;
        let (inputs, body, captured) = match h {
            Handle::Named(name) => return Ok(self.invoke(name, args, 1)?.remove(0)),
            Handle::Anonymous {
                inputs,
                body,
                captured,
            } => (inputs, body, captured),
        };
        if inputs.len() != args.len() {
            return Err("Nombre d’arguments incorrect pour la fonction anonyme".into());
        }
        let mut frame = captured.clone();
        frame.extend(inputs.iter().cloned().zip(args).filter(|(id, _)| id != "~"));
        check(&frame)?;
        // Function offsets still refer to the caller's token table. Append the
        // expression after its sentinel so it can also call local functions.
        let mut t = if self.functions.is_empty() && self.classes.is_empty() {
            vec![]
        } else {
            self.t.clone()
        };
        let at = t.len();
        t.extend(lex(body)?);
        if t.len() > 120_000 {
            return Err("Expression trop longue".into());
        }
        let mut child = Parser {
            record_call: None,
            method: None,
            grants: self.grants.clone(),
            references: self.references,
            owner: None,
            accessor: None,
            sources: self.sources.clone(),
            public_routes: self.public_routes,
            imports: Vec::new(),
            arity: (inputs.len(), 1),
            cache: self.cache,
            functions: self.functions.clone(),
            mex: self.mex.clone(),
            classes: self.classes.clone(),
            t,
            at,
            vars: &mut frame,
            calls: self.calls + 1,
            steps: self.steps,
            missing: None,
            depth: 0,
            loops: 0,
            flow: None,
            returning: false,
            end: None,
            text: String::new(),
            plots: vec![],
            layout: None,
        };
        let result = child.expr(0, false);
        self.missing = child.missing.take();
        self.steps = child.steps;
        let value = result?;
        if !child.peek().is_empty() {
            return Err("Expression anonyme incorrecte".into());
        }
        self.text.push_str(&child.text);
        self.plots.extend(child.plots);
        if self.plots.len() > 8 || self.text.len() > 256_000 {
            return Err("Sortie trop grande".into());
        }
        Ok(value)
    }

    pub(super) fn map_handle(&mut self, name: &str, mut args: Vec<V>) -> Result<V> {
        if args.is_empty() {
            return Err("Fonction attendue".into());
        }
        let V::Handle(h) = args.remove(0) else {
            return Err("Handle de fonction attendu".into());
        };
        if name == "feval" {
            return self.apply(&h, args);
        }
        if args.len() != 1 {
            return Err(format!("{name} attend un tableau"));
        }
        let arg = args.remove(0);
        let (rows, cols) = arg.shape();
        if rows.saturating_mul(cols) > 10_000 {
            return Err("Limite de 10 000 appels".into());
        }
        let mut data = Vec::new();
        let mut logical = None;
        for i in 0..rows * cols {
            let v = match &arg {
                item if name == "arrayfun" && item.object() => item.objects()[i].clone(),
                V::Num(m) if name == "arrayfun" => V::Num(M::scalar(m.data[i]).typed(m.logical)),
                V::Cells(_, _, cells) if name == "cellfun" => cells[i].clone(),
                _ => return Err(format!("Tableau incompatible avec {name}")),
            };
            let result = self.apply(&h, vec![v])?.matrix()?;
            if result.data.len() != 1 || logical.is_some_and(|b| b != result.logical) {
                return Err("Résultats scalaires de même classe attendus".into());
            }
            logical = Some(result.logical);
            data.push(result.data[0]);
        }
        Ok(match logical {
            None => V::Empty,
            Some(logical) => V::Num(M {
                rows,
                cols,
                data: data.into(),
                single: false,
                logical,
            }),
        })
    }
}
