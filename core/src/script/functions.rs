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
            let name = if self.take("~") { "~" } else { self.ident()? };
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
        self.read_definitions(stop, false)?;
        Ok(stop)
    }

    pub(super) fn read_definitions(&mut self, stop: usize, file_function: bool) -> Result<()> {
        self.at = stop;
        while self.take("function") {
            // Only a standalone function file can close at its own EOF.
            let (name, def) =
                self.function_header(file_function && self.at == stop + 1, None, false)?;
            if self.functions.insert(name, def).is_some() {
                return Err(format!("Fonction en double : {name}"));
            }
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

    pub(super) fn function_header(
        &mut self,
        file_function: bool,
        owner: Option<&'a str>,
        prototype: bool,
    ) -> Result<(&'a str, Function<'a>)> {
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
        let accessor = if owner.is_some() && matches!(name, "get" | "set") && self.take(".") {
            Some((self.ident()?, name == "set"))
        } else {
            None
        };
        let inputs = if self.take("(") {
            self.names(")")?
        } else {
            vec![]
        };
        if !matches!(self.peek(), "\n" | ";" | ",") {
            return Err(format!("Signature incorrecte : {name}"));
        }
        let start = self.at;
        let (alt, end) = if prototype {
            (None, start)
        } else {
            self.block_bounds(file_function)?
        };
        if alt.is_some() {
            return Err("else hors condition".into());
        }
        self.at = end + usize::from(self.t[end].s == "end");
        Ok((
            name,
            Function {
                owner,
                accessor,
                inputs,
                outputs,
                start,
                stop: end,
            },
        ))
    }

    pub(super) fn separators(&mut self) {
        while matches!(self.peek(), "\n" | ";" | ",") {
            self.next();
        }
    }
    pub(super) fn invoke(&mut self, name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        if let Some((head, tail)) = name.split_once('.') {
            if let Some(full) = self.class_alias(head)? {
                return self.invoke_global(&format!("{full}.{tail}"), args, nout);
            }
        } else if let Some(owner) = self.owner {
            if owner.rsplit('.').next() == Some(name) {
                return self.construct(owner, args, nout);
            }
        }
        if self.calls == 0 && !self.imports.is_empty() && !self.vars.contains_key(name) {
            let mut candidates = self
                .imports
                .iter()
                .filter(|s| s.rsplit('.').next() == Some(name));
            if let Some(full) = candidates.next().cloned() {
                if let Some(other) = candidates.next() {
                    return Err(format!("Import ambigu / Ambiguous import: {full}, {other}"));
                }
                return self.invoke_global(&full, args, nout);
            }
        }
        if !self.sources.is_empty() && !name.contains('.') {
            if let Some(&(_, _, owner)) = self
                .sources
                .iter()
                .find(|&&(start, stop, _)| (start..stop).contains(&self.at))
            {
                let scoped = format!("{owner}:{name}");
                if let Some(f) = self.functions.get(scoped.as_str()).cloned() {
                    return self.execute_function(name, f, args, nout, None);
                }
                // A public source resolved for a different caller says nothing
                // about whether this caller has a private override.
                if owner != name
                    && self.public_routes.is_some()
                    && self.sources.iter().any(|&(_, _, key)| key == name)
                    && !self
                        .public_routes
                        .unwrap_or_default()
                        .lines()
                        .any(|key| key == scoped)
                {
                    self.missing = Some(if owner.is_empty() {
                        name.into()
                    } else {
                        scoped
                    });
                    return Err(format!("Résolution privée requise pour {name}"));
                }
                let result = self.invoke_global(name, args, nout);
                if !owner.is_empty() && self.missing.as_deref() == Some(name) {
                    self.missing = Some(scoped);
                }
                return result;
            }
        }
        self.invoke_global(name, args, nout)
    }

    fn invoke_global(&mut self, name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        if self.classes.contains_key(name) {
            return self.construct(name, args, nout);
        }
        if let Some((class, key)) = name.rsplit_once('.') {
            if self.classes.contains_key(class) {
                let f = self
                    .lookup_method(class, key, true)?
                    .ok_or_else(|| format!("Méthode statique inconnue · {name}"))?;
                return self.execute_function(name, f, args, nout, None);
            }
        }
        if name.contains('.') && !self.functions.contains_key(name) {
            self.missing = Some(name.to_string());
            return Err(format!("Fonction de package inconnue : {name}"));
        }
        if let Some(mex) = self
            .mex
            .get(name)
            .filter(|_| !self.functions.contains_key(name))
        {
            return mex.call(args, nout);
        }
        if nout == 1
            && matches!(name, "feval" | "arrayfun" | "cellfun")
            && !self.functions.contains_key(name)
        {
            return self.map_handle(name, args).map(|v| vec![v]);
        }
        if let Some(obj) = args.first().filter(|v| v.object()) {
            let class = obj.kind();
            let controlled = !matches!(obj, V::Object(_, _, false));
            if nout == 1 && name == "isvalid" && args.len() == 1 {
                return Ok(vec![self.references.isvalid(obj)?]);
            }
            if nout == 1
                && matches!(name, "eq" | "ne" | "isequal")
                && args.len() == 2
                && obj.reference()
            {
                return Ok(vec![self.references.compare(obj, &args[1], name)?]);
            }
            if nout == 1 && matches!(name, "reshape" | "repmat") && args.len() == 3 {
                let mut args = args;
                let r = matrix::count(args.pop().unwrap().number()?)?;
                let h = matrix::count(args.pop().unwrap().number()?)?;
                return Ok(vec![args.remove(0).object_shape(h, r, name == "repmat")?]);
            }
            if nout == 1 && name == "properties" && controlled && args.len() == 1 {
                return Ok(vec![self.public_properties(class)?]);
            }
            if nout == 1 && name == "methods" && args.len() == 1 {
                return Ok(vec![self.public_methods(class)?]);
            }
            if nout == 1 && name == "isa" && args.len() == 2 && controlled {
                let target = args[1].text()?;
                if target == "handle" || class == target {
                    return Ok(vec![V::boolean(class == target || obj.reference())]);
                }
                return Ok(vec![V::boolean(
                    self.lineage(class)?.contains(&args[1].text()?),
                )]);
            }
            if !self.classes.contains_key(class)
                && !matches!(
                    name,
                    "class"
                        | "isa"
                        | "isobject"
                        | "properties"
                        | "size"
                        | "numel"
                        | "isempty"
                        | "length"
                )
            {
                self.missing = Some(class.into());
                return Err(format!("Classe introuvable · {class}"));
            }
        }
        if !self.classes.is_empty() {
            if let Some(object) = args
                .iter()
                .find(|v| v.object() && self.classes.contains_key(v.kind()))
            {
                if let Some(method) = self.lookup_method(object.kind(), name, false)? {
                    self.check_instance(object)?;
                    return self.execute_function(name, method, args, nout, None);
                }
            }
        }
        let Some(f) = self.functions.get(name).cloned() else {
            let mut args = args;
            // Keep MATLAB option names compatible with both quote styles.
            if args.iter().any(|arg| matches!(arg, V::Strings(1, 1, _))) {
                match name {
                    "setfield" => {
                        let n = args.len().saturating_sub(1);
                        for v in &mut args[..n] {
                            v.as_char_option();
                        }
                    }
                    "struct" => {
                        for v in args.iter_mut().step_by(2) {
                            v.as_char_option();
                        }
                    }
                    "ismissing" | "anymissing" | "fillmissing" | "string" | "isstring"
                    | "isStringScalar" | "ischar" | "isa" | "class" | "cellstr" | "numel"
                    | "size" | "length" | "isempty" | "ndims" | "contains" | "startsWith"
                    | "endsWith" | "strcmp" | "strcmpi" | "strcat" | "strjoin" | "join"
                    | "split" | "str2double" | "sprintf" | "strtrim" | "extractBefore"
                    | "extractAfter" | "strlength" | "lower" | "upper" | "replace" | "strrep"
                    | "strfind" => {}
                    _ => {
                        for v in &mut args {
                            v.as_char_option();
                        }
                    }
                }
            }
            if name == "exist" && nout == 1 {
                return match args.as_slice() {
                    [V::Text(id), V::Text(kind)] if kind == "var" => {
                        Ok(vec![V::scalar(if self.vars.contains_key(id) {
                            1.
                        } else {
                            0.
                        })])
                    }
                    _ => Err("Seule la forme exist(nom,'var') est disponible".into()),
                };
            }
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
                    | "mfv_multirate"
                    | "dcgain"
                    | "step"
                    | "impulse"
                    | "lsim"
                    | "freqz"
                    | "impz"
                    | "filter"
            ) {
                return crate::control::call(name, args, nout);
            }
            if name == "vecnorm" {
                return crate::linalg::vecnorm(args, nout);
            }
            if name == "normalize" {
                return crate::linalg::normalize(args, nout);
            }
            if matches!(name, "linsolve" | "lsqminnorm") {
                return crate::linalg::systems::solve(name, args, nout);
            }
            if matches!(name, "tril" | "triu" | "istril" | "istriu") {
                return crate::linalg::systems::triangle(name, args, nout);
            }
            if name == "gradient" {
                return crate::signal::calculus::gradient(args, nout);
            }
            if matches!(
                name,
                "deg2rad"
                    | "rad2deg"
                    | "sind"
                    | "cosd"
                    | "tand"
                    | "asin"
                    | "acos"
                    | "atan"
                    | "asind"
                    | "acosd"
                    | "atand"
            ) {
                return matrix::angles::unary(name, args, nout);
            }
            if matches!(
                name,
                "atan2" | "atan2d" | "hypot" | "cart2pol" | "pol2cart" | "cart2sph" | "sph2cart"
            ) {
                return matrix::angles::coordinates(name, args, nout);
            }
            if matches!(name, "polyder" | "polyint") {
                return crate::signal::calculus::polynomial(name, args, nout);
            }
            if matches!(name, "eig" | "svd" | "pinv" | "det" | "rank" | "cond")
                || name == "norm" && !matches!(args.get(1), Some(V::Text(_)))
            {
                return self.cache.singular.compute(name, args, nout);
            }
            if matches!(name, "pwelch" | "periodogram" | "spectrogram") {
                return crate::signal::spectrum(name, args, nout);
            }
            if matches!(
                name,
                "integral" | "ode45" | "ode23tb" | "ode15i" | "fzero" | "fsolve" | "lsqnonlin"
            ) {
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
            if name == "pcg" {
                return crate::sparse::pcg(args, nout);
            }
            if matches!(
                name,
                "flip" | "fliplr" | "flipud" | "circshift" | "permute" | "ipermute"
            ) || name == "rot90"
                && matches!(
                    args.first(),
                    Some(V::Cells(..) | V::Records(..) | V::Record(_))
                )
            {
                return super::reorder::call(name, args, nout);
            }
            if matches!(
                name,
                "rgb2gray"
                    | "rot90"
                    | "filter2"
                    | "xcorr2"
                    | "mat2gray"
                    | "imcomplement"
                    | "graythresh"
                    | "imbinarize"
                    | "imfilter"
                    | "imgaussfilt"
                    | "medfilt2"
                    | "imresize"
            ) {
                return crate::imaging::call(name, args, nout);
            }
            if matches!(name, "fir1" | "filtfilt") {
                return crate::dsp::call(name, args, nout);
            }
            if name == "butter" {
                return crate::signal::butter(args, nout);
            }
            if name == "find" {
                return super::find(args, nout);
            }
            if name == "strsplit" {
                return super::text::split(&args, nout);
            }
            if matches!(name, "sort" | "sortrows") {
                return super::sorting::call(name, args, nout);
            }
            if nout == 1
                && matches!(
                    name,
                    "contains"
                        | "startsWith"
                        | "endsWith"
                        | "strcmp"
                        | "strcmpi"
                        | "strcat"
                        | "strjoin"
                        | "join"
                        | "split"
                        | "str2double"
                        | "sprintf"
                        | "strtrim"
                        | "extractBefore"
                        | "extractAfter"
                        | "strlength"
                        | "lower"
                        | "upper"
                        | "replace"
                        | "strrep"
                        | "strfind"
                )
            {
                return super::text::call(name, &args).map(|v| vec![v]);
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
            let result = if matches!(name, "fft" | "ifft") {
                self.cache.transform(name, args)
            } else if matches!(name, "sin" | "cos") {
                self.cache.trig(name, args)
            } else if matches!(name, "sum" | "prod" | "mean" | "any" | "all") {
                super::reductions::call(name, args)
            } else {
                value::call(name, args)
            };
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
        self.execute_function(name, f, args, nout, None)
    }

    pub(super) fn execute_function(
        &mut self,
        name: &str,
        f: Function<'a>,
        args: Vec<V>,
        nout: usize,
        instance: Option<V>,
    ) -> Result<Vec<V>> {
        if self.calls >= 24 {
            return Err("Limite de récursion atteinte".into());
        }
        let variadic = f.inputs.last() == Some(&"varargin");
        if (!variadic && args.len() > f.inputs.len()) || nout > f.outputs.len() {
            return Err(format!(
                "Nombre d’arguments ou de sorties incorrect pour {name}"
            ));
        }
        let mut frame = Workspace::new();
        frame.insert("nargin".into(), V::scalar(args.len() as f64));
        frame.insert("nargout".into(), V::scalar(nout as f64));
        let arity = (args.len(), nout);
        let fixed = f.inputs.len() - usize::from(variadic);
        let mut args = args.into_iter();
        for (key, val) in f.inputs[..fixed].iter().zip(&mut args) {
            if *key != "~" {
                frame.insert(key.to_string(), val);
            }
        }
        if variadic {
            let cols = args.len();
            frame.insert(
                "varargin".into(),
                V::Cells(usize::from(cols > 0), cols, args.collect()),
            );
        }
        if let Some(object) = instance {
            frame.insert(f.outputs[0].into(), object);
        }
        check(&frame)?;
        let caller = std::mem::replace(self.vars, frame);
        let resume = self.at;
        let old_end = self.end.take();
        self.at = f.start;
        self.calls += 1;
        let loops = std::mem::take(&mut self.loops);
        let outer_arity = std::mem::replace(&mut self.arity, arity);
        let owner = std::mem::replace(&mut self.owner, f.owner);
        let accessor = std::mem::replace(&mut self.accessor, f.accessor);
        let status = self.block(0, f.stop);
        self.owner = owner;
        self.accessor = accessor;
        self.arity = outer_arity;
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
        let values = if self.peek() == "." && self.vars.get(name).is_some_and(V::object) {
            let obj = self.vars[name].clone();
            self.next();
            let key = self.ident()?;
            if self.has_property(&obj, key)? {
                if ids.len() > obj.objects().len() {
                    return Err("Trop de sorties pour la liste de propriétés".into());
                }
                obj.objects()
                    .iter()
                    .take(ids.len())
                    .cloned()
                    .map(|item| self.read_property(item, key))
                    .collect::<Result<Vec<_>>>()?
            } else {
                self.call_member(obj, key, Some(ids.len()))?
            }
        } else {
            let qualified;
            let name = if self.peek() == "." && !self.vars.contains_key(name) {
                qualified = self.qualified(name)?;
                qualified.as_str()
            } else {
                name
            };
            self.expect("(")?;
            let args = self.args()?;
            self.invoke(name, args, ids.len())?
        };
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
