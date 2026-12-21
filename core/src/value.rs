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
    Record(Workspace),
    Object(String, Workspace),
    Cells(usize, usize, Vec<Data>),
    Empty,
}

impl Data {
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
            _ => Err("Texte attendu".into()),
        }
    }
    pub fn shape(&self) -> (usize, usize) {
        match self {
            Self::Sparse(s) => (s.rows, s.cols),
            Self::Tensor(_, m) | Self::Num(m) => (m.rows, m.cols),
            Self::Records(r, c, _) | Self::Cells(r, c, _) => (*r, *c),
            Self::Text(t) => (1, t.chars().count()),
            Self::Handle(_) | Self::Record(_) | Self::Object(..) => (1, 1),
            Self::Empty => (0, 0),
        }
    }
    pub fn kind(&self) -> &str {
        match self {
            Self::Sparse(s) if s.logical => "logical",
            Self::Sparse(s) if s.val.iter().any(|v| v.im != 0.) => "complex double",
            Self::Sparse(_) => "double",
            Self::Tensor(_, m) | Self::Num(m) if m.logical => "logical",
            Self::Tensor(_, m) | Self::Num(m) if m.complex() => "complex double",
            Self::Tensor(..) | Self::Num(_) | Self::Empty => "double",
            Self::Handle(_) => "function_handle",
            Self::Object(class, _) => class,
            Self::Records(..) | Self::Record(_) => "struct",
            Self::Cells(..) => "cell",
            Self::Text(_) => "char",
        }
    }
    pub fn bytes(&self) -> usize {
        match self {
            Self::Sparse(s) => 8 * s.ptr.len() + 24 * s.val.len(),
            Self::Tensor(_, m) | Self::Num(m) if m.logical => m.data.len(),
            Self::Records(_, _, rows) => {
                rows.iter().flat_map(|m| m.values()).map(Self::bytes).sum()
            }
            Self::Tensor(_, m) | Self::Num(m) => m.data.len() * if m.complex() { 16 } else { 8 },
            Self::Object(_, v) | Self::Record(v) => v.values().map(Self::bytes).sum(),
            Self::Cells(_, _, v) => v.iter().map(Self::bytes).sum(),
            Self::Text(t) => t.encode_utf16().count() * 2,
            Self::Handle(_) | Self::Empty => 0,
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
            Self::Sparse(s) => Ok(s.ptr.len() + 2 * s.val.len()),
            Self::Tensor(_, m) | Self::Num(m) => Ok(m.data.len()),
            Self::Record(v) if v.len() > 256 => Err("Trop de champs".into()),
            Self::Object(_, v) | Self::Record(v) => v.values().try_fold(8 * v.len() + 1, add),
            Self::Cells(_, _, v) => v.iter().try_fold(8 * v.len() + 1, add),
            Self::Text(t) => Ok(t.len() + 1),
            Self::Handle(h) => match h.as_ref() {
                Handle::Named(name) => Ok(name.len() + 1),
                Handle::Anonymous { body, captured, .. } => {
                    captured.values().try_fold(body.len() + 1, add)
                }
            },
            Self::Empty => Ok(1),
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
            Self::Object(_, map) | Self::Record(map) => map
                .iter()
                .take(32)
                .map(|(k, v)| format!("{k}: {}\n", v.brief()))
                .collect(),
            Self::Text(t) => format!("{}\n", t.chars().take(4096).collect::<String>()),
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
            Self::Empty => "[]\n".into(),
        }
    }
    pub fn field(&self, name: &str) -> Result<&Self> {
        if let Self::Object(_, map) | Self::Record(map) = self {
            map.get(name)
                .ok_or_else(|| format!("Champ inconnu : {name}"))
        } else {
            Err("Structure attendue".into())
        }
    }
    pub fn binary(self, op: &str, b: Self) -> Result<Self> {
        if matches!(self, Self::Sparse(_)) || matches!(b, Self::Sparse(_)) {
            return crate::sparse::binary(&self, op, &b);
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
            logical: false,
        },
    )
}

pub fn call(name: &str, mut args: Vec<Data>) -> Result<Data> {
    use Data::*;
    let bool_value = |b: bool| Ok(Data::boolean(b));
    let count = |i: usize| args[i].clone().number().and_then(matrix::count);
    match (name, args.len()) {
        ("cross", 2 | 3) => cross(args),
        ("mldivide" | "mrdivide", 2) => {
            let left = args.remove(0);
            left.binary(if name == "mldivide" { "\\" } else { "/" }, args.remove(0))
        }
        ("sparse", 1..=3 | 5) | ("speye", 1 | 2) => crate::sparse::make(name, args),
        ("issparse", 1) => bool_value(matches!(args[0], Sparse(_))),
        ("full", 1) => match args.remove(0) {
            Sparse(s) => s.dense(),
            v @ (Num(_) | Tensor(..) | Empty) => Ok(v),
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
        ("hilbert", 1 | 2) => crate::fourier::hilbert(args),
        ("cummin" | "cummax" | "cumsum" | "cumprod", 1..=4) => {
            crate::signal::cumulative::call(name, args)
        }
        ("conv", 2 | 3)
        | ("xcorr", 1 | 2)
        | ("polyval", 2)
        | ("interp1", 3 | 4)
        | ("trapz" | "cumtrapz", 1..=3)
        | ("blackman" | "hann" | "hamming" | "rms", 1 | 2)
        | ("tukeywin" | "gausswin" | "blackmanharris", 1 | 2)
        | ("diff", 1..=3)
        | ("movsum" | "movmean" | "movmin" | "movmax", 2..=6)
        | ("bartlett" | "rectwin", 1) => crate::signal::call(name, args),
        ("isobject", 1) => bool_value(matches!(args[0], Object(..))),
        ("class", 1) => Ok(Text(args[0].kind().trim_start_matches("complex ").into())),
        ("isa", 2) => bool_value(args[0].kind().trim_start_matches("complex ") == args[1].text()?),
        ("properties", 1) if matches!(args[0], Object(..)) => {
            let Object(_, map) = args.remove(0) else {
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
        ("diag", 1) => {
            let m = args.remove(0).matrix()?;
            if m.rows.min(m.cols) == 1 {
                Ok(Num(Matrix::new(m.data.len(), m.data.len(), |i, j| {
                    if i == j {
                        m.data[i]
                    } else {
                        Z::default()
                    }
                })?))
            } else {
                Ok(Num(Matrix::new(m.rows.min(m.cols), 1, |i, _| m.get(i, i))?))
            }
        }
        ("struct", n) if n % 2 == 0 => crate::arrays::records(args),
        ("reshape", n) if n >= 2 => crate::arrays::shape_call(name, args),
        ("zeros" | "ones" | "true" | "false", n) if n > 0 => crate::arrays::shape_call(name, args),
        ("cat", n) if n >= 2 => crate::arrays::stack(args),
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
            let r = count(0)?;
            let c = if args.len() == 1 { r } else { count(1)? };
            if r > MAX_CELLS / c {
                return Err("Trop de cellules".into());
            }
            Ok(Cells(r, c, vec![Empty; r * c]))
        }
        ("fieldnames", 1) => match args.remove(0) {
            Record(m) => Ok(Cells(m.len(), 1, m.into_keys().map(Text).collect())),
            Records(_, _, mut v) => call("fieldnames", vec![Record(v.remove(0))]),
            _ => Err("Structure attendue".into()),
        },
        ("isfield", 2) => bool_value(match &args[0] {
            Records(_, _, v) => v[0].contains_key(args[1].text()?),
            a => a.field(args[1].text()?).is_ok(),
        }),
        ("iscellstr", 1) => {
            bool_value(matches!(&args[0], Cells(_,_,v) if v.iter().all(|x| matches!(x,Text(_)))))
        }
        ("cellstr", 1) => match args.remove(0) {
            Text(s) => Ok(Cells(1, 1, vec![Text(s.trim_end_matches(' ').into())])),
            Cells(r, c, v) if v.iter().all(|x| matches!(x, Text(_))) => Ok(Cells(r, c, v)),
            _ => Err("Texte ou cellules de texte attendus".into()),
        },
        ("getfield", 2) => match &args[0] {
            Record(fields) => fields
                .get(args[1].text()?)
                .cloned()
                .ok_or_else(|| "Champ absent".into()),
            _ => Err("Structure scalaire attendue".into()),
        },
        ("setfield", 3) => {
            let value = args.pop().unwrap();
            let field = args.pop().unwrap();
            let key = field.text()?;
            if !key.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
                || key.len() > 63
                || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                return Err("Nom de champ MATLAB attendu".into());
            }
            let Record(mut fields) = args.remove(0) else {
                return Err("Structure scalaire attendue".into());
            };
            fields.insert(key.into(), value);
            Ok(Record(fields))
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
            matches!(&args[0], Empty) || matches!(&args[0],Num(m)|Tensor(_,m) if !m.logical),
        ),
        ("any" | "all", 1) if matches!(args[0], Empty) => bool_value(name == "all"),
        ("nnz" | "sum", 1) if matches!(args[0], Empty) => Ok(Data::scalar(0.)),
        ("any" | "all", 2) if matches!(&args[1],Text(t) if t=="all") => {
            if matches!(args[0], Empty) {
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
