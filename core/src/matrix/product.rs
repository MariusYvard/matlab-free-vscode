//! Dense real kernels and incremental row updates.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
use super::tiles;
use super::{Matrix, Z};

mod stripes;
pub(crate) use stripes::RowPanel;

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

const WIDTH: usize = 8;
const MAX_COLUMNS: usize = 2 * WIDTH;
const TILE_ROWS: usize = 64;
const STRIP: usize = 8;
const LIMIT: usize = 4 * STRIP;

#[derive(Default)]
struct Rows {
    bands: [usize; LIMIT],
    dirty: [u8; LIMIT],
    used: usize,
    changes: usize,
}

impl Rows {
    #[inline]
    fn mark(&mut self, at: usize, bits: u8) -> Option<()> {
        let slot = if let Some(i) = self.bands[..self.used].iter().position(|&b| b == at) {
            i
        } else {
            if self.used == LIMIT {
                return None;
            }
            self.bands[self.used] = at;
            self.used += 1;
            self.used - 1
        };
        let new = bits & !self.dirty[slot];
        self.changes += new.count_ones() as usize;
        self.dirty[slot] |= bits;
        (self.changes <= LIMIT).then_some(())
    }
}

#[cfg(test)]
mod profile062;
#[cfg(test)]
mod strict063;

struct Columns {
    indices: [usize; MAX_COLUMNS],
    count: usize,
}

impl Columns {
    fn panel(&self, b: &Matrix, rows: usize) -> nalgebra::DMatrix<f64> {
        // Native nalgebra may switch to a different reduction for narrow
        // panels. The portable 4x4 kernel uses the same dot product at 4.
        let width = if cfg!(all(target_arch = "wasm32", target_feature = "simd128"))
            && self.count <= 4
            && rows.is_multiple_of(4)
        {
            4
        } else {
            self.count.next_multiple_of(WIDTH)
        };
        let mut values = Vec::with_capacity(width * b.rows);
        for &j in &self.indices[..self.count] {
            let col = &b.data[j * b.rows..(j + 1) * b.rows];
            values.extend(col.iter().map(|z| z.re));
        }
        values.resize(width * b.rows, 0.);
        nalgebra::DMatrix::from_vec(b.rows, width, values)
    }

    fn scatter(&self, out: &mut Matrix, updates: &nalgebra::DMatrix<f64>) {
        out.data.scatter_columns(
            out.rows,
            &self.indices[..self.count],
            &updates.as_slice()[..self.count * out.rows],
        );
    }

    fn scatter_tile(&self, out: &mut Matrix, offset: usize, updates: &nalgebra::DMatrix<f64>) {
        let mut dst = out.data.real_panel();
        for (&j, col) in self.indices[..self.count].iter().zip(updates.column_iter()) {
            let height = col.len().min(out.rows - offset);
            dst.copy_at(j * out.rows + offset, &col.as_slice()[..height]);
        }
    }

    // Broad simultaneous edits would leave two full prepared operands
    // attached to the session. Bound the temporary left panel instead.
    fn stream_left(&self, a: &Matrix, panel: &nalgebra::DMatrix<f64>, out: &mut Matrix) {
        let mut tile = nalgebra::DMatrix::zeros(TILE_ROWS, a.cols);
        for offset in (0..a.rows).step_by(TILE_ROWS) {
            let height = (a.rows - offset).min(TILE_ROWS);
            for (dst, src) in tile
                .as_mut_slice()
                .as_chunks_mut::<TILE_ROWS>()
                .0
                .iter_mut()
                .zip(a.data.chunks_exact(a.rows))
            {
                for (value, z) in dst.iter_mut().zip(&src[offset..offset + height]) {
                    *value = z.re;
                }
            }
            // The final tile may have spare rows. No reduction ever mixes
            // rows and scatter_tile writes only the valid prefix.
            self.scatter_tile(out, offset, &real_product(&tile, panel));
        }
    }
}

impl Matrix {
    // Locate and validate the changes before touching either cache.
    fn changed_columns(&self, old: &Self, b: &Self, out: &Self) -> Option<Columns> {
        if self.rows < 32
            || self.cols < 32
            || self.cols != b.rows
            || !b.rows.is_multiple_of(WIDTH)
            || !b.cols.is_multiple_of(WIDTH)
            || b.cols < 32
            || (old.rows, old.cols, old.logical) != (b.rows, b.cols, b.logical)
            || (out.rows, out.cols) != (self.rows, b.cols)
        {
            return None;
        }
        let mut cols = [0; MAX_COLUMNS];
        let mut used = 0;
        let limit = MAX_COLUMNS.min(b.cols / 4);
        // The shared history certifies that the list exhausts all writes.
        // Compare final values, including repetitions, restored values and
        // signed zeros. Callers still validate the old operand on cold paths.
        if let Some(edits) = b.data.candidate_cells(&old.data) {
            for i in edits {
                let (x, y) = (b.data[i], old.data[i]);
                if x.re.to_bits() == y.re.to_bits() && x.im.to_bits() == y.im.to_bits() {
                    continue;
                }
                if x.im != 0. || !x.re.is_finite() {
                    return None;
                }
                let j = i / b.rows;
                if !cols[..used].contains(&j) {
                    if used == limit {
                        return None;
                    }
                    cols[used] = j;
                    used += 1;
                }
            }
            return (used > 0).then_some(Columns {
                indices: cols,
                count: used,
            });
        }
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
            if used == limit || x.iter().any(|z| z.im != 0. || !z.re.is_finite()) {
                return None;
            }
            cols[used] = j;
            used += 1;
        }
        (used > 0).then_some(Columns {
            indices: cols,
            count: used,
        })
    }

    pub(crate) fn refresh_columns(
        &self,
        old: &Self,
        b: &Self,
        out: &mut Self,
        packed: &mut Option<nalgebra::DMatrix<f64>>,
        stripes: &mut Option<RowPanel>,
    ) -> bool {
        let Some(changes) = self.changed_columns(old, b, out) else {
            return false;
        };
        // A cached panel certifies the unchanged left operand and all
        // columns of old. Nonfinite values can affect even untouched dots.
        if packed.is_none()
            && self
                .data
                .iter()
                .chain(&old.data)
                .any(|z| z.im != 0. || !z.re.is_finite())
        {
            return false;
        }
        if let Some(lhs) = packed {
            if changes.refresh_striped(lhs, b, out, stripes) {
                return true;
            }
        }
        let panel = changes.panel(b, self.rows);
        let updates = real_product(packed.get_or_insert_with(|| self.packed()), &panel);
        changes.scatter(out, &updates);
        true
    }

    pub(crate) fn refresh_both(
        &self,
        old_left: &Self,
        old_right: &Self,
        right: &Self,
        out: &mut Self,
        packed_right: &mut Option<nalgebra::DMatrix<f64>>,
        packed_left: &mut Option<nalgebra::DMatrix<f64>>,
    ) -> bool {
        let Some(changes) = self.changed_columns(old_right, right, out) else {
            return false;
        };
        // First update rows using the OLD right operand. Its packed form
        // is still valid. All rejection paths precede the first write.
        let stream =
            changes.count > WIDTH && self.rows >= 2 * TILE_ROWS && self.data.len() >= 16 * 1024;
        let update_left = if stream { None } else { packed_left.as_mut() };
        if !self.refresh_rows(old_left, old_right, out, packed_right, update_left) {
            return false;
        }
        // Now replace whole columns using the NEW left operand, including
        // every intersection. Patch only these columns of the prepared RHS.
        let panel = changes.panel(right, self.rows);
        if stream {
            *packed_left = None;
            changes.stream_left(self, &panel, out);
        } else {
            let updates = real_product(packed_left.get_or_insert_with(|| self.packed()), &panel);
            changes.scatter(out, &updates);
        }
        let packed = packed_right.as_mut().expect("successful row refresh");
        if !right.patch_traced(old_right, packed) {
            for (&j, col) in changes.indices[..changes.count]
                .iter()
                .zip(panel.column_iter())
            {
                packed.column_mut(j).copy_from(&col);
            }
        }
        true
    }

    // Called after the complete edit set has passed the finite/real checks.
    // The prepared matrix is an exact image of old, in the same column order.
    fn patch_traced(&self, old: &Self, packed: &mut nalgebra::DMatrix<f64>) -> bool {
        let Some(indices) = self.data.candidate_cells(&old.data) else {
            return false;
        };
        let dst = packed.as_mut_slice();
        for i in indices {
            dst[i] = self.data[i].re;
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
        self.refresh_rows(old, b, out, packed, None)
    }

    #[inline]
    fn changed_rows(&self, old: &Self, certified: bool) -> Option<Rows> {
        let mut rows = Rows::default();
        // A certified input plus an exhaustive write list lets us visit
        // individual coefficients. Validate every edit, including later
        // columns of rows we already marked and repeated assignments.
        if let Some(edits) = self.data.candidate_cells(&old.data).filter(|_| certified) {
            for i in edits {
                let (x, y) = (self.data[i], old.data[i]);
                if x.re.to_bits() == y.re.to_bits() && x.im.to_bits() == y.im.to_bits() {
                    continue;
                }
                if x.im != 0. || !x.re.is_finite() {
                    return None;
                }
                let r = i % self.rows;
                rows.mark(r / STRIP * STRIP, 1 << (r % STRIP))?;
            }
            return Some(rows);
        }
        // A successful refresh certifies both inputs as finite and real.
        // On later passes only changed strips can invalidate that invariant.
        let stride = self.rows / STRIP;
        let current = self.data.as_chunks::<STRIP>().0;
        let previous = old.data.as_chunks::<STRIP>().0;
        for (i, (x, y)) in current.iter().zip(previous).enumerate() {
            if certified && same_block(x, y) {
                continue;
            }
            if x.iter().any(|v| v.im != 0. || !v.re.is_finite()) {
                return None;
            }
            if !certified {
                if y.iter().any(|v| v.im != 0. || !v.re.is_finite()) {
                    return None;
                }
                if same_block(x, y) {
                    continue;
                }
            }
            let mut bits = 0;
            for (row, (a, b)) in x.iter().zip(y).enumerate() {
                if a.re.to_bits() != b.re.to_bits() || a.im.to_bits() != b.im.to_bits() {
                    bits |= 1 << row;
                }
            }
            rows.mark((i % stride) * STRIP, bits)?;
        }
        Some(rows)
    }

    #[cfg(any(
        test,
        all(target_arch = "aarch64", target_feature = "neon"),
        all(target_arch = "wasm32", target_feature = "simd128")
    ))]
    #[inline]
    fn single_row(&self, row: usize, right: &[f64], dst: &mut [f64], fused: bool) {
        let k = self.cols;
        let mut left = [0.; 128];
        for (x, col) in left[..k].iter_mut().zip(self.data.chunks_exact(self.rows)) {
            *x = col[row].re;
        }
        // Independent accumulators expose parallelism without reassociation.
        for (out, block) in dst
            .as_chunks_mut::<WIDTH>()
            .0
            .iter_mut()
            .zip(right.chunks_exact(WIDTH * k))
        {
            let mut sums = [0.; WIDTH];
            for (i, &x) in left[..k].iter().enumerate() {
                for (j, acc) in sums.iter_mut().enumerate() {
                    let y = block[j * k + i];
                    *acc = if fused {
                        x.mul_add(y, *acc)
                    } else {
                        *acc + x * y
                    };
                }
            }
            out.copy_from_slice(&sums);
        }
    }

    fn refresh_rows(
        &self,
        old: &Self,
        b: &Self,
        out: &mut Self,
        packed: &mut Option<nalgebra::DMatrix<f64>>,
        prepared_left: Option<&mut nalgebra::DMatrix<f64>>,
    ) -> bool {
        if self.rows < 32
            || !self.rows.is_multiple_of(STRIP)
            || self.cols < 32
            || b.cols < 32
            || (self.rows, self.cols, self.logical) != (old.rows, old.cols, old.logical)
            || self.cols != b.rows
            || (out.rows, out.cols) != (self.rows, b.cols)
        {
            return false;
        }
        let certified = packed.is_some();
        let Some(Rows {
            bands,
            dirty,
            used,
            changes,
        }) = self.changed_rows(old, certified)
        else {
            return false;
        };
        if used == 0 {
            // With a certified RHS, the caller skips the preliminary scan.
            // Every block of A just compared bit-identical.
            return certified;
        }
        if packed.is_none() && b.data.iter().any(|z| z.im != 0. || !z.re.is_finite()) {
            return false;
        }
        // A single short dot product per column needs no padded GEMM.
        // ARM NEON uses fused accumulation. WASM SIMD uses separate ops.
        // Stay inside one reduction block and retain the full k order.
        #[cfg(any(
            all(target_arch = "aarch64", target_feature = "neon"),
            all(target_arch = "wasm32", target_feature = "simd128")
        ))]
        if changes == 1
            && self.cols <= 128
            && b.cols <= 128
            && b.cols.is_multiple_of(WIDTH)
            && prepared_left.is_none()
        {
            let row = bands[0] + dirty[0].trailing_zeros() as usize;
            let right = packed.get_or_insert_with(|| b.packed());
            let mut values = [0.; 128];
            let updates = &mut values[..b.cols];
            self.single_row(
                row,
                right.as_slice(),
                updates,
                cfg!(target_arch = "aarch64"),
            );
            out.data.scatter_rows(self.rows, &[row], 1, updates);
            return true;
        }
        // Gather when it saves a band, or when at least half the padded
        // panel can be zero-filled instead of loaded and scattered.
        // Keep the entire inner dimension of every dot product.
        // With the portable 4x4 kernel all four outputs keep the same
        // summation order as in the full product. Native GEMM keeps 8.
        let panel = if cfg!(all(target_arch = "wasm32", target_feature = "simd128"))
            && b.cols.is_multiple_of(4)
            && changes <= 4
        {
            4
        } else {
            changes.next_multiple_of(STRIP)
        };
        if panel <= LIMIT.min(self.rows / 4) && (panel < used * STRIP || 2 * changes <= panel) {
            let mut rows = [0; LIMIT];
            let mut count = 0;
            for (&base, mut mask) in bands[..used].iter().zip(dirty) {
                while mask != 0 {
                    rows[count] = base + mask.trailing_zeros() as usize;
                    count += 1;
                    mask &= mask - 1;
                }
            }
            let mut values = vec![0.; panel * self.cols];
            for (dst, col) in values
                .chunks_exact_mut(panel)
                .zip(self.data.chunks_exact(self.rows))
            {
                for (value, &i) in dst.iter_mut().zip(&rows[..count]) {
                    *value = col[i].re;
                }
            }
            let a = nalgebra::DMatrix::from_vec(panel, self.cols, values);
            // All rejection checks have passed. Reuse the gathered
            // coefficients in the next column calculation.
            if let Some(left) = prepared_left {
                if !self.patch_traced(old, left) {
                    for (col, values) in left
                        .as_mut_slice()
                        .chunks_exact_mut(self.rows)
                        .zip(a.as_slice().chunks_exact(panel))
                    {
                        for (&row, &value) in rows[..count].iter().zip(values) {
                            col[row] = value;
                        }
                    }
                }
            }
            let updates = real_product(&a, packed.get_or_insert_with(|| b.packed()));
            out.data
                .scatter_rows(self.rows, &rows[..count], panel, updates.as_slice());
            return true;
        }
        let height = used * STRIP;
        if used > 4 || height > self.rows / 2 {
            return false;
        }
        let mut values = Vec::with_capacity(height * self.cols);
        for column in self.data.chunks_exact(self.rows) {
            for &at in &bands[..used] {
                values.extend(column[at..at + STRIP].iter().map(|z| z.re));
            }
        }
        let a = nalgebra::DMatrix::from_vec(height, self.cols, values);
        if let Some(left) = prepared_left {
            if !self.patch_traced(old, left) {
                for (col, values) in left
                    .as_mut_slice()
                    .chunks_exact_mut(self.rows)
                    .zip(a.as_slice().chunks_exact(height))
                {
                    for (&at, band) in bands[..used].iter().zip(values.as_chunks::<STRIP>().0) {
                        col[at..at + STRIP].copy_from_slice(band);
                    }
                }
            }
        }
        // Cache::binary proves the complete right operand is bit-identical.
        let rows = real_product(&a, packed.get_or_insert_with(|| b.packed()));
        let mut dst = out.data.real_panel();
        for (j, src) in rows.as_slice().chunks_exact(height).enumerate() {
            for (&at, band) in bands[..used].iter().zip(src.as_chunks::<STRIP>().0) {
                dst.copy_at(j * self.rows + at, band);
            }
        }
        true
    }
}
