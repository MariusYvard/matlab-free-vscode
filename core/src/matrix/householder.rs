//! Compact column-pivoted Householder QR. Store a real diagonal in R
//! and the tails of the reflectors below it. A single factorisation can
//! remove a common trend from many channels or solve multiple RHS.
use nalgebra::RealField;
use rustfft::num_complex::Complex as C;

pub(crate) struct Qr<T> {
    m: usize,
    a: Vec<C<T>>,
    perm: Vec<usize>,
    tau: Vec<C<T>>,
}

fn norm<T: RealField + Copy>(col: &[C<T>]) -> T {
    let scale = col
        .iter()
        .fold(T::zero(), |s, z| s.max(z.re.abs()).max(z.im.abs()));
    if scale.is_zero() {
        return scale;
    }
    let sum = col.iter().fold(T::zero(), |s, z| {
        let x = z.re / scale;
        let y = z.im / scale;
        s + (x * x + y * y)
    });
    scale * sum.sqrt()
}

fn apply<T: RealField + Copy>(v: &[C<T>], tau: C<T>, x: &mut [C<T>]) {
    let dot = v
        .iter()
        .zip(&x[1..])
        .fold(C::from(T::zero()), |acc, (h, z)| acc + h.conj() * *z);
    let w = tau.conj() * (x[0] + dot);
    x[0] -= w;
    for (z, h) in x[1..].iter_mut().zip(v) {
        *z -= *h * w;
    }
}

impl<T: RealField + Copy> Qr<T> {
    pub(crate) fn new(m: usize, mut a: Vec<C<T>>, eps: T) -> Self {
        let n = a.len() / m;
        let mut perm: Vec<_> = (0..n).collect();
        let mut tau = Vec::with_capacity(n.min(m));
        let mut cutoff = T::zero();
        for k in 0..m.min(n) {
            let (mut pivot, mut largest) = (k, T::zero());
            for j in k..n {
                let length = norm(&a[j * m + k..(j + 1) * m]);
                if length > largest {
                    pivot = j;
                    largest = length;
                }
            }
            if k == 0 {
                cutoff = eps * largest;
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
            let (head, rest) = a.split_at_mut((k + 1) * m);
            let col = &mut head[k * m + k..];
            let x = col[0];
            if x.im.is_zero() && col[1..].iter().all(|z| z.re.is_zero() && z.im.is_zero()) {
                tau.push(C::from(T::zero()));
                continue;
            }
            // Compute the reflector from its leading value and the norm of
            // the tail (xLARFG convention). Keep pivot selection separate.
            let tail = norm(&col[1..]);
            let d = -norm(&[x, C::from(tail)]).copysign(x.re);
            let t = (C::from(d) - x) / d;
            // |Re(x)-d| >= |Im(x)|, so this ratio stays bounded.
            let real = x.re - d;
            let ratio = x.im / real;
            let inv = C::new(T::one(), -ratio) / (real + x.im * ratio);
            for v in &mut col[1..] {
                *v *= inv;
            }
            col[0] = C::from(d);
            tau.push(t);
            for other in rest.chunks_exact_mut(m) {
                apply(&col[1..], t, &mut other[k..]);
            }
        }
        Self { m, a, perm, tau }
    }

    pub(crate) fn solve(&self, rhs: &mut [C<T>], out: &mut [C<T>]) {
        let m = self.m;
        for (k, &t) in self.tau.iter().enumerate() {
            apply(&self.a[k * m + k + 1..(k + 1) * m], t, &mut rhs[k..]);
        }
        out.fill(C::from(T::zero()));
        for k in (0..self.tau.len()).rev() {
            let y = rhs[k] * (T::one() / self.a[k * m + k].re);
            out[self.perm[k]] = y;
            for (r, &a) in rhs[..k].iter_mut().zip(&self.a[k * m..]) {
                *r -= a * y;
            }
        }
    }
}
