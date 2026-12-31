//! Recompute changed rows against a verified RHS, or changed columns
//! against a verified LHS. Each lane represents one independent output.
//! The inner dimension is never split, preserving the full reduction.
use super::{Columns, Matrix, STRIP};
use nalgebra::DMatrix;

const LANES: usize = 16;
const MAX_DIM: usize = 256;
const MAX_ROWS: usize = 4;

pub(crate) struct RowPanel(Box<[[f64; LANES]]>);

impl RowPanel {
    // Columns of A are already contiguous. Group their 16-row slices in
    // ascending k order to feed the same kernel as a row of B' * A'.
    fn transposed(lhs: &DMatrix<f64>) -> Self {
        let m = lhs.nrows();
        let mut packed = Vec::with_capacity(lhs.len() / LANES);
        for i in (0..m).step_by(LANES) {
            for col in lhs.as_slice().chunks_exact(m) {
                packed.push(col[i..i + LANES].try_into().unwrap());
            }
        }
        Self(packed.into_boxed_slice())
    }

    fn new(rhs: &DMatrix<f64>) -> Self {
        let k = rhs.nrows();
        let mut packed = vec![[0.; LANES]; rhs.len() / LANES];
        for (src, dst) in rhs
            .as_slice()
            .chunks_exact(k * LANES)
            .zip(packed.chunks_exact_mut(k))
        {
            for (j, col) in src.chunks_exact(k).enumerate() {
                for (stripe, &v) in dst.iter_mut().zip(col) {
                    stripe[j] = v;
                }
            }
        }
        Self(packed.into_boxed_slice())
    }

    // One vector lane per output column. Each unaligned load/store below
    // uses a complete array of exactly the vector width, never a tail.
    // SAFETY: the caller must check supported() before dispatch.
    #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,fma"))]
    unsafe fn row(&self, left: &[f64], dest: &mut [f64]) {
        for (stripe, values) in self
            .0
            .chunks_exact(left.len())
            .zip(dest.as_chunks_mut::<LANES>().0)
        {
            #[cfg(target_arch = "x86_64")]
            {
                use std::arch::x86_64::*;
                let mut acc = [_mm256_setzero_pd(); LANES / 4];
                for (&x, y) in left.iter().zip(stripe) {
                    let scale = _mm256_set1_pd(x);
                    for (sum, chunk) in acc.iter_mut().zip(y.as_chunks::<4>().0) {
                        *sum = _mm256_fmadd_pd(scale, _mm256_loadu_pd(chunk.as_ptr()), *sum);
                    }
                }
                for (sum, chunk) in acc.into_iter().zip(values.as_chunks_mut::<4>().0) {
                    _mm256_storeu_pd(chunk.as_mut_ptr(), sum);
                }
            }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            {
                use std::arch::aarch64::*;
                let mut acc = [vdupq_n_f64(0.); LANES / 2];
                for (&x, y) in left.iter().zip(stripe) {
                    for (sum, chunk) in acc.iter_mut().zip(y.as_chunks::<2>().0) {
                        *sum = vfmaq_n_f64(*sum, vld1q_f64(chunk.as_ptr()), x);
                    }
                }
                for (sum, chunk) in acc.into_iter().zip(values.as_chunks_mut::<2>().0) {
                    vst1q_f64(chunk.as_mut_ptr(), sum);
                }
            }
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            {
                use std::arch::wasm32::*;
                let mut acc = [f64x2_splat(0.); LANES / 2];
                for (&x, y) in left.iter().zip(stripe) {
                    let scale = f64x2_splat(x);
                    for (sum, chunk) in acc.iter_mut().zip(y.as_chunks::<2>().0) {
                        let coeff = v128_load(chunk.as_ptr().cast());
                        *sum = f64x2_add(*sum, f64x2_mul(scale, coeff));
                    }
                }
                for (sum, chunk) in acc.into_iter().zip(values.as_chunks_mut::<2>().0) {
                    v128_store(chunk.as_mut_ptr().cast(), sum);
                }
            }
            #[cfg(not(any(
                target_arch = "x86_64",
                all(target_arch = "aarch64", target_feature = "neon"),
                all(target_arch = "wasm32", target_feature = "simd128")
            )))]
            {
                let _ = (stripe, values);
                unreachable!("unsupported SIMD target");
            }
        }
    }

    pub(crate) fn supported() -> bool {
        // matrixmultiply 0.3.11 uses one reduction block through k=256
        // on the native FMA paths. Respect custom block-size builds too.
        if option_env!("MATMUL_DGEMM_KC").is_some() || option_env!("MATMUL_SGEMM_KC").is_some() {
            return false;
        }
        #[cfg(target_arch = "x86_64")]
        {
            std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            cfg!(any(
                all(target_arch = "aarch64", target_feature = "neon"),
                all(target_arch = "wasm32", target_feature = "simd128")
            ))
        }
    }

    // GEMM epilogues differ for a negative zero or an overflow. Reject the
    // entire update before any write to the product, even on the last dot.
    fn valid(values: &[f64]) -> bool {
        values
            .iter()
            .all(|v| v.is_finite() && v.to_bits() != (-0.0f64).to_bits())
    }
}

impl Columns {
    pub(super) fn refresh_striped(
        &self,
        lhs: &DMatrix<f64>,
        rhs: &Matrix,
        out: &mut Matrix,
        panel: &mut Option<RowPanel>,
    ) -> bool {
        let (m, k) = lhs.shape();
        if self.count > MAX_ROWS
            || m > MAX_DIM
            || !m.is_multiple_of(LANES)
            || k > MAX_DIM
            || !RowPanel::supported()
        {
            return false;
        }
        let packed = panel.get_or_insert_with(|| RowPanel::transposed(lhs));
        let cols = &self.indices[..self.count];
        let mut output = [0.; MAX_DIM * MAX_ROWS];
        let updates = &mut output[..self.count * m];
        let mut input = [0.; MAX_DIM];
        for (&j, line) in cols.iter().zip(updates.chunks_exact_mut(m)) {
            let column = &rhs.data[j * k..(j + 1) * k];
            for (dst, x) in input[..k].iter_mut().zip(column) {
                *dst = x.re;
            }
            // SAFETY: supported() checked the target's required features.
            unsafe {
                packed.row(&input[..k], line);
            }
            if !RowPanel::valid(line) {
                return false;
            }
        }
        out.data.scatter_columns(m, cols, updates);
        true
    }
}

impl Matrix {
    // The caller has already certified both old operands finite and real,
    // compared B bit-for-bit, and kept its panel only while B was unchanged.
    pub(crate) fn refresh_traced(
        &self,
        old: &Self,
        rhs: &DMatrix<f64>,
        out: &mut Self,
        panel: &mut Option<RowPanel>,
    ) -> bool {
        let (m, k, n) = (self.rows, self.cols, rhs.ncols());
        if m < 32
            || !m.is_multiple_of(STRIP)
            || !(32..=MAX_DIM).contains(&k)
            || !(32..=MAX_DIM).contains(&n)
            || !n.is_multiple_of(LANES)
            || k != rhs.nrows()
            || (m, k, self.logical) != (old.rows, old.cols, old.logical)
            || (out.rows, out.cols) != (m, n)
            || self.data.candidate_cells(&old.data).is_none()
            || !RowPanel::supported()
        {
            return false;
        }
        let Some(plan) = self.changed_rows(old, true) else {
            return false;
        };
        if plan.changes == 0 {
            return true;
        }
        if plan.changes > MAX_ROWS {
            return false;
        }
        let mut rows = [0; MAX_ROWS];
        let mut count = 0;
        for (&base, mut bits) in plan.bands[..plan.used].iter().zip(plan.dirty) {
            while bits != 0 {
                rows[count] = base + bits.trailing_zeros() as usize;
                count += 1;
                bits &= bits - 1;
            }
        }

        let packed = panel.get_or_insert_with(|| RowPanel::new(rhs));
        // Avoid zeroing the maximum scratch space for small matrices.
        // Reuse the gathered row across all dirty rows in this transaction.
        if k <= 32 && n <= 32 {
            self.recompute_rows::<32>(packed, out, &rows[..count])
        } else if k <= 128 && n <= 128 {
            self.recompute_rows::<128>(packed, out, &rows[..count])
        } else {
            self.recompute_rows::<MAX_DIM>(packed, out, &rows[..count])
        }
    }
    fn recompute_rows<const CAP: usize>(
        &self,
        packed: &RowPanel,
        out: &mut Self,
        rows: &[usize],
    ) -> bool {
        let (m, k, n, count) = (self.rows, self.cols, out.cols, rows.len());
        let mut input = [0.; CAP];
        let mut recompute = |row: usize, line: &mut [f64]| {
            for (x, col) in input[..k].iter_mut().zip(self.data.chunks_exact(m)) {
                *x = col[row].re;
            }
            // SAFETY: supported() checked the target's required features.
            unsafe {
                packed.row(&input[..k], line);
            }
            RowPanel::valid(line)
        };
        let mut values = [0.; CAP];
        let line = &mut values[..n];
        if count == 1 {
            if !recompute(rows[0], line) {
                return false;
            }
            out.data.scatter_rows(m, &rows[..1], 1, line);
            return true;
        }
        let mut output = [[0.; CAP]; MAX_ROWS];
        let updates = &mut output.as_flattened_mut()[..count * n];
        for (r, &row) in rows[..count].iter().enumerate() {
            if !recompute(row, line) {
                return false;
            }
            for (dst, &x) in updates.chunks_exact_mut(count).zip(line.iter()) {
                dst[r] = x;
            }
        }
        out.data.scatter_rows(m, &rows[..count], count, updates);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matrix::Z;

    fn identical(a: &Matrix, b: &Matrix) {
        assert_eq!((a.rows, a.cols), (b.rows, b.cols));
        for (x, y) in a.data.iter().zip(&b.data) {
            assert_eq!(x.re.to_bits(), y.re.to_bits());
            assert_eq!(x.im.to_bits(), y.im.to_bits());
        }
    }

    #[test]
    fn striped_columns_match_full_products_at_simd_and_reduction_boundaries() {
        for (m, k, n) in [
            (32, 32, 32),
            (96, 128, 80),
            (48, 248, 32),
            (256, 256, 32),
            (40, 64, 32),
            (64, 264, 32),
        ] {
            let a = Matrix::new(m, k, |i, j| {
                if j == 0 {
                    1.
                } else {
                    ((i + m * j) as f64).sin()
                }
            })
            .unwrap();
            let old = Matrix::new(k, n, |i, j| {
                if j == 0 {
                    -0.
                } else {
                    ((i + k * j) as f64).cos()
                }
            })
            .unwrap();
            let base = a.clone().binary("*", old.clone()).unwrap();
            let mut lhs = Some(a.packed());
            for count in 1..=5 {
                let mut b = old.clone();
                let ids = [0, k * n - 1, k, 2 * k, 3 * k];
                b.data.assign(
                    &ids[..count],
                    &[Z::from(f64::from_bits(1)), Z::from(-2.)],
                    false,
                );
                let mut out = base.clone();
                let mut panel = None;
                assert!(a.refresh_columns(&old, &b, &mut out, &mut lhs, &mut panel));
                assert_eq!(
                    panel.is_some(),
                    RowPanel::supported() && m.is_multiple_of(LANES) && k <= MAX_DIM && count <= 4
                );
                identical(&out, &a.clone().binary("*", b).unwrap());
            }
        }
    }

    #[test]
    fn restored_nonfinite_cells_and_overflows_never_partially_commit() {
        let a = Matrix::new(32, 32, |_, _| 2.).unwrap();
        let mut parent = Matrix::new(32, 32, |_, _| 1.).unwrap();
        parent.data[1023] = Z::from(f64::INFINITY);
        let mut old = parent.clone();
        old.data.assign(&[1023], &[Z::from(1.)], false);
        let base = a.clone().binary("*", old.clone()).unwrap();
        let mut out = base.clone();
        let mut lhs = Some(a.packed());
        let mut panel = None;
        // The current branch only writes the first entry. Its sibling's
        // final entry must still be inspected, since it restores infinity.
        let mut b = parent.clone();
        b.data.assign(&[0], &[Z::from(5.)], false);
        assert!(!a.refresh_columns(&old, &b, &mut out, &mut lhs, &mut panel));
        identical(&out, &base);
        b.data.assign(&[1023], &[Z::from(f64::MAX)], false);
        let columns = a.changed_columns(&old, &b, &out).unwrap();
        assert!(!columns.refresh_striped(lhs.as_ref().unwrap(), &b, &mut out, &mut panel));
        identical(&out, &base);
        assert!(a.refresh_columns(&old, &b, &mut out, &mut lhs, &mut panel));
        identical(&out, &a.binary("*", b).unwrap());
    }

    #[test]
    fn sparse_rows_preserve_full_reductions_and_untouched_neighbors() {
        for (m, k, n) in [
            (32, 32, 32),
            (384, 64, 32),
            (512, 64, 32),
            (72, 71, 48),
            (64, 255, 64),
            (256, 256, 256),
        ] {
            let old = Matrix::new(m, k, |i, j| {
                if i < 2 {
                    -0.
                } else {
                    ((i + m * j) as f64).sin()
                }
            })
            .unwrap();
            let b = Matrix::new(k, n, |i, j| {
                if i == 0 || j == 0 {
                    1.
                } else {
                    ((i + k * j) as f64).cos()
                }
            })
            .unwrap();
            let packed = b.packed();
            let base = old.clone().binary("*", b.clone()).unwrap();
            let mut panel = None;
            let mut ptr = None;
            for ids in [&[m * k - 1][..], &[0, 1, m + 6, 6, m * k - 1]] {
                let mut a = old.clone();
                a.data.assign(
                    ids,
                    &[
                        Z::from(f64::from_bits(1)),
                        Z::from(f64::MIN_POSITIVE),
                        Z::from(-0.),
                        Z::from(-4.),
                    ],
                    false,
                );
                let mut out = base.clone();
                let accepted = a.refresh_traced(&old, &packed, &mut out, &mut panel);
                assert_eq!(accepted, RowPanel::supported());
                if accepted {
                    identical(&out, &a.binary("*", b.clone()).unwrap());
                    let stripes = &panel.as_ref().unwrap().0;
                    assert_eq!(stripes.len() * LANES, k * n);
                    assert!(std::mem::size_of_val(&**stripes) <= 512 * 1024);
                    assert_eq!(*ptr.get_or_insert(stripes.as_ptr()), stripes.as_ptr());
                } else {
                    identical(&out, &base);
                }
            }
        }
    }

    #[test]
    fn dense_bands_and_large_or_ragged_panels_keep_the_general_kernel() {
        for (k, n, rows) in [(256, 32, 8), (257, 32, 1), (64, 272, 1), (64, 40, 1)] {
            let old = Matrix::new(64, k, |i, j| ((i + 64 * j) as f64).cos()).unwrap();
            let b = Matrix::new(k, n, |i, j| ((i + k * j) as f64).sin()).unwrap();
            let base = old.clone().binary("*", b.clone()).unwrap();
            let mut out = base.clone();
            let mut a = old.clone();
            let indices = (0..rows).map(|i| 64 * (k - 1) + i).collect::<Vec<_>>();
            a.data
                .assign(&indices, &[Z::from(-0.), Z::from(f64::from_bits(1))], false);
            let mut panel = None;
            let mut rhs = Some(b.packed());
            assert!(!a.refresh_traced(&old, rhs.as_ref().unwrap(), &mut out, &mut panel));
            assert!(panel.is_none());
            identical(&out, &base);
            assert!(a.refresh_product(&old, &b, &mut out, &mut rhs));
            identical(&out, &a.binary("*", b).unwrap());
        }
    }

    #[test]
    fn invalid_or_untraced_updates_leave_every_row_untouched() {
        let old = Matrix::new(64, 64, |_, _| 1.).unwrap();
        let b = Matrix::new(64, 32, |_, _| 2.).unwrap();
        let packed = b.packed();
        let base = old.clone().binary("*", b).unwrap();
        let mut out = base.clone();
        let mut panel = None;
        let mut reject = |a: Matrix| {
            assert!(!a.refresh_traced(&old, &packed, &mut out, &mut panel));
            identical(&out, &base);
        };
        for last in [
            Z::from(f64::NAN),
            Z::from(f64::INFINITY),
            Z::new(0., 1.),
            Z::from(f64::MAX),
        ] {
            let mut a = old.clone();
            a.data.assign(&[0, 4095], &[Z::from(-3.), last], false);
            reject(a);
        }
        let mut a = old.clone();
        a.data.assign(&[1, 2, 3, 4, 5], &[Z::from(-2.)], false);
        reject(a);
        let mut a = old.clone();
        a.data.as_mut_slice()[23] = Z::from(-7.);
        reject(a);
    }
}
