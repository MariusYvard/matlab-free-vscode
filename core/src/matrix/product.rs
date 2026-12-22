//! Dense real kernels and incremental row updates.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
use super::tiles;
use super::{Matrix, Z};

// Split only large products along complete columns. Each thread writes a
// disjoint output view, with the original inner dimension and no reduction.
pub(super) fn real_product(
    a: &nalgebra::DMatrix<f64>,
    b: &nalgebra::DMatrix<f64>,
) -> nalgebra::DMatrix<f64> {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    if a.nrows().is_multiple_of(4) && b.ncols().is_multiple_of(4) && a.ncols() >= 16 {
        return tiles::multiply(a, b);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if a.len() * b.ncols()
        >= (if cfg!(windows) {
            12_000_000
        } else {
            24_000_000
        })
        && b.ncols() >= 64
    {
        let workers = std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(4);
        if workers > 1 {
            let rows = a.nrows();
            let cols = b.ncols().div_ceil(workers);
            let mut out = nalgebra::DMatrix::zeros(rows, b.ncols());
            std::thread::scope(|scope| {
                let fill = |(i, dst): (usize, &mut [f64])| {
                    let n = dst.len() / rows;
                    let view = b.columns(i * cols, n);
                    nalgebra::DMatrixViewMut::from_slice(dst, rows, n).gemm(1., a, &view, 0.);
                };
                let mut groups = out.as_mut_slice().chunks_mut(rows * cols).enumerate();
                let first = groups.next().unwrap();
                for group in groups {
                    scope.spawn(move || fill(group));
                }
                fill(first);
            });
            return out;
        }
    }
    a * b
}

// Reduce bitwise differences without a branch per coefficient. In particular,
// signed zeros and NaN payloads must not alias as cache keys.
#[inline]
pub(crate) fn same_block<const N: usize>(a: &[Z; N], b: &[Z; N]) -> bool {
    let mut diff = 0u64;
    for (x, y) in a.iter().zip(b) {
        diff |= x.re.to_bits() ^ y.re.to_bits();
        diff |= x.im.to_bits() ^ y.im.to_bits();
    }
    diff == 0
}

impl Matrix {
    // When A is the same live snapshot, only changed columns of B affect
    // A*B. Pad a small selection to a full panel for the standard kernels.
    pub(crate) fn refresh_columns(
        &self,
        old: &Self,
        b: &Self,
        out: &mut Self,
        packed: &mut Option<nalgebra::DMatrix<f64>>,
    ) -> bool {
        const WIDTH: usize = 8;
        if self.rows < 64
            || self.cols < 32
            || self.cols != b.rows
            || !b.rows.is_multiple_of(WIDTH)
            || !b.cols.is_multiple_of(WIDTH)
            || b.cols < 32
            || (old.rows, old.cols, old.logical) != (b.rows, b.cols, b.logical)
            || (out.rows, out.cols) != (self.rows, b.cols)
        {
            return false;
        }
        let mut cols = [0; WIDTH];
        let mut used = 0;
        for (j, (x, y)) in b
            .data
            .chunks_exact(b.rows)
            .zip(old.data.chunks_exact(b.rows))
            .enumerate()
        {
            if x.as_chunks::<WIDTH>()
                .0
                .iter()
                .zip(y.as_chunks::<WIDTH>().0)
                .all(|(a, b)| same_block(a, b))
            {
                continue;
            }
            // A cached panel certifies the unchanged left operand and all
            // columns of old. Check every changed column before any write.
            if used == WIDTH || x.iter().any(|z| z.im != 0. || !z.re.is_finite()) {
                return false;
            }
            cols[used] = j;
            used += 1;
        }
        // A nonfinite element can switch multiplication to complex arithmetic
        // globally, even for an untouched column. Check before writing.
        if used == 0
            || (packed.is_none()
                && self
                    .data
                    .iter()
                    .chain(&old.data)
                    .any(|z| z.im != 0. || !z.re.is_finite()))
        {
            return false;
        }
        let panel = nalgebra::DMatrix::from_fn(b.rows, WIDTH, |i, j| b.get(i, cols[j]).re);
        let updates = real_product(packed.get_or_insert_with(|| self.packed()), &panel);
        let dst = out.data.as_mut_slice();
        for (&j, col) in cols[..used].iter().zip(updates.column_iter()) {
            for (z, &v) in dst[j * self.rows..(j + 1) * self.rows]
                .iter_mut()
                .zip(col.iter())
            {
                *z = Z::from(v);
            }
        }
        true
    }

    // A row of A*B depends only on the corresponding row of A and all of B.
    // The caller has already checked every bit of B. Recompute each dirty
    // row with the normal kernel, never a sequence of delta updates.
    pub(crate) fn refresh_product(
        &self,
        old: &Self,
        b: &Self,
        out: &mut Self,
        packed: &mut Option<nalgebra::DMatrix<f64>>,
    ) -> bool {
        const STRIP: usize = 8;
        if self.rows < 64
            || !self.rows.is_multiple_of(STRIP)
            || self.cols < 32
            || b.cols < 32
            || (self.rows, self.cols, self.logical) != (old.rows, old.cols, old.logical)
            || self.cols != b.rows
            || (out.rows, out.cols) != (self.rows, b.cols)
        {
            return false;
        }
        // Keep enough row masks for two micro-panels, even when every
        // change belongs to a different band.
        const LIMIT: usize = 2 * STRIP;
        let mut bands = [0; LIMIT];
        let mut dirty = [0u8; LIMIT];
        let mut used = 0;
        // A successful refresh certifies both inputs as finite and real.
        // On later passes only changed strips can invalidate that invariant.
        let certified = packed.is_some();
        let stride = self.rows / STRIP;
        for (i, (x, y)) in self
            .data
            .as_chunks::<STRIP>()
            .0
            .iter()
            .zip(old.data.as_chunks::<STRIP>().0)
            .enumerate()
        {
            if certified && same_block(x, y) {
                continue;
            }
            if x.iter().any(|v| v.im != 0. || !v.re.is_finite()) {
                return false;
            }
            if !certified {
                if y.iter().any(|v| v.im != 0. || !v.re.is_finite()) {
                    return false;
                }
                if same_block(x, y) {
                    continue;
                }
            }
            let at = (i % stride) * STRIP;
            let slot = if let Some(slot) = bands[..used].iter().position(|&b| b == at) {
                slot
            } else {
                if used == bands.len() {
                    return false;
                }
                bands[used] = at;
                used += 1;
                used - 1
            };
            for (row, (a, b)) in x.iter().zip(y).enumerate() {
                if a.re.to_bits() != b.re.to_bits() || a.im.to_bits() != b.im.to_bits() {
                    dirty[slot] |= 1 << row;
                }
            }
        }
        if used == 0 {
            // With a certified RHS, the caller skips the preliminary scan.
            // Every block of A just compared bit-identical.
            return certified;
        }
        if packed.is_none() && b.data.iter().any(|z| z.im != 0. || !z.re.is_finite()) {
            return false;
        }
        // Only gather when it saves at least one full band. Keep the
        // inner dimension unchanged so every dot product runs in full.
        let changes = dirty[..used]
            .iter()
            .map(|mask| mask.count_ones() as usize)
            .sum::<usize>();
        let panel = changes.next_multiple_of(STRIP);
        if panel <= LIMIT && panel < used * STRIP {
            let mut rows = [0; LIMIT];
            let mut count = 0;
            for (&base, mut mask) in bands[..used].iter().zip(dirty) {
                while mask != 0 {
                    rows[count] = base + mask.trailing_zeros() as usize;
                    count += 1;
                    mask &= mask - 1;
                }
            }
            let a = nalgebra::DMatrix::from_fn(panel, self.cols, |i, j| {
                self.data[rows[i] + j * self.rows].re
            });
            let updates = real_product(&a, packed.get_or_insert_with(|| b.packed()));
            for (col, values) in out
                .data
                .as_mut_slice()
                .chunks_exact_mut(self.rows)
                .zip(updates.as_slice().chunks_exact(panel))
            {
                for (&row, &value) in rows[..count].iter().zip(values) {
                    col[row] = Z::from(value);
                }
            }
            return true;
        }
        let height = used * STRIP;
        if used > 4 || height > self.rows / 2 {
            return false;
        }
        let a = nalgebra::DMatrix::from_fn(height, self.cols, |i, j| {
            self.data[bands[i / STRIP] + i % STRIP + j * self.rows].re
        });
        // Cache::binary proves the complete right operand is bit-identical.
        let rows = real_product(&a, packed.get_or_insert_with(|| b.packed()));
        for (dst, src) in out
            .data
            .as_mut_slice()
            .chunks_exact_mut(self.rows)
            .zip(rows.as_slice().chunks_exact(height))
        {
            for (&at, band) in bands[..used].iter().zip(src.as_chunks::<STRIP>().0) {
                for (z, &v) in dst[at..at + STRIP].iter_mut().zip(band) {
                    *z = Z::from(v);
                }
            }
        }
        true
    }
}
