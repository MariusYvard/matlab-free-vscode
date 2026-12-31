use super::*;
mod membership;
mod subscripts;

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
        // Resolve forward declarations only after parsing every local
        // definition. An invalid contract must fail before any body runs.
        for sig in self.functions.values().filter_map(|f| f.contracts.as_ref()) {
            for name in sig.local_validators() {
                let Some(f) = self.functions.get(name) else {
                    return Err(format!("Validateur inconnu · {name}"));
                };
                if f.inputs.len() != 1 || !f.outputs.is_empty() {
                    return Err(format!("Signature du validateur invalide · {name}"));
                }
            }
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
        let contracts = if prototype {
            None
        } else {
            self.signature(&inputs, &outputs)?
        };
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
                name,
                owner,
                accessor,
                inputs,
                outputs,
                contracts,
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
        if matches!(
            name,
            "ellipke"
                | "polyshape"
                | "perimeter"
                | "centroid"
                | "vertices"
                | "numboundaries"
                | "numsides"
                | "isinterior"
                | "area"
                | "boundary"
                | "isconvex"
                | "boundingbox"
                | "translate"
                | "rotate"
        ) && !self.functions.contains_key(name)
            && (matches!(name, "ellipke" | "polyshape")
                || args.first().is_some_and(|v| v.kind() == "polyshape"))
        {
            return value::geometry(name, args, nout);
        }
        if name == "spdiags" && !self.functions.contains_key(name) {
            return crate::sparse::diagonals(args, nout);
        }
        if name == "deal" && !self.functions.contains_key(name) {
            if nout == 0 || nout > 64 || args.is_empty() || (args.len() != 1 && args.len() != nout)
            {
                return Err("deal attend un argument ou un argument par sortie".into());
            }
            if args.len() == 1 {
                if args[0].weight(0)? > 2 * MAX / nout {
                    return Err("Sorties de deal trop grandes".into());
                }
                return Ok(vec![args.into_iter().next().unwrap(); nout]);
            }
            return Ok(args);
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
            if nout == 1 && matches!(name, "reshape" | "repmat") {
                return Ok(vec![V::reshape_objects(args, name == "repmat")?]);
            }
            if nout == 1 && name == "properties" && controlled && args.len() == 1 {
                return Ok(vec![self.public_properties(class)?]);
            }
            if nout == 1 && name == "methods" && args.len() == 1 {
                return Ok(vec![self.public_methods(class)?]);
            }
            if nout == 1 && matches!(name, "ismethod" | "isprop") && args.len() == 2 {
                return Ok(vec![self.member_query(
                    obj,
                    args[1].text()?,
                    name == "ismethod",
                )?]);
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
            // Only a char vector denotes UTF-16 codes. Test before option
            // normalization so a scalar string does not enter this branch.
            if name == "double" && nout == 1 {
                if let [V::Text(s)] = args.as_slice() {
                    return super::text::codes(s).map(|v| vec![v]);
                }
            }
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
            if matches!(name, "isequaln" | "ismember")
                && args.iter().any(|v| matches!(v, V::Integer(..)))
            {
                for v in &mut args {
                    if matches!(v, V::Integer(..)) {
                        let V::Integer(_, inner) = std::mem::replace(v, V::Empty) else {
                            unreachable!()
                        };
                        *v = *inner;
                    }
                }
            }
            // These built-ins dispatch before value::call. Reuse the dense
            // kernels for the underlying exact 8/16/32-bit payload. Restore
            // only selected samples, never double indices or promoted sums.
            if matches!(args.first(), Some(V::Integer(..))) {
                let preserve = match name {
                    "sort" | "sortrows" | "flip" | "fliplr" | "flipud" | "circshift" | "rot90"
                    | "permute" | "ipermute" | "triu" | "tril" => Some(0),
                    "max" | "min"
                        if args.len() == 1 || (args.len() == 3 && matches!(args[1], V::Empty)) =>
                    {
                        Some(0)
                    }
                    "find" => Some(2),
                    "fft" | "ifft" | "sum" | "prod" | "mean" | "any" | "all" => Some(usize::MAX),
                    _ => None,
                };
                if let Some(position) = preserve {
                    let V::Integer(kind, inner) = std::mem::replace(&mut args[0], V::Empty) else {
                        unreachable!()
                    };
                    args[0] = *inner;
                    let mut results = self.invoke_global(name, args, nout)?;
                    if let Some(value) = results.get_mut(position) {
                        *value = kind.wrap(std::mem::replace(value, V::Empty))?;
                    }
                    return Ok(results);
                }
            }
            if matches!(name, "rand" | "randi") && nout == 1 {
                return Ok(vec![uniform::draw(
                    &mut self.references.random,
                    name,
                    args,
                )?]);
            }
            if matches!(name, "sub2ind" | "ind2sub") {
                return subscripts::convert(name, &args, nout);
            }
            if name == "accumarray" && nout == 1 {
                if let Some(V::Handle(h)) = args.get(3) {
                    if matches!(&**h,value::Handle::Named(k) if self.functions.contains_key(k.as_str()))
                    {
                        return Err("Réduction intégrée attendue".into());
                    }
                }
                return Ok(vec![subscripts::accumulate(&args)?]);
            }
            if name == "bsxfun" && nout == 1 && args.len() == 3 {
                let b = args.pop().unwrap();
                let a = args.pop().unwrap();
                let V::Handle(f) = &args[0] else {
                    return Err("Fonction attendue pour bsxfun".into());
                };
                let value::Handle::Named(key) = f.as_ref() else {
                    return Err("Fonction binaire nommée attendue pour bsxfun".into());
                };
                if self.functions.contains_key(key.as_str()) {
                    return Err("Opérateur intégré attendu pour bsxfun".into());
                }
                let op = match key.as_str() {
                    "plus" => "+",
                    "minus" => "-",
                    "times" => ".*",
                    "rdivide" => "./",
                    "ldivide" => ".\\",
                    "power" => ".^",
                    "eq" => "==",
                    "ne" => "~=",
                    "lt" => "<",
                    "gt" => ">",
                    "le" => "<=",
                    "ge" => ">=",
                    "and" => "&",
                    "or" => "|",
                    _ => return Err("Opérateur bsxfun non pris en charge".into()),
                };
                return Ok(vec![self.cache.binary(a, op, b)?]);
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
            if matches!(name, "sos2tf" | "sos2zp" | "zp2tf") {
                return value::sections(name, args, nout);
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
            if matches!(
                name,
                "norm" | "eig" | "svd" | "pinv" | "det" | "rank" | "cond" | "inv"
            ) && matches!(args.first(),Some(V::Num(m)|V::Tensor(_,m)) if m.logical)
            {
                return Err(format!("{name} attend une matrice flottante"));
            }
            if nout <= 1 && args.iter().any(|a| a.is_vacant()) {
                if let Some(result) = value::empty::call(name, &args) {
                    return result.map(|v| vec![v]);
                }
            }
            if matches!(name, "isequaln" | "ismember") {
                return membership::call(name, &args, nout);
            }
            if name == "vecnorm" {
                return crate::linalg::vecnorm(args, nout);
            }
            if name == "qr" {
                return crate::linalg::qr::decompose(args, nout);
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
            if matches!(
                name,
                "bitrevorder" | "digitrevorder" | "buffer" | "db" | "buttord" | "eqtflength"
            ) {
                return crate::signal::frames::call(name, &args, nout);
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
                        | "num2str"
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
                if matches!(&args[0], V::Tensor(..)) {
                    return super::reductions::extrema(name, args, nout);
                }
                let dim = if args.len() == 3 {
                    matrix::count(args[2].clone().number()?)?
                } else if args[0].shape().0 == 1 {
                    2
                } else {
                    1
                };
                let m = args.into_iter().next().unwrap().matrix()?;
                let (logical, single) = (m.logical, m.single);
                let mut outputs = matrix::extrema(name, m, dim)?;
                // Selected samples are copied verbatim. Position indices
                // always remain double, even for logical and single input.
                outputs[0].logical = logical;
                outputs[0].single = single;
                return Ok(outputs.into_iter().take(nout).map(V::Num).collect());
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
            let result = if matches!(name, "mldivide" | "mrdivide") && args.len() == 2 {
                let b = args.pop().unwrap();
                self.division(
                    args.pop().unwrap(),
                    if name == "mldivide" { "\\" } else { "/" },
                    b,
                )
            } else if matches!(name, "fft" | "ifft") {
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
        let options = f.contracts.as_ref().filter(|s| !s.options.is_empty());
        let grouped = f.contracts.as_ref().filter(|s| !s.repeating.is_empty());
        let variable_outputs = f.outputs.last() == Some(&"varargout");
        let fixed_outputs = f.outputs.len() - usize::from(variable_outputs);
        if f.outputs[..fixed_outputs].contains(&"varargout") {
            return Err(format!("{name} : varargout doit être la dernière sortie"));
        }
        if (!variadic && options.is_none() && grouped.is_none() && args.len() > f.inputs.len())
            || nout > 64
            || (!variable_outputs && nout > fixed_outputs)
        {
            return Err(format!(
                "Nombre d’arguments ou de sorties incorrect pour {name}"
            ));
        }
        let mut frame = Workspace::new();
        frame.insert("nargin".into(), V::scalar(args.len() as f64));
        frame.insert("nargout".into(), V::scalar(nout as f64));
        let arity = (args.len(), nout);
        let fixed = f.inputs.len()
            - usize::from(variadic)
            - options.map_or(0, |s| s.options.len())
            - grouped.map_or(0, |s| s.repeating.len());
        let mut args = args.into_iter();
        for (key, val) in f.inputs[..fixed].iter().zip(&mut args) {
            if *key != "~" {
                frame.insert(key.to_string(), val);
            }
        }
        if let Some(sig) = options {
            sig.collect_options(&mut frame, args)?;
        } else if let Some(signature) = grouped {
            signature.group(&mut frame, args)?;
        } else if variadic {
            let cols = args.len();
            frame.insert(
                "varargin".into(),
                V::Cells(usize::from(cols > 0), cols, args.collect()),
            );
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
        let method = std::mem::replace(&mut self.method, f.owner.map(|_| f.name));
        let status = (|| {
            if let Some(signature) = &f.contracts {
                self.bind_arguments(&signature.inputs)?;
                self.bind_options(signature)?;
            }
            if let Some(object) = instance {
                let initialized = self.initialize_parent(&f, object)?;
                self.vars.insert(f.outputs[0].into(), initialized);
                check(self.vars)?;
            }
            self.block(0, f.stop)?;
            if let Some(signature) = &f.contracts {
                self.bind_arguments(&signature.outputs[..nout.min(signature.outputs.len())])?;
            }
            Ok::<(), String>(())
        })();
        self.method = method;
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
        // varargout starts uninitialized. Extract cells only after the
        // caller frame has been restored, moving their values in order.
        let implicit = variable_outputs && nout == 0;
        let requested = if implicit { 1 } else { nout };
        let mut results = Vec::with_capacity(requested);
        for &key in f.outputs.iter().take(requested.min(fixed_outputs)) {
            match locals.remove(key) {
                Some(value) => results.push(value),
                None if implicit => return Ok(results),
                None => return Err(format!("{name} : sortie {key} non affectée")),
            }
        }
        let extra = requested.saturating_sub(fixed_outputs);
        if extra != 0 {
            let values = match locals.remove("varargout") {
                Some(V::Cells(.., values)) => values,
                Some(_) => {
                    return Err(format!(
                        "{name} : varargout doit être un tableau de cellules"
                    ))
                }
                None if implicit => return Ok(results),
                None => return Err(format!("{name} : sortie varargout non affectée")),
            };
            if values.len() < extra && !implicit {
                return Err(format!(
                    "{name} : sortie varargout{{{}}} non affectée",
                    values.len() + 1
                ));
            }
            results.extend(values.into_iter().take(extra));
        }
        Ok(results)
    }

    // Evaluate the entire right side before the first write. This preserves
    // permutations and lets the session roll back an error in a later setter.
    fn list_assignment(&mut self) -> Result<()> {
        let id = self.ident()?;
        let mut target = self.vars.get(id).cloned().unwrap_or(V::Empty);
        let (r, c) = target.shape();
        let brace = self.take("{");
        let indices = if brace {
            self.cell_targets(&mut target, 64)?
        } else if self.take("(") {
            self.offsets(r, c, false, None)?.2
        } else {
            (0..r * c).collect()
        };
        if !(1..=64).contains(&indices.len()) {
            return Err("Une à 64 sorties attendues".into());
        }
        let property = if brace {
            None
        } else {
            self.expect(".")?;
            Some(self.ident()?)
        };
        self.expect("]")?;
        self.expect("=")?;
        let values = self.output_list(indices.len())?;
        for (index, value) in indices.into_iter().zip(values) {
            match (&mut target, property) {
                (V::Cells(_, _, items), None) => items[index] = value,
                (V::Objects(_, _, items), Some(key)) => {
                    self.set_list_property(&mut items[index], key, value)?
                }
                (obj, Some(key)) if obj.object() => self.set_list_property(obj, key, value)?,
                _ => return Err("Cible de liste incompatible".into()),
            }
        }
        if self.peek() != ";" {
            self.text.push_str(&format!("{id} =\n{}", target.display()))
        }
        self.vars.insert(id.to_string(), target);
        check(self.vars)
    }

    fn output_list(&mut self, count: usize) -> Result<Vec<V>> {
        let name = self.ident()?;
        let values = if self.peek() == "@" {
            self.super_method(name, Some(count))?
        } else if self.peek() == "{" && matches!(self.vars.get(name), Some(V::Cells(..))) {
            self.next();
            let (r, c) = self.vars[name].shape();
            let ids = self.cell_list_indices(r, c)?;
            if ids.len() < count {
                return Err("Trop de sorties pour la liste de cellules".into());
            }
            let V::Cells(_, _, cells) = &self.vars[name] else {
                unreachable!()
            };
            let mut weight = 0;
            let mut values = Vec::with_capacity(count);
            for &i in &ids[..count] {
                weight += cells[i].weight(0)?;
                if weight > 2 * MAX {
                    return Err("Liste de cellules trop grande".into());
                }
                values.push(cells[i].clone());
            }
            values
        } else if matches!(self.peek(), "." | "(") && self.vars.get(name).is_some_and(V::object) {
            let mut obj = self.vars[name].clone();
            if self.take("(") {
                obj = self.index(obj, false)?
            }
            self.expect(".")?;
            let key = self.ident()?;
            if self.has_property(&obj, key)? {
                if count > obj.objects().len() {
                    return Err("Trop de sorties pour la liste de propriétés".into());
                }
                let mut values = Vec::with_capacity(count);
                let mut weight = 0;
                for item in &obj.objects()[..count] {
                    let v = self.read_property(item.clone(), key)?;
                    weight += v.weight(0)?;
                    if weight > 2 * MAX {
                        return Err("Liste de propriétés trop grande".into());
                    }
                    values.push(v);
                }
                values
            } else {
                self.call_member(obj, key, Some(count))?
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
            self.invoke(name, args, count)?
        };
        if values.len() != count {
            return Err("Nombre de sorties incompatible".into());
        }
        Ok(values)
    }

    pub(super) fn multi(&mut self) -> Result<()> {
        self.expect("[")?;
        let target = self.vars.get(self.peek());
        let indexed = self.t.get(self.at + 1).is_some_and(|t| match t.s {
            "{" => matches!(target, None | Some(V::Empty | V::Cells(..))),
            "." | "(" => target.is_some_and(V::object),
            _ => false,
        });
        if indexed {
            return self.list_assignment();
        }
        let ids = self.names("]")?;
        self.expect("=")?;
        let values = self.output_list(ids.len())?;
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
