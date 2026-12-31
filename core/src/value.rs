use crate::{
    matrix::{self, Matrix, MAX, Z},
    Result, Workspace,
};
pub const MAX_CELLS: usize = 16_384;

#[derive(Clone, Debug)]
pub enum Handle {
    Named(String),
    Anonymous {
        inputs: Vec<String>,
        body: String,
        captured: Workspace,
    },
}

#[derive(Clone, Debug)]
pub enum Data {
    Handle(std::sync::Arc<Handle>),
    Num(Matrix),
    Sparse(std::sync::Arc<crate::sparse::Sparse>),
    Tensor(Vec<usize>, Matrix),
    Records(usize, usize, Vec<Workspace>),
    Text(String),
    Missing,
    // String leaves are Text or Missing. Neither empty text nor the literal
    // '<missing>' is a sentinel. Storage follows MATLAB column-major order.
    Strings(usize, usize, Vec<Data>),
    Record(Workspace),
    // Controlled classes must reload their definition before member access.
    // This flag follows value copies across separate project executions.
    Object(String, Workspace, bool),
    Reference(String, u64),
    // Nonempty homogeneous arrays of scalar objects, in column order.
    Objects(usize, usize, Vec<Data>),
    Cells(usize, usize, Vec<Data>),
    Empty,
    // Preserve the shape of an empty row without introducing zero-width
    // dense buffers into the numerical kernels.
    EmptyRow,
    // Preserve class and both axes without allocating a dense payload.
    Vacant(usize, usize, EmptyKind, Option<Box<[usize]>>),
    Integer(IntegerKind, Box<Data>),
}

pub(crate) mod empty;
pub use empty::EmptyKind;
mod integer;
pub use integer::IntegerKind;

impl Data {
    pub fn object(&self) -> bool {
        matches!(
            self,
            Self::Object(..) | Self::Reference(..) | Self::Objects(..)
        )
    }
    pub fn reference(&self) -> bool {
        match self {
            Self::Reference(..) => true,
            Self::Objects(_, _, items) => matches!(items.first(), Some(Self::Reference(..))),
            _ => false,
        }
    }
    pub fn scalar(x: impl Into<Z>) -> Self {
        Self::Num(Matrix::scalar(x))
    }
    pub fn boolean(x: bool) -> Self {
        Self::Num(Matrix::scalar(x as u8 as f64).typed(true))
    }
    pub fn matrix(self) -> Result<Matrix> {
        match self {
            Self::Num(m) => Ok(m),
            _ => Err("Matrice numérique attendue".into()),
        }
    }
    pub fn number(self) -> Result<f64> {
        self.matrix()?.number()
    }
    pub fn text(&self) -> Result<&str> {
        match self {
            Self::Text(t) => Ok(t),
            Self::Strings(1, 1, v) => v[0].text(),
            _ => Err("Texte attendu".into()),
        }
    }
    pub(crate) fn quoted(s: &str) -> Self {
        let q = &s[..1];
        let value = Self::Text(s[1..s.len() - 1].replace(&q.repeat(2), q));
        if q == "\"" {
            Self::Strings(1, 1, vec![value])
        } else {
            value
        }
    }
    pub(crate) fn as_char_option(&mut self) {
        if let Self::Strings(1, 1, v) = self {
            if matches!(v[0], Self::Text(_)) {
                *self = v.remove(0);
            }
        }
    }
    pub fn shape(&self) -> (usize, usize) {
        match self {
            Self::Sparse(s) => (s.rows, s.cols),
            Self::Tensor(_, m) | Self::Num(m) => (m.rows, m.cols),
            Self::Strings(r, c, _)
            | Self::Records(r, c, _)
            | Self::Cells(r, c, _)
            | Self::Objects(r, c, _) => (*r, *c),
            Self::Text(t) => (1, t.chars().count()),
            Self::Missing
            | Self::Handle(_)
            | Self::Record(_)
            | Self::Object(..)
            | Self::Reference(..) => (1, 1),
            Self::Integer(_, v) => v.shape(),
            Self::Vacant(r, c, ..) => (*r, *c),
            Self::Empty => (0, 0),
            Self::EmptyRow => (1, 0),
        }
    }
    pub fn kind(&self) -> &str {
        match self {
            Self::Integer(k, _) => k.name(),
            Self::Vacant(_, _, k, _) => k.name(),
            Self::Sparse(s) if s.logical => "logical",
            Self::Sparse(s) if s.val.iter().any(|v| v.im != 0.) => "complex double",
            Self::Sparse(_) => "double",
            Self::Tensor(_, m) | Self::Num(m) if m.logical => "logical",
            Self::Tensor(_, m) | Self::Num(m) if m.single => {
                if m.complex() {
                    "complex single"
                } else {
                    "single"
                }
            }
            Self::Tensor(_, m) | Self::Num(m) if m.complex() => "complex double",
            Self::Tensor(..) | Self::Num(_) | Self::Empty | Self::EmptyRow => "double",
            Self::Handle(_) => "function_handle",
            Self::Object(class, ..) | Self::Reference(class, _) => class,
            Self::Objects(_, _, items) => items[0].kind(),
            Self::Records(..) | Self::Record(_) => "struct",
            Self::Cells(..) => "cell",
            Self::Text(_) => "char",
            Self::Strings(..) => "string",
            Self::Missing => "missing",
        }
    }
    pub fn bytes(&self) -> usize {
        match self {
            Self::Integer(k, v) => v.bytes() / 8 * k.width(),
            Self::Sparse(s) => 8 * s.ptr.len() + 24 * s.val.len(),
            Self::Tensor(_, m) | Self::Num(m) if m.logical => m.data.len(),
            Self::Records(_, _, rows) => {
                rows.iter().flat_map(|m| m.values()).map(Self::bytes).sum()
            }
            Self::Tensor(_, m) | Self::Num(m) => m.data.len() * if m.complex() { 16 } else { 8 },
            Self::Object(_, v, _) | Self::Record(v) => v.values().map(Self::bytes).sum(),
            Self::Reference(..) => 8,
            Self::Strings(_, _, v) | Self::Cells(_, _, v) | Self::Objects(_, _, v) => {
                v.iter().map(Self::bytes).sum()
            }
            Self::Text(t) => t.encode_utf16().count() * 2,
            Self::Missing | Self::Handle(_) | Self::Empty | Self::EmptyRow | Self::Vacant(..) => 0,
        }
    }
    pub fn weight(&self, depth: usize) -> Result<usize> {
        if depth > 16 {
            return Err("Valeur trop imbriquée".into());
        }
        let add = |total: usize, v: &Self| -> Result<usize> {
            Ok(total.saturating_add(v.weight(depth + 1)?))
        };
        match self {
            Self::Records(_, _, rows) => rows.iter().try_fold(1, |n, rec| {
                rec.values().try_fold(n + 1 + 8 * rec.len(), add)
            }),
            Self::Integer(_, v) => v.weight(depth + 1),
            Self::Sparse(s) => Ok(s.ptr.len() + 2 * s.val.len()),
            Self::Tensor(_, m) | Self::Num(m) => Ok(m.data.len()),
            Self::Record(v) if v.len() > 256 => Err("Trop de champs".into()),
            Self::Object(_, v, _) | Self::Record(v) => v.values().try_fold(8 * v.len() + 1, add),
            Self::Reference(..) => Ok(1),
            Self::Strings(_, _, v) | Self::Cells(_, _, v) | Self::Objects(_, _, v) => {
                v.iter().try_fold(8 * v.len() + 1, add)
            }
            Self::Text(t) => Ok(t.len() + 1),
            Self::Handle(h) => match h.as_ref() {
                Handle::Named(name) => Ok(name.len() + 1),
                Handle::Anonymous { body, captured, .. } => {
                    captured.values().try_fold(body.len() + 1, add)
                }
            },
            Self::Missing | Self::Empty | Self::EmptyRow | Self::Vacant(..) => Ok(1),
        }
    }
    fn brief(&self) -> String {
        match self {
            Self::Num(m) if m.data.len() == 1 => m.display().trim().to_string(),
            Self::Text(t) => format!("'{}'", t.chars().take(64).collect::<String>()),
            _ => {
                let (r, c) = self.shape();
                format!("[{r}×{c} {}]", self.kind())
            }
        }
    }
    pub fn display(&self) -> String {
        match self {
            Self::Integer(_, v) => v.display(),
            Self::Handle(h) => match h.as_ref() {
                Handle::Named(name) => format!("@{name}\n"),
                Handle::Anonymous { inputs, body, .. } => {
                    format!("@({}) {body}\n", inputs.join(","))
                }
            },
            Self::Records(r, c, rows) => format!(
                "{r}×{c} struct: {}\n",
                rows[0].keys().cloned().collect::<Vec<_>>().join(", ")
            ),
            Self::Tensor(d, m) => format!("{d:?} {}\n{}", self.kind(), m.display()),
            Self::Sparse(s) => {
                let mut text = format!(
                    "{}×{} sparse · {} coefficients non nuls\n",
                    s.rows,
                    s.cols,
                    s.val.len()
                );
                for (i, j, x) in s.entries().take(24) {
                    text.push_str(&format!("  ({},{})  {}\n", i + 1, j + 1, x))
                }
                text
            }
            Self::Num(m) => m.display(),
            Self::Object(class, _, true) | Self::Reference(class, _) => format!("1×1 {class}\n"),
            Self::Objects(r, c, _) => format!("{r}×{c} {}\n", self.kind()),
            Self::Object(_, map, false) | Self::Record(map) => map
                .iter()
                .take(32)
                .map(|(k, v)| format!("{k}: {}\n", v.brief()))
                .collect(),
            Self::Text(t) => format!("{}\n", t.chars().take(4096).collect::<String>()),
            Self::Strings(rows, cols, v) => {
                let mut out = String::new();
                for i in 0..(*rows).min(12) {
                    for j in 0..(*cols).min(10) {
                        if j > 0 {
                            out.push('\t');
                        }
                        let remaining = 4096usize.saturating_sub(out.len());
                        out.extend(
                            v[i + j * rows]
                                .text()
                                .unwrap_or("<missing>")
                                .chars()
                                .take(remaining),
                        );
                    }
                    out.push('\n');
                }
                out
            }
            Self::Cells(rows, cols, v) => {
                let mut out = String::new();
                for i in 0..(*rows).min(12) {
                    for j in 0..(*cols).min(10) {
                        if j > 0 {
                            out.push('\t')
                        }
                        out.push_str(&format!("{{{}}}", v[i + j * rows].brief()))
                    }
                    out.push('\n')
                }
                out
            }
            Self::Missing => "<missing>\n".into(),
            Self::Empty | Self::EmptyRow | Self::Vacant(..) => "[]\n".into(),
        }
    }
    pub fn field(&self, name: &str) -> Result<&Self> {
        if let Self::Object(_, map, false) | Self::Record(map) = self {
            map.get(name)
                .ok_or_else(|| format!("Champ inconnu : {name}"))
        } else {
            Err("Structure attendue".into())
        }
    }
    pub fn binary(self, op: &str, b: Self) -> Result<Self> {
        if matches!(self, Self::Integer(..)) || matches!(b, Self::Integer(..)) {
            return integer::binary(self, op, b);
        }
        if self.is_vacant() || b.is_vacant() {
            return empty::binary(&self, op, &b);
        }
        if matches!(self, Self::Sparse(_)) || matches!(b, Self::Sparse(_)) {
            return crate::sparse::binary(&self, op, &b);
        }
        if matches!(&self, Self::Tensor(..)) || matches!(&b, Self::Tensor(..)) {
            return paged::binary(self, op, b);
        }
        Ok(Self::Num(self.matrix()?.binary(op, b.matrix()?)?))
    }
}

fn cross(mut args: Vec<Data>) -> Result<Data> {
    let dims = args[0].dims();
    if dims != args[1].dims() {
        return Err("cross attend deux tableaux de même taille".into());
    }
    let axis = if args.len() == 3 {
        matrix::count(args.remove(2).number()?)? - 1
    } else {
        dims.iter().position(|&n| n == 3).unwrap_or(dims.len())
    };
    if dims.get(axis) != Some(&3) {
        return Err("cross attend une dimension de longueur 3".into());
    }
    let dense = |v| match v {
        Data::Num(m) | Data::Tensor(_, m) if !m.logical => Ok(m.data),
        _ => Err("cross attend des tableaux numériques denses"),
    };
    let mut a = dense(args.remove(0))?;
    let b = dense(args.remove(0))?;
    // Column-major storage. Load a complete triple before replacing it.
    // The matrix buffer detaches on write if the workspace still owns it.
    let stride: usize = dims[..axis].iter().product();
    for (x, y) in a
        .chunks_exact_mut(3 * stride)
        .zip(b.chunks_exact(3 * stride))
    {
        for i in 0..stride {
            let j = i + stride;
            let k = j + stride;
            let (u, v, w) = (x[i], x[j], x[k]);
            x[i] = v * y[k] - w * y[j];
            x[j] = w * y[i] - u * y[k];
            x[k] = u * y[j] - v * y[i];
        }
    }
    Data::shaped(
        dims,
        Matrix {
            rows: a.len(),
            cols: 1,
            data: a,
            single: false,
            logical: false,
        },
    )
}

// A cell argument denotes parenthesized indexing, never brace expansion.
// Only one element is selected. Check bounds before column-major arithmetic.
fn field_index(index: &Data, rows: usize, cols: usize) -> Result<usize> {
    let Data::Cells(_, _, parts) = index else {
        return Err("Cellule d’indices attendue".into());
    };
    let sub = |part: &Data, bound: usize| -> Result<usize> {
        if let Data::Num(m) = part {
            if !m.logical {
                let k = matrix::count(m.number()?)?;
                if k <= bound {
                    return Ok(k - 1);
                }
            }
        }
        Err("Indice scalaire hors limites".into())
    };
    match parts.as_slice() {
        [k] => sub(k, rows * cols),
        [i, j] => Ok(sub(i, rows)? + rows * sub(j, cols)?),
        _ => Err("Un ou deux indices attendus".into()),
    }
}

fn field_path(mut args: Vec<Data>, value: Option<Data>) -> Result<Data> {
    use Data::*;
    let mut root = args.remove(0);
    let mut current = &mut root;
    let mut path = args.as_slice();
    let mut depth = 0;
    loop {
        depth += 1;
        if depth > 16 {
            return Err("Chemin de champs trop profond".into());
        }
        let index = if let [cell @ Cells(..), tail @ ..] = path {
            let (r, c) = current.shape();
            path = tail;
            Some(field_index(cell, r, c)?)
        } else {
            None
        };
        let [Text(key), tail @ ..] = path else {
            return Err("Champ attendu".into());
        };
        if !crate::script::valid_name(key) {
            return Err("Nom de champ MATLAB attendu".into());
        }
        let fields = match current {
            Record(fields) => fields,
            Records(_, _, records) => {
                if value.is_some() && index.is_none() {
                    return Err("Indice de structure attendu".into());
                }
                let row = &mut records[index.unwrap_or(0)];
                if value.is_some() && !row.contains_key(key) {
                    return Err("Ajout de champ sur un tableau non pris en charge".into());
                }
                row
            }
            _ => return Err("Structure attendue".into()),
        };
        if tail.is_empty() {
            if let Some(v) = value {
                fields.insert(key.clone(), v);
                break;
            }
            return fields
                .remove(key)
                .ok_or_else(|| format!("Champ absent : {key}"));
        }
        if value.is_some() && matches!(tail[0], Text(_)) {
            current = fields
                .entry(key.clone())
                .or_insert_with(|| Record(Workspace::new()));
        } else {
            current = fields
                .get_mut(key)
                .ok_or_else(|| format!("Champ absent : {key}"))?;
        }
        if let [cell @ Cells(..)] = tail {
            let (r, c) = current.shape();
            let k = field_index(cell, r, c)?;
            match (current, value) {
                (Num(m), None) => {
                    return Ok(Num(Matrix::scalar(m.data[k])
                        .typed(m.logical)
                        .precision(m.single)))
                }
                (Num(m), Some(v)) => crate::arrays::assign(m, vec![k], v)?,
                (Cells(_, _, items), None) => return Ok(Cells(1, 1, vec![items.swap_remove(k)])),
                (Cells(_, _, items), Some(Cells(1, 1, mut v))) => items[k] = v.remove(0),
                (Records(_, _, rows), None) => return Ok(Record(rows.swap_remove(k))),
                (Record(fields), None) => return Ok(Record(std::mem::take(fields))),
                _ => return Err("Indexation de champ non prise en charge".into()),
            }
            break;
        }
        path = tail;
    }
    if root.weight(0)? > 2 * MAX {
        return Err("Structure trop volumineuse".into());
    }
    Ok(root)
}

mod bits;
mod construct;
mod cylindrical;
mod distributions;
mod elementary;
mod fitting;
mod geometry;
mod integrals;
mod measurements;
mod observations;
mod paged;
mod prediction;
mod probability;
mod responses;
mod scientific;
mod sections;
mod sets;
mod sliding;
mod special;
mod waveforms;
pub(crate) use geometry::geometry;
pub(crate) use sections::sections;

pub fn call(name: &str, mut args: Vec<Data>) -> Result<Data> {
    use Data::*;
    if matches!(
        name,
        "bitand" | "bitor" | "bitxor" | "bitcmp" | "bitget" | "bitset" | "bitshift"
    ) {
        return bits::call(name, args);
    }
    if let Some(k) = IntegerKind::from_name(name) {
        if args.len() != 1 {
            return Err("Un argument numérique attendu".into());
        }
        return k.wrap(args.remove(0));
    }
    if matches!(name, "intmin" | "intmax") && args.len() <= 1 {
        return integer::limits(name, &args);
    }
    if args.iter().any(|a| matches!(a, Integer(..))) {
        return integer::call(name, args);
    }

    if args.iter().any(Data::is_vacant)
        || matches!(name, "zeros" | "ones" | "eye" | "true" | "false")
    {
        if let Some(result) = empty::call(name, &args) {
            return result;
        }
    }
    if matches!(name, "zeros" | "ones" | "eye")
        && args.len() >= 2
        && args.last().unwrap().text().is_ok()
    {
        let precision = args.pop().unwrap();
        let kind = precision.text()?;
        if !matches!(kind, "single" | "double") {
            return Err("Type single ou double attendu".into());
        }
        return call(kind, vec![dispatch(name, args)?]);
    }
    // setdiff returns elements of its first operand in their original class.
    let operands = if name == "setdiff" && !args.is_empty() {
        &args[..1]
    } else {
        &args[..]
    };
    let single = operands
        .iter()
        .any(|a| matches!(a,Num(m)|Tensor(_,m) if m.single));
    if matches!(name, "single" | "double") && args.len() == 1 {
        let v = args.into_iter().next().unwrap();
        let dim = v.dims();
        return match v {
            Num(m) | Tensor(_, m) => Data::shaped(dim, m.typed(false).precision(name == "single")),
            v @ (Empty | EmptyRow) if name == "double" => Ok(v),
            _ => Err("Conversion attendue sur un tableau dense non vide".into()),
        };
    }
    if name == "isequal" && args.len() >= 2 {
        return numeric_equal(&args);
    }
    // For pairwise extrema both operands determine the output class.
    // A window width, dimension or endpoint policy is not a data operand.
    let logical_extrema = match name {
        "min" | "max" => args
            .iter()
            .all(|v| matches!(v, Num(m)|Tensor(_,m) if m.logical)),
        "movmin" | "movmax" => matches!(args.first(), Some(Num(m)) if m.logical),
        _ => false,
    };
    let value = dispatch(name, args)?;
    if logical_extrema {
        return Ok(match value {
            Num(m) => Num(m.typed(true)),
            Tensor(d, m) => Tensor(d, m.typed(true)),
            other => other,
        });
    }
    if single
        && !matches!(
            name,
            "numel"
                | "mldivide"
                | "mrdivide"
                | "size"
                | "length"
                | "nnz"
                | "ndims"
                | "find"
                | "zeros"
                | "ones"
                | "eye"
                | "pascal"
                | "gammainc"
                | "hilb"
                | "true"
                | "false"
        )
    {
        return Ok(match value {
            Num(m) => Num(m.precision(true)),
            Tensor(d, m) => Tensor(d, m.precision(true)),
            other => other,
        });
    }
    Ok(value)
}
// Equality has no scalar expansion. Never materialize the dense equivalent
// of two CSC inputs, and do not shortcut shared buffers containing NaNs.
fn numeric_equal(args: &[Data]) -> Result<Data> {
    use Data::*;
    if !args.iter().all(|v| {
        matches!(
            v,
            Num(_) | Tensor(..) | Sparse(_) | Empty | EmptyRow | Vacant(..)
        )
    }) {
        return Err("isequal attend ici des tableaux numériques".into());
    }
    let dims = args[0].dims();
    Ok(Data::boolean(args[1..].iter().all(|v| {
        if v.dims() != dims {
            return false;
        }
        match (&args[0], v) {
            (Sparse(a), Sparse(b)) => a.ptr == b.ptr && a.row == b.row && a.val == b.val,
            (Num(m), Sparse(s)) | (Sparse(s), Num(m)) => {
                m.data.iter().enumerate().all(|(i, z)| *z == s.get(i))
            }
            (Num(a) | Tensor(_, a), Num(b) | Tensor(_, b)) => a.data.iter().eq(b.data.iter()),
            (Empty | EmptyRow | Vacant(..), _) | (_, Empty | EmptyRow | Vacant(..)) => true,
            _ => false,
        }
    })))
}
fn dispatch(name: &str, mut args: Vec<Data>) -> Result<Data> {
    if name == "logical"
        && matches!(args.first(),Some(Data::Num(m)) if m.data.iter().any(|z|z.is_nan()||z.im!=0.))
    {
        return Err("logical · valeurs réelles sans NaN attendues".into());
    }
    if name == "inv" && matches!(args.first(),Some(Data::Num(m)) if m.logical) {
        return Err("inv attend une matrice flottante".into());
    }
    if matches!(
        name,
        "exp" | "cos" | "sin" | "tan" | "log" | "log10" | "sqrt"
    ) && matches!(args.first(),Some(Data::Num(m)|Data::Tensor(_,m)) if m.logical)
    {
        return Err("Argument flottant attendu".into());
    }
    if matches!(name, "and" | "or" | "xor" | "not")
        && args
            .iter()
            .any(|a| matches!(a,Data::Num(m)|Data::Tensor(_,m) if m.complex()))
    {
        return Err("Valeurs réelles attendues pour une opération logique".into());
    }
    if let Some(op) = elementary::operation(name).or_else(|| special::operation(name)) {
        return op.apply(name, args);
    }
    use Data::*;
    let bool_value = |b: bool| Ok(Data::boolean(b));
    let count = |i: usize| args[i].clone().number().and_then(matrix::count);
    match (name, args.len()) {
        (
            "betainc" | "gammainc" | "psi" | "besselj" | "besseli" | "bessely" | "besselh"
            | "besselk" | "betaincinv" | "gammaincinv" | "erfinv" | "erfcinv" | "normpdf"
            | "normcdf" | "norminv" | "lognpdf" | "logncdf" | "logninv" | "exppdf" | "expcdf"
            | "expinv" | "tpdf" | "tcdf" | "tinv" | "gamcdf" | "gampdf" | "gaminv" | "betapdf"
            | "betacdf" | "betainv" | "chi2pdf" | "chi2cdf" | "chi2inv",
            _,
        ) => scientific::evaluate(name, args),
        (_, _) if distributions::arity(name).is_some() => scientific::evaluate(name, args),
        ("skewness" | "kurtosis" | "mad" | "zscore", 1..=3)
        | ("moment", 2 | 3)
        | ("iqr" | "range" | "geomean" | "harmmean" | "rssq" | "peak2rms" | "peak2peak", 1 | 2) => {
            measurements::evaluate(name, args)
        }
        ("chebwin" | "enbw", 1 | 2)
        | ("diric", 2)
        | ("cconv", 2 | 3)
        | ("gauspuls", 1..=5)
        | ("sgolayfilt", 3..=5) => waveforms::evaluate(name, args),
        (
            "toeplitz" | "hankel" | "issymmetric" | "ishermitian" | "magic" | "invhilb"
            | "hadamard" | "wilkinson",
            1 | 2,
        )
        | ("isdiag" | "trace" | "vander" | "compan", 1)
        | ("kron", 2)
        | ("blkdiag", 1..)
        | ("repmat" | "repelem", 2..=17) => construct::evaluate(name, &args),
        ("union" | "intersect" | "setdiff" | "setxor", 2..=4) => sets::evaluate(name, &args),
        ("polyfit", 3) | ("poly" | "roots", 1) | ("polyarea", 2 | 3) | ("deconv", 2) => {
            fitting::evaluate(name, &args)
        }
        ("inpolygon", 4) => geometry::inpolygon(&args),
        ("cov", 1..=3)
        | ("corr", 1..=4)
        | ("corrcoef", 1 | 2)
        | ("pdist", 1..=3)
        | ("pdist2", 2..=4)
        | ("squareform" | "tiedrank", 1)
        | ("quantile" | "prctile", 2 | 3) => observations::evaluate(name, &args),
        ("median", 1..=3) => sliding::median(&args),
        ("unwrap", 1..=3)
        | ("medfilt1", 1..=6)
        | ("movmedian" | "movprod" | "movstd" | "movvar", 2..=7) => sliding::evaluate(name, &args),
        ("aryule" | "arburg" | "lpc" | "rc2ac" | "poly2ac", 2)
        | ("levinson", 1 | 2)
        | ("rc2poly" | "poly2rc" | "ac2rc" | "ac2poly", 1) => prediction::evaluate(name, &args),
        ("isstable", 1 | 2) => sections::stable(&args),
        ("xcorr", 1..=4) if matches!(args[0], Tensor(..)) => {
            // MATLAB treats each column of each page as a signal.
            let Tensor(_, m) = args.remove(0) else {
                unreachable!()
            };
            args.insert(0, Num(m));
            responses::evaluate(name, &args)
        }
        ("filtic", 3 | 4)
        | ("stepz" | "freqs", 3)
        | ("sosfilt", 2 | 3)
        | ("grpdelay" | "phasez", 3..=5)
        | ("xcov", 1..=4)
        | ("xcorr", 3 | 4) => responses::evaluate(name, &args),
        ("xcorr", 1 | 2)
            if matches!(&args[0],Num(m) if m.rows>1&&m.cols>1)
                || matches!(args.get(1), Some(Text(_)))
                || matches!(args.get(1),Some(Num(m)) if m.data.len()==1) =>
        {
            responses::evaluate(name, &args)
        }
        ("expm" | "logm" | "sqrtm" | "rcond", 1) | ("chol", 1 | 2) => {
            crate::linalg::functions::evaluate(name, args)
        }
        ("nchoosek", 2) => measurements::choose(args),
        ("pascal", 1..=3) => special::pascal(args),
        ("hilb", 1) => {
            let n = count(0)?;
            Ok(Num(Matrix::new(n, n, |i, j| 1.0 / ((i + j + 1) as f64))?))
        }
        ("cross", 2 | 3) => cross(args),
        ("mldivide" | "mrdivide", 2) => {
            let left = args.remove(0);
            left.binary(if name == "mldivide" { "\\" } else { "/" }, args.remove(0))
        }
        ("sparse", 1..=3 | 5) | ("speye", 1 | 2) => crate::sparse::make(name, args),
        ("issparse", 1) => bool_value(matches!(args[0], Sparse(_))),
        ("full", 1) => match args.remove(0) {
            Sparse(s) => s.dense(),
            v @ (Num(_) | Tensor(..) | Empty | EmptyRow) => Ok(v),
            _ => Err("Tableau numérique attendu".into()),
        },
        ("nnz" | "isreal" | "islogical" | "isnumeric" | "transpose" | "ctranspose", 1)
            if matches!(args[0], Sparse(_)) =>
        {
            let Sparse(s) = &args[0] else { unreachable!() };
            match name {
                "nnz" => Ok(Data::scalar(s.val.len() as f64)),
                "isreal" => bool_value(s.val.iter().all(|v| v.im == 0.)),
                "islogical" => bool_value(s.logical),
                "isnumeric" => bool_value(!s.logical),
                _ => s.transpose(name == "ctranspose"),
            }
        }
        ("round", 2 | 3) => {
            let significant = match args
                .get(2)
                .map(Data::text)
                .transpose()?
                .unwrap_or("decimals")
            {
                "significant" => true,
                "decimals" => false,
                _ => return Err("Mode decimals ou significant attendu".into()),
            };
            let n = args[1].clone().number()?;
            if !(-308. ..=308.).contains(&n) || n.fract() != 0. || significant && n < 1. {
                return Err("Nombre entier de chiffres invalide".into());
            }
            let round = |x: f64| {
                if !x.is_finite() || x == 0. {
                    return x;
                }
                let digits = if significant {
                    n as i32 - 1 - x.abs().log10().floor() as i32
                } else {
                    n as i32
                };
                if digits > 308 {
                    return x;
                }
                if digits < -308 {
                    return 0.;
                }
                let factor = 10f64.powi(digits.abs());
                let scaled = if digits >= 0 { x * factor } else { x / factor };
                if !scaled.is_finite() || scaled.abs() >= 4503599627370496. {
                    return x;
                }
                let half = scaled.abs().floor() + 0.5;
                let v = if (scaled.abs() - half).abs() <= f64::EPSILON * half {
                    half.copysign(scaled)
                } else {
                    scaled
                };
                if digits >= 0 {
                    v.round() / factor
                } else {
                    v.round() * factor
                }
            };
            let mut m = args.remove(0).matrix()?;
            m.logical = false;
            for x in &mut m.data {
                x.re = round(x.re);
                x.im = round(x.im)
            }
            Ok(Num(m))
        }
        ("conv2", 2..=4) => crate::signal::conv2(args),
        (_, _) if crate::signal::library::supports(name) => {
            crate::signal::library::call(name, args)
        }
        ("hilbert", 1 | 2) => crate::fourier::hilbert(args),
        ("dct" | "idct", 1..=5) if matches!(&args[0],Num(m)|Tensor(_,m) if m.logical) => {
            Err("Entrée flottante attendue pour la transformée cosinus".into())
        }
        ("dct" | "idct", 1..=5)
        | ("dct2" | "idct2", 1..=3)
        | ("dctmtx" | "dftmtx", 1)
        | ("interpft", 2 | 3) => crate::fourier::transform(name, args),
        ("cummin" | "cummax" | "cumsum" | "cumprod", 1..=4) => {
            crate::signal::cumulative::call(name, args)
        }
        ("interp1", 2..=5) => crate::signal::interpolation::call(args),
        (
            "mag2db" | "db2mag" | "pow2db" | "db2pow" | "logical" | "not" | "isnan" | "isinf"
            | "isfinite" | "abs" | "real" | "imag" | "angle" | "conj" | "sqrt" | "log" | "log10"
            | "ceil" | "floor" | "round" | "exp" | "sin" | "cos" | "tan" | "sinc" | "nextpow2",
            1,
        ) if matches!(args[0], Tensor(..)) => {
            let Tensor(dims, m) = args.remove(0) else {
                unreachable!()
            };
            if name == "logical" && m.data.iter().any(|z| z.is_nan() || z.im != 0.) {
                return Err("logical · valeurs réelles sans NaN attendues".into());
            }
            Data::shaped(dims, matrix::call(name, vec![m])?)
        }
        ("conv", 2 | 3)
        | ("xcorr", 1 | 2)
        | ("polyval", 2)
        | ("trapz" | "cumtrapz", 1..=3)
        | ("blackman" | "hann" | "hamming" | "rms", 1 | 2)
        | ("tukeywin" | "gausswin" | "blackmanharris", 1 | 2)
        | ("flattopwin" | "nuttallwin" | "kaiser", 1 | 2)
        | ("barthannwin" | "bohmanwin" | "parzenwin" | "triang", 1)
        | ("diff", 1..=3)
        | ("detrend", 1..=8)
        | ("movsum" | "movmean" | "movmin" | "movmax", 2..=6)
        | ("bartlett" | "rectwin", 1) => crate::signal::call(name, args),
        ("isobject", 1) => bool_value(args[0].object()),
        ("class", 1) => Ok(Text(args[0].kind().trim_start_matches("complex ").into())),
        ("isa", 2) => bool_value(args[0].kind().trim_start_matches("complex ") == args[1].text()?),
        ("properties", 1) if matches!(args[0], Object(_, _, false)) => {
            let Object(_, map, _) = args.remove(0) else {
                unreachable!()
            };
            if map.is_empty() {
                return Ok(Empty);
            }
            Ok(Cells(map.len(), 1, map.into_keys().map(Text).collect()))
        }
        ("norm", 2) if matches!(&args[1],Text(t) if t=="fro") => {
            let m = args.remove(0).matrix()?;
            Ok(Data::scalar(
                m.data.iter().fold(0.0_f64, |acc, z| acc.hypot(z.norm())),
            ))
        }
        ("diag", 1 | 2) => paged::diag(args),
        ("isfloat", 1) => bool_value(matches!(
            args[0].kind(),
            "single" | "double" | "complex double" | "complex single"
        )),
        ("isinteger", 1) => bool_value(matches!(
            args[0].kind(),
            "uint8" | "uint16" | "uint32" | "uint64" | "int8" | "int16" | "int32" | "int64"
        )),
        ("nonzeros" | "unique" | "eps", 1) => paged::inspect(name, args.remove(0)),
        ("std" | "var", 1..=3) | ("dot", 2 | 3) => paged::reduce(name, args),
        ("and" | "or" | "xor" | "min" | "max" | "complex", 2)
            if args.iter().any(|a| matches!(a, Tensor(..))) =>
        {
            let op = match name {
                "and" => "&",
                "or" => "|",
                n => n,
            };
            args.remove(0).binary(op, args.remove(0))
        }
        ("isreal" | "nnz", 1) if matches!(args[0], Tensor(..)) => {
            let Tensor(_, m) = args.remove(0) else {
                unreachable!()
            };
            Ok(Num(matrix::call(name, vec![m])?))
        }
        ("struct", n) if n % 2 == 0 => crate::arrays::records(args),
        ("reshape", n) if n >= 2 => crate::arrays::shape_call(name, args),
        ("zeros" | "ones" | "true" | "false", n) if n > 0 => crate::arrays::shape_call(name, args),
        ("cat", n) if n >= 2 => crate::arrays::stack(args),
        ("horzcat" | "vertcat", n) if n >= 1 => {
            args.insert(0, Data::scalar(if name == "horzcat" { 2. } else { 1. }));
            crate::arrays::stack(args)
        }
        ("isscalar" | "isvector" | "ismatrix" | "isrow" | "iscolumn", 1) => {
            let shape = args[0].dims();
            bool_value(
                shape.len() == 2
                    && match name {
                        "isscalar" => shape[0] == 1 && shape[1] == 1,
                        "isvector" => shape[0] == 1 || shape[1] == 1,
                        "isrow" => shape[0] == 1,
                        "iscolumn" => shape[1] == 1,
                        _ => true,
                    },
            )
        }
        ("ndims", 1) => Ok(Data::scalar(args[0].dims().len() as f64)),
        ("squeeze", 1) => match args.remove(0) {
            Tensor(d, m) => {
                let mut dims: Vec<_> = d.into_iter().filter(|n| *n > 1).collect();
                while dims.len() < 2 {
                    dims.push(1)
                }
                Data::shaped(dims, m)
            }
            v => Ok(v),
        },
        ("cell", 1 | 2) => {
            // Validate axes independently: a zero product must not bypass
            // the bounds used by the cell indexer and checkpoint reader.
            let dimension = |x: f64| {
                if x.fract() != 0. || !(0.0..=MAX_CELLS as f64).contains(&x) {
                    return Err(format!(
                        "Dimension de cellule entre 0 et {MAX_CELLS} attendue"
                    ));
                }
                Ok(x as usize)
            };
            let (r, c) = if args.len() == 2 {
                (
                    dimension(args.remove(0).number()?)?,
                    dimension(args.remove(0).number()?)?,
                )
            } else {
                let size = args.remove(0).matrix()?;
                if (size.rows, size.cols) == (1, 2) {
                    let axes = size.real_data()?;
                    (dimension(axes[0])?, dimension(axes[1])?)
                } else {
                    let n = dimension(size.number()?)?;
                    (n, n)
                }
            };
            if r.saturating_mul(c) > MAX_CELLS {
                return Err("Trop de cellules".into());
            }
            Ok(Cells(r, c, vec![Empty; r * c]))
        }
        ("fieldnames", 1) => match args.remove(0) {
            Record(m) => Ok(Cells(m.len(), 1, m.into_keys().map(Text).collect())),
            Records(_, _, mut v) => call("fieldnames", vec![Record(v.remove(0))]),
            _ => Err("Structure attendue".into()),
        },
        ("isfield", 2) => {
            let exists = |key: &str| match &args[0] {
                Records(_, _, v) => v[0].contains_key(key),
                a => a.field(key).is_ok(),
            };
            if let Cells(r, c, names) = &args[1] {
                let keys = names.iter().map(Data::text).collect::<Result<Vec<_>>>()?;
                return Ok(Num(Matrix::new(*r, *c, |i, j| {
                    exists(keys[i + j * r]) as u8 as f64
                })?
                .typed(true)));
            }
            bool_value(exists(args[1].text()?))
        }
        ("missing", 0) => Ok(Missing),
        ("ismissing" | "anymissing", 1) => {
            let input = &args[0];
            let (r, c) = input.shape();
            let missing = |k: usize| match input {
                Missing => true,
                Strings(_, _, v) => matches!(v[k], Missing),
                Num(m) | Tensor(_, m) => m.data[k].re.is_nan() || m.data[k].im.is_nan(),
                _ => false,
            };
            if !matches!(input, Missing | Strings(..) | Num(_) | Tensor(..)) || r == 0 || c == 0 {
                return Err("Chaînes ou matrice numérique dense non vide attendues".into());
            }
            if name == "anymissing" {
                return bool_value((0..r * c).any(missing));
            }
            Data::shaped(
                input.dims(),
                Matrix::new(r, c, |i, j| f64::from(missing(i + j * r)))?.typed(true),
            )
        }
        ("fillmissing", 3) if args[1].text()? == "constant" => {
            let replacement = args.pop().unwrap();
            let mut out = args.remove(0);
            match &mut out {
                Strings(_, _, items) => {
                    let text = replacement.text()?;
                    let mut budget = 2 * MAX;
                    for item in items {
                        let fill = matches!(item, Missing);
                        let len = if fill { text.len() } else { item.text()?.len() };
                        budget = budget
                            .checked_sub(len + 9)
                            .ok_or("Résultat texte trop long")?;
                        if fill {
                            *item = Text(text.into());
                        }
                    }
                }
                Num(m) if !m.logical && !m.complex() => {
                    let scalar = replacement.number()?;
                    for z in m.data.as_mut_slice() {
                        if z.re.is_nan() {
                            z.re = scalar;
                        }
                    }
                }
                _ => return Err("Tableau string ou matrice réelle attendue".into()),
            }
            Ok(out)
        }
        ("isstring", 1) => bool_value(matches!(args[0], Strings(..))),
        ("isStringScalar", 1) => bool_value(matches!(args[0], Strings(1, 1, _))),
        ("char", 1) if matches!(args[0], Strings(1, 1, _) | Text(_)) => {
            args[0].as_char_option();
            if matches!(args[0], Strings(..)) {
                return Err("Conversion char d’une chaîne manquante non prise en charge".into());
            }
            Ok(args.remove(0))
        }
        ("strings", 0..=2) => {
            let r = if args.is_empty() { 1 } else { count(0)? };
            let c = if args.len() < 2 { r } else { count(1)? };
            if r > MAX_CELLS / c {
                return Err("Trop de chaînes".into());
            }
            Ok(Strings(r, c, vec![Text(String::new()); r * c]))
        }
        ("string", 1) => match args.remove(0) {
            v @ Strings(..) => Ok(v),
            v @ (Text(_) | Missing) => Ok(Strings(1, 1, vec![v])),
            Cells(r, c, v) if v.iter().all(|x| matches!(x, Text(_))) => Ok(Strings(r, c, v)),
            Num(m) if m.data.len() <= MAX_CELLS && !m.complex() => {
                let mut v = Vec::with_capacity(m.data.len());
                for z in m.data.iter() {
                    let x = z.re;
                    if m.logical {
                        v.push(Text((x != 0.).to_string()));
                    } else if x.is_nan() {
                        v.push(Missing);
                    } else if x.fract() == 0. && x.abs() < 1e5 {
                        v.push(Text((x + 0.).to_string()));
                    } else {
                        return Err("Entier de cinq chiffres au plus attendu".into());
                    }
                }
                Ok(Strings(m.rows, m.cols, v))
            }
            _ => Err("Conversion string non prise en charge".into()),
        },
        ("iscellstr", 1) => {
            bool_value(matches!(&args[0], Cells(_,_,v) if v.iter().all(|x| matches!(x,Text(_)))))
        }
        ("cellstr", 1) => match args.remove(0) {
            Strings(r, c, mut v) => {
                for item in &mut v {
                    if matches!(item, Missing) {
                        *item = Text(String::new());
                    }
                }
                Ok(Cells(r, c, v))
            }
            Text(s) => Ok(Cells(1, 1, vec![Text(s.trim_end_matches(' ').into())])),
            Cells(r, c, v) if v.iter().all(|x| matches!(x, Text(_))) => Ok(Cells(r, c, v)),
            _ => Err("Texte ou cellules de texte attendus".into()),
        },
        ("getfield", 2..) => field_path(args, None),
        ("setfield", 3..) => {
            let value = args.pop();
            field_path(args, value)
        }
        ("rmfield", 2) => {
            let field = args.pop().unwrap();
            let keys = match &field {
                Cells(_, _, v) => v.iter().map(Data::text).collect::<Result<Vec<_>>>()?,
                v => vec![v.text()?],
            };
            let remove = |m: &mut Workspace| -> Result<()> {
                for &k in &keys {
                    if m.remove(k).is_none() {
                        return Err(format!("Champ absent : {k}"));
                    }
                }
                Ok(())
            };
            let mut out = args.remove(0);
            match &mut out {
                Record(m) => remove(m)?,
                Records(_, _, v) => {
                    for m in v {
                        remove(m)?;
                    }
                }
                _ => return Err("Structure attendue".into()),
            }
            Ok(out)
        }
        ("isstruct", 1) => bool_value(matches!(args[0], Record(_) | Records(..))),
        ("iscell", 1) => bool_value(matches!(args[0], Cells(..))),
        ("ischar", 1) => bool_value(matches!(args[0], Text(_))),
        ("islogical", 1) => bool_value(matches!(&args[0],Num(m)|Tensor(_,m) if m.logical)),
        ("isnumeric", 1) => bool_value(
            matches!(&args[0], Empty | EmptyRow)
                || matches!(&args[0],Num(m)|Tensor(_,m) if !m.logical),
        ),
        ("isreal", 1) if matches!(args[0], Empty | EmptyRow) => bool_value(true),
        ("any" | "all", 1) if matches!(args[0], Empty | EmptyRow) => bool_value(name == "all"),
        ("nnz" | "sum" | "length", 1) if matches!(args[0], Empty | EmptyRow) => {
            Ok(Data::scalar(0.))
        }
        ("any" | "all", 2) if matches!(&args[1],Text(t) if t=="all") => {
            if matches!(args[0], Empty | EmptyRow) {
                return bool_value(name == "all");
            }
            let m = args.remove(0).matrix()?;
            let mut values = m.data.iter().map(|z| *z != Z::default());
            bool_value(if name == "any" {
                values.any(|b| b)
            } else {
                values.all(|b| b)
            })
        }
        ("isempty", 1) => {
            let (r, c) = args[0].shape();
            bool_value(r * c == 0)
        }
        ("size", 1 | 2) | ("length" | "numel", 1) => {
            let dims = args[0].dims();
            if name == "size" && args.len() == 1 {
                return Ok(Num(Matrix::new(1, dims.len(), |_, j| dims[j] as f64)?));
            }
            Ok(Data::scalar(match name {
                "length" if dims.contains(&0) => 0,
                "length" => *dims.iter().max().unwrap(),
                "numel" => dims.iter().product(),
                _ => dims.get(count(1)? - 1).copied().unwrap_or(1),
            } as f64))
        }
        ("cell2mat", 1) => {
            let Cells(rows, cols, v) = args.remove(0) else {
                return Err("Tableau de cellules attendu".into());
            };
            let mut all = None;
            for c in 0..cols {
                let mut col = None;
                for r in 0..rows {
                    let m = v[c * rows + r].clone().matrix()?;
                    col = Some(if let Some(prev) = col {
                        Matrix::join(prev, m, true)?
                    } else {
                        m
                    })
                }
                let m = col.ok_or("Colonne vide")?;
                all = Some(if let Some(prev) = all {
                    Matrix::join(prev, m, false)?
                } else {
                    m
                })
            }
            Ok(Num(all.ok_or("Tableau vide")?))
        }
        ("fft" | "ifft" | "fft2" | "ifft2" | "fftn" | "ifftn" | "fftshift" | "ifftshift", n)
            if n > 0 =>
        {
            crate::fourier::transform(name, args)
        }
        _ => Ok(Num(matrix::call(
            name,
            args.into_iter().map(Data::matrix).collect::<Result<_>>()?,
        )?)),
    }
}

pub fn check(vars: &Workspace) -> Result<()> {
    let mut total = 0usize;
    for v in vars.values() {
        total = total.saturating_add(v.weight(0)?)
    }
    if vars.len() > 256 || total > 2 * MAX {
        Err("Espace limité à 256 variables et deux millions d’éléments".into())
    } else {
        Ok(())
    }
}
