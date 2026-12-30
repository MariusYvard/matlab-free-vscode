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

// Column-pivoted Householder QR for a basic least-squares solution.
// Free coordinates are zero in pivot order, unlike the minimum-norm
// solution returned by lsqminnorm. No normal equations or dense Q.
impl Matrix {
    pub(super) fn rectangular_division(self, rhs: Self, right: bool) -> Result<Self> {
        let single = self.single || rhs.single;
        let complex = self.complex() || rhs.complex();
        let (mut a, mut b) = if right {
            (self.transpose()?, rhs.transpose()?)
        } else {
            (self, rhs)
        };
        let (m, n, p) = (a.rows, a.cols, b.cols);
        if m == 0
            || n == 0
            || p == 0
            || m != b.rows
            || n > super::MAX / p
            || m.max(n) > 512
            || m * n > 50_000_000 / (m.min(n) + p)
        {
            return Err("Dimensions incompatibles ou système rectangulaire trop grand".into());
        }
        if a.data.iter().chain(&b.data).any(|z| !z.is_finite()) {
            return Err("Système rectangulaire non fini".into());
        }
        let scale = a
            .data
            .iter()
            .map(|z| z.re.abs().max(z.im.abs()))
            .fold(0., f64::max);
        if scale == 0. {
            return Err("Système rectangulaire de rang nul".into());
        }
        let a = a.data.as_mut_slice();
        let b = b.data.as_mut_slice();
        for v in a.iter_mut().chain(b.iter_mut()) {
            *v /= scale;
        }
        let mut perm: Vec<_> = (0..n).collect();
        let mut reflector = Vec::with_capacity(m);
        let mut rank = 0;
        let mut cutoff = 0.;
        let eps = if single {
            f32::EPSILON as f64
        } else {
            f64::EPSILON
        };
        for k in 0..m.min(n) {
            // Recompute trailing norms. Subtracting squares of previously
            // eliminated entries loses precision for nearly parallel columns.
            let (mut pivot, mut largest) = (k, 0.);
            for j in k..n {
                let norm = a[j * m + k..(j + 1) * m]
                    .iter()
                    .map(|z| z.norm_sqr())
                    .sum::<f64>()
                    .sqrt();
                if norm > largest {
                    largest = norm;
                    pivot = j;
                }
            }
            if k == 0 {
                cutoff = eps * (m.max(n) as f64) * largest;
            }
            if largest <= cutoff {
                break;
            }
            if pivot != k {
                perm.swap(k, pivot);
                for i in 0..m {
                    a.swap(k * m + i, pivot * m + i);
                }
            }
            reflector.clear();
            reflector.extend_from_slice(&a[k * m + k..(k + 1) * m]);
            let first = reflector[0];
            let phase = if first == Z::default() {
                Z::from(1.)
            } else {
                first / first.norm()
            };
            let diagonal = phase * (-largest);
            reflector[0] -= diagonal;
            let norm = reflector.iter().map(|z| z.norm_sqr()).sum::<f64>().sqrt();
            for z in &mut reflector {
                *z /= norm;
            }
            for col in a[(k + 1) * m..]
                .chunks_exact_mut(m)
                .chain(b.chunks_exact_mut(m))
            {
                let tail = &mut col[k..];
                let weight = 2.
                    * reflector
                        .iter()
                        .zip(tail.iter())
                        .map(|(q, z)| q.conj() * z)
                        .sum::<Z>();
                for (v, q) in tail.iter_mut().zip(&reflector) {
                    *v -= weight * q;
                }
            }
            a[k * m + k] = diagonal;
            rank = k + 1;
        }
        let mut out = Self::new(n, p, |_, _| 0.)?;
        for (src, dst) in b.chunks_exact(m).zip(out.data.chunks_exact_mut(n)) {
            for i in (0..rank).rev() {
                let tail = (i + 1..rank)
                    .map(|j| a[j * m + i] * dst[perm[j]])
                    .sum::<Z>();
                dst[perm[i]] = divide(src[i] - tail, a[i * m + i]);
            }
        }
        if right {
            out = out.transpose()?;
        }
        out = out.precision(single);
        if out.data.iter().any(|z| !z.is_finite()) {
            return Err("Solution rectangulaire non finie".into());
        }
        if complex {
            out.data.mark_complex();
        }
        Ok(out)
    }
}
