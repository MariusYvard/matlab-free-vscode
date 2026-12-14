use crate::Result;

pub const MAX: usize = 1_000_000;
#[derive(Clone, Debug)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>, // MATLAB column order
}

pub fn count(n: f64) -> Result<usize> {
    if n.fract() != 0.0 || !(1.0..=MAX as f64).contains(&n) {
        return Err(format!("Entier attendu entre 1 et {MAX}"));
    }
    Ok(n as usize)
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, f: impl Fn(usize, usize) -> f64) -> Result<Self> {
        if rows == 0 || cols == 0 || rows > MAX / cols {
            return Err("Dimensions vides ou trop grandes".into());
        }
        let data = (0..rows * cols).map(|k| f(k % rows, k / rows)).collect();
        Ok(Self { rows, cols, data })
    }
    pub fn scalar(x: f64) -> Self {
        Self {
            rows: 1,
            cols: 1,
            data: vec![x],
        }
    }
    pub fn number(&self) -> Result<f64> {
        if self.data.len() != 1 {
            return Err("Scalaire attendu".into());
        }
        Ok(self.data[0])
    }
    pub fn get(&self, r: usize, c: usize) -> f64 {
        self.data[c * self.rows + r]
    }
    pub fn transpose(&self) -> Result<Self> {
        Self::new(self.cols, self.rows, |i, j| self.get(j, i))
    }
    pub fn display(&self) -> String {
        let mut s = String::new();
        for r in 0..self.rows.min(12) {
            for c in 0..self.cols.min(10) {
                if c > 0 {
                    s.push('\t')
                }
                s.push_str(&self.get(r, c).to_string());
            }
            if self.cols > 10 {
                s.push_str("\t…")
            }
            s.push('\n');
        }
        if self.rows > 12 {
            s.push_str("…\n")
        }
        s
    }
    pub fn join(a: Self, b: Self, vertical: bool) -> Result<Self> {
        if vertical && a.cols == b.cols {
            Self::new(a.rows + b.rows, a.cols, |r, c| {
                if r < a.rows {
                    a.get(r, c)
                } else {
                    b.get(r - a.rows, c)
                }
            })
        } else if !vertical && a.rows == b.rows {
            Self::new(a.rows, a.cols + b.cols, |r, c| {
                if c < a.cols {
                    a.get(r, c)
                } else {
                    b.get(r, c - a.cols)
                }
            })
        } else {
            Err("Dimensions incompatibles dans le bloc".into())
        }
    }

    fn solve(mut self, mut b: Self) -> Result<Self> {
        let n = self.rows;
        if self.cols != n || b.rows != n || n > 512 {
            return Err("Résolution limitée aux systèmes carrés de taille ≤ 512".into());
        }
        for k in 0..n {
            let mut pivot = k;
            for i in k + 1..n {
                if self.get(i, k).abs() > self.get(pivot, k).abs() {
                    pivot = i
                }
            }
            if self.get(pivot, k) == 0.0 {
                return Err("Matrice singulière".into());
            }
            for m in [&mut self, &mut b] {
                for j in 0..m.cols {
                    m.data.swap(j * n + k, j * n + pivot)
                }
            }
            for i in k + 1..n {
                let ratio = self.get(i, k) / self.get(k, k);
                for j in k + 1..n {
                    self.data[j * n + i] -= ratio * self.get(k, j)
                }
                for j in 0..b.cols {
                    b.data[j * n + i] -= ratio * b.get(k, j)
                }
            }
        }
        for j in 0..b.cols {
            for i in (0..n).rev() {
                let tail: f64 = (i + 1..n).map(|k| self.get(i, k) * b.get(k, j)).sum();
                b.data[j * n + i] = (b.get(i, j) - tail) / self.get(i, i);
            }
        }
        Ok(b)
    }
    pub fn binary(self, op: &str, b: Self) -> Result<Self> {
        let a = self;
        let scalar = a.data.len() == 1 || b.data.len() == 1;
        match op {
            "*" if !scalar => {
                if a.cols != b.rows || a.rows.saturating_mul(b.cols) > 50_000_000 / a.cols {
                    return Err("Produit matriciel incompatible ou trop grand".into());
                }
                return Self::new(a.rows, b.cols, |i, j| {
                    (0..a.cols).map(|k| a.get(i, k) * b.get(k, j)).sum()
                });
            }
            "\\" if a.data.len() != 1 => return a.solve(b),
            "/" if b.data.len() != 1 => return b.transpose()?.solve(a.transpose()?)?.transpose(),
            "^" if a.data.len() != 1 => {
                let p = b.number()?;
                if a.rows != a.cols || p.fract() != 0. || p.abs() > 64. {
                    return Err("Puissance matricielle entière entre -64 et 64 attendue".into());
                }
                let mut out = Self::new(a.rows, a.rows, |i, j| (i == j) as u8 as f64)?;
                let base = if p < 0. { a.solve(out.clone())? } else { a };
                for _ in 0..p.abs() as usize {
                    out = out.binary("*", base.clone())?
                }
                return Ok(out);
            }
            _ => {}
        }
        if (a.rows != b.rows && a.rows.min(b.rows) != 1)
            || (a.cols != b.cols && a.cols.min(b.cols) != 1)
        {
            return Err("Dimensions incompatibles".into());
        }
        let m = Self::new(a.rows.max(b.rows), a.cols.max(b.cols), |i, j| {
            let x = a.get(i % a.rows, j % a.cols);
            let y = b.get(i % b.rows, j % b.cols);
            match op {
                "+" => x + y,
                "-" => x - y,
                "*" | ".*" => x * y,
                "/" | "./" => x / y,
                "\\" | ".\\" => y / x,
                "^" | ".^" => x.powf(y),
                "max" => x.max(y),
                "min" => x.min(y),
                _ => {
                    (match op {
                        "==" => x == y,
                        "~=" => x != y,
                        ">" => x > y,
                        "<" => x < y,
                        ">=" => x >= y,
                        "<=" => x <= y,
                        _ => unreachable!(),
                    }) as u8 as f64
                }
            }
        })?;
        if matches!(op, "^" | ".^") && m.data.iter().any(|v| v.is_nan()) {
            return Err("Puissance indéfinie ou complexe".into());
        }
        Ok(m)
    }
}

pub fn call(name: &str, mut args: Vec<Matrix>) -> Result<Matrix> {
    let arity = args.len();
    let mut a = args.remove(0);
    let scalar = Matrix::scalar;
    let arg = |i: usize| args[i].number();
    match (name, arity) {
        ("zeros" | "ones" | "eye", 1 | 2) => {
            let r = count(a.number()?)?;
            let c = if arity == 1 { r } else { count(arg(0)?)? };
            Matrix::new(r, c, |i, j| {
                (name == "ones" || name == "eye" && i == j) as u8 as f64
            })
        }
        ("linspace", 2 | 3) => {
            let n = if arity == 3 { count(arg(1)?)? } else { 100 };
            let (x, y) = (a.number()?, arg(0)?);
            Matrix::new(1, n, |_, j| {
                if j + 1 == n {
                    y
                } else {
                    x + (y - x) * j as f64 / (n - 1) as f64
                }
            })
        }
        ("reshape", 3) => {
            let (r, c) = (count(arg(0)?)?, count(arg(1)?)?);
            if r.checked_mul(c) != Some(a.data.len()) {
                return Err("reshape doit conserver le nombre d’éléments".into());
            }
            a.rows = r;
            a.cols = c;
            Ok(a)
        }
        ("size", 1) => Matrix::new(1, 2, |_, j| [a.rows, a.cols][j] as f64),
        ("size", 2) => Ok(scalar(match count(arg(0)?)? {
            1 => a.rows,
            2 => a.cols,
            _ => 1,
        } as f64)),
        ("length", 1) => Ok(scalar(a.rows.max(a.cols) as f64)),
        ("numel", 1) => Ok(scalar(a.data.len() as f64)),
        ("inv", 1) => a.binary("^", scalar(-1.)),
        ("transpose", 1) => a.transpose(),
        ("min" | "max", 2) => a.binary(name, args.remove(0)),
        ("norm", 1) if a.rows == 1 || a.cols == 1 => {
            Ok(scalar(a.data.iter().fold(0.0_f64, |acc, &v| acc.hypot(v))))
        }
        ("distance_points", 1 | 2) => {
            let b = if arity == 1 {
                a.clone()
            } else {
                args.remove(0)
            };
            if a.cols != b.cols || a.rows.saturating_mul(b.rows) > 50_000_000 / a.cols {
                return Err("Nuages de points incompatibles ou trop grands".into());
            }
            Matrix::new(a.rows, b.rows, |i, j| {
                (0..a.cols)
                    .map(|k| (a.get(i, k) - b.get(j, k)).powi(2))
                    .sum::<f64>()
                    .sqrt()
            })
        }
        ("norm2", 1) | ("sum" | "mean" | "prod", 1 | 2) | ("min" | "max" | "std", 1) => {
            let dim = if arity == 2 {
                count(arg(0)?)?
            } else if name == "norm2" || a.rows == 1 {
                2
            } else {
                1
            };
            if dim > 2 {
                return Err("Dimension 1 ou 2 attendue".into());
            }
            let n = if dim == 1 { a.rows } else { a.cols };
            Matrix::new(
                if dim == 1 { 1 } else { a.rows },
                if dim == 1 { a.cols } else { 1 },
                |i, j| {
                    let v = (0..n).map(|k| if dim == 1 { a.get(k, j) } else { a.get(i, k) });
                    match name {
                        "mean" => v.sum::<f64>() / n as f64,
                        "prod" => v.product(),
                        "min" => v.fold(f64::INFINITY, f64::min),
                        "max" => v.fold(f64::NEG_INFINITY, f64::max),
                        "norm2" => v.map(|x| x * x).sum::<f64>().sqrt(),
                        "std" => {
                            let m = v.clone().sum::<f64>() / n as f64;
                            (v.map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1).max(1) as f64).sqrt()
                        }
                        _ => v.sum(),
                    }
                },
            )
        }
        (_, 1) => {
            let f: fn(f64) -> f64 = match name {
                "sin" => f64::sin,
                "cos" => f64::cos,
                "tan" => f64::tan,
                "exp" => f64::exp,
                "sqrt" => f64::sqrt,
                "abs" => f64::abs,
                "log" => f64::ln,
                "log10" => f64::log10,
                "round" => f64::round,
                "floor" => f64::floor,
                "ceil" => f64::ceil,
                _ => return Err(format!("Fonction ou signature inconnue : {name}")),
            };
            for x in &mut a.data {
                if *x < 0. && matches!(name, "log" | "log10" | "sqrt") {
                    return Err("Résultat complexe non géré".into());
                }
                *x = f(*x)
            }
            Ok(a)
        }
        _ => Err(format!("Fonction ou signature inconnue : {name}")),
    }
}
