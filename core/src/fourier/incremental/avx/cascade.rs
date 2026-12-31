//! The 256- and 512-point rows use radix 8 or 16, followed by 4
//! and 8. Store intermediates grouped by input residue. A write to j
//! invalidates one strip j mod 32, then one strip j mod 8. The last
//! eight-way pass writes the final frequency order without a transpose.
use super::{four, fused, phase, Z};
use std::arch::x86_64::*;

pub(super) struct Cascade<const M: usize, const L: usize> {
    columns: Box<[[Z; L]]>,
    lanes: Box<[[Z; M]]>,
    roots: Box<[Z]>,
}

impl<const M: usize, const L: usize> Cascade<M, L> {
    pub(super) fn new() -> Self {
        assert!(matches!((M, L), (256, 64) | (512, 128)));
        Self {
            columns: vec![[Z::default(); L]; 32].into_boxed_slice(),
            lanes: vec![[Z::default(); M]; 8].into_boxed_slice(),
            roots: (0..512).map(|k| phase(k, 512)).collect(),
        }
    }

    // SAFETY: dispatch only on CPUs with AVX and FMA. All offsets are
    // checked in the typed slices before loading two complex values.
    #[target_feature(enable = "avx,fma")]
    pub(super) unsafe fn refresh(&mut self, src: &[Z], dst: &mut [Z], edits: Option<&[u16]>) {
        let mut dirty = edits.map_or(u32::MAX, |indices| {
            indices.iter().fold(0u32, |bits, &j| bits | (1 << (j % 32)))
        });
        let mut rows = 0u8;
        while dirty != 0 {
            let c = dirty.trailing_zeros() as usize;
            dirty &= dirty - 1;
            rows |= 1 << (c % 8);
            let strip = &mut self.columns[c];
            for (r, input) in src.as_chunks::<M>().0.iter().enumerate() {
                if M == 256 {
                    let band = super::eight(|k| input[c + 32 * k]);
                    strip[r] = band[0];
                    for (q, z) in band.into_iter().enumerate().skip(1) {
                        strip[8 * q + r] = product(z, self.roots[2 * c * q]);
                    }
                    continue;
                }
                let mut mid = [[Z::default(); 4]; 4];
                for (j, group) in mid.iter_mut().enumerate() {
                    let k = c + 32 * j;
                    *group = four(input[k], input[k + 128], input[k + 256], input[k + 384]);
                    for (s, z) in group.iter_mut().enumerate().skip(1) {
                        *z = rotate(*z, 2 * j * s, &self.roots);
                    }
                }
                for s in 0..4 {
                    let b = four(mid[0][s], mid[1][s], mid[2][s], mid[3][s]);
                    for (j, z) in b.into_iter().enumerate() {
                        let q = s + 4 * j;
                        strip[8 * q + r] = if q == 0 {
                            z
                        } else {
                            product(z, self.roots[c * q])
                        };
                    }
                }
            }
        }
        while rows != 0 {
            let r = rows.trailing_zeros() as usize;
            rows &= rows - 1;
            let col = &self.columns;
            let target = &mut self.lanes[r];
            // The zero-residue strip has no phase multipliers. Keep
            // this contiguous pass independent of the rotation dispatch.
            if r == 0 {
                for k in 0..L {
                    let [p, q, s, t] = four(col[0][k], col[8][k], col[16][k], col[24][k]);
                    target[k] = p;
                    target[k + L] = q;
                    target[k + 2 * L] = s;
                    target[k + 3 * L] = t;
                }
                continue;
            }
            for k in 0..L {
                let b = four(col[r][k], col[r + 8][k], col[r + 16][k], col[r + 24][k]);
                for (j, z) in b.into_iter().enumerate() {
                    target[k + L * j] = rotate(z, j * r, &self.roots);
                }
            }
        }
        self.emit(dst);
    }

    #[target_feature(enable = "avx")]
    unsafe fn emit(&self, dst: &mut [Z]) {
        let output = dst.as_chunks_mut::<M>().0;
        let sign = _mm256_set_pd(-0., 0., -0., 0.);
        let scale = _mm256_set1_pd(std::f64::consts::FRAC_1_SQRT_2);
        let turn = |v| _mm256_xor_pd(_mm256_permute_pd::<5>(v), sign);
        let dft4 = |a, b, c, d| {
            let sum = _mm256_add_pd(a, c);
            let diff = _mm256_sub_pd(a, c);
            let side = _mm256_add_pd(b, d);
            let cross = turn(_mm256_sub_pd(b, d));
            [
                _mm256_add_pd(sum, side),
                _mm256_add_pd(diff, cross),
                _mm256_sub_pd(sum, side),
                _mm256_sub_pd(diff, cross),
            ]
        };
        for k in 0..M / 2 {
            let load = |i: usize| {
                let pair = &self.lanes[i].as_chunks::<2>().0[k];
                // Complex64 has C layout [re, im]. Load exactly four f64s.
                _mm256_loadu_pd(pair.as_ptr().cast())
            };
            let even = dft4(load(0), load(2), load(4), load(6));
            let mut odd = dft4(load(1), load(3), load(5), load(7));
            odd[1] = _mm256_mul_pd(scale, _mm256_add_pd(turn(odd[1]), odd[1]));
            odd[2] = turn(odd[2]);
            odd[3] = _mm256_mul_pd(scale, _mm256_sub_pd(turn(odd[3]), odd[3]));
            for j in 0..4 {
                let sum = _mm256_add_pd(even[j], odd[j]);
                let diff = _mm256_sub_pd(even[j], odd[j]);
                let first = &mut output[j].as_chunks_mut::<2>().0[k];
                _mm256_storeu_pd(first.as_mut_ptr().cast(), sum);
                let last = &mut output[j + 4].as_chunks_mut::<2>().0[k];
                _mm256_storeu_pd(last.as_mut_ptr().cast(), diff);
            }
        }
    }
}

#[inline(always)]
fn product(z: Z, w: Z) -> Z {
    Z::new(
        fused(z.re, w.re, -(z.im * w.im)),
        fused(z.re, w.im, z.im * w.re),
    )
}

// W32^k. Quarter turns are exact, and eighth turns scale after the
// sum or difference. For other exponents match the dispatcher's first
// quadrant reduction before the complex fused multiply.
#[inline(always)]
fn rotate(z: Z, k: usize, roots: &[Z]) -> Z {
    let factor = std::f64::consts::FRAC_1_SQRT_2;
    let turn = |v: Z| Z::new(v.im, -v.re);
    match k {
        0 => z,
        4 => (turn(z) + z) * factor,
        8 => turn(z),
        12 => (turn(z) - z) * factor,
        _ => {
            let base = roots[(k % 8) * 16];
            let w = match k / 8 {
                0 => base,
                1 => turn(base),
                _ => -base,
            };
            product(z, w)
        }
    }
}
