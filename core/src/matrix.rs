pub(crate) mod angles;
mod buffer;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod tiles;
use crate::Result;
pub(crate) use buffer::{Buffer, MAX_EDITS};
pub use rustfft::num_complex::Complex64 as Z;

// Some system math libraries lose precision reducing large angles.
// Use the full-range libm reduction for those arguments on every target.
pub(crate) fn real_sin(x: f64) -> f64 {
    if x.abs() >= 1048576. {
        libm::sin(x)
    } else {
        x.sin()
    }
}
pub(crate) fn real_cos(x: f64) -> f64 {
    if x.abs() >= 1048576. {
        libm::cos(x)
    } else {
        x.cos()
    }
}

// Smith's ratio form avoids squaring the divisor. Keep the arithmetic
// in the requested precision, including the cancellation in the numerator.
pub(crate) fn scaled_divide(x: Z, y: Z, single: bool) -> Z {
    macro_rules! quotient {
        ($t:ty) => {{
            let (a, b, c, d) = (x.re as $t, x.im as $t, y.re as $t, y.im as $t);
            let (real, imag) = if c.abs() >= d.abs() {
                let t = d / c;
                let den = c + t * d;
                ((a + t * b) / den, (b - t * a) / den)
            } else {
                let t = c / d;
                let den = d + t * c;
                ((b + t * a) / den, (t * b - a) / den)
            };
            Z::new(real as f64, imag as f64)
        }};
    }
    if single {
        quotient!(f32)
    } else {
        quotient!(f64)
    }
}

fn complex_extreme(x: Z, y: Z, maximum: bool) -> Z {
    if x.is_nan() {
        return y;
    }
    if y.is_nan() {
        return x;
    }
    let ord = (x.norm(), x.arg())
        .partial_cmp(&(y.norm(), y.arg()))
        .unwrap();
    if (maximum && ord.is_lt()) || (!maximum && ord.is_gt()) {
        y
    } else {
        x
    }
}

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
    pub single: bool,
    pub rows: usize,
    pub cols: usize,
    pub data: Buffer, // MATLAB column order
}

pub(crate) mod householder;
mod solve;
pub(crate) use solve::Elimination;

pub fn count(n: f64) -> Result<usize> {
    if n.fract() != 0.0 || !(1.0..=MAX as f64).contains(&n) {
        return Err(format!("Entier attendu entre 1 et {MAX}"));
    }
    Ok(n as usize)
}

mod product;
use product::real_product;
pub(crate) use product::{same_block, RowPanel};

impl Matrix {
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
            single: false,
            logical: false,
        })
    }
    pub fn scalar(x: impl Into<Z>) -> Self {
        Self {
            single: false,
            logical: false,
            rows: 1,
            cols: 1,
            data: Buffer::Scalar(x.into()),
        }
    }
    pub fn typed(mut self, logical: bool) -> Self {
        self.logical = logical;
        self.single &= !logical;
        self
    }
    // Values use widened storage so the worker and SIMD layouts stay intact.
    // Quantise both components at the boundary of each supported operation.
    pub(crate) fn precision(mut self, single: bool) -> Self {
        self.single = single && !self.logical;
        if self.single {
            for z in self.data.iter_mut() {
                *z = Z::new(z.re as f32 as f64, z.im as f32 as f64);
            }
        }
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
        Self::new(self.cols, self.rows, |i, j| self.get(j, i))
            .map(|m| m.typed(self.logical).precision(self.single))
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
        .map(|m| m.typed(logical).precision(a.single || b.single))
    }

    fn packed(&self) -> nalgebra::DMatrix<f64> {
        nalgebra::DMatrix::from_iterator(self.rows, self.cols, self.data.iter().map(|z| z.re))
    }
    fn unpack(m: nalgebra::DMatrix<f64>) -> Self {
        Self {
            rows: m.nrows(),
            cols: m.ncols(),
            data: m.iter().copied().map(Z::from).collect(),
            single: false,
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
        if op == "\\" && self.rows != self.cols {
            return self.rectangular_division(b, false);
        }
        if op == "/" && b.rows != b.cols {
            return b.rectangular_division(self, true);
        }
        if self.single || b.single {
            // MATLAB evaluates the logarithm, product and exponential in
            // single precision for complex single powers.
            if op == ".^" && b.complex() && self.single && b.single {
                use rustfft::num_complex::Complex32;
                if (self.rows != b.rows && self.rows.min(b.rows) != 1)
                    || (self.cols != b.cols && self.cols.min(b.cols) != 1)
                {
                    return Err("Dimensions incompatibles".into());
                }
                return Self::new(self.rows.max(b.rows), self.cols.max(b.cols), |r, c| {
                    let x = self.get(r % self.rows, c % self.cols);
                    let y = b.get(r % b.rows, c % b.cols);
                    if y.im == 0. || x == Z::default() {
                        return power(x, y);
                    }
                    let a = Complex32::new(x.re as f32, x.im as f32);
                    let v = Complex32::new(y.re as f32, y.im as f32);
                    let z = (a.ln() * v).exp();
                    Z::new(z.re as f64, z.im as f64)
                })
                .map(|m| m.precision(true));
            }
            let mut a = self;
            let mut b = b;
            a.single = false;
            b.single = false;
            return a.binary(op, b).map(|m| m.precision(true));
        }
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
                        single: false,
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
        if op == "complex" && (a.complex() || b.complex()) {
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
            "min" | "max" if a.complex() || b.complex() => {
                if op == "min" {
                    |x, y| complex_extreme(x, y, false)
                } else {
                    |x, y| complex_extreme(x, y, true)
                }
            }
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
                // Divide real samples only and keep the exact scalar rounding.
                if a.data.shared() {
                    a.data = a.data.iter().map(|z| Z::from(z.re / y.re)).collect();
                } else {
                    let (groups, tail) = a.data.as_mut_slice().as_chunks_mut::<4>();
                    for group in groups {
                        let values = group.map(|z| z.re / y.re);
                        *group = values.map(Z::from);
                    }
                    for v in tail {
                        *v = Z::from(v.re / y.re);
                    }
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
    if arity == 1 && matches!(name, "min" | "max") && a.complex() {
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
                    "not" if v.is_nan() => {
                        return Err("Conversion logique de NaN impossible".into())
                    }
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
                        "prod" if !a.complex() => Z::from(v.map(|x| x.re).product::<f64>()),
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
                    if x.im == 0. {
                        *x = Z::from(if sine { real_sin(x.re) } else { real_cos(x.re) });
                    } else {
                        *x = if sine { x.sin() } else { x.cos() };
                    }
                }
                return Ok(a);
            }
            let f: fn(Z) -> Z = match name {
                "sinc" => |x| {
                    if x == Z::default() {
                        Z::from(1.)
                    } else if x.im == 0. {
                        let t = x.re * std::f64::consts::PI;
                        Z::from(t.sin() / t)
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
                "exp" => |x| {
                    if x.im == 0. {
                        Z::from(x.re.exp())
                    } else {
                        x.exp()
                    }
                },
                "sin" => |x| {
                    if x.im == 0. {
                        Z::from(real_sin(x.re))
                    } else {
                        x.sin()
                    }
                },
                "cos" => |x| {
                    if x.im == 0. {
                        Z::from(real_cos(x.re))
                    } else {
                        x.cos()
                    }
                },
                "tan" => |x| {
                    if x.im == 0. {
                        Z::from(x.re.tan())
                    } else {
                        x.tan()
                    }
                },
                "abs" => |x| Z::from(x.norm()),
                "angle" => |x| Z::from(x.arg()),
                "conj" => |x| x.conj(),
                "real" => |x| Z::from(x.re),
                "imag" => |x| Z::from(x.im),
                "sqrt" => Z::sqrt,
                "log" => |x| {
                    if x.im == 0. && x.re.is_nan() {
                        Z::from(f64::NAN)
                    } else {
                        x.ln()
                    }
                },
                "log10" => |x| {
                    if x.im == 0. && x.re.is_nan() {
                        Z::from(f64::NAN)
                    } else {
                        x.ln() / std::f64::consts::LN_10
                    }
                },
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
