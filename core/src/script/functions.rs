use super::*;

impl<'a> Parser<'a> {
    pub(super) fn ident(&mut self) -> Result<&'a str> {
        let id = self.next();
        if valid_name(id) {
            Ok(id)
        } else {
            Err(format!("Identifiant invalide : {id}"))
        }
    }

    pub(super) fn names(&mut self, close: &str) -> Result<Vec<&'a str>> {
        let mut names = vec![];
        while !self.take(close) {
            if names.len() == 64 {
                return Err("64 noms maximum".into());
            }
            let name = if close == "]" && self.take("~") {
                "~"
            } else {
                self.ident()?
            };
            if name != "~" && names.contains(&name) {
                return Err(format!("Nom en double : {name}"));
            }
            names.push(name);
            if self.take(close) {
                break;
            }
            if !self.take(",") && !self.t[self.at].space {
                return Err("Séparateur manquant".into());
            }
        }
        Ok(names)
    }

    // Register the trailing definitions before running any script statements.
    pub(super) fn definitions(&mut self) -> Result<usize> {
        let stop = self
            .t
            .iter()
            .position(|t| t.s == "function")
            .unwrap_or(self.t.len() - 1);
        self.read_definitions(stop)?;
        Ok(stop)
    }

    pub(super) fn read_definitions(&mut self, stop: usize) -> Result<()> {
        self.at = stop;
        while self.take("function") {
            let outputs = if self.take("[") {
                let ids = self.names("]")?;
                self.expect("=")?;
                ids
            } else if self.t.get(self.at + 1).is_some_and(|t| t.s == "=") {
                let id = self.ident()?;
                self.expect("=")?;
                vec![id]
            } else {
                vec![]
            };
            let name = self.ident()?;
            let inputs = if self.take("(") {
                self.names(")")?
            } else {
                vec![]
            };
            if !matches!(self.peek(), "\n" | ";" | ",") {
                return Err(format!("Signature incorrecte : {name}"));
            }
            let start = self.at;
            let (alt, end) = self.bounds()?;
            if alt.is_some() {
                return Err("else hors condition".into());
            }
            if self
                .functions
                .insert(
                    name,
                    Function {
                        inputs,
                        outputs,
                        start,
                        stop: end,
                    },
                )
                .is_some()
            {
                return Err(format!("Fonction en double : {name}"));
            }
            self.at = end + 1;
            while matches!(self.peek(), "\n" | ";" | ",") {
                self.next();
            }
        }
        if self.peek() != "" {
            return Err("Les fonctions locales doivent terminer le script".into());
        }
        self.at = 0;
        Ok(())
    }

    pub(super) fn invoke(&mut self, name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        if nout == 1
            && matches!(name, "feval" | "arrayfun" | "cellfun")
            && !self.functions.contains_key(name)
        {
            return self.map_handle(name, args).map(|v| vec![v]);
        }
        let Some(f) = self.functions.get(name).cloned() else {
            if matches!(
                name,
                "ss" | "ssdata"
                    | "pid"
                    | "c2d"
                    | "series"
                    | "freqresp"
                    | "bode"
                    | "nyquist"
                    | "logspace"
                    | "tf"
                    | "feedback"
                    | "dcgain"
                    | "step"
                    | "impulse"
                    | "lsim"
                    | "filter"
            ) {
                return crate::control::call(name, args, nout);
            }
            if matches!(name, "eig" | "svd" | "pinv" | "det" | "rank") {
                return crate::linalg::call(name, args, nout);
            }
            if matches!(name, "integral" | "ode45" | "fzero") {
                return self.scientific(name, args, nout);
            }
            if name == "meshgrid" && (1..=2).contains(&args.len()) && (1..=2).contains(&nout) {
                let mut args = args.into_iter();
                let x = args.next().unwrap().matrix()?;
                let y = if let Some(v) = args.next() {
                    v.matrix()?
                } else {
                    x.clone()
                };
                if x.rows.min(x.cols) != 1 || y.rows.min(y.cols) != 1 {
                    return Err("Vecteurs attendus".into());
                }
                let (r, c) = (y.data.len(), x.data.len());
                let mut out = vec![V::Num(M::new(r, c, |_, j| x.data[j])?)];
                if nout == 2 {
                    out.push(V::Num(M::new(r, c, |i, _| y.data[i])?))
                }
                return Ok(out);
            }
            if name == "find" {
                return super::find(args, nout);
            }
            if matches!(name, "max" | "min")
                && (args.len() == 1 || (args.len() == 3 && matches!(args[1], V::Empty)))
                && (1..=2).contains(&nout)
            {
                let dim = if args.len() == 3 {
                    matrix::count(args[2].clone().number()?)?
                } else if args[0].shape().0 == 1 {
                    2
                } else {
                    1
                };
                let m = args.into_iter().next().unwrap().matrix()?;
                return Ok(matrix::extrema(name, m, dim)?
                    .into_iter()
                    .take(nout)
                    .map(V::Num)
                    .collect());
            }
            if name == "size" && args.len() == 1 && nout >= 2 {
                let mut d = args[0].dims();
                d.resize(d.len().max(nout), 1);
                d[nout - 1] = d[nout - 1..].iter().product();
                return Ok(d
                    .into_iter()
                    .take(nout)
                    .map(|k| V::scalar(k as f64))
                    .collect());
            }
            if nout != 1 {
                self.missing = Some(name.into());
                return Err(format!("Nombre de sorties incorrect pour {name}"));
            }
            let result = value::call(name, args);
            if let Err(e) = &result {
                if e.starts_with("Fonction ou signature inconnue")
                    || e.starts_with("Arguments manquants")
                    || e == "Matrice numérique attendue"
                {
                    self.missing = Some(name.into())
                }
            }
            return result.map(|v| vec![v]);
        };
        if self.calls >= 24 {
            return Err("Limite de récursion atteinte".into());
        }
        if args.len() > f.inputs.len() || nout > f.outputs.len() {
            return Err(format!(
                "Nombre d’arguments ou de sorties incorrect pour {name}"
            ));
        }
        let mut frame = Workspace::new();
        frame.insert("nargin".into(), V::scalar(args.len() as f64));
        frame.insert("nargout".into(), V::scalar(nout as f64));
        for (key, val) in f.inputs.iter().zip(args) {
            frame.insert(key.to_string(), val);
        }
        check(&frame)?;
        let caller = std::mem::replace(self.vars, frame);
        let resume = self.at;
        let old_end = self.end.take();
        self.at = f.start;
        self.calls += 1;
        let loops = std::mem::take(&mut self.loops);
        let status = self.block(0, f.stop);
        self.loops = loops;
        let line = self.t[self.at.saturating_sub(1)].line;
        self.returning = false;
        self.calls -= 1;
        self.at = resume;
        self.end = old_end;
        let mut locals = std::mem::replace(self.vars, caller);
        status.map_err(|e| format!("{name}, ligne {line} — {e}"))?;
        f.outputs
            .iter()
            .take(nout)
            .map(|&key| {
                locals
                    .remove(key)
                    .ok_or_else(|| format!("{name} : sortie {key} non affectée"))
            })
            .collect()
    }

    pub(super) fn multi(&mut self) -> Result<()> {
        self.expect("[")?;
        let ids = self.names("]")?;
        self.expect("=")?;
        let name = self.ident()?;
        self.expect("(")?;
        let args = self.args()?;
        let values = self.invoke(name, args, ids.len())?;
        for (id, val) in ids.into_iter().zip(values) {
            if id == "~" {
                continue;
            }
            if self.peek() != ";" {
                self.text.push_str(&format!("{id} =\n{}", val.display()))
            }
            self.vars.insert(id.to_string(), val);
        }
        check(self.vars)
    }
}
