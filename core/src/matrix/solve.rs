//! Pivoted elimination and repeated right-hand sides. The factors are immutable
//! once the decomposition succeeds, including when a session caches them.
use super::{divide, Matrix, Result, Z};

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
impl Matrix {
    pub(super) fn solve(self, b: Self) -> Result<Self> {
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
}
