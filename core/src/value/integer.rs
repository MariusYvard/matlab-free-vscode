//! Exact storage of MATLAB 8-, 16- and 32-bit integers in the shared dense
//! buffer. Every component in this range is representable as f64. Never
//! implicitly use this representation for 64-bit inputs or arithmetic.
use super::{Data as V, Matrix, Result, Z};
mod statistics;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IntegerKind {
    I8 = 8,
    U8,
    I16,
    U16,
    I32,
    U32,
}
impl IntegerKind {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "int8" => Self::I8,
            "uint8" => Self::U8,
            "int16" => Self::I16,
            "uint16" => Self::U16,
            "int32" => Self::I32,
            "uint32" => Self::U32,
            _ => return None,
        })
    }
    pub fn from_id(id: usize) -> Option<Self> {
        [
            Self::I8,
            Self::U8,
            Self::I16,
            Self::U16,
            Self::I32,
            Self::U32,
        ]
        .get(id.checked_sub(8)?)
        .copied()
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::I8 => "int8",
            Self::U8 => "uint8",
            Self::I16 => "int16",
            Self::U16 => "uint16",
            Self::I32 => "int32",
            Self::U32 => "uint32",
        }
    }
    pub fn width(self) -> usize {
        1 << ((self as usize - 8) / 2)
    }
    fn bounds(self) -> (f64, f64) {
        let size = (1u64 << (8 * self.width())) as f64;
        if self as u8 & 1 == 0 {
            (-size / 2., size / 2. - 1.)
        } else {
            (0., size - 1.)
        }
    }
    pub(crate) fn component(self, x: f64) -> f64 {
        let (lo, hi) = self.bounds();
        if x.is_nan() {
            0.
        } else {
            x.round().clamp(lo, hi) + 0.
        }
    }
    pub fn wrap(self, v: V) -> Result<V> {
        let mut v = unwrap(v);
        match &mut v {
            V::Num(m) | V::Tensor(_, m) => {
                m.single = false;
                m.logical = false;
                let complex = m.complex();
                for z in m.data.iter_mut() {
                    *z = Z::new(self.component(z.re), self.component(z.im));
                }
                if complex {
                    m.data.mark_complex();
                }
            }
            x if x.is_vacant() => {
                let dims = x.dims();
                v = V::vacant_nd(
                    dims,
                    if x.kind().starts_with("complex") {
                        "complex double"
                    } else {
                        "double"
                    },
                )?;
            }
            _ => return Err("Conversion entière sur tableau numérique dense attendue".into()),
        }
        Ok(V::Integer(self, Box::new(v)))
    }
    pub fn valid(self, v: &V) -> bool {
        match v {
            V::Num(m) | V::Tensor(_, m) => {
                !m.single
                    && !m.logical
                    && m.data
                        .iter()
                        .all(|z| self.component(z.re) == z.re && self.component(z.im) == z.im)
            }
            x => x.is_vacant() && x.kind().ends_with("double"),
        }
    }
}
pub(super) fn unwrap(x: V) -> V {
    match x {
        V::Integer(_, v) => *v,
        other => other,
    }
}
fn kind_of(a: &V, b: &V) -> Result<IntegerKind> {
    match (a, b) {
        (V::Integer(k, _), V::Integer(l, _)) if k == l => Ok(*k),
        (V::Integer(k, _), V::Num(m)) | (V::Num(m), V::Integer(k, _))
            if !m.logical && !m.single && m.data.len() == 1 =>
        {
            Ok(*k)
        }
        _ => Err("Entiers de même classe ou scalaire double attendus".into()),
    }
}
pub(super) fn binary(a: V, op: &str, b: V) -> Result<V> {
    if matches!(op, "&" | "|" | "xor") {
        return unwrap(a).binary(op, unwrap(b));
    }
    let kind = kind_of(&a, &b)?;
    let op = match op {
        "/" if b.shape() == (1, 1) => "./",
        "\\" if a.shape() == (1, 1) => ".\\",
        "\\" if a.dims().len() > 2 && b.shape() == (1, 1) => ".\\",
        "^" if a.shape() == (1, 1) && b.shape() == (1, 1) => ".^",
        other => other,
    };
    let comparison = matches!(op, "==" | "~=" | "<" | "<=" | ">" | ">=");
    if !comparison {
        if !matches!(op, "+" | "-" | ".*" | "*" | "./" | ".\\" | ".^")
            || op == "*" && a.shape() != (1, 1) && b.shape() != (1, 1)
        {
            return Err(
                "Opération entière indisponible. Convertissez explicitement avec double.".into(),
            );
        }
        if [&a, &b].iter().any(|v| match v {
            V::Integer(_, x) => x.kind().starts_with("complex"),
            _ => v.kind().starts_with("complex"),
        }) {
            return Err("Opération entière complexe indisponible".into());
        }
    }
    let y = unwrap(a).binary(op, unwrap(b))?;
    if comparison {
        Ok(y)
    } else {
        kind.wrap(y)
    }
}
pub(super) fn call(name: &str, mut args: Vec<V>) -> Result<V> {
    let kind = args
        .iter()
        .find_map(|x| {
            if let V::Integer(k, _) = x {
                Some(*k)
            } else {
                None
            }
        })
        .ok_or("Entier attendu")?;
    let preserve = match (name, args.len()) {
        ("iqr" | "harmmean" | "cumtrapz" | "trapz" | "unwrap" | "poly" | "compan", 1) => {
            return statistics::evaluate(name, kind, unwrap(args.remove(0)));
        }
        ("cov", 1) if args[0].shape() == (1, 1) => return kind.wrap(V::scalar(0.)),
        ("roots", 1) if matches!(&args[0],V::Integer(_,v) if v.is_vacant() || v.shape()==(1,1)) => {
            true
        }
        ("zscore", 1) if matches!(&args[0],V::Integer(_,v) if v.is_vacant()) => {
            return Ok(args.remove(0))
        }
        ("trace", 1) | ("pdist2" | "polyarea", 2) => false,
        ("tiedrank", 1) => {
            let shape = args[0].dims();
            shape.contains(&0) || shape.iter().filter(|&&n| n > 1).count() > 1
        }
        ("nchoosek", 2) if matches!(args[0], V::Integer(..)) && args[0].shape() != (1, 1) => true,
        ("mpower", 2) => return binary(args.remove(0), "^", args.remove(0)),
        ("raylpdf" | "raylcdf" | "tpdf" | "poisspdf", 2)
            if matches!(&args[0],V::Integer(_,v) if v.is_vacant()) && args[1].shape() == (1, 1) =>
        {
            return Ok(args.remove(0))
        }
        ("poisspdf" | "poisscdf", 2)
            if matches!(args[0], V::Integer(..)) && matches!(args[1], V::Num(_)) =>
        {
            true
        }
        (
            "double" | "single" | "logical" | "isreal" | "isfinite" | "isinf" | "isnan"
            | "isnumeric" | "isempty" | "isscalar" | "length" | "numel" | "ndims" | "isrow"
            | "iscolumn" | "isvector" | "ismatrix" | "nnz" | "sum" | "prod" | "mean" | "find"
            | "ismissing" | "rms" | "fft2" | "ifft2" | "hilbert" | "all" | "any" | "not",
            1,
        )
        | ("sum" | "prod" | "mean" | "all" | "any", 2)
            if args.len() == 1 || matches!(args[1], V::Num(_)) =>
        {
            false
        }
        ("deconv", 2) if matches!(&args[0], V::Integer(_, v) if v.is_vacant()) => {
            return Err("deconv attend un dividende flottant ou non vide".into());
        }
        ("cumsum" | "cumprod", 1..=4) => {
            let raw = args.into_iter().map(unwrap).collect::<Vec<_>>();
            if raw[0].is_vacant() {
                return kind.wrap(super::call(name, raw)?);
            }
            return kind.wrap(crate::signal::cumulative::scan(name, raw, Some(kind))?);
        }
        (
            "and" | "or" | "xor" | "conv" | "conv2" | "deconv" | "xcorr" | "chi2pdf" | "chi2cdf"
            | "chi2inv",
            2,
        ) => false,
        (
            "mod" | "rem" | "complex" | "kron" | "blkdiag" | "union" | "intersect" | "setdiff"
            | "setxor",
            2,
        ) => {
            kind_of(&args[0], &args[1])?;
            true
        }
        ("nextpow2" | "factorial" | "peak2peak" | "vander" | "toeplitz" | "hankel", 1) => true,
        ("size", 1 | 2) | ("isequal", 2..) => false,
        ("isfloat" | "islogical" | "issparse", 1) => return Ok(V::boolean(false)),
        ("isinteger", 1) => return Ok(V::boolean(true)),
        ("isa", 2) => return Ok(V::boolean(args[1].text()? == kind.name())),
        ("class", 1) => return Ok(V::Text(kind.name().into())),
        ("real" | "imag" | "transpose" | "ctranspose" | "abs" | "conj" | "uminus" | "uplus", 1)
        | (
            "flip" | "fliplr" | "flipud" | "squeeze" | "sort" | "rot90" | "triu" | "tril" | "diag"
            | "diff" | "max" | "min" | "cummax" | "cummin" | "nonzeros" | "unique" | "fftshift"
            | "ifftshift" | "sign" | "median" | "range",
            1,
        )
        | ("reshape", 2..) => true,
        ("floor" | "ceil" | "round" | "fix", 1) => return Ok(args.remove(0)),
        (
            "flip" | "sort" | "rot90" | "triu" | "tril" | "diag" | "diff" | "fftshift"
            | "ifftshift" | "circshift",
            2,
        ) if matches!(args[1], V::Num(_)) => true,
        ("max" | "min", 2) => {
            kind_of(&args[0], &args[1])?;
            true
        }
        (
            "plus" | "minus" | "times" | "mtimes" | "power" | "rdivide" | "ldivide" | "eq" | "ne"
            | "lt" | "le" | "gt" | "ge",
            2,
        ) => {
            let op = match name {
                "plus" => "+",
                "minus" => "-",
                "times" => ".*",
                "mtimes" => "*",
                "rdivide" => "./",
                "ldivide" => ".\\",
                "power" => ".^",
                "eq" => "==",
                "ne" => "~=",
                "lt" => "<",
                "le" => "<=",
                "gt" => ">",
                _ => ">=",
            };
            return binary(args.remove(0), op, args.remove(0));
        }
        _ => {
            return Err(format!(
                "{name} sur entiers indisponible. Convertissez explicitement avec double."
            ))
        }
    };
    let y = super::call(name, args.into_iter().map(unwrap).collect())?;
    if preserve {
        kind.wrap(y)
    } else {
        Ok(y)
    }
}

pub(super) fn limits(name: &str, args: &[V]) -> Result<V> {
    let k = if let Some(x) = args.first() {
        IntegerKind::from_name(x.text()?).ok_or("Classe entière 8, 16 ou 32 bits attendue")?
    } else {
        IntegerKind::I32
    };
    let (lo, hi) = k.bounds();
    k.wrap(V::Num(Matrix::scalar(if name == "intmin" {
        lo
    } else {
        hi
    })))
}
