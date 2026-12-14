use crate::{
    matrix::{self, Matrix, MAX, Z},
    script, Result, Workspace,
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
    Text(String),
    Record(Workspace),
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
            Self::Num(m) => (m.rows, m.cols),
            Self::Cells(r, c, _) => (*r, *c),
            Self::Text(t) => (1, t.chars().count()),
            Self::Handle(_) | Self::Record(_) => (1, 1),
            Self::Empty => (0, 0),
        }
    }
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Num(m) if m.logical => "logical",
            Self::Num(m) if m.complex() => "complex double",
            Self::Num(_) | Self::Empty => "double",
            Self::Handle(_) => "function_handle",
            Self::Record(_) => "struct",
            Self::Cells(..) => "cell",
            Self::Text(_) => "char",
        }
    }
    pub fn bytes(&self) -> usize {
        match self {
            Self::Num(m) if m.logical => m.data.len(),
            Self::Num(m) => m.data.len() * if m.complex() { 16 } else { 8 },
            Self::Record(v) => v.values().map(Self::bytes).sum(),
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
            Self::Num(m) => Ok(m.data.len()),
            Self::Record(v) if v.len() > 256 => Err("Trop de champs".into()),
            Self::Record(v) => v.values().try_fold(8 * v.len() + 1, add),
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
            Self::Num(m) => m.display(),
            Self::Record(map) => map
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
        if let Self::Record(map) = self {
            map.get(name)
                .ok_or_else(|| format!("Champ inconnu : {name}"))
        } else {
            Err("Structure attendue".into())
        }
    }
    pub fn binary(self, op: &str, b: Self) -> Result<Self> {
        Ok(Self::Num(self.matrix()?.binary(op, b.matrix()?)?))
    }
}

pub fn call(name: &str, mut args: Vec<Data>) -> Result<Data> {
    use Data::*;
    let bool_value = |b: bool| Ok(Data::boolean(b));
    let count = |i: usize| args[i].clone().number().and_then(matrix::count);
    match (name, args.len()) {
        ("struct", n) if n % 2 == 0 => {
            let mut fields = Workspace::new();
            let mut it = args.into_iter();
            while let Some(k) = it.next() {
                let key = k.text()?;
                if !script::valid_name(key) {
                    return Err("Nom de champ incorrect".into());
                }
                let mut val = it.next().unwrap();
                if let Cells(_, _, mut cells) = val {
                    if cells.len() != 1 {
                        return Err("Tableaux de structures non pris en charge".into());
                    }
                    val = cells.remove(0);
                }
                if fields.insert(key.into(), val).is_some() {
                    return Err("Champ en double".into());
                }
            }
            Ok(Record(fields))
        }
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
            _ => Err("Structure attendue".into()),
        },
        ("isfield", 2) => bool_value(args[0].field(args[1].text()?).is_ok()),
        ("isstruct", 1) => bool_value(matches!(args[0], Record(_))),
        ("iscell", 1) => bool_value(matches!(args[0], Cells(..))),
        ("ischar", 1) => bool_value(matches!(args[0], Text(_))),
        ("islogical", 1) => bool_value(matches!(&args[0],Num(m) if m.logical)),
        ("isnumeric", 1) => {
            bool_value(matches!(&args[0], Empty) || matches!(&args[0],Num(m) if !m.logical))
        }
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
        ("strcmp", 2) => bool_value(args[0].text()? == args[1].text()?),
        ("size", 1 | 2) | ("length" | "numel", 1) => {
            let (r, c) = args[0].shape();
            if name == "size" && args.len() == 1 {
                return Ok(Num(Matrix::new(1, 2, |_, j| [r, c][j] as f64)?));
            }
            Ok(Data::scalar(match name {
                "length" => r.max(c),
                "numel" => r * c,
                _ => match count(1)? {
                    1 => r,
                    2 => c,
                    _ => 1,
                },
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
        _ => {
            let numeric = args
                .into_iter()
                .enumerate()
                .map(|(i, a)| {
                    if i == 1 && matches!(name, "fft" | "ifft") && matches!(a, Empty) {
                        Ok(Matrix {
                            logical: false,
                            rows: 0,
                            cols: 0,
                            data: vec![],
                        })
                    } else {
                        a.matrix()
                    }
                })
                .collect::<Result<Vec<_>>>()?;
            Ok(Num(matrix::call(name, numeric)?))
        }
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
