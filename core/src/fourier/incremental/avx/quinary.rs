//! Decimation in frequency for 25 times an odd prime. Both radix-5 passes
//! use input residues, so one edit changes only one column per outer band.
//! Store the second pass in emitted digit order to avoid a second transpose.
use super::fused;
use super::{phase, with_plan, Z};

pub(in crate::fourier::incremental) struct Quinary {
    outer: Box<[Z]>,
    inner: Box<[Z]>,
    spectrum: Box<[Z]>,
    roots: Box<[Z]>,
    secondary: Box<[Z]>,
    pair: [Z; 2],
}

impl Quinary {
    pub(super) fn eligible(n: usize) -> bool {
        (825..=2025).contains(&n)
            && n.is_multiple_of(25)
            && !(2..=9).any(|p| (n / 25).is_multiple_of(p))
    }

    pub(super) fn new(n: usize) -> Self {
        Self {
            outer: vec![Z::default(); n].into_boxed_slice(),
            inner: vec![Z::default(); n].into_boxed_slice(),
            spectrum: vec![Z::default(); n].into_boxed_slice(),
            roots: (0..n).map(|k| phase(k, n)).collect(),
            secondary: (0..n / 5).map(|k| phase(k, n / 5)).collect(),
            pair: [phase(1, 5), phase(2, 5)],
        }
    }

    pub(super) fn work(&mut self) -> &mut [Z] {
        &mut self.spectrum
    }
    pub(super) fn len(&self) -> usize {
        self.spectrum.len()
    }

    // SAFETY: the layout is constructed only when AVX and FMA are available.
    #[target_feature(enable = "avx,fma")]
    pub(super) unsafe fn refresh(&mut self, src: &[Z], dst: &mut [Z], edits: Option<&[u16]>) {
        let m = src.len() / 25;
        let width = 5 * m;
        let mut update = |index: usize| {
            let outer_k = index % width;
            let col = self.five(src, outer_k, width, 1);
            for (r, z) in col.into_iter().enumerate() {
                self.outer[outer_k + r * width] = z
            }
        };
        if let Some(changes) = edits {
            for &k in changes {
                update(k as usize)
            }
        } else {
            for k in 0..width {
                update(k)
            }
        }

        let mut update_inner = |index: usize| {
            let k = index % m;
            for r in 0..5 {
                let band = self.five(&self.outer[r * width..], k, m, 5);
                for (s, z) in band.into_iter().enumerate() {
                    self.inner[k + (r + 5 * s) * m] = z
                }
            }
        };
        if let Some(changes) = edits {
            for &k in changes {
                update_inner(k as usize)
            }
        } else {
            for k in 0..m {
                update_inner(k)
            }
        }
        with_plan(m, false, |p| p.read_into(&self.inner, &mut self.spectrum));
        for (r, lane) in self.spectrum.chunks_exact(m).enumerate() {
            for (to, &v) in dst[r..].iter_mut().step_by(25).zip(lane) {
                *to = v
            }
        }
    }

    #[inline(always)]
    fn five(&self, x: &[Z], k: usize, n: usize, step: usize) -> [Z; 5] {
        let [a, b, c, d, e] = std::array::from_fn(|r| x[k + r * n]);
        let [u, v] = self.pair;
        let (p, q) = (b + e, c + d);
        let turn = |z: Z| Z::new(-z.im, z.re);
        let (s, t) = (turn(b - e), turn(c - d));
        let axpy = |scale: f64, w: Z, base: Z| {
            Z::new(fused(scale, w.re, base.re), fused(scale, w.im, base.im))
        };
        let plus = axpy(v.re, q, axpy(u.re, p, a));
        let minus = axpy(u.re, q, axpy(v.re, p, a));
        let r = axpy(v.im, t, s * u.im);
        let h = axpy(-u.im, t, s * v.im);
        let mut y = [a + (p + q), plus + r, minus + h, minus - h, plus - r];
        for (j, z) in y.iter_mut().enumerate().skip(1) {
            let w = if step == 1 {
                self.roots[j * k]
            } else {
                self.secondary[j * k]
            };
            *z = Z::new(
                fused(w.re, z.re, -(w.im * z.im)),
                fused(w.re, z.im, w.im * z.re),
            );
        }
        y
    }
}
