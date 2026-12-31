//! Pivoted elimination and repeated right-hand sides. The factors are immutable
//! once the decomposition succeeds, including when a session caches them.
use super::{divide, Matrix, Result, Z};

// Complex division via |pivot|² can overflow or underflow even
// when both the multiplier and the final solution are representable.
fn pivot_divide(x: Z, pivot: Z, scaled: bool) -> Z {
    if pivot.im == 0. {
        return divide(x, pivot);
    }
    let scale = pivot.re.abs().max(pivot.im.abs());
    if !(1e-145..1e145).contains(&scale) && scale.is_finite() {
        divide(x / scale, pivot / scale)
    } else if scaled {
        super::scaled_divide(x, pivot, false)
    } else {
        divide(x, pivot)
    }
}

// Earlier columns are not permuted retroactively. Replay each swap immediately
// before its elimination step to preserve the same operation order for every RHS.
pub(crate) struct Elimination {
    factors: Matrix,
    pivots: Vec<usize>,
    singular: bool,
}
impl Elimination {
    pub(crate) fn warning(&self, single: bool) -> Option<&'static str> {
        if self.singular {
            Some("MATLAB:singularMatrix")
        } else {
            let mut smallest = f64::INFINITY;
            let mut largest: f64 = 0.;
            for i in 0..self.factors.rows {
                let d = self.factors.get(i, i).norm();
                smallest = smallest.min(d);
                largest = largest.max(d);
            }
            let eps = if single {
                f32::EPSILON as f64
            } else {
                f64::EPSILON
            };
            (smallest < eps * largest).then_some("MATLAB:nearlySingularMatrix")
        }
    }

    pub(crate) fn apply(&self, mut b: Matrix) -> Matrix {
        let n = self.factors.rows;
        debug_assert_eq!(b.rows, n);
        b.logical = false;
        if n == 0 {
            return b;
        }
        let a = self.factors.data.as_slice();
        // IEEE real division distinguishes inconsistent and dependent RHS.
        // A complex product with an infinite real component would create
        // a spurious imaginary NaN through 0 * Inf.
        if self.singular && !self.factors.complex() && !b.complex() {
            for x in b.data.chunks_exact_mut(n) {
                for (k, &pivot) in self.pivots.iter().enumerate() {
                    x.swap(k, pivot);
                    let top = x[k].re;
                    for (v, r) in x[k + 1..].iter_mut().zip(&a[k * n + k + 1..(k + 1) * n]) {
                        v.re -= r.re * top;
                    }
                }
                for i in (0..n).rev() {
                    let tail: f64 = (i + 1..n)
                        .filter(|&k| a[k * n + i].re != 0.)
                        .map(|k| a[k * n + i].re * x[k].re)
                        .sum();
                    x[i].re = (x[i].re - tail) / a[i * n + i].re;
                }
            }
            return b;
        }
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
                let tail: Z = (i + 1..n)
                    .filter(|&k| !self.singular || a[k * n + i] != Z::default())
                    .map(|k| a[k * n + i] * x[k])
                    .sum();
                x[i] = pivot_divide(x[i] - tail, a[i * n + i], false);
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
    // Interactive / and \ retain a result and a diagnostic on exact zero
    // pivots. Inverses, negative powers and cached LU remain strict.
    pub(crate) fn square_division(
        self,
        rhs: Self,
        right: bool,
    ) -> Result<(Self, Option<&'static str>)> {
        let single = self.single || rhs.single;
        let (a, b) = if right {
            (self.transpose()?, rhs.transpose()?)
        } else {
            (self, rhs)
        };
        if a.rows != b.rows {
            return Err("Dimensions incompatibles pour la division matricielle".into());
        }
        let lu = a.eliminate(true, !right && !single)?;
        let warning = lu.warning(single);
        let x = lu.apply(b).precision(single);
        Ok((if right { x.transpose()? } else { x }, warning))
    }

    pub(crate) fn factor(self) -> Result<Elimination> {
        self.eliminate(false, true)
    }

    fn eliminate(mut self, allow_zero: bool, scaled: bool) -> Result<Elimination> {
        let n = self.rows;
        if self.cols != n || n > 512 {
            return Err("Résolution limitée aux systèmes carrés de taille ≤ 512".into());
        }
        // Detach each snapshot once. Store the elimination ratios below
        // the diagonal, then update each column with contiguous accesses.
        let a = self.data.as_mut_slice();
        let mut pivots = Vec::with_capacity(n);
        let mut singular = false;
        for k in 0..n {
            let base = k * n;
            let mut pivot = k;
            for i in k + 1..n {
                if a[base + i].norm() > a[base + pivot].norm() {
                    pivot = i
                }
            }
            if a[base + pivot] == Z::default() {
                if !allow_zero {
                    return Err("Matrice singulière".into());
                }
                // Every entry below this pivot is also zero.
                singular = true;
                pivots.push(k);
                continue;
            }
            pivots.push(pivot);
            let (left, trailing) = a.split_at_mut(base + n);
            let col = &mut left[base..];
            col.swap(k, pivot);
            let diagonal = col[k];
            let ratios = &mut col[k + 1..];
            for value in ratios.iter_mut() {
                *value = pivot_divide(*value, diagonal, scaled);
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
            singular,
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
        // Compute in working precision. Keep the scaled f64 path for
        // extreme magnitudes, where single reflectors could overflow.
        if single
            && (1e-30..1e30).contains(&scale)
            && b.data.iter().all(|z| {
                [z.re, z.im]
                    .into_iter()
                    .all(|x| x == 0. || (f32::MIN_POSITIVE as f64..1e30).contains(&x.abs()))
            })
        {
            use rustfft::num_complex::Complex32;
            let narrow = |z: &Z| Complex32::new(z.re as f32, z.im as f32);
            let qr = super::householder::Qr::new(
                m,
                a.data.iter().map(narrow).collect(),
                f32::EPSILON * m.max(n) as f32,
            );
            let mut work = vec![Complex32::default(); m];
            let mut col = vec![Complex32::default(); n];
            let mut out = Self::new(n, p, |_, _| 0.)?;
            for (src, dst) in b.data.chunks_exact(m).zip(out.data.chunks_exact_mut(n)) {
                for (z, r) in work.iter_mut().zip(src) {
                    *z = narrow(r);
                }
                qr.solve(&mut work, &mut col);
                for (z, r) in dst.iter_mut().zip(&col) {
                    *z = Z::new(r.re as f64, r.im as f64);
                }
            }
            if out.data.iter().all(|z| z.is_finite()) {
                if right {
                    out = out.transpose()?;
                }
                out.single = true;
                if complex {
                    out.data.mark_complex();
                }
                return Ok(out);
            }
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
