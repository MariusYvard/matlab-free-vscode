//! Canonical compressed columns. Dimensions may exceed the dense element budget.
use crate::{
    matrix::{count, Matrix, MAX, Z},
    value::Data as V,
    Result,
};
use std::sync::Arc;
mod diagonals;
mod solve;
pub(crate) use diagonals::diagonals;
pub(crate) use solve::pcg;

#[derive(Clone, Debug)]
pub struct Sparse {
    pub rows: usize,
    pub cols: usize,
    pub ptr: Vec<usize>,
    pub row: Vec<usize>,
    pub val: Vec<Z>,
    pub logical: bool,
}

impl Sparse {
    fn empty(rows: usize, cols: usize, logical: bool) -> Result<Self> {
        if rows > MAX || cols > MAX || rows.checked_mul(cols).is_none() {
            return Err("Dimensions creuses hors limites".into());
        }
        Ok(Self {
            rows,
            cols,
            ptr: vec![0; cols + 1],
            row: vec![],
            val: vec![],
            logical,
        })
    }
    fn finish(self) -> V {
        V::Sparse(Arc::new(self))
    }
    fn push(&mut self, i: usize, x: Z) -> Result<()> {
        if x != Z::default() {
            if self.val.len() >= MAX {
                return Err("Trop de coefficients creux".into());
            }
            self.row.push(i);
            self.val.push(x);
        }
        Ok(())
    }
    fn column(&self, j: usize) -> std::ops::Range<usize> {
        self.ptr[j]..self.ptr[j + 1]
    }
    pub fn entries(&self) -> impl Iterator<Item = (usize, usize, Z)> + '_ {
        (0..self.cols).flat_map(move |j| self.column(j).map(move |k| (self.row[k], j, self.val[k])))
    }
    pub fn get(&self, offset: usize) -> Z {
        let j = offset / self.rows;
        self.row[self.column(j)]
            .binary_search(&(offset % self.rows))
            .map_or_else(|_| Z::default(), |k| self.val[self.ptr[j] + k])
    }
    pub fn dense(&self) -> Result<V> {
        if self.rows == 0 || self.cols == 0 {
            return Ok(V::Empty);
        }
        let mut m = Matrix::new(self.rows, self.cols, |_, _| 0.)?;
        let data = &mut *m.data;
        for (i, j, x) in self.entries() {
            data[i + j * self.rows] = x
        }
        Ok(V::Num(m.typed(self.logical)))
    }
    pub fn transpose(&self, conjugate: bool) -> Result<V> {
        let mut t = Self::empty(self.cols, self.rows, self.logical)?;
        for &i in &self.row {
            t.ptr[i + 1] += 1
        }
        for j in 0..t.cols {
            t.ptr[j + 1] += t.ptr[j]
        }
        let mut next = t.ptr.clone();
        t.val.resize(self.val.len(), Z::default());
        t.row.resize(self.val.len(), 0);
        for (i, j, x) in self.entries() {
            let k = next[i];
            next[i] += 1;
            t.row[k] = j;
            t.val[k] = if conjugate { x.conj() } else { x };
        }
        Ok(t.finish())
    }
    fn scale(&self, x: Z) -> Result<V> {
        if !x.is_finite() {
            return Err("Facteur creux non fini".into());
        }
        let mut out = Self::empty(self.rows, self.cols, false)?;
        for j in 0..self.cols {
            for k in self.column(j) {
                out.push(self.row[k], self.val[k] * x)?
            }
            out.ptr[j + 1] = out.val.len();
        }
        Ok(out.finish())
    }
    fn combine(&self, b: &Self, op: &str) -> Result<V> {
        if (self.rows, self.cols) != (b.rows, b.cols) {
            return Err("Dimensions creuses incompatibles".into());
        }
        let mut out = Self::empty(self.rows, self.cols, false)?;
        for j in 0..self.cols {
            let mut a = self.column(j).peekable();
            let mut rhs = b.column(j).peekable();
            while a.peek().is_some() || rhs.peek().is_some() {
                let i = a.peek().map_or(self.rows, |&k| self.row[k]);
                let l = rhs.peek().map_or(self.rows, |&k| b.row[k]);
                let x = if i <= l {
                    self.val[a.next().unwrap()]
                } else {
                    Z::default()
                };
                let y = if l <= i {
                    b.val[rhs.next().unwrap()]
                } else {
                    Z::default()
                };
                out.push(
                    i.min(l),
                    match op {
                        "+" => x + y,
                        "-" => x - y,
                        _ => x * y,
                    },
                )?;
            }
            out.ptr[j + 1] = out.val.len();
        }
        Ok(out.finish())
    }
    fn product(&self, b: &Self) -> Result<V> {
        let mut out = Self::empty(self.rows, b.cols, false)?;
        let mut touched = Vec::new();
        let mut mark = vec![0; self.rows];
        let mut sums = vec![Z::default(); self.rows];
        let mut budget = 64_000_000usize;
        for j in 0..b.cols {
            for k in b.column(j) {
                let col = self.column(b.row[k]);
                budget = budget
                    .checked_sub(col.len())
                    .ok_or("Produit creux trop coûteux")?;
                for p in col {
                    let i = self.row[p];
                    if mark[i] != j + 1 {
                        mark[i] = j + 1;
                        touched.push(i);
                        sums[i] = Z::default()
                    }
                    sums[i] += self.val[p] * b.val[k];
                }
            }
            touched.sort_unstable();
            for i in touched.drain(..) {
                out.push(i, sums[i])?
            }
            out.ptr[j + 1] = out.val.len();
        }
        Ok(out.finish())
    }
}

fn dim(v: &V) -> Result<usize> {
    let x = v.clone().number()?;
    if x == 0. {
        Ok(0)
    } else {
        count(x)
    }
}

pub fn make(name: &str, mut args: Vec<V>) -> Result<V> {
    if name == "speye" || args.len() == 2 {
        let r = dim(&args[0])?;
        let c = dim(args.last().unwrap())?;
        let mut out = Sparse::empty(r, c, false)?;
        if name == "speye" {
            for j in 0..c {
                if j < r {
                    out.push(j, Z::from(1.))?
                }
                out.ptr[j + 1] = out.val.len();
            }
        }
        return Ok(out.finish());
    }
    if args.len() == 1 {
        let m = match args.remove(0) {
            a @ V::Sparse(_) => return Ok(a),
            V::Empty => return Ok(Sparse::empty(0, 0, false)?.finish()),
            v => v.matrix()?,
        };
        let mut out = Sparse::empty(m.rows, m.cols, m.logical)?;
        for j in 0..m.cols {
            for i in 0..m.rows {
                out.push(i, m.get(i, j))?
            }
            out.ptr[j + 1] = out.val.len();
        }
        return Ok(out.finish());
    }
    let shape = if args.len() == 5 {
        Some((dim(&args[3])?, dim(&args[4])?))
    } else {
        None
    };
    if args[..3].iter().all(|v| matches!(v, V::Empty)) {
        let (r, c) = shape.unwrap_or_default();
        return Ok(Sparse::empty(r, c, false)?.finish());
    }
    let a = args.remove(0).matrix()?;
    let b = args.remove(0).matrix()?;
    let v = args.remove(0).matrix()?;
    let lengths = [a.data.len(), b.data.len(), v.data.len()];
    let n = *lengths.iter().max().unwrap();
    if lengths.iter().any(|&k| k != n && k != 1) || a.complex() || b.complex() {
        return Err("Triplets creux invalides".into());
    }
    let mut entries = Vec::with_capacity(n);
    let (mut rows, mut cols) = (0, 0);
    for k in 0..n {
        let i = count(a.data[k % lengths[0]].re)?;
        let j = count(b.data[k % lengths[1]].re)?;
        rows = rows.max(i);
        cols = cols.max(j);
        entries.push((j - 1, i - 1, v.data[k % lengths[2]]));
    }
    let (r, c) = shape.unwrap_or((rows, cols));
    if r < rows || c < cols {
        return Err("Indice creux hors limites".into());
    }
    let mut out = Sparse::empty(r, c, v.logical)?;
    entries.sort_by_key(|&(j, i, _)| (j, i));
    for group in entries.chunk_by(|x, y| (x.0, x.1) == (y.0, y.1)) {
        let (j, i, _) = group[0];
        let mut x: Z = group.iter().map(|t| t.2).sum();
        if v.logical && x != Z::default() {
            x = Z::from(1.)
        }
        out.push(i, x)?;
        out.ptr[j + 1] = out.val.len();
    }
    for j in 0..c {
        out.ptr[j + 1] = out.ptr[j + 1].max(out.ptr[j])
    }
    Ok(out.finish())
}

pub fn binary(a: &V, op: &str, b: &V) -> Result<V> {
    if let (V::Sparse(s), "\\", V::Num(rhs)) = (a, op, b) {
        return solve::direct(s, rhs);
    }
    if let (V::Num(lhs), "/", V::Sparse(s)) = (a, op, b) {
        let V::Sparse(t) = s.transpose(false)? else {
            unreachable!()
        };
        return Ok(V::Num(
            solve::direct(&t, &lhs.transpose()?)?
                .matrix()?
                .transpose()?,
        ));
    }
    if let (V::Sparse(x), V::Sparse(y)) = (a, b) {
        if matches!(op, "+" | "-" | ".*") {
            return x.combine(y, op);
        }
    }
    if matches!(op, "*" | ".*") {
        match (a, b) {
            (V::Sparse(s), V::Num(m)) | (V::Num(m), V::Sparse(s)) if m.data.len() == 1 => {
                return s.scale(m.data[0])
            }
            _ => {}
        }
    }
    let (r, k) = a.shape();
    let (p, c) = b.shape();
    if op != "*" || k != p {
        return Err(
            "Opération ou dimensions creuses incompatibles. Utilisez full pour convertir.".into(),
        );
    }
    if let (V::Sparse(x), V::Sparse(y)) = (a, b) {
        return x.product(y);
    }
    let mut out = Matrix::new(r, c, |_, _| 0.)?;
    let data = &mut *out.data;
    match (a, b) {
        (V::Sparse(x), V::Num(y)) if x.val.len() <= 64_000_000 / c => {
            // Traverse empty columns only once even for very wide inputs.
            for (i, l, z) in x.entries() {
                for (j, col) in data.chunks_exact_mut(r).enumerate() {
                    col[i] += z * y.get(l, j)
                }
            }
        }
        (V::Num(x), V::Sparse(y)) if y.val.len() <= 64_000_000 / r => {
            for (l, j, z) in y.entries() {
                for i in 0..r {
                    data[j * r + i] += x.get(i, l) * z
                }
            }
        }
        _ => return Err("Produit creux incompatible ou trop coûteux".into()),
    }
    Ok(V::Num(out))
}
