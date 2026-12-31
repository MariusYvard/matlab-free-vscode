//! Zero-volume arrays. Numerical kernels require nonempty
//! buffers, so perform shape algebra and reductions before entering them.
use super::{Data, Matrix, Result, MAX};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyKind {
    Double,
    Single,
    Logical,
    ComplexSingle,
    ComplexDouble,
}
impl EmptyKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Double => "double",
            Self::ComplexSingle => "complex single",
            Self::ComplexDouble => "complex double",
            Self::Single => "single",
            Self::Logical => "logical",
        }
    }
}
impl Data {
    pub(crate) fn vacant(rows: usize, cols: usize, kind: &str) -> Result<Self> {
        if rows.max(cols) > MAX || rows.min(cols) != 0 {
            return Err("Dimensions de matrice vide invalides".into());
        }
        let kind = match kind {
            "single" => EmptyKind::Single,
            "complex single" => EmptyKind::ComplexSingle,
            "complex double" => EmptyKind::ComplexDouble,
            "logical" => EmptyKind::Logical,
            "double" => match (rows, cols) {
                (0, 0) => return Ok(Self::Empty),
                (1, 0) => return Ok(Self::EmptyRow),
                _ => EmptyKind::Double,
            },
            _ => return Err("Classe de matrice vide invalide".into()),
        };
        Ok(Self::Vacant(rows, cols, kind, None))
    }
    pub(crate) fn vacant_nd(mut dims: Vec<usize>, kind: &str) -> Result<Self> {
        if !(2..=16).contains(&dims.len()) || !dims.contains(&0) {
            return Err("Axes vides attendus".into());
        }
        while dims.len() > 2 && dims.last() == Some(&1) {
            dims.pop();
        }
        if dims.len() == 2 {
            return Self::vacant(dims[0], dims[1], kind);
        }
        crate::arrays::volume(&dims.iter().map(|&n| n.max(1)).collect::<Vec<_>>())?;
        let rows = dims[0];
        let cols = dims[1..].iter().product();
        let k = match Self::vacant(0, 0, kind)? {
            Self::Vacant(_, _, k, _) => k,
            _ => EmptyKind::Double,
        };
        Ok(Self::Vacant(rows, cols, k, Some(dims.into_boxed_slice())))
    }
    pub(crate) fn is_vacant(&self) -> bool {
        matches!(self, Self::Empty | Self::EmptyRow | Self::Vacant(..))
    }
}

fn fill((r, c): (usize, usize), kind: &str, value: f64) -> Result<Data> {
    if r.min(c) == 0 {
        Data::vacant(r, c, kind)
    } else {
        Ok(Data::Num(
            Matrix::new(r, c, |_, _| value)?
                .typed(kind == "logical")
                .precision(kind == "single"),
        ))
    }
}
fn float(a: &Data) -> &'static str {
    if a.kind().ends_with("single") {
        "single"
    } else {
        "double"
    }
}
fn dimension(a: usize, b: usize) -> Result<usize> {
    match (a, b) {
        (1, n) | (n, 1) => Ok(n),
        _ if a == b => Ok(a),
        _ => Err("Dimensions incompatibles".into()),
    }
}
pub(super) fn binary(a: &Data, op: &str, b: &Data) -> Result<Data> {
    if ![a, b]
        .iter()
        .all(|v| v.is_vacant() || matches!(v, Data::Num(_)))
    {
        return Err("Tableaux numériques denses attendus".into());
    }
    if a.dims().len() > 2 || b.dims().len() > 2 {
        return Err("Opération vide N-D indisponible".into());
    }
    let (r, k) = a.shape();
    let (l, c) = b.shape();
    let both = a.kind() == "logical" && b.kind() == "logical";
    let kind = if matches!(
        op,
        "==" | "~=" | "<" | ">" | "<=" | ">=" | "&" | "|" | "xor" | "ismember"
    ) || both && matches!(op, "min" | "max" | "blkdiag")
    {
        "logical"
    } else if float(a) == "single" || float(b) == "single" {
        "single"
    } else {
        "double"
    };
    let shape = match op {
        "ismember" => (r, k),
        "kron" => (
            r.checked_mul(l).ok_or("Dimensions excessives")?,
            k.checked_mul(c).ok_or("Dimensions excessives")?,
        ),
        "blkdiag" if a.is_vacant() && b.is_vacant() => (r + l, k + c),
        "*" if (r, k) != (1, 1) && (l, c) != (1, 1) => {
            if k != l {
                return Err("Dimensions de produit incompatibles".into());
            }
            (r, c)
        }
        "/" if (l, c) != (1, 1) => {
            if k != c {
                return Err("Dimensions de division incompatibles".into());
            }
            (r, l)
        }
        "\\" if (r, k) != (1, 1) => {
            if r != l {
                return Err("Dimensions de division incompatibles".into());
            }
            (k, c)
        }
        "^" if (r != k || (l, c) != (1, 1)) => {
            return Err("Puissance matricielle incompatible".into())
        }
        _ => (dimension(r, l)?, dimension(k, c)?),
    };
    let kind = if op == "complex"
        || (kind != "logical"
            && (a.kind().starts_with("complex") || b.kind().starts_with("complex")))
    {
        if kind == "single" {
            "complex single"
        } else {
            "complex double"
        }
    } else {
        kind
    };
    fill(shape, kind, 0.)
}

fn constructor(name: &str, args: &[Data]) -> Option<Result<Data>> {
    let (dims, kind) = match args.last() {
        Some(Data::Text(t))
            if matches!(t.as_str(), "single" | "double") && !matches!(name, "true" | "false") =>
        {
            (&args[..args.len() - 1], t.as_str())
        }
        _ => (
            args,
            if matches!(name, "true" | "false") {
                "logical"
            } else {
                "double"
            },
        ),
    };
    let axis = |v: &Data| -> Option<usize> {
        let n = v.clone().number().ok()?;
        (n >= 0. && n.fract() == 0. && n <= MAX as f64).then_some(n as usize)
    };
    if name != "eye" {
        let shape = match dims {
            [Data::Num(m)] if m.rows == 1 && (2..=16).contains(&m.cols) => m
                .real_data()
                .ok()?
                .into_iter()
                .map(|n| axis(&Data::scalar(n)))
                .collect::<Option<Vec<_>>>()?,
            _ if (3..=16).contains(&dims.len()) => {
                dims.iter().map(axis).collect::<Option<Vec<_>>>()?
            }
            _ => Vec::new(),
        };
        if shape.contains(&0) {
            return Some(Data::vacant_nd(shape, kind));
        }
    }
    let (r, c) = match dims {
        [n] => (axis(n)?, axis(n)?),
        [r, c] => (axis(r)?, axis(c)?),
        _ => return None,
    };
    (r.min(c) == 0).then(|| Data::vacant(r, c, kind))
}

// Keep page axes through unary transforms. A reduction keeps its reduced
// dimension with length one, except for empty extrema and differences.
fn pages(name: &str, a: &Data, dims: &[usize]) -> Option<Result<Data>> {
    let mut shape = dims.to_vec();
    let kind = a.kind();
    let axis = dims.iter().position(|&n| n != 1)?;
    let out = match name {
        "isfinite" | "isnan" | "isinf" | "logical" | "not" | "ismissing" => "logical",
        "double" | "single" => name,
        "isreal" => return Some(Ok(Data::boolean(!kind.starts_with("complex")))),
        "isnumeric" | "isfloat" => return Some(Ok(Data::boolean(kind != "logical"))),
        "islogical" => return Some(Ok(Data::boolean(kind == "logical"))),
        "isempty" => return Some(Ok(Data::boolean(true))),
        "ismatrix" | "isvector" | "isrow" | "iscolumn" | "isscalar" | "issparse" | "isdiag"
        | "issymmetric" | "ishermitian" | "isinteger" => return Some(Ok(Data::boolean(false))),
        "length" | "numel" | "nnz" => return Some(Ok(Data::scalar(0.))),
        "ndims" => return Some(Ok(Data::scalar(dims.len() as f64))),
        "size" => return Some(Matrix::new(1, dims.len(), |_, j| dims[j] as f64).map(Data::Num)),
        "find" if dims[0] == 0 && dims[1] == 0 => return Some(Ok(Data::Empty)),
        "det" if dims[0] == 0 && dims[1] == 0 && kind != "logical" => {
            return Some(fill((1, 1), float(a), 1.))
        }
        "poly" if dims[0] == 1 && kind != "logical" => return Some(fill((1, 1), float(a), 1.)),
        // A nonempty set of channels cannot be transformed with zero samples.
        // If a trailing dimension is zero there are no channels to process.
        "hilbert" if dims[0] == 0 && !dims[1..].contains(&0) => {
            return Some(Err("Longueur de transformée nulle".into()))
        }
        "find" | "roots" | "nonzeros" | "unique" => {
            return Some(Data::vacant(
                0,
                1,
                if name == "find" { "double" } else { kind },
            ))
        }
        "dct" | "idct" | "vander" | "hankel" => return Some(Data::vacant(0, 0, kind)),
        "rot90" => {
            shape.swap(0, 1);
            kind
        }
        "squeeze" => {
            shape.retain(|&n| n != 1);
            shape.resize(shape.len().max(2), 1);
            kind
        }
        "diff" => {
            shape[axis] = shape[axis].saturating_sub(1);
            float(a)
        }
        "median" | "std" | "var" | "sum" | "prod" | "mean" | "max" | "min" | "range" | "iqr"
        | "skewness" | "kurtosis" | "geomean" | "harmmean" | "rms" | "rssq" | "peak2peak"
        | "vecnorm" | "trapz" | "any" | "all" => {
            if dims[axis] != 0 || !matches!(name, "max" | "min" | "range" | "peak2peak") {
                shape[axis] = 1;
            }
            let ty = match name {
                "all" | "any" => "logical",
                "max" | "min" => kind,
                _ => float(a),
            };
            if !shape.contains(&0) {
                let neutral = match name {
                    "prod" | "all" => 1.,
                    "sum" | "any" | "trapz" | "vecnorm" | "rssq" => 0.,
                    _ => f64::NAN,
                };
                return Some(crate::arrays::volume(&shape).and_then(|n| {
                    let m = Matrix::new(n, 1, |_, _| neutral)?
                        .typed(ty == "logical")
                        .precision(ty == "single");
                    Data::shaped(shape, m)
                }));
            }
            ty
        }
        "sort" | "flip" | "fliplr" | "flipud" | "fftshift" | "ifftshift" | "cummin" | "cummax"
        | "conj" => kind,
        "abs" | "angle" | "imag" | "real" | "eps" | "nextpow2" => float(a),
        "acos" | "acosd" | "acosh" | "acot" | "acotd" | "acoth" | "acsc" | "acscd" | "acsch"
        | "asec" | "asecd" | "asech" | "asin" | "asind" | "asinh" | "atan" | "atand" | "atanh"
        | "ceil" | "cos" | "cosd" | "cosh" | "cot" | "cotd" | "coth" | "csc" | "cscd" | "csch"
        | "exp" | "expm1" | "fix" | "floor" | "log" | "log1p" | "log2" | "log10" | "round"
        | "sec" | "secd" | "sech" | "sign" | "sin" | "sind" | "sinh" | "sqrt" | "tan" | "tand"
        | "tanh" | "uplus" | "uminus" | "rad2deg" | "deg2rad" | "sinc" | "erf" | "erfc"
        | "erfinv" | "erfcinv" | "erfcx" | "gamma" | "gammaln" | "psi" | "factorial"
        | "normcdf" | "normpdf" | "norminv" | "cumsum" | "cumprod" | "fft" | "ifft" | "fft2"
        | "ifft2" | "hilbert" | "unwrap" | "detrend" | "tiedrank" | "zscore" | "cumtrapz"
            if kind != "logical" =>
        {
            kind
        }
        _ => return None,
    };
    Some(Data::vacant_nd(shape, out))
}

pub(crate) fn call(name: &str, args: &[Data]) -> Option<Result<Data>> {
    if matches!(name, "zeros" | "ones" | "eye" | "true" | "false") {
        return constructor(name, args);
    }
    let a = args.first()?;
    if let Data::Vacant(_, _, _, Some(dims)) = a {
        return if args.len() == 1 {
            pages(name, a, dims)
        } else {
            None
        };
    }
    let logical = a.kind() == "logical";
    let original = a.kind();
    if logical
        && matches!(
            name,
            "std"
                | "var"
                | "skewness"
                | "kurtosis"
                | "geomean"
                | "rssq"
                | "vecnorm"
                | "norm"
                | "rank"
                | "det"
                | "cond"
                | "rcond"
                | "eig"
                | "svd"
                | "cov"
                | "corrcoef"
        )
    {
        return Some(Err("Données flottantes attendues".into()));
    }
    if a.is_vacant() && a.shape() == (0, 0) {
        let kind = float(a);
        let x = |v| fill((1, 1), kind, v);
        match args {
            [_] => match name {
                "poly" if !logical => return Some(x(1.)),
                "angle" | "ceil" | "fix" | "floor" | "round" | "sign" | "nextpow2" | "sinc"
                | "normcdf" | "normpdf" | "range" | "hilbert" | "peak2peak"
                    if logical =>
                {
                    return Some(Ok(Data::Empty))
                }
                "unwrap" | "vander" | "hankel" | "tiedrank" | "zscore" if logical => {
                    return Some(Ok(a.clone()))
                }
                _ => {}
            },
            [_, b] if b.is_vacant() && b.shape() == (0, 0) => {
                let k = if float(b) == "single" { "single" } else { kind };
                match name {
                    "cov" | "corrcoef" => return Some(fill((2, 2), k, f64::NAN)),
                    "conv2" | "pdist2" => return Some(Data::vacant(0, 0, k)),
                    "polyarea" | "dot" => return Some(fill((1, 1), k, 0.)),
                    _ => {}
                }
            }
            [_, Data::Num(m)] => {
                if name == "blkdiag" {
                    return Some(Ok(Data::Num(
                        m.clone().precision(m.single || kind == "single"),
                    )));
                }
                if let Ok(n) = m.number() {
                    match name {
                        "deconv" if n != 0. => return Some(x(0.)),
                        "conv2" => return Some(x(0.)),
                        "vecnorm" if n > 0. => return Some(x(0.)),
                        "std" | "var" if n == 0. || n == 1. => return Some(x(f64::NAN)),
                        "quantile" if n.fract() == 0. && n > 0. && n <= MAX as f64 => {
                            return Some(fill((1, n as usize), kind, f64::NAN))
                        }
                        "prctile" if (0. ..=100.).contains(&n) => return Some(x(f64::NAN)),
                        "xcorr" if n >= 0. && n.fract() == 0. && n <= (MAX / 2) as f64 => {
                            return Some(Data::vacant(2 * n as usize + 1, 0, kind))
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    let numeric = float(a);
    let (r, c) = a.shape();
    if let [a, b] = args {
        if matches!(name, "exppdf" | "expcdf" | "expinv") && b.kind() == "logical" {
            return Some(Err("Échelle numérique attendue".into()));
        }
        let op = match name {
            "plus" => "+",
            "minus" => "-",
            "times" => ".*",
            "rdivide" => "./",
            "ldivide" => ".\\",
            "power" => ".^",
            "mtimes" => "*",
            "mrdivide" => "/",
            "mldivide" => "\\",
            "mpower" => "^",
            "eq" => "==",
            "ne" => "~=",
            "lt" => "<",
            "gt" => ">",
            "le" => "<=",
            "ge" => ">=",
            "and" => "&",
            "or" => "|",
            "mod" | "rem" | "max" | "min" | "xor" | "complex" | "ismember" | "kron" => name,
            "blkdiag" if b.is_vacant() && a.is_vacant() => name,
            "atan2" | "atan2d" | "hypot" | "cart2pol" | "pol2cart" | "beta" | "betaln"
            | "besseli" | "besselj" | "besselk" | "bessely" | "gammainc" | "gammaincinv"
            | "norminv"
                if !logical && b.kind() != "logical" =>
            {
                name
            }
            "exppdf" | "expcdf" | "expinv" | "normpdf" | "normcdf" | "poisspdf" | "raylpdf"
            | "raylcdf" | "tpdf" | "tcdf" | "tinv" | "chi2cdf" | "chi2pdf" | "chi2inv" => name,
            "wblpdf" | "wblcdf" | "poisscdf" if b.kind() != "logical" => name,
            _ => "",
        };
        if !op.is_empty() {
            return Some(binary(a, op, b));
        }
    }
    if !a.is_vacant() {
        return None;
    }
    if args.len() == 1
        && (r, c) != (0, 0)
        && matches!(
            name,
            "mean" | "sum" | "prod" | "median" | "trapz" | "any" | "all"
        )
    {
        let axis = Data::scalar(if r == 1 { 2. } else { 1. });
        return call(name, &[a.clone(), axis]);
    }
    let option = if let [_, n] = args {
        Some(n.clone().number().ok()?)
    } else {
        None
    };
    let axis = option.filter(|n| n.fract() == 0. && *n >= 1. && *n <= MAX as f64);
    let unary = args.len() == 1;
    let blank = |kind: &str| Data::vacant(r, c, kind);
    let scalar = |x| fill((1, 1), numeric, x);
    let square = r == c;
    let flag = |x| Ok(Data::boolean(x));
    if unary {
        return Some(match name {
            "single" | "double" | "logical" => blank(name),
            "isnumeric" | "isfloat" => flag(!logical),
            "islogical" => flag(logical),
            "isreal" => flag(!original.starts_with("complex")),
            "ismatrix" | "isempty" => flag(true),
            "isvector" => flag(r == 1 || c == 1),
            "iscolumn" => flag(c == 1),
            "isrow" => flag(r == 1),
            "isscalar" | "isinteger" | "issparse" => flag(false),
            "isdiag" => flag(true),
            "issymmetric" | "ishermitian" => flag(square),
            "isnan" | "isinf" | "isfinite" | "ismissing" | "not" => blank("logical"),
            "transpose" | "ctranspose" | "rot90" => Data::vacant(c, r, original),
            "nonzeros" | "unique" | "roots" | "svd" | "eig" if square => {
                Data::vacant(0, 1, original)
            }
            "find" if square => Ok(Data::Empty),
            "find" => Data::vacant(if r == 1 { 1 } else { 0 }, usize::from(r != 1), "double"),
            "rank" | "nnz" => Ok(Data::scalar(0.)),
            "trace" | "norm" | "rssq" | "vecnorm" => scalar(0.),
            "cond" if square => scalar(0.),
            "rcond" if square => scalar(f64::INFINITY),
            "det" if square => scalar(1.),
            "any" | "all" if square => flag(name == "all"),
            "mean" | "std" | "var" | "geomean" | "harmmean" | "kurtosis" | "skewness" | "iqr"
            | "cov" | "corrcoef" | "rms"
                if square =>
            {
                scalar(f64::NAN)
            }
            "median" if square => fill((1, 1), original, if logical { 0. } else { f64::NAN }),
            "sum" | "prod" | "trapz" if square => fill(
                (1, 1),
                if name == "trapz" { original } else { numeric },
                f64::from(name == "prod"),
            ),
            "full" | "sort" | "squeeze" | "flip" | "fliplr" | "flipud" | "cummin" | "cummax"
            | "cumtrapz" | "fftshift" | "ifftshift" | "tril" | "triu" | "min" | "max" => {
                blank(original)
            }
            "diag" if square => blank(original),
            "pinv" if !logical => Data::vacant(c, r, numeric),
            "inv" | "expm" | "logm" | "sqrtm" | "chol" if square && !logical => blank(numeric),
            "fft" | "ifft" | "fft2" | "ifft2" | "cumsum" | "cumprod" | "diff" | "uplus"
            | "uminus" | "abs" | "real" | "imag" | "conj" => blank(numeric),
            "deg2rad" | "rad2deg" | "angle" | "acos" | "acosd" | "acosh" | "acot" | "acotd"
            | "acoth" | "acsc" | "acscd" | "acsch" | "asec" | "asecd" | "asech" | "asin"
            | "asind" | "asinh" | "atan" | "atand" | "atanh" | "ceil" | "cos" | "cosd" | "cosh"
            | "cot" | "cotd" | "coth" | "csc" | "cscd" | "csch" | "dct" | "detrend" | "eps"
            | "erf" | "erfc" | "erfcinv" | "erfcx" | "erfinv" | "exp" | "expm1" | "factorial"
            | "fix" | "floor" | "gamma" | "gammaln" | "hilbert" | "idct" | "log" | "log10"
            | "log1p" | "log2" | "nextpow2" | "normcdf" | "norminv" | "normpdf" | "psi"
            | "round" | "sec" | "secd" | "sech" | "sign" | "sin" | "sinc" | "sind" | "sinh"
            | "sqrt" | "tan" | "tand" | "tanh" | "tiedrank" | "unwrap" | "zscore"
                if !logical =>
            {
                blank(numeric)
            }
            "range" | "peak2peak" | "vander" | "hankel" if square && !logical => blank(numeric),
            _ => return None,
        });
    }
    let n = option?;
    if n.fract() != 0. || n.abs() > MAX as f64 {
        return None;
    }
    Some(match name {
        "tril" | "triu" | "circshift" => blank(original),
        "diag" if square => blank(original),
        "rot90" if n % 2. != 0. => Data::vacant(c, r, original),
        "rot90" => blank(original),
        "movmin" | "movmax" | "flip" | "cummin" | "cummax" | "cumtrapz" | "fftshift"
        | "ifftshift" | "sort"
            if axis.is_some() =>
        {
            blank(original)
        }
        "movmean" | "movsum" | "movvar" | "movstd" | "movmedian" | "movprod" | "diff"
        | "cumsum" | "cumprod"
            if axis.is_some() =>
        {
            blank(numeric)
        }
        "dct" | "idct" if square && axis.is_some() && !logical => blank(numeric),
        "fft" | "ifft" if square && n >= 0. => Data::vacant(n as usize, 0, numeric),
        "sum" | "mean" | "prod" | "median" | "trapz" | "any" | "all" if axis.is_some() => {
            let shape = if n == 1. {
                (1, c)
            } else if n == 2. {
                (r, 1)
            } else {
                (r, c)
            };
            let kind = match name {
                "any" | "all" => "logical",
                "median" => original,
                _ => numeric,
            };
            let identity = match name {
                "mean" | "median" if kind != "logical" => f64::NAN,
                "all" | "prod" => 1.,
                _ => 0.,
            };
            fill(shape, kind, identity)
        }
        _ => return None,
    })
}
