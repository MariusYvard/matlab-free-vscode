//! Four-by-four microkernel for WebAssembly. Both inner loops walk packed
//! strips so no transpose or unaligned pointer access is needed in the kernel.
use nalgebra::DMatrix;
use std::arch::wasm32::*;

#[inline(always)]
fn store(out: &mut [f64], m: usize, row: usize, accum: [[v128; 2]; 4]) {
    for (j, [lo, hi]) in accum.into_iter().enumerate() {
        out[j * m + row..][..4].copy_from_slice(&[
            f64x2_extract_lane::<0>(lo),
            f64x2_extract_lane::<1>(lo),
            f64x2_extract_lane::<0>(hi),
            f64x2_extract_lane::<1>(hi),
        ]);
    }
}

pub(super) fn multiply(a: &DMatrix<f64>, b: &DMatrix<f64>) -> DMatrix<f64> {
    let (m, k, n) = (a.nrows(), a.ncols(), b.ncols());
    let mut dst = DMatrix::zeros(m, n);
    // For a single strip the opposite operand has no tile reuse. Load
    // both inputs directly, preserving the general kernel's i ordering.
    // In particular a four-column edit no longer repacks all of A.
    if m == 4 || n == 4 {
        for (out, cols) in dst
            .as_mut_slice()
            .chunks_exact_mut(4 * m)
            .zip(b.as_slice().chunks_exact(4 * k))
        {
            for row in (0..m).step_by(4) {
                let mut accum = [[f64x2_splat(0.); 2]; 4];
                for (i, col) in a.as_slice().chunks_exact(m).enumerate() {
                    let strip = &col[row..][..4];
                    let lo = f64x2(strip[0], strip[1]);
                    let hi = f64x2(strip[2], strip[3]);
                    for j in 0..4 {
                        let scalar = f64x2_splat(cols[j * k + i]);
                        accum[j][0] = f64x2_add(accum[j][0], f64x2_mul(lo, scalar));
                        accum[j][1] = f64x2_add(accum[j][1], f64x2_mul(hi, scalar));
                    }
                }
                store(out, m, row, accum);
            }
        }
        return dst;
    }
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
            store(out, m, 4 * row, accum);
        }
    }
    dst
}
