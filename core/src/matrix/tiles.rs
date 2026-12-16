//! Four-by-four microkernel for WebAssembly. Both inner loops walk packed
//! strips so no transpose or unaligned pointer access is needed in the kernel.
use nalgebra::DMatrix;
use std::arch::wasm32::*;

pub(super) fn multiply(a: &DMatrix<f64>, b: &DMatrix<f64>) -> DMatrix<f64> {
    let (m, k, n) = (a.nrows(), a.ncols(), b.ncols());
    let mut dst = DMatrix::zeros(m, n);
    let mut left = Vec::with_capacity(m * k / 4);
    for row in (0..m).step_by(4) {
        for i in 0..k {
            let col = &a.as_slice()[i * m + row..][..4];
            left.push([f64x2(col[0], col[1]), f64x2(col[2], col[3])]);
        }
    }
    let mut right = Vec::with_capacity(k);
    for (out, cols) in dst
        .as_mut_slice()
        .chunks_exact_mut(4 * m)
        .zip(b.as_slice().chunks_exact(4 * k))
    {
        right.clear();
        for i in 0..k {
            right.push([cols[i], cols[i + k], cols[i + 2 * k], cols[i + 3 * k]]);
        }
        for (row, strip) in left.chunks_exact(k).enumerate() {
            let mut accum = [[f64x2_splat(0.); 2]; 4];
            for (&[lo, hi], r) in strip.iter().zip(&right) {
                for j in 0..4 {
                    let scalar = f64x2_splat(r[j]);
                    accum[j][0] = f64x2_add(accum[j][0], f64x2_mul(lo, scalar));
                    accum[j][1] = f64x2_add(accum[j][1], f64x2_mul(hi, scalar));
                }
            }
            for (j, [lo, hi]) in accum.into_iter().enumerate() {
                out[j * m + 4 * row..][..4].copy_from_slice(&[
                    f64x2_extract_lane::<0>(lo),
                    f64x2_extract_lane::<1>(lo),
                    f64x2_extract_lane::<0>(hi),
                    f64x2_extract_lane::<1>(hi),
                ]);
            }
        }
    }
    dst
}
