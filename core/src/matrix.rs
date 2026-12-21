pub(crate) mod angles;
mod buffer;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod tiles;
use crate::Result;
pub(crate) use buffer::Buffer;
pub use rustfft::num_complex::Complex64 as Z;

fn divide(x: Z, y: Z) -> Z {
    if y.im == 0. {
        if x.im == 0. {
            Z::from(x.re / y.re)
        } else {
            x / y.re
        }
    } else {
        x / y
    }
}

fn power(x: Z, y: Z) -> Z {
    if y.im == 0. {
        if x.im == 0. && (x.re >= 0. || y.re.fract() == 0.) {
            return Z::from(x.re.powf(y.re));
        }
        if y.re.fract() == 0. && y.re.abs() < 1e6 {
            return x.powi(y.re as i32);
        }
    }
    x.powc(y)
}

pub const MAX: usize = 1_000_000;
#[derive(Clone, Debug)]
pub struct Matrix {
    pub logical: bool,
    pub rows: usize,
    pub cols: usize,
    pub data: Buffer, // MATLAB column order
}

// Earlier columns are not permuted retroactively. Replay each swap immediately
// before its elimination step to preserve the same operation order for every RHS.
pub(crate) struct Elimination {
    factors: Matrix,
    pivots: Vec<usize>,
}
impl Elimination {
    pub(crate) fn apply(&self, mut b: Matrix) -> Matrix {
        let n = self.factors.rows;
        debug_assert_eq!(b.rows, n);
        b.logical = false;
        if n == 0 {
            return b;
        }
        let a = self.factors.data.as_slice();
        // Preserve the pivot and dot-product order. Retry the original
        // complex path on overflow, without modifying the input vector.
        if n <= 256 && b.cols == 1 && !self.factors.complex() && !b.complex() {
            let mut work = [0.; 256];
            let x = &mut work[..n];
            for (dst, src) in x.iter_mut().zip(&b.data) {
                *dst = src.re;
            }
            for (k, &pivot) in self.pivots.iter().enumerate() {
                x.swap(k, pivot);
                let top = x[k];
                for (value, ratio) in x[k + 1..].iter_mut().zip(&a[k * n + k + 1..(k + 1) * n]) {
                    *value -= ratio.re * top;
                }
            }
            for i in (0..n).rev() {
                let tail: f64 = (i + 1..n).map(|k| a[k * n + i].re * x[k]).sum();
                x[i] = (x[i] - tail) / a[i * n + i].re;
            }
            if x.iter().all(|v| v.is_finite()) {
                for (dst, &src) in b.data.as_mut_slice().iter_mut().zip(x.iter()) {
                    *dst = Z::from(src);
                }
                return b;
            }
        }
        let rhs = b.data.as_mut_slice();
        for x in rhs.chunks_exact_mut(n) {
            for (k, &pivot) in self.pivots.iter().enumerate() {
                x.swap(k, pivot);
                let top = x[k];
                let ratios = &a[k * n + k + 1..(k + 1) * n];
                for (value, &ratio) in x[k + 1..].iter_mut().zip(ratios) {
                    *value -= ratio * top;
                }
            }
            for i in (0..n).rev() {
                let tail: Z = (i + 1..n).map(|k| a[k * n + i] * x[k]).sum();
                x[i] = divide(x[i] - tail, a[i * n + i]);
            }
        }
        b
    }
}
pub fn count(n: f64) -> Result<usize> {
    if n.fract() != 0.0 || !(1.0..=MAX as f64).contains(&n) {
        return Err(format!("Entier attendu entre 1 et {MAX}"));
    }
    Ok(n as usize)
}

// Split only large products along complete columns. Each thread writes a
// disjoint output view, with the original inner dimension and no reduction.
fn real_product(a: &nalgebra::DMatrix<f64>, b: &nalgebra::DMatrix<f64>) -> nalgebra::DMatrix<f64> {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    if a.nrows().is_multiple_of(4) && b.ncols().is_multiple_of(4) && a.ncols() >= 16 {
        return tiles::multiply(a, b);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if a.len() * b.ncols()
        >= (if cfg!(windows) {
            12_000_000
        } else {
            24_000_000
        })
        && b.ncols() >= 64
    {
        let workers = std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(4);
        if workers > 1 {
            let rows = a.nrows();
            let cols = b.ncols().div_ceil(workers);
            let mut out = nalgebra::DMatrix::zeros(rows, b.ncols());
            std::thread::scope(|scope| {
                let fill = |(i, dst): (usize, &mut [f64])| {
                    let n = dst.len() / rows;
                    let view = b.columns(i * cols, n);
                    nalgebra::DMatrixViewMut::from_slice(dst, rows, n).gemm(1., a, &view, 0.);
                };
                let mut groups = out.as_mut_slice().chunks_mut(rows * cols).enumerate();
                let first = groups.next().unwrap();
                for group in groups {
                    scope.spawn(move || fill(group));
                }
                fill(first);
            });
            return out;
        }
    }
    a * b
}

// Reduce bitwise differences without a branch per coefficient. In particular,
// signed zeros and NaN payloads must not alias as cache keys.
#[inline]
pub(crate) fn same_block<const N: usize>(a: &[Z; N], b: &[Z; N]) -> bool {
    let mut diff = 0u64;
    for (x, y) in a.iter().zip(b) {
        diff |= x.re.to_bits() ^ y.re.to_bits();
        diff |= x.im.to_bits() ^ y.im.to_bits();
    }
    diff == 0
}

impl Matrix {
    // A row of A*B depends only on the corresponding row of A and all of B.
    // The caller has already checked every bit of B. Recompute the entire
    // affected strip with the normal kernel, never a sequence of delta updates.
    pub(crate) fn refresh_product(
        &self,
        old: &Self,
        b: &Self,
        out: &mut Self,
        packed: &mut Option<nalgebra::DMatrix<f64>>,
    ) -> bool {
        const STRIP: usize = 8;
        if self.rows < 64
            || !self.rows.is_multiple_of(STRIP)
            || self.cols < 32
            || b.cols < 32
            || (self.rows, self.cols, self.logical) != (old.rows, old.cols, old.logical)
            || self.cols != b.rows
            || (out.rows, out.cols) != (self.rows, b.cols)
        {
            return false;
        }
        // Pack up to four disjoint bands. Keep a fixed stack budget and
        // fall back early when a dense recomputation is cheaper.
        let mut bands = [0; 4];
        let mut used = 0;
        // A successful refresh certifies both inputs as finite and real.
        // On later passes only changed strips can invalidate that invariant.
        let certified = packed.is_some();
        let stride = self.rows / STRIP;
        for (i, (x, y)) in self
            .data
            .as_chunks::<STRIP>()
            .0
            .iter()
            .zip(old.data.as_chunks::<STRIP>().0)
            .enumerate()
        {
            if certified && same_block(x, y) {
                continue;
            }
            if x.iter().any(|v| v.im != 0. || !v.re.is_finite()) {
                return false;
            }
            if !certified {
                if y.iter().any(|v| v.im != 0. || !v.re.is_finite()) {
                    return false;
                }
                if same_block(x, y) {
                    continue;
                }
            }
            let at = (i % stride) * STRIP;
            if !bands[..used].contains(&at) {
                if used == bands.len() || (used + 1) * STRIP > self.rows / 2 {
                    return false;
                }
                bands[used] = at;
                used += 1;
            }
        }
        if used == 0 {
            return false;
        }
        let height = used * STRIP;
        if packed.is_none() && b.data.iter().any(|z| z.im != 0. || !z.re.is_finite()) {
            return false;
        }
        let a = nalgebra::DMatrix::from_fn(height, self.cols, |i, j| {
            self.data[bands[i / STRIP] + i % STRIP + j * self.rows].re
        });
        // Cache::binary proves the complete right operand is bit-identical.
        let rows = real_product(&a, packed.get_or_insert_with(|| b.packed()));
        for (dst, src) in out
            .data
            .as_mut_slice()
            .chunks_exact_mut(self.rows)
            .zip(rows.as_slice().chunks_exact(height))
        {
            for (&at, band) in bands[..used].iter().zip(src.as_chunks::<STRIP>().0) {
                for (z, &v) in dst[at..at + STRIP].iter_mut().zip(band) {
                    *z = Z::from(v);
                }
            }
        }
        true
    }
    pub fn new<T: Into<Z>>(
        rows: usize,
        cols: usize,
        mut f: impl FnMut(usize, usize) -> T,
    ) -> Result<Self> {
        if rows == 0 || cols == 0 || rows > MAX / cols {
            return Err("Dimensions vides ou trop grandes".into());
        }
        let data = (0..rows * cols)
            .map(|k| f(k % rows, k / rows).into())
            .collect();
        Ok(Self {
            rows,
            cols,
            data,
            logical: false,
        })
    }
    pub fn scalar(x: impl Into<Z>) -> Self {
        Self {
            logical: false,
            rows: 1,
            cols: 1,
            data: Buffer::Scalar(x.into()),
        }
    }
    pub fn typed(mut self, logical: bool) -> Self {
        self.logical = logical;
        self
    }
    pub fn number(&self) -> Result<f64> {
        if self.data.len() != 1 || self.data[0].im != 0. {
            return Err("Scalaire réel attendu".into());
        }
        Ok(self.data[0].re)
    }
    pub fn complex(&self) -> bool {
        self.data.complex()
    }
    pub fn real_data(&self) -> Result<Vec<f64>> {
        if self.complex() {
            return Err("Vecteur réel attendu. Utilisez abs, real ou imag.".into());
        }
        Ok(self.data.iter().map(|z| z.re).collect())
    }
    pub fn get(&self, r: usize, c: usize) -> Z {
        self.data[c * self.rows + r]
    }
    pub fn transpose(&self) -> Result<Self> {
        Self::new(self.cols, self.rows, |i, j| self.get(j, i)).map(|m| m.typed(self.logical))
    }
    pub fn display(&self) -> String {
        let mut s = String::new();
        for r in 0..self.rows.min(12) {
            for c in 0..self.cols.min(10) {
                if c > 0 {
                    s.push('\t')
                }
                let z = self.get(r, c);
                if z.im == 0. {
                    s.push_str(&z.re.to_string())
                } else {
                    s.push_str(&z.to_string())
                }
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
        let logical = a.logical && b.logical;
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
        .map(|m| m.typed(logical))
    }

    fn solve(self, b: Self) -> Result<Self> {
        if b.rows != self.rows {
            return Err("Résolution limitée aux systèmes carrés de taille ≤ 512".into());
        }
        Ok(self.factor()?.apply(b))
    }
    pub(crate) fn factor(mut self) -> Result<Elimination> {
        let n = self.rows;
        if self.cols != n || n > 512 {
            return Err("Résolution limitée aux systèmes carrés de taille ≤ 512".into());
        }
        // Detach each snapshot once. Store the elimination ratios below
        // the diagonal, then update each column with contiguous accesses.
        let a = self.data.as_mut_slice();
        let mut pivots = Vec::with_capacity(n);
        for k in 0..n {
            let base = k * n;
            let mut pivot = k;
            for i in k + 1..n {
                if a[base + i].norm() > a[base + pivot].norm() {
                    pivot = i
                }
            }
            if a[base + pivot] == Z::default() {
                return Err("Matrice singulière".into());
            }
            pivots.push(pivot);
            let (left, trailing) = a.split_at_mut(base + n);
            let col = &mut left[base..];
            col.swap(k, pivot);
            let diagonal = col[k];
            let ratios = &mut col[k + 1..];
            for value in ratios.iter_mut() {
                *value = divide(*value, diagonal);
            }
            for dst in trailing.chunks_exact_mut(n) {
                if pivot != k {
                    dst.swap(k, pivot);
                }
                let top = dst[k];
                for (value, &ratio) in dst[k + 1..].iter_mut().zip(ratios.iter()) {
                    *value -= ratio * top;
                }
            }
        }
        Ok(Elimination {
            factors: self,
            pivots,
        })
    }
    fn packed(&self) -> nalgebra::DMatrix<f64> {
        nalgebra::DMatrix::from_iterator(self.rows, self.cols, self.data.iter().map(|z| z.re))
    }
    fn unpack(m: nalgebra::DMatrix<f64>) -> Self {
        Self {
            rows: m.nrows(),
            cols: m.ncols(),
            data: m.iter().copied().map(Z::from).collect(),
            logical: false,
        }
    }
    // Keep repeated squarings in real storage. If an intermediate overflows,
    // start over with the ordinary complex-aware path for Inf/NaN propagation.
    fn real_power(&self, mut n: usize) -> Option<Self> {
        let mut a = self.packed();
        let mut result: Option<nalgebra::DMatrix<f64>> = None;
        loop {
            if n & 1 != 0 {
                result = Some(match result {
                    Some(m) => real_product(&m, &a),
                    None if n == 1 => return Some(Self::unpack(a)),
                    None => a.clone(),
                });
                if !result.as_ref()?.iter().all(|v| v.is_finite()) {
                    return None;
                }
            }
            n >>= 1;
            if n == 0 {
                return result.map(Self::unpack);
            }
            a = real_product(&a, &a);
            if !a.iter().all(|v| v.is_finite()) {
                return None;
            }
        }
    }
    pub fn binary(self, op: &str, b: Self) -> Result<Self> {
        if let (Buffer::Scalar(x), Buffer::Scalar(y)) = (&self.data, &b.data) {
            match op {
                "+" => return Ok(Self::scalar(*x + *y)),
                "-" => return Ok(Self::scalar(*x - *y)),
                "*" | ".*" => return Ok(Self::scalar(*x * *y)),
                "/" | "./" => return Ok(Self::scalar(divide(*x, *y))),
                "\\" | ".\\" => return Ok(Self::scalar(divide(*y, *x))),
                "^" | ".^" => return Ok(Self::scalar(power(*x, *y))),
                _ => {}
            }
        }
        let a = self.typed(false);
        let b = b.typed(false);
        let scalar = a.data.len() == 1 || b.data.len() == 1;
        match op {
            "*" if !scalar => {
                if a.cols != b.rows || a.rows.saturating_mul(b.cols) > 50_000_000 / a.cols {
                    return Err("Produit matriciel incompatible ou trop grand".into());
                }
                // Reuse a temporary 2x2 operand. Buffer detaches shared inputs.
                if (a.rows, a.cols, b.cols) == (2, 2, 2) {
                    let mut out = a;
                    let x = &mut out.data[..];
                    let y = &b.data[..];
                    for i in 0..2 {
                        let (u, v) = (x[i], x[i + 2]);
                        x[i] = u * y[0] + v * y[1];
                        x[i + 2] = u * y[2] + v * y[3];
                    }
                    return Ok(out);
                }
                // Pack real operands only when a dense product amortizes both copies.
                // Keep complex arithmetic for non-finite inputs, including Inf * 0i.
                if a.rows > MAX / b.cols {
                    return Err("Dimensions vides ou trop grandes".into());
                }
                if a.rows.min(a.cols).min(b.cols) >= 8
                    && a.rows * b.cols * a.cols >= 4096
                    && a.data
                        .iter()
                        .chain(&b.data)
                        .all(|z| z.im == 0. && z.re.is_finite())
                {
                    let left = a.packed();
                    let product =
                        if std::ptr::eq(a.data.as_ptr(), b.data.as_ptr()) && a.rows == b.rows {
                            real_product(&left, &left)
                        } else {
                            real_product(&left, &b.packed())
                        };
                    return Ok(Self::unpack(product));
                }
                // Accumulate in column order for contiguous reads, including
                // complex matrices. Preserve the dot-product summation order.
                if a.rows >= 8 && a.cols >= 8 {
                    let mut data = vec![Z::default(); a.rows * b.cols];
                    for (dst, right) in data
                        .chunks_exact_mut(a.rows)
                        .zip(b.data.chunks_exact(b.rows))
                    {
                        for (left, &y) in a.data.chunks_exact(a.rows).zip(right) {
                            for (v, &x) in dst.iter_mut().zip(left) {
                                *v += x * y;
                            }
                        }
                    }
                    return Ok(Self {
                        rows: a.rows,
                        cols: b.cols,
                        data: data.into(),
                        logical: false,
                    });
                }
                return Self::new(a.rows, b.cols, |i, j| {
                    (0..a.cols).map(|k| a.get(i, k) * b.get(k, j)).sum::<Z>()
                });
            }
            "\\" if a.data.len() != 1 => return a.solve(b),
            "/" if b.data.len() != 1 => return b.transpose()?.solve(a.transpose()?)?.transpose(),
            "^" if a.data.len() != 1 => {
                let p = b.number()?;
                if a.rows != a.cols || p.fract() != 0. || p.abs() > 64. {
                    return Err("Puissance matricielle entière entre -64 et 64 attendue".into());
                }
                let n = a.rows;
                let identity = || Self::new(n, n, |i, j| (i == j) as u8 as f64);
                if p == 0. {
                    return identity();
                }
                let mut base = if p < 0. { a.solve(identity()?)? } else { a };
                let mut power = p.abs() as usize;
                if power > 1
                    && n >= 16
                    && n * n <= 50_000_000 / n
                    && base.data.iter().all(|z| z.im == 0. && z.re.is_finite())
                {
                    if let Some(result) = base.real_power(power) {
                        return Ok(result);
                    }
                }
                let mut product: Option<Self> = None;
                loop {
                    if power & 1 != 0 {
                        product = Some(match product {
                            Some(x) => x.binary("*", base.clone())?,
                            None => base.clone(),
                        });
                    }
                    power >>= 1;
                    if power == 0 {
                        return Ok(product.unwrap());
                    }
                    base = base.clone().binary("*", base)?;
                }
            }
            _ => {}
        }
        if (a.rows != b.rows && a.rows.min(b.rows) != 1)
            || (a.cols != b.cols && a.cols.min(b.cols) != 1)
        {
            return Err("Dimensions incompatibles".into());
        }
        if matches!(op, "min" | "max" | "<" | ">" | "<=" | ">=" | "complex")
            && (a.complex() || b.complex())
        {
            return Err(format!("Arguments réels attendus pour {op}"));
        }
        let logical = matches!(
            op,
            "==" | "~=" | "<" | ">" | "<=" | ">=" | "&" | "|" | "xor"
        );
        let apply: fn(Z, Z) -> Z = match op {
            "+" => |x, y| x + y,
            "-" => |x, y| x - y,
            "*" | ".*" => |x, y| x * y,
            "/" | "./" => divide,
            "\\" | ".\\" => |x, y| divide(y, x),
            "^" | ".^" => power,
            "complex" => |x, y| Z::new(x.re, y.re),
            "min" => |x, y| Z::from(x.re.min(y.re)),
            "max" => |x, y| Z::from(x.re.max(y.re)),
            "&" => |x, y| Z::from((x != Z::default() && y != Z::default()) as u8 as f64),
            "|" => |x, y| Z::from((x != Z::default() || y != Z::default()) as u8 as f64),
            "xor" => |x, y| Z::from(((x != Z::default()) != (y != Z::default())) as u8 as f64),
            "==" => |x, y| Z::from((x == y) as u8 as f64),
            "~=" => |x, y| Z::from((x != y) as u8 as f64),
            ">" => |x, y| Z::from((x.re > y.re) as u8 as f64),
            "<" => |x, y| Z::from((x.re < y.re) as u8 as f64),
            ">=" => |x, y| Z::from((x.re >= y.re) as u8 as f64),
            "<=" => |x, y| Z::from((x.re <= y.re) as u8 as f64),
            _ => unreachable!(),
        };
        // Scalar expansion and equal shapes can reuse one owned buffer.
        let mut a = a;
        let mut b = b;
        // A shared grid needs a new buffer. Write the shifted or scaled
        // coefficients directly rather than copying and then revisiting them.
        if b.data.len() == 1
            && a.data.len() >= 128
            && a.data.shared()
            && matches!(op, "+" | "-" | "*" | ".*")
        {
            let y = b.data[0];
            a.data = match op {
                "+" => a.data.iter().map(|&x| x + y).collect(),
                "-" => a.data.iter().map(|&x| x - y).collect(),
                _ => a.data.iter().map(|&x| x * y).collect(),
            };
            return Ok(a);
        }
        // Keep the common scaling and addition loops statically dispatched.
        if a.data.len() == 1 && matches!(op, "*" | ".*") {
            let x = a.data[0];
            for v in &mut b.data {
                *v = x * *v;
            }
            return Ok(b);
        }
        if b.data.len() == 1 && matches!(op, "/" | "./") {
            let y = b.data[0];
            // Exact binary scalings only. Multiplying by the reciprocal of
            // other divisors would introduce a second rounding.
            if y.im == 0.
                && y.re.is_normal()
                && y.re.to_bits() & ((1 << 52) - 1) == 0
                && a.data.len() >= 32
            {
                let scale = y.re.recip();
                for v in &mut a.data {
                    v.re *= scale;
                    v.im = if v.im == 0. { 0. } else { v.im * scale };
                }
                return Ok(a);
            }
            // Do not turn a non-binary division into two roundings. Real
            // sample grids can use contiguous divisions by the same scalar.
            if y.im == 0. && a.data.len() >= 128 && !a.complex() {
                for v in &mut a.data {
                    *v = Z::from(v.re / y.re);
                }
            } else {
                for v in &mut a.data {
                    *v = divide(*v, y);
                }
            }
            return Ok(a);
        }
        if op == "+" && a.rows == b.rows && a.cols == b.cols {
            for (x, y) in a.data.iter_mut().zip(&b.data) {
                *x += *y;
            }
            return Ok(a);
        }
        if a.data.len() == 1 {
            let x = a.data[0];
            for y in &mut b.data {
                *y = apply(x, *y);
            }
            return Ok(b.typed(logical));
        }
        if b.data.len() == 1 {
            let y = b.data[0];
            // Keep the operation outside the loop on shifted and scaled axes.
            match op {
                "*" | ".*" => a.data.iter_mut().for_each(|x| *x *= y),
                "+" => a.data.iter_mut().for_each(|x| *x += y),
                "-" => a.data.iter_mut().for_each(|x| *x -= y),
                _ => a.data.iter_mut().for_each(|x| *x = apply(*x, y)),
            }
            return Ok(a.typed(logical));
        }
        if a.rows == b.rows && a.cols == b.cols {
            // Select the operation once so LLVM can vectorize the contiguous
            // product. Keep the complex formula, including signed zeros.
            if op == ".*" {
                for (x, y) in a.data.iter_mut().zip(&b.data) {
                    *x *= *y;
                }
                return Ok(a.typed(false));
            }
            for (x, y) in a.data.iter_mut().zip(&b.data) {
                *x = apply(*x, *y);
            }
            return Ok(a.typed(logical));
        }
        Self::new(a.rows.max(b.rows), a.cols.max(b.cols), |i, j| {
            apply(a.get(i % a.rows, j % a.cols), b.get(i % b.rows, j % b.cols))
        })
        .map(|m| m.typed(logical))
    }
}

pub fn extrema(name: &str, m: Matrix, dim: usize) -> Result<Vec<Matrix>> {
    if !(1..=2).contains(&dim) {
        return Err("Dimension 1 ou 2 attendue".into());
    }
    let mut values = Matrix::new(
        if dim == 1 { 1 } else { m.rows },
        if dim == 1 { m.cols } else { 1 },
        |_, _| 0.,
    )?;
    let mut indices = values.clone();
    let complex = m.complex();
    for k in 0..values.data.len() {
        let get = |j| if dim == 1 { m.get(j, k) } else { m.get(k, j) };
        let mut best = 0;
        for j in 1..if dim == 1 { m.rows } else { m.cols } {
            let a = get(j);
            let b = get(best);
            let order = if complex {
                (a.norm(), a.arg()).partial_cmp(&(b.norm(), b.arg()))
            } else {
                a.re.partial_cmp(&b.re)
            };
            if b.is_nan()
                || order.is_some_and(|o| if name == "max" { o.is_gt() } else { o.is_lt() })
            {
                best = j
            }
        }
        values.data[k] = get(best);
        indices.data[k] = Z::from((best + 1) as f64);
    }
    Ok(vec![values, indices])
}

// Evaluate nearly uniform real grids by angle addition. Re-anchor each
// block independently, so rounding cannot accumulate along a long signal.
fn grid_trig(a: &mut Matrix, cosine: bool) -> bool {
    const BLOCK: usize = 32;
    if a.data.len() < 256 || a.rows.min(a.cols) != 1 {
        return false;
    }
    let step = a.data[1].re - a.data[0].re;
    if !step.is_finite() || step.abs() > 1. {
        return false;
    }
    let offsets = std::array::from_fn::<_, BLOCK, _>(|i| step * i as f64);
    // Validate before detaching a shared buffer or modifying any samples.
    for block in a.data.chunks(BLOCK) {
        let base = block[0].re;
        // A non-finite argument or anchor also fails the ordered comparison.
        // Combine predicates inside a block, then branch once. The comparisons
        // reject NaN and infinity before any sample is overwritten.
        let mut valid = true;
        for (x, offset) in block.iter().zip(offsets.iter()) {
            valid &= (x.im == 0.) & (((x.re - base) - offset).abs() <= 1e-10);
        }
        if !valid {
            return false;
        }
    }
    // Choose coefficients once. Keep the two operations in the same order
    // as scalar angle addition, including the first-order residual.
    let angles = offsets.map(|a| {
        let (s, c) = a.sin_cos();
        if cosine {
            (c, -s)
        } else {
            (s, c)
        }
    });
    for block in a.data.chunks_mut(BLOCK) {
        let base = block[0].re;
        let (s, c) = base.sin_cos();
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        let first = {
            use std::arch::wasm32::*;
            let sv = f64x2_splat(s);
            let cv = f64x2_splat(c);
            for (j, pair) in block.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let i = 2 * j;
                let u = f64x2(angles[i].0, angles[i + 1].0);
                let v = f64x2(angles[i].1, angles[i + 1].1);
                let initial = f64x2_add(f64x2_mul(cv, u), f64x2_mul(sv, v));
                let derivative = f64x2_sub(f64x2_mul(cv, v), f64x2_mul(sv, u));
                let input = f64x2(pair[0].re, pair[1].re);
                let r = f64x2_sub(
                    f64x2_sub(input, f64x2_splat(base)),
                    f64x2(offsets[i], offsets[i + 1]),
                );
                let y = f64x2_add(initial, f64x2_mul(derivative, r));
                let a = f64x2_abs(y);
                if i64x2_all_true(v128_and(
                    f64x2_gt(a, f64x2_splat(1e-6)),
                    f64x2_lt(a, f64x2_splat(1.)),
                )) {
                    pair[0].re = f64x2_extract_lane::<0>(y);
                    pair[1].re = f64x2_extract_lane::<1>(y);
                } else {
                    for (x, z) in pair
                        .iter_mut()
                        .zip([f64x2_extract_lane::<0>(y), f64x2_extract_lane::<1>(y)])
                    {
                        x.re = grid_sample(x.re, z, cosine);
                    }
                }
            }
            block.len() & !1
        };
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        let first = 0;
        for (i, x) in block.iter_mut().enumerate().skip(first) {
            let (u, v) = angles[i];
            // The residual includes rounding of the input grid. Its square
            // is below 1e-20. Use libm near zeros to preserve relative error.
            let r = (x.re - base) - offsets[i];
            let y = (c * u + s * v) + (c * v - s * u) * r;
            x.re = grid_sample(x.re, y, cosine);
        }
    }
    true
}

#[inline]
fn grid_sample(x: f64, y: f64, cosine: bool) -> f64 {
    if (y.abs() > 1e-6) & (y.abs() < 1.) {
        y
    } else if cosine {
        x.cos()
    } else {
        x.sin()
    }
}

pub fn call(name: &str, mut args: Vec<Matrix>) -> Result<Matrix> {
    let arity = args.len();
    if arity == 0 {
        return Err(format!("Arguments manquants pour {name}"));
    }
    let mut a = args.remove(0);
    if !matches!(
        name,
        "reshape" | "transpose" | "ctranspose" | "fftshift" | "ifftshift"
    ) {
        a.logical = false;
    }
    if a.complex() && matches!(name, "min" | "max") {
        return Err(format!("Argument réel attendu pour {name}"));
    }
    let scalar = |x: f64| Matrix::scalar(x);
    let arg = |i: usize| args[i].number();
    match (name, arity) {
        ("zeros" | "ones" | "eye" | "true" | "false", 1 | 2) => {
            let r = count(a.number()?)?;
            let c = if arity == 1 { r } else { count(arg(0)?)? };
            Matrix::new(r, c, |i, j| {
                (matches!(name, "ones" | "true") || name == "eye" && i == j) as u8 as f64
            })
            .map(|m| m.typed(matches!(name, "true" | "false")))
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
        ("complex", 1) => Ok(a),
        ("isreal", 1) => Ok(scalar((!a.complex()) as u8 as f64).typed(true)),
        ("double", 1) => Ok(a),
        ("logical" | "not" | "isnan" | "isinf" | "isfinite", 1) => {
            for v in &mut a.data {
                let b = match name {
                    "isnan" => v.is_nan(),
                    "isinf" => v.is_infinite(),
                    "isfinite" => v.is_finite(),
                    "not" => *v == Z::default(),
                    _ => *v != Z::default(),
                };
                *v = Z::from(b as u8 as f64);
            }
            Ok(a.typed(true))
        }
        ("and" | "or" | "xor", 2) => a.binary(
            match name {
                "and" => "&",
                "or" => "|",
                _ => "xor",
            },
            args.remove(0),
        ),
        ("nnz", 1) => Ok(scalar(
            a.data.iter().filter(|v| **v != Z::default()).count() as f64,
        )),
        ("ctranspose", 1) => {
            Matrix::new(a.cols, a.rows, |i, j| a.get(j, i).conj()).map(|m| m.typed(a.logical))
        }
        ("min" | "max" | "complex", 2) => a.binary(name, args.remove(0)),
        ("norm", 1) if a.rows == 1 || a.cols == 1 => Ok(scalar(
            a.data.iter().fold(0.0_f64, |acc, &v| acc.hypot(v.norm())),
        )),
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
                    .map(|k| (a.get(i, k) - b.get(j, k)).norm_sqr())
                    .sum::<f64>()
                    .sqrt()
            })
        }
        ("norm2", 1)
        | ("any" | "all" | "sum" | "mean" | "prod", 1 | 2)
        | ("min" | "max" | "std" | "var" | "median", 1) => {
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
            if name == "median" && a.complex() {
                return Err("Médiane réelle attendue".into());
            }
            let n = if dim == 1 { a.rows } else { a.cols };
            Matrix::new(
                if dim == 1 { 1 } else { a.rows },
                if dim == 1 { a.cols } else { 1 },
                |i, j| {
                    let v = (0..n).map(|k| if dim == 1 { a.get(k, j) } else { a.get(i, k) });
                    match name {
                        "any" => Z::from(v.into_iter().any(|z| z != Z::default()) as u8 as f64),
                        "all" => Z::from(v.into_iter().all(|z| z != Z::default()) as u8 as f64),
                        "mean" => v.sum::<Z>() / n as f64,
                        "prod" => v.product::<Z>(),
                        "min" => Z::from(v.map(|x| x.re).fold(f64::INFINITY, f64::min)),
                        "max" => Z::from(v.map(|x| x.re).fold(f64::NEG_INFINITY, f64::max)),
                        "norm2" => Z::from(v.map(|x| x.norm_sqr()).sum::<f64>().sqrt()),
                        "median" => {
                            let mut sorted: Vec<_> = v.map(|x| x.re).collect();
                            if sorted.iter().any(|x| x.is_nan()) {
                                return Z::from(f64::NAN);
                            }
                            sorted.sort_by(f64::total_cmp);
                            Z::from(0.5 * sorted[n / 2] + 0.5 * sorted[(n - 1) / 2])
                        }
                        "std" | "var" => {
                            let m = v.clone().sum::<Z>() / n as f64;
                            let variance =
                                v.map(|x| (x - m).norm_sqr()).sum::<f64>() / (n - 1).max(1) as f64;
                            Z::from(if name == "std" {
                                variance.sqrt()
                            } else {
                                variance
                            })
                        }
                        _ => v.sum::<Z>(),
                    }
                },
            )
            .map(|m| m.typed(matches!(name, "any" | "all")))
        }
        ("mag2db" | "db2mag" | "pow2db" | "db2pow", 1) => {
            if a.complex() {
                return Err("Valeurs réelles attendues".into());
            }
            let scale = if name.contains("mag") { 20. } else { 10. };
            for x in &mut a.data {
                x.re = if name.starts_with("db") {
                    10f64.powf(x.re / scale)
                } else {
                    x.re.log10() * scale
                }
            }
            Ok(a.typed(false))
        }
        (_, 1) => {
            if matches!(name, "sin" | "cos") && grid_trig(&mut a, name == "cos") {
                return Ok(a);
            }
            // Static dispatch for samples outside the regular-grid kernel.
            if matches!(name, "sin" | "cos") && a.data.len() >= 64 {
                let sine = name == "sin";
                for x in &mut a.data {
                    if x.im == 0. && x.re.is_finite() {
                        *x = Z::from(if sine { x.re.sin() } else { x.re.cos() });
                    } else {
                        if x.im == 0. {
                            x.im = 0.;
                        }
                        *x = if sine { x.sin() } else { x.cos() };
                    }
                }
                return Ok(a);
            }
            let f: fn(Z) -> Z = match name {
                "sinc" => |x| {
                    if x == Z::default() {
                        Z::from(1.)
                    } else {
                        let t = x * std::f64::consts::PI;
                        t.sin() / t
                    }
                },
                "nextpow2" => |x| {
                    Z::from(if x == Z::default() {
                        0.
                    } else {
                        x.norm().log2().ceil()
                    })
                },
                "exp" => Z::exp,
                "sin" => |x| {
                    if x.im == 0. && x.re.is_finite() {
                        Z::from(x.re.sin())
                    } else {
                        x.sin()
                    }
                },
                "cos" => |x| {
                    if x.im == 0. && x.re.is_finite() {
                        Z::from(x.re.cos())
                    } else {
                        x.cos()
                    }
                },
                "tan" => Z::tan,
                "abs" => |x| Z::from(x.norm()),
                "angle" => |x| Z::from(x.arg()),
                "conj" => |x| x.conj(),
                "real" => |x| Z::from(x.re),
                "imag" => |x| Z::from(x.im),
                "sqrt" => Z::sqrt,
                "log" => Z::ln,
                "log10" => |x| x.ln() / std::f64::consts::LN_10,
                "round" => |x| Z::new(x.re.round(), x.im.round()),
                "ceil" => |x| Z::new(x.re.ceil(), x.im.ceil()),
                "floor" => |x| Z::new(x.re.floor(), x.im.floor()),
                _ => return Err(format!("Fonction ou signature inconnue : {name}")),
            };
            for x in &mut a.data {
                if x.im == 0. {
                    x.im = 0.
                }
                *x = f(*x)
            }
            Ok(a)
        }
        _ => Err(format!("Fonction ou signature inconnue : {name}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pivoted_complex_solve_preserves_shared_operands() {
        let a = Matrix::new(9, 9, |i, j| {
            Z::new(if (i + 3) % 9 == j { 50. } else { i as f64 }, j as f64)
        })
        .unwrap();
        let x = Matrix::new(9, 5, |i, j| Z::new(i as f64, j as f64)).unwrap();
        let b = a.clone().binary("*", x.clone()).unwrap();
        let snapshots = (a.data.to_vec(), b.data.to_vec());
        let y = a.clone().solve(b.clone()).unwrap();
        assert_eq!(a.data.as_slice(), snapshots.0);
        assert_eq!(b.data.as_slice(), snapshots.1);
        assert!(x
            .data
            .iter()
            .zip(&y.data)
            .all(|(u, v)| (u - v).norm() < 1e-12));
    }

    #[test]
    fn large_product_has_no_gaps_at_column_boundaries() {
        let a = Matrix::new(239, 241, |i, j| (i + j) as f64).unwrap();
        let b = Matrix::new(241, 223, |i, j| (i == j) as u8 as f64).unwrap();
        let c = a.binary("*", b).unwrap();
        assert_eq!((c.rows, c.cols), (239, 223));
        for (i, z) in c.data.iter().enumerate() {
            assert_eq!(z.re, (i % 239 + i / 239) as f64);
        }
    }

    #[test]
    fn rectangular_products_match_column_major_dot_products() {
        for (m, k, n) in [(7, 64, 15), (16, 16, 16), (19, 31, 23), (65, 17, 9)] {
            let a = Matrix::new(m, k, |i, j| ((i * 13 + j) as f64).sin()).unwrap();
            let b = Matrix::new(k, n, |i, j| ((i + j * 7) as f64).cos()).unwrap();
            let c = a.clone().binary("*", b.clone()).unwrap();
            assert_eq!((c.rows, c.cols, c.logical), (m, n, false));
            for j in 0..n {
                for i in 0..m {
                    let expected: Z = (0..k).map(|p| a.get(i, p) * b.get(p, j)).sum();
                    assert!((c.get(i, j) - expected).norm() < 1e-12);
                }
            }
        }
    }

    #[test]
    fn complex_rectangular_product_preserves_dot_product_order() {
        let a = Matrix::new(31, 13, |i, j| Z::new((i as f64).sin(), j as f64)).unwrap();
        let b = Matrix::new(13, 11, |i, j| Z::new(i as f64, (j as f64).cos())).unwrap();
        let result = a.clone().binary("*", b.clone()).unwrap();
        for j in 0..b.cols {
            for i in 0..a.rows {
                let v: Z = (0..a.cols).map(|k| a.get(i, k) * b.get(k, j)).sum();
                assert_eq!(result.get(i, j), v);
            }
        }
    }
    #[test]
    fn product_handles_complex_nonfinite_and_limits() {
        let mut a = Matrix::new(17, 17, |_, _| 1.).unwrap();
        let ones = a.clone();
        a.data[288] = Z::new(2., -3.);
        let c = ones.clone().binary("*", a.clone()).unwrap();
        assert_eq!(c.get(0, 16), Z::new(18., -3.));
        a.data[288] = Z::from(f64::INFINITY);
        let c = a.binary("*", ones).unwrap();
        assert!(c.get(16, 0).re.is_infinite() && c.get(16, 0).im.is_nan());
        assert_eq!(c.get(0, 0), Z::from(17.));
        let tall = Matrix::new(1001, 8, |_, _| 0.).unwrap();
        assert!(tall.clone().binary("*", tall.transpose().unwrap()).is_err());
    }

    #[test]
    fn elementwise_reuse_preserves_order_shape_and_type() {
        let a = Matrix::new(2, 2, |i, j| (1 + i + 2 * j) as f64).unwrap();
        let left = Matrix::scalar(12.).binary("./", a.clone()).unwrap();
        assert_eq!(left.data[..], [12., 6., 4., 3.].map(Z::from));
        let right = a.clone().binary("-", Matrix::scalar(1.)).unwrap();
        assert_eq!(right.data[..], [0., 1., 2., 3.].map(Z::from));
        let lt = right.binary("<", a).unwrap();
        assert!(lt.logical && lt.data[..] == vec![Z::from(1.); 4]);
        let col = Matrix::new(2, 1, |i, _| i as f64).unwrap();
        let row = Matrix::new(1, 3, |_, j| j as f64).unwrap();
        let outer = col.binary("-", row).unwrap();
        assert_eq!(outer.data[..], [0., 1., -1., 0., -2., -1.].map(Z::from));
    }

    #[test]
    fn binary_scaling_matches_division_including_subnormals() {
        let a = Matrix::new(1, 257, |_, i| {
            let v = [
                0.,
                -0.,
                f64::MIN_POSITIVE,
                f64::MAX,
                f64::from_bits(3),
                -1.25,
                4.5,
            ];
            Z::new(v[i % 7], v[i / 7 % 7])
        })
        .unwrap();
        for y in [2., -4., 8192., 3., f64::MIN_POSITIVE, 2f64.powi(1023)] {
            let scaled = a.clone().binary("./", Matrix::scalar(y)).unwrap();
            for (input, output) in a.data.iter().zip(&scaled.data) {
                let expected = divide(*input, Z::from(y));
                assert_eq!(output.re.to_bits(), expected.re.to_bits());
                assert_eq!(output.im.to_bits(), expected.im.to_bits());
            }
        }
    }

    #[test]
    fn varying_axes_match_scalar_arithmetic_including_prime_lengths() {
        let samples = Matrix::new(1, 997, |_, j| j as f64 - 17.).unwrap();
        for y in [11., 50., 0., -3.25] {
            let shifted = samples.clone().binary("+", Matrix::scalar(y)).unwrap();
            let scaled = shifted.clone().binary(".*", Matrix::scalar(y)).unwrap();
            let quotient = shifted.binary("./", Matrix::scalar(y)).unwrap();
            for (i, &v) in samples.data.iter().enumerate() {
                let expected = v.re + y;
                assert_eq!(scaled.data[i].re, expected * y);
                assert_eq!(quotient.data[i].re.to_bits(), (expected / y).to_bits());
            }
        }
    }

    #[test]
    fn elementwise_product_preserves_aliases_and_complex_signs() {
        let a = Matrix::new(13, 17, |i, j| Z::new(i as f64 - 2., -(j as f64))).unwrap();
        let b = Matrix::new(13, 17, |i, j| Z::new(-(j as f64), i as f64)).unwrap();
        for rhs in [&a, &b] {
            let product = a.clone().binary(".*", rhs.clone()).unwrap();
            for (i, z) in product.data.iter().enumerate() {
                let expected = a.data[i] * rhs.data[i];
                assert_eq!(z.re.to_bits(), expected.re.to_bits());
                assert_eq!(z.im.to_bits(), expected.im.to_bits());
            }
        }
        assert_eq!(a.get(2, 3), Z::new(0., -3.));
    }

    #[test]
    fn grid_trig_preserves_real_values_and_falls_back_atomically() {
        for step in [0., 1., -0.1, 0.01, std::f64::consts::TAU * 37. / 8192.] {
            for cosine in [false, true] {
                let mut m = Matrix::new(1, 16385, |_, i| i as f64 * step).unwrap();
                let input = m.clone();
                assert!(grid_trig(&mut m, cosine));
                for (x, y) in input.data.iter().zip(&m.data) {
                    let expected = if cosine { x.re.cos() } else { x.re.sin() };
                    assert!((expected - y.re).abs() < 6e-15);
                }
            }
        }
        let mut m = Matrix::new(256, 1, |i, _| i as f64).unwrap();
        m.data[255].im = 1.;
        let old = m.clone();
        assert!(!grid_trig(&mut m, false));
        assert_eq!(m.data[..], old.data[..]);
    }

    #[test]
    fn trigonometry_accepts_mixed_real_and_complex_entries() {
        let a = Matrix::new(1, 3, |_, j| Z::new(2., if j == 2 { -1. } else { 0. })).unwrap();
        for (name, f) in [("sin", Z::sin as fn(Z) -> Z), ("cos", Z::cos)] {
            let result = call(name, vec![a.clone()]).unwrap();
            assert_eq!(
                result.data[..],
                a.data.iter().copied().map(f).collect::<Vec<_>>()
            );
        }
    }
}
