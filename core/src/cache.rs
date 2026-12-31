//! At most one dense operation, one elementwise product and one transform per session, in addition
//! to the bounded SVD cache, two regular grids, one scaled axis and two trigonometric arrays.
//! Short call plans are separate from these numerical caches and never capture bindings.
use crate::{
    linalg::SpectrumCache,
    matrix::{Buffer, Matrix},
    value::{self, Data},
    Result,
};

// Every offset must fit in the u16 edit trace, including the last cell.
// Three independently owned slots retain at most 3 MiB of coefficients.
const RETIRED_CAPACITY: usize = u16::MAX as usize + 1;

#[derive(Default)]
pub(crate) struct Cache {
    pub calls: crate::script::prepared::Plans,
    pub singular: SpectrumCache,
    dense: Option<(String, Matrix, Matrix, Data)>,
    // Narrow simultaneous edits can retain both prepared sides. Broad
    // edits on large inputs stream A instead. Both live with dense.
    packed_left: Option<nalgebra::DMatrix<f64>>,
    packed_right: Option<nalgebra::DMatrix<f64>>,
    // At most one SIMD panel, up to 512 KiB. Keep a striped B while
    // updating rows, or a striped A transpose while updating columns.
    row_panel: Option<crate::matrix::RowPanel>,
    column_panel: Option<crate::matrix::RowPanel>,
    // COW storage for the previous left operand (or FFT input), right
    // operand and product. Each slot checks capacity, not just length.
    retired_inputs: [Option<Buffer>; 2],
    retired_product: Option<Buffer>,
    elimination: Option<(Matrix, crate::matrix::Elimination)>,
    product: Option<(Matrix, Matrix, Data)>,
    axis: Option<(Matrix, [u64; 2], Data)>,
    fft: Option<(bool, Matrix, Data)>,
    #[cfg(any(
        target_arch = "aarch64",
        target_arch = "x86_64",
        target_arch = "wasm32"
    ))]
    fft_stages: crate::fourier::Stages,
    // At most two older FFT outputs, with a combined capacity <= 32768.
    // The workspace can still own the previous two during a transaction.
    retired_fft: [Option<Matrix>; 2],
    trig: [Trig; 2],
    grids: [Grid; 2],
    victim: usize,
}

#[derive(Default)]
struct Grid {
    key: Option<(u64, u64, usize)>,
    values: Option<Matrix>,
}

#[derive(Default)]
struct Trig {
    hint: Option<[u64; 3]>,
    entry: Option<(Matrix, Data)>,
}

fn same(a: &Matrix, b: &Matrix) -> bool {
    if (a.rows, a.cols, a.logical, a.single) != (b.rows, b.cols, b.logical, b.single) {
        return false;
    }
    if std::ptr::eq(a.data.as_slice(), b.data.as_slice()) {
        return true;
    }
    let equal_bits = |x: &crate::matrix::Z, y: &crate::matrix::Z| {
        x.re.to_bits() == y.re.to_bits() && x.im.to_bits() == y.im.to_bits()
    };
    if let Some(mut edits) = a.data.candidate_cells(&b.data) {
        return edits.all(|i| equal_bits(&a.data[i], &b.data[i]));
    }
    let (x, xt) = a.data.as_chunks::<8>();
    let (y, yt) = b.data.as_chunks::<8>();
    x.iter()
        .zip(y)
        .all(|(a, b)| crate::matrix::same_block(a, b))
        && xt.iter().zip(yt).all(|(x, y)| equal_bits(x, y))
}

impl Cache {
    // Called after expression evaluation and index validation, only for
    // a single numeric cell. Ordinary variables keep their normal COW path.
    pub(crate) fn prepare_scalar_edit(&mut self, target: &mut Matrix) {
        if !target.data.shared() || !(256..=RETIRED_CAPACITY).contains(&target.data.len()) {
            return;
        }
        let is_target = |m: &Matrix| std::ptr::eq(m.data.as_slice(), target.data.as_slice());
        let slot = if matches!(&self.fft,Some((_,m,_)) if is_target(m)) {
            0
        } else if let Some((kind, a, b, _)) = &self.dense {
            if kind != "*" {
                return;
            }
            if is_target(a) {
                0
            } else if is_target(b) {
                1
            } else {
                let slot = usize::from(a.data.edits_since(&target.data).is_none());
                let previous = if slot == 0 { a } else { b };
                target.data.detach_rebuilt(
                    &previous.data,
                    &mut self.retired_inputs[slot],
                    RETIRED_CAPACITY,
                );
                return;
            }
        } else {
            return;
        };
        target
            .data
            .detach_cached(&mut self.retired_inputs[slot], RETIRED_CAPACITY, true);
    }

    fn release_dense(&mut self) {
        self.row_panel = None;
        self.column_panel = None;
        self.retired_product = None;
        self.retired_inputs = [None, None];
        self.packed_left = None;
        self.packed_right = None;
        self.dense = None;
    }

    // Called after colon validation. The generated element is exactly
    // start + j*step. The stop value affects only the already computed length.
    // A hit can also make the trig cache compare by identity rather than scan.
    pub fn grid(&mut self, start: f64, step: f64, n: usize) -> Result<Matrix> {
        let generate = || Matrix::new(1, n, |_, j| start + j as f64 * step);
        if !(256..=65536).contains(&n) {
            return generate();
        }
        let key = Some((start.to_bits(), step.to_bits(), n));
        if let Some(i) = self.grids.iter().position(|g| g.key == key) {
            self.victim = 1 - i;
            let slot = &mut self.grids[i].values;
            if let Some(grid) = slot {
                return Ok(grid.clone());
            }
            let grid = generate()?;
            *slot = Some(grid.clone());
            return Ok(grid);
        }
        // Do not share temporaries until the same grid is requested twice.
        self.grids[self.victim] = Grid { key, values: None };
        self.victim = 1 - self.victim;
        generate()
    }

    pub fn trig(&mut self, name: &str, args: Vec<Data>) -> Result<Data> {
        if let [Data::Num(x)] = args.as_slice() {
            let n = x.data.len();
            if !x.single && (256..=65536).contains(&n) && x.data.capacity() <= 65536 {
                let slot = &mut self.trig[usize::from(name == "cos")];
                // This hint controls admission only. Avoid a COW copy for
                // changing grids. Every hit requires exact equality.
                let hint = [1, n / 2, n - 1].map(|i| x.data[i].re.to_bits());
                if slot.hint.replace(hint) == Some(hint) {
                    if let Some((old, result)) = &slot.entry {
                        if same(x, old) {
                            return Ok(result.clone());
                        }
                    }
                    let input = x.clone();
                    let result = value::call(name, args)?;
                    slot.entry = Some((input, result.clone()));
                    return Ok(result);
                }
            }
        }
        value::call(name, args)
    }

    pub(crate) fn cacheable_system(x: &Matrix, y: &Matrix) -> bool {
        (16..=256).contains(&x.rows)
            && x.rows == x.cols
            && !x.single
            && !y.single
            && y.rows == x.rows
            && x.data.capacity() <= 65536
            && (x.data.capacity() + y.data.capacity()).saturating_add(x.rows.saturating_mul(y.cols))
                <= 3 * 65536
    }
    pub(crate) fn division_warning(&self) -> Option<&'static str> {
        self.elimination.as_ref()?.1.warning(false)
    }

    pub fn binary(&mut self, a: Data, op: &str, b: Data) -> Result<Data> {
        if matches!(&a,Data::Num(m) if m.single) || matches!(&b,Data::Num(m) if m.single) {
            return a.binary(op, b);
        }
        // A parametric plot often scales the same time base for both axes.
        // Keep the actual result of division, never a reciprocal approximation.
        if matches!(op, "/" | "./") {
            if let (Data::Num(x), Data::Num(y)) = (&a, &b) {
                if y.data.len() == 1
                    && x.rows.min(x.cols) == 1
                    && x.data.shared()
                    && x.data.len() >= 256
                    && x.data.capacity() <= 65536
                {
                    let divisor = [y.data[0].re.to_bits(), y.data[0].im.to_bits()];
                    if let Some((old, den, result)) = &self.axis {
                        if divisor == *den
                            && std::ptr::eq(old.data.as_slice(), x.data.as_slice())
                            && (x.rows, x.cols, x.logical) == (old.rows, old.cols, old.logical)
                        {
                            return Ok(result.clone());
                        }
                    }
                    let input = x.clone();
                    let result = a.binary(op, b)?;
                    self.axis = Some((input, divisor, result.clone()));
                    return Ok(result);
                }
            }
        }
        // A shared product often feeds reshape, sin and then a decomposition.
        // Compare live COW snapshots, never addresses of released allocations.
        // Unique temporaries still take the in-place path.
        if op == ".*" {
            if let (Data::Num(x), Data::Num(y)) = (&a, &b) {
                if (256..=65536).contains(&x.data.len())
                    && (x.rows, x.cols) == (y.rows, y.cols)
                    && x.data.shared()
                    && y.data.shared()
                    && x.data.capacity() <= 65536
                    && y.data.capacity() <= 65536
                {
                    if let Some((left, right, result)) = &self.product {
                        let identical = |lhs: &Matrix, rhs: &Matrix| {
                            std::ptr::eq(lhs.data.as_slice(), rhs.data.as_slice())
                                && (lhs.rows, lhs.cols, lhs.logical)
                                    == (rhs.rows, rhs.cols, rhs.logical)
                        };
                        if identical(x, left) && identical(y, right) {
                            return Ok(result.clone());
                        }
                    }
                    let pair = (x.clone(), y.clone());
                    let result = a.binary(op, b)?;
                    self.product = Some((pair.0, pair.1, result.clone()));
                    return Ok(result);
                }
            }
        }
        if matches!(op, "*" | "^" | "\\") {
            if let (Data::Num(x), Data::Num(y)) = (&a, &b) {
                let width = if op == "^" { x.cols } else { y.cols };
                if x.rows.min(x.cols) >= 16
                    && (op != "*" || y.cols >= 8)
                    && (x.data.capacity() + y.data.capacity())
                        .saturating_add(x.rows.max(x.cols).saturating_mul(width))
                        <= 3 * 65536
                {
                    if let Some((kind, left, right, result)) = &mut self.dense {
                        if kind == op && same(y, right) {
                            // A certified refresh already checks all coefficients of
                            // the left input. A second comparison is costly for edits
                            // near the end. Identical live snapshots need neither.
                            if self.packed_right.is_some() {
                                if (x.rows, x.cols, x.logical)
                                    == (left.rows, left.cols, left.logical)
                                    && std::ptr::eq(x.data.as_slice(), left.data.as_slice())
                                {
                                    return Ok(result.clone());
                                }
                            } else if same(x, left) {
                                return Ok(result.clone());
                            }
                            if let ("*", Data::Num(previous)) = (op, &mut *result) {
                                self.column_panel = None;
                                previous.data.detach_cached(
                                    &mut self.retired_product,
                                    RETIRED_CAPACITY,
                                    false,
                                );
                                let refreshed = self.packed_right.as_ref().is_some_and(|rhs| {
                                    x.refresh_traced(left, rhs, previous, &mut self.row_panel)
                                });
                                if refreshed
                                    || x.refresh_product(left, y, previous, &mut self.packed_right)
                                {
                                    *left = x.clone();
                                    self.packed_left = None;
                                    return Ok(result.clone());
                                }
                            }
                        } else if kind == "*" && op == "*" {
                            self.row_panel = None;
                            if let Data::Num(previous) = &mut *result {
                                previous.data.detach_cached(
                                    &mut self.retired_product,
                                    RETIRED_CAPACITY,
                                    false,
                                );
                                if same(x, left) {
                                    if x.refresh_columns(
                                        right,
                                        y,
                                        previous,
                                        &mut self.packed_left,
                                        &mut self.column_panel,
                                    ) {
                                        *right = y.clone();
                                        self.packed_right = None;
                                        return Ok(result.clone());
                                    }
                                } else if x.refresh_both(
                                    left,
                                    right,
                                    y,
                                    previous,
                                    &mut self.packed_right,
                                    &mut self.packed_left,
                                ) {
                                    *left = x.clone();
                                    *right = y.clone();
                                    self.column_panel = None;
                                    return Ok(result.clone());
                                }
                            }
                        }
                    }
                    // Outgoing snapshots and panels are no longer needed.
                    // Release them before allocating the full-product buffers.
                    self.release_dense();
                    let pair = (x.clone(), y.clone());
                    let result = if op == "\\" && Self::cacheable_system(x, y) {
                        // Only the coefficient matrix determines pivot selection.
                        // A new RHS always runs both triangular substitutions.
                        if !self
                            .elimination
                            .as_ref()
                            .is_some_and(|(key, _)| same(key, x))
                        {
                            let factors = x.clone().factor()?;
                            self.elimination = Some((x.clone(), factors));
                        }
                        let (_, factors) =
                            self.elimination.as_ref().expect("factor just installed");
                        Data::Num(factors.apply(y.clone()))
                    } else {
                        a.binary(op, b)?
                    };
                    self.dense = Some((op.to_owned(), pair.0, pair.1, result.clone()));
                    return Ok(result);
                }
                // Large products can bypass admission entirely. Do not
                // strand the previous preparation alongside their storage.
                if op == "*" && x.rows.min(x.cols) >= 16 && y.cols >= 8 {
                    self.release_dense();
                }
            }
        }
        a.binary(op, b)
    }

    fn take_fft_output(&mut self, len: usize) -> Option<Matrix> {
        // A dropped result can be recycled immediately. A result still
        // bound in the workspace or aliased by the input must stay intact.
        let reusable = |m: &Matrix| !m.data.shared() && (len..=32768).contains(&m.data.capacity());
        if matches!(&self.fft, Some((_, _, Data::Num(m))) if reusable(m)) {
            if let Some((_, _, Data::Num(m))) = self.fft.take() {
                self.retired_fft = [None, None];
                return Some(m);
            }
        }
        if self.retired_fft[0].as_ref().is_some_and(reusable) {
            self.retired_fft[1] = None;
            return self.retired_fft[0].take();
        }
        self.retired_fft[1].take().filter(reusable)
    }

    pub fn transform(&mut self, name: &str, args: Vec<Data>) -> Result<Data> {
        if let [Data::Num(x)] = args.as_slice() {
            // Temporary operands can be transformed in place. Keep that path.
            if !x.single
                && (256..=65536).contains(&x.data.len())
                && x.data.capacity() <= 65536
                && x.data.shared()
            {
                let inverse = name == "ifft";
                if let Some((old_inverse, old, result)) = &self.fft {
                    if inverse == *old_inverse && same(x, old) {
                        return Ok(result.clone());
                    }
                }
                let input = x.clone();
                // The retired output may consume self.fft. Obtain the trace
                // against the previous transform's exact input before that.
                #[cfg(any(
                    target_arch = "aarch64",
                    target_arch = "x86_64",
                    target_arch = "wasm32"
                ))]
                let edits = self
                    .fft
                    .as_ref()
                    .and_then(|(_, old, _)| x.data.edits_since(&old.data));
                let spare = if x.rows.min(x.cols) == 1 && x.data.len() <= 32768 {
                    self.take_fft_output(x.data.len())
                } else {
                    None
                };
                #[cfg(any(
                    target_arch = "aarch64",
                    target_arch = "x86_64",
                    target_arch = "wasm32"
                ))]
                let output = self.fft_stages.vector(x, inverse, spare, edits);
                #[cfg(not(any(
                    target_arch = "aarch64",
                    target_arch = "x86_64",
                    target_arch = "wasm32"
                )))]
                let output = crate::fourier::vector(x, inverse, spare);
                let result = if let Some(output) = output {
                    Data::Num(output)
                } else {
                    value::call(name, args)?
                };
                // In "saved=answer; answer=fft(x)" two snapshots can be
                // alive until the workspace commits. Give the older one
                // another turn, without raising the retained capacity cap.
                if let Some((_, _, Data::Num(previous))) =
                    self.fft.replace((inverse, input, result.clone()))
                {
                    let capacity = previous.data.capacity();
                    let older = self.retired_fft[0].take().filter(|m| {
                        m.data.capacity() + capacity <= 32768
                            && m.data.capacity() >= previous.data.len()
                    });
                    self.retired_fft = [(capacity <= 32768).then_some(previous), older];
                }
                return Ok(result);
            }
        }
        value::call(name, args)
    }
}

#[cfg(test)]
mod rebuilt;
#[cfg(test)]
mod recycle064;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_recycles_after_two_live_snapshots_and_preserves_a_saved_alias() {
        for n in [997, 2048, 4096, 16385] {
            let mut s = crate::Session::default();
            s.run(&format!(
                "x=sin(1:{n}); answer=fft(x); keep=answer; saved=answer;"
            ))
            .unwrap();
            let answer = |s: &crate::Session| s.vars["answer"].clone().matrix().unwrap();
            let saved = answer(&s);
            let before = saved.data.to_vec();
            let mut addresses = vec![];
            for pass in 1..=7 {
                let prev = answer(&s);
                s.run(&format!("saved=answer; x(1)={pass}; answer=fft(x);"))
                    .unwrap();
                let out = answer(&s);
                assert_ne!(out.data.as_ptr(), prev.data.as_ptr());
                assert_ne!(out.data.as_ptr(), saved.data.as_ptr());
                assert!(same(&prev, &s.vars["saved"].clone().matrix().unwrap()));
                let expected = crate::fourier::transform("fft", vec![s.vars["x"].clone()])
                    .unwrap()
                    .matrix()
                    .unwrap();
                assert!(same(&out, &expected));
                let size = s
                    .cache
                    .retired_fft
                    .iter()
                    .flatten()
                    .map(|m| m.data.capacity())
                    .sum::<usize>();
                assert!(size <= 32768);
                if n <= 16384 && pass > 3 {
                    assert_eq!(out.data.as_ptr(), addresses[pass - 4]);
                }
                addresses.push(out.data.as_ptr());
            }
            assert_eq!(saved.data.as_slice(), before);
        }
    }

    #[test]
    fn indexed_assignments_preserve_rhs_order_and_rollback() {
        let mut session = crate::Session::default();
        session.run("x=[1 2 3]; a=x; L=false(1,3);").unwrap();
        let reply = session.run("x([3 2 1])=x; x(x(2))=f(x(end)); L([1 2 2])=[7 4 0]; x(1)=x(2)+1\nfunction z=f(v),z=v+5;end").unwrap();
        assert!(reply["text"].as_str().unwrap().starts_with("x =\n"));
        let values = |s: &crate::Session, id: &str| {
            s.vars[id]
                .clone()
                .matrix()
                .unwrap()
                .data
                .iter()
                .map(|z| z.re)
                .collect::<Vec<_>>()
        };
        assert_eq!(values(&session, "a"), [1., 2., 3.]);
        assert_eq!(values(&session, "x"), [7., 6., 1.]);
        assert_eq!(values(&session, "L"), [1., 0., 0.]);
        for invalid in [
            "x(1)=0; x(2:3)=[1 2 3];",
            "x(4)=8; x(0)=1;",
            "x(1)=unknown_variable;",
        ] {
            assert!(session.run(invalid).is_err(), "{invalid}");
            assert_eq!(values(&session, "x"), [7., 6., 1.]);
        }
        // A write beyond the end grows the vector, but a read still fails.
        assert!(session.run("z=x(4);").is_err());
        session.run("x(4)=8;").unwrap();
        assert_eq!(values(&session, "x"), [7., 6., 1., 8.]);
        assert_eq!(values(&session, "a"), [1., 2., 3.]);
    }

    #[test]
    fn indexed_assignments_record_all_scattered_rows_and_protect_failed_products() {
        let mut session = crate::Session::default();
        let matrix = |s: &crate::Session, key: &str| s.vars[key].clone().matrix().unwrap();
        session
            .run(
                "A=reshape(sin(1:16384),128,128); B=reshape(cos(1:16384),128,128); C=A*B; saved=C;",
            )
            .unwrap();
        let saved = matrix(&session, "C");
        for count in [1, 24, 32, 24] {
            let before = matrix(&session, "A");
            let mut code = String::new();
            for i in 0..count {
                let (r, c) = (128 * i / count + 1, (i * 31) % 128 + 1);
                code += &format!("A({r},{c})=A({r},{c})+1;");
            }
            session.run(&(code + "C=A*B;")).unwrap();
            let a = matrix(&session, "A");
            assert_eq!(a.data.edits_since(&before.data).unwrap().len(), count);
            assert!(session.cache.packed_right.is_some());
            let full = a.binary("*", matrix(&session, "B")).unwrap();
            assert!(same(&matrix(&session, "C"), &full));
            assert!(same(&matrix(&session, "saved"), &saved));
        }
        assert!(session.run("A(1)=123; C=A*B; A(0)=8;").is_err());
        session.run("A(end)=0; C=A*B;").unwrap();
        let full = matrix(&session, "A")
            .binary("*", matrix(&session, "B"))
            .unwrap();
        assert!(same(&matrix(&session, "C"), &full));
        session.run("A(2)=1i; C=A*B;").unwrap();
        assert!(session.cache.packed_right.is_none());
        let full = matrix(&session, "A")
            .binary("*", matrix(&session, "B"))
            .unwrap();
        assert!(same(&matrix(&session, "C"), &full));
    }

    #[test]
    fn long_product_session_bounds_preparations_and_detaches_only_live_aliases() {
        let mut a = Matrix::new(128, 128, |i, j| ((i * 13 + j) as f64).sin()).unwrap();
        let mut b = Matrix::new(128, 128, |i, j| ((i + j * 7) as f64).cos()).unwrap();
        let mut cache = Cache::default();
        let compute = |c: &mut Cache, x: &Matrix, y: &Matrix| {
            c.binary(Data::Num(x.clone()), "*", Data::Num(y.clone()))
                .unwrap()
                .matrix()
                .unwrap()
        };
        let mut previous = compute(&mut cache, &a, &b);
        let mut detaches = 0;
        let mut reused = 0;
        for pass in 1usize..=256 {
            let (rows, columns, expected_bytes) = match pass {
                97..=128 => (3, 3, 256 * 1024),
                129..=160 => (48, 16, 0),
                _ => (32, 16, 128 * 1024),
            };
            for i in 0..rows {
                a.data[(i * 37 + pass) % 128 + 127 * 128].re += 0.125;
            }
            for j in 0..columns {
                b.data[127 + 128 * ((j * 13 + pass) % 128)].re -= 0.25;
            }
            let address = previous.data.as_ptr();
            let keep = pass.is_multiple_of(16);
            let alias = keep.then_some(previous);
            let saved = alias.as_ref().map(|m| m.data.to_vec());
            previous = compute(&mut cache, &a, &b);
            assert!(same(&previous, &a.clone().binary("*", b.clone()).unwrap()));
            let bytes: usize = [&cache.packed_left, &cache.packed_right]
                .into_iter()
                .filter_map(|m| m.as_ref())
                .map(|m| m.data.as_vec().capacity() * std::mem::size_of::<f64>())
                .sum();
            assert_eq!(bytes, expected_bytes, "pass {pass}");
            if let Some(alias) = alias {
                assert_eq!(alias.data.as_slice(), saved.unwrap());
            }
            if expected_bytes > 0 {
                if keep {
                    assert_ne!(previous.data.as_ptr(), address);
                    detaches += 1;
                } else {
                    assert_eq!(previous.data.as_ptr(), address);
                    reused += 1;
                }
            }
        }
        assert_eq!((detaches, reused), (14, 210));
    }

    #[test]
    fn broad_edits_stream_left_and_release_both_panels_on_dense_fallback() {
        let compute = |c: &mut Cache, x: &Matrix, y: &Matrix| {
            let actual = c
                .binary(Data::Num(x.clone()), "*", Data::Num(y.clone()))
                .unwrap()
                .matrix()
                .unwrap();
            assert!(same(&actual, &x.clone().binary("*", y.clone()).unwrap()));
            actual
        };
        for (m, k, n) in [(128, 128, 128), (136, 128, 80), (192, 96, 64)] {
            let mut a = Matrix::new(m, k, |i, j| ((i * 13 + j) as f64).sin()).unwrap();
            let mut b = Matrix::new(k, n, |i, j| ((i + j * 7) as f64).cos()).unwrap();
            let mut cache = Cache::default();
            let saved = compute(&mut cache, &a, &b);
            let original = a.clone().binary("*", b.clone()).unwrap();
            for count in [3, 16, 16, 8, 9] {
                for i in 0..32 {
                    a.data[m * k - 1 - (i * 37) % m].re += 0.125;
                }
                for j in 0..count {
                    b.data[k * (n - j) - 1].re -= 0.25;
                }
                compute(&mut cache, &a, &b);
                assert_eq!(cache.packed_left.is_some(), count <= 8);
                let right = cache.packed_right.as_ref().unwrap();
                assert_eq!(
                    right.as_slice(),
                    b.data.iter().map(|z| z.re).collect::<Vec<_>>()
                );
            }
            for i in 0..48 {
                a.data[3 * i % m].re -= 0.25;
            }
            compute(&mut cache, &a, &b);
            assert!(cache.packed_left.is_none() && cache.packed_right.is_none());
            assert!(same(&original, &saved));
            a.data[0].re += 1.;
            compute(&mut cache, &a, &b);
            assert!(cache.packed_right.is_some());
            // A short logical view can retain a much larger allocation.
            a.data.reserve(3 * 65536);
            compute(&mut cache, &a, &b);
            assert!(cache.dense.is_none());
            assert!(cache.packed_left.is_none() && cache.packed_right.is_none());
        }
    }

    #[test]
    fn fft_recycles_dropped_output_across_lengths_without_mutating_live_aliases() {
        let mut cache = Cache::default();
        let mut compute = |x: &Matrix| {
            let y = cache
                .transform("fft", vec![Data::Num(x.clone())])
                .unwrap()
                .matrix()
                .unwrap();
            let expected = crate::fourier::transform("fft", vec![Data::Num(x.clone())])
                .unwrap()
                .matrix()
                .unwrap();
            assert!(same(&y, &expected));
            y
        };
        let mut input = Matrix::new(1, 4096, |_, i| (i as f64 / 31.).cos()).unwrap();
        let first = compute(&input);
        let addr = first.data.as_ptr();
        drop(first);
        for n in [4096, 2048, 4096] {
            input.cols = n;
            input.data.resize(n, crate::matrix::Z::default());
            input.data[0].re += 0.125;
            let out = compute(&input);
            assert_eq!(out.data.as_ptr(), addr);
        }
        let alias = compute(&input);
        let saved = alias.data.to_vec();
        input.data[4095].im = 2.;
        let second = compute(&input);
        assert_ne!(second.data.as_ptr(), addr);
        input.data[0].im = -4.;
        let third = compute(&input);
        assert_ne!(third.data.as_ptr(), addr);
        assert_ne!(third.data.as_ptr(), second.data.as_ptr());
        assert_eq!(alias.data.as_slice(), saved);
        // A previous spectrum can itself be the new input.
        let snapshot = second.data.to_vec();
        compute(&second);
        assert_eq!(second.data.as_slice(), snapshot);
    }

    #[test]
    fn paired_panels_track_scattered_edits_and_reject_over_budget() {
        let mut a = Matrix::new(128, 96, |i, j| ((i * 13 + j) as f64).sin()).unwrap();
        let mut b = Matrix::new(96, 80, |i, j| ((i + j * 7) as f64).cos()).unwrap();
        let mut cache = Cache::default();
        let compute = |c: &mut Cache, x: &Matrix, y: &Matrix| {
            let actual = c
                .binary(Data::Num(x.clone()), "*", Data::Num(y.clone()))
                .unwrap()
                .matrix()
                .unwrap();
            assert!(same(&actual, &x.clone().binary("*", y.clone()).unwrap()));
            actual
        };
        let original = a.clone().binary("*", b.clone()).unwrap();
        let alias = compute(&mut cache, &a, &b);
        let mut addr = None;
        for (rows, cols) in [(24, 12), (32, 16), (1, 1), (12, 9)] {
            for i in 0..rows {
                a.data[128 * 95 + (37 * i) % 128].re += 0.125;
            }
            for j in 0..cols {
                b.data[95 + (79 - 4 * j) * 96].re -= 0.5;
            }
            compute(&mut cache, &a, &b);
            let prepared = cache.packed_left.as_ref().unwrap();
            assert_eq!(
                prepared.as_slice(),
                a.data.iter().map(|z| z.re).collect::<Vec<_>>()
            );
            assert_eq!(*addr.get_or_insert(prepared.as_ptr()), prepared.as_ptr());
            assert!(cache.packed_right.is_some());
        }
        a.data[0].re += 1.;
        for j in 0..17 {
            b.data[j * 96].re += 1.;
        }
        compute(&mut cache, &a, &b);
        assert!(cache.packed_left.is_none() && cache.packed_right.is_none());
        for j in 0..16 {
            b.data[j * 96].re += 1.;
        }
        compute(&mut cache, &a, &b);
        assert!(cache.packed_left.is_some() && cache.packed_right.is_none());
        for i in 0..33 {
            a.data[(37 * i) % 128].re += 1.;
        }
        b.data[0].re += 1.;
        compute(&mut cache, &a, &b);
        assert!(cache.packed_left.is_none() && cache.packed_right.is_none());
        assert!(same(&alias, &original));
    }

    #[test]
    fn paired_edits_preserve_verified_rhs_even_on_rejection() {
        let mut a = Matrix::new(160, 96, |i, j| ((i * 13 + j) as f64).sin()).unwrap();
        let mut b = Matrix::new(96, 80, |i, j| ((i + j * 7) as f64).cos()).unwrap();
        let mut cache = Cache::default();
        let compute = |c: &mut Cache, x: &Matrix, y: &Matrix| {
            c.binary(Data::Num(x.clone()), "*", Data::Num(y.clone()))
                .unwrap()
                .matrix()
                .unwrap()
        };
        let saved = compute(&mut cache, &a, &b);
        let original = a.clone().binary("*", b.clone()).unwrap();
        let mut addr = None;
        for count in [1, 3, 4, 5, 8, 2] {
            a.data[159 + 95 * 160].re -= 1.;
            for j in 0..count {
                b.data[95 + (79 - 7 * j) * 96].re += 0.125;
            }
            let result = compute(&mut cache, &a, &b);
            assert!(same(&result, &a.clone().binary("*", b.clone()).unwrap()));
            let rhs = cache.packed_right.as_ref().unwrap();
            assert_eq!(
                rhs.as_slice(),
                b.data.iter().map(|z| z.re).collect::<Vec<_>>()
            );
            assert_eq!(*addr.get_or_insert(rhs.as_ptr()), rhs.as_ptr());
            let mut invalid = a.clone();
            invalid.data[159 + 95 * 160].im = 2.;
            let mut proposed = b.clone();
            proposed.data[0].re = -1.;
            let mut out = result.clone();
            let before = cache.packed_right.clone();
            let before_left = cache.packed_left.clone();
            assert!(!invalid.refresh_both(
                &a,
                &b,
                &proposed,
                &mut out,
                &mut cache.packed_right,
                &mut cache.packed_left
            ));
            assert!(same(&out, &result));
            assert_eq!(before, cache.packed_right);
            assert_eq!(before_left, cache.packed_left);
            proposed.data[0].re = f64::NAN;
            assert!(!a.refresh_both(
                &a,
                &b,
                &proposed,
                &mut out,
                &mut cache.packed_right,
                &mut cache.packed_left
            ));
            assert!(same(&out, &result));
            assert_eq!(before, cache.packed_right);
            assert_eq!(before_left, cache.packed_left);
        }
        assert!(same(&saved, &original));
    }

    #[test]
    fn prepared_left_is_invalidated_by_row_edits_and_nonfinite_columns() {
        let mut a = Matrix::new(96, 128, |i, j| ((i + j * 7) as f64).sin()).unwrap();
        let mut b = Matrix::new(128, 80, |i, j| ((i * 13 + j) as f64).cos()).unwrap();
        let mut cache = Cache::default();
        let check = |cache: &mut Cache, x: &Matrix, y: &Matrix| {
            let got = cache
                .binary(Data::Num(x.clone()), "*", Data::Num(y.clone()))
                .unwrap()
                .matrix()
                .unwrap();
            assert!(same(&got, &x.clone().binary("*", y.clone()).unwrap()));
        };
        check(&mut cache, &a, &b);
        b.data[0].re += 0.5;
        check(&mut cache, &a, &b);
        let ptr = cache.packed_left.as_ref().unwrap().as_ptr();
        b.data[128 * 79 + 127].re -= 0.5;
        check(&mut cache, &a, &b);
        assert_eq!(cache.packed_left.as_ref().unwrap().as_ptr(), ptr);
        a.data[95].re += 1.;
        check(&mut cache, &a, &b);
        assert!(cache.packed_left.is_none());
        for v in [f64::INFINITY, f64::NAN] {
            b.data[1].re += 1.;
            check(&mut cache, &a, &b);
            assert!(cache.packed_left.is_some() && cache.packed_right.is_none());
            let mut bad = b.clone();
            bad.data[127].re = v;
            check(&mut cache, &a, &bad);
            assert!(cache.packed_left.is_none());
            check(&mut cache, &a, &b);
        }
    }

    #[test]
    fn simultaneous_edits_recompute_intersections_and_reject_invalid_snapshots() {
        let mut a = Matrix::new(136, 72, |i, j| ((i + j * 7) as f64).sin()).unwrap();
        let mut b = Matrix::new(72, 80, |i, j| ((i * 13 + j) as f64).cos()).unwrap();
        let mut cache = Cache::default();
        let check = |cache: &mut Cache, x: &Matrix, y: &Matrix| {
            let actual = cache
                .binary(Data::Num(x.clone()), "*", Data::Num(y.clone()))
                .unwrap()
                .matrix()
                .unwrap();
            assert!(same(&actual, &x.clone().binary("*", y.clone()).unwrap()));
            actual
        };
        let original = check(&mut cache, &a, &b);
        let saved = a.clone().binary("*", b.clone()).unwrap();
        for edits in [16, 9, 3, 1] {
            for i in 0..edits {
                a.data[136 * 71 + 8 * i].re -= 0.125;
            }
            b.data[72 * 79 + 71].re += 0.75;
            check(&mut cache, &a, &b);
            assert!(cache.packed_right.is_some());
            a.data[135].re += 1.;
            check(&mut cache, &a, &b);
        }
        for invalid in [f64::INFINITY, f64::NAN] {
            let mut bad = a.clone();
            bad.data[134].re = invalid;
            b.data[0].re += 0.5;
            check(&mut cache, &bad, &b);
            assert!(cache.packed_right.is_none());
            check(&mut cache, &a, &b);
        }
        a.data[0].im = 2.;
        b.data[1].re += 2.;
        check(&mut cache, &a, &b);
        let reshaped = Matrix::new(64, 72, |i, j| a.get(i, j)).unwrap();
        check(&mut cache, &reshaped, &b);
        assert!(same(&original, &saved));
    }

    #[test]
    fn dense_edits_recompute_complete_dot_products_and_preserve_aliases() {
        let mut cache = Cache::default();
        let mut x = Matrix::new(96, 73, |i, j| ((i + j * 13) as f64).sin()).unwrap();
        let mut y = Matrix::new(73, 83, |i, j| ((i * 11 + j) as f64).cos()).unwrap();
        let mut call = |a: &Matrix, b: &Matrix| {
            cache
                .binary(Data::Num(a.clone()), "*", Data::Num(b.clone()))
                .unwrap()
                .matrix()
                .unwrap()
        };
        let saved = call(&x, &y);
        let expected = x.clone().binary("*", y.clone()).unwrap();
        for i in [95, 4, 33, 39] {
            x.data[96 * 13 + i].re -= 0.125;
        }
        let mut partial = expected.clone();
        let original = Matrix::new(96, 73, |i, j| ((i + j * 13) as f64).sin()).unwrap();
        assert!(x.refresh_product(&original, &y, &mut partial, &mut None));
        assert!(same(&partial, &x.clone().binary("*", y.clone()).unwrap()));
        assert!(same(&partial, &call(&x, &y)));
        for i in [0, 15, 16, 70, 95] {
            x.data[96 * 37 + i].re += 0.71;
            let actual = call(&x, &y);
            assert!(same(&actual, &x.clone().binary("*", y.clone()).unwrap()));
            assert!(same(&saved, &expected));
        }
        x.data[1].re = 7.;
        x.data[88].re = 4.;
        assert!(same(
            &call(&x, &y),
            &x.clone().binary("*", y.clone()).unwrap()
        ));
        y.data[43].re = -8.;
        assert!(same(
            &call(&x, &y),
            &x.clone().binary("*", y.clone()).unwrap()
        ));
        x.data[34].im = 1.;
        assert!(same(&call(&x, &y), &x.clone().binary("*", y).unwrap()));
    }
    #[test]
    fn sparse_edits_on_either_side_preserve_snapshots_and_reset_packed_rhs() {
        let mut x = Matrix::new(96, 72, |i, j| ((i + j * 7) as f64).sin()).unwrap();
        let mut y = Matrix::new(72, 64, |i, j| ((i * 13 + j) as f64).cos()).unwrap();
        let mut cache = Cache::default();
        let mut check = |x: &Matrix, y: &Matrix| {
            let actual = cache
                .binary(Data::Num(x.clone()), "*", Data::Num(y.clone()))
                .unwrap()
                .matrix()
                .unwrap();
            assert!(same(&actual, &x.clone().binary("*", y.clone()).unwrap()));
            actual
        };
        let first = check(&x, &y);
        let saved = x.clone().binary("*", y.clone()).unwrap();
        let old = x.clone();
        for i in [0, 9, 23, 31, 48, 64, 80, 95] {
            x.data[71 * 96 + i].re += 0.5;
        }
        let mut partial = first.clone();
        let mut packed = None;
        assert!(x.refresh_product(&old, &y, &mut partial, &mut packed));
        assert!(same(&partial, &check(&x, &y)));
        let copy = Matrix::new(96, 72, |i, j| x.get(i, j)).unwrap();
        assert!(copy.refresh_product(&x, &y, &mut partial, &mut packed));
        let old_y = y.clone();
        for j in [0, 7, 9, 15, 21, 33, 54, 63] {
            y.data[72 * j + 71].re -= 0.75;
        }
        assert!(x.refresh_columns(&old_y, &y, &mut partial, &mut None, &mut None));
        assert!(same(&partial, &check(&x, &y)));
        x.data[95].re += 1.;
        check(&x, &y);
        assert!(same(&first, &saved));
        let prev = y.clone();
        y.data[7].im = 0.125;
        let before = partial.clone();
        assert!(!x.refresh_columns(&prev, &y, &mut partial, &mut None, &mut None));
        assert!(same(&partial, &before));
        check(&x, &y);
    }

    #[test]
    fn shared_axis_keeps_division_and_detaches_writers() {
        let mut cache = Cache::default();
        let mut x = Matrix::new(1, 512, |_, j| j as f64).unwrap();
        let mut divide = |m: &Matrix, d: f64| {
            cache
                .binary(Data::Num(m.clone()), "/", Data::scalar(d))
                .unwrap()
                .matrix()
                .unwrap()
        };
        let mut a = divide(&x, 10.);
        assert_eq!(a.data.as_ptr(), divide(&x, 10.).data.as_ptr());
        a.data[3].re = 100.;
        assert_eq!(divide(&x, 10.).data[3].re, 0.3);
        assert_eq!(divide(&x, 20.).data[3].re, 0.15);
        x.data[3].re = 50.;
        assert_eq!(divide(&x, 20.).data[3].re, 2.5);
        std::mem::swap(&mut x.rows, &mut x.cols);
        assert_eq!(divide(&x, 20.).rows, 512);
    }

    #[test]
    fn matching_surface_samples_are_not_a_cache_key() {
        let mut cache = Cache::default();
        let mut x = Matrix::new(16, 16, |i, j| (i + j) as f64).unwrap();
        let mut sin = |m: &Matrix| {
            cache
                .trig("sin", vec![Data::Num(m.clone())])
                .unwrap()
                .matrix()
                .unwrap()
        };
        sin(&x);
        let a = sin(&x);
        assert_eq!(a.data.as_ptr(), sin(&x).data.as_ptr());
        x.data[19].re = 0.;
        assert_ne!(a.data[19], sin(&x).data[19]);
    }
    #[test]
    fn pivot_reuse_tracks_matrix_contents_and_multiple_complex_rhs() {
        use crate::matrix::Z;
        let mut cache = Cache::default();
        let mut a = Matrix::new(19, 19, |i, j| {
            Z::new(
                if i == (j + 7) % 19 {
                    20.
                } else {
                    ((i + j) as f64).sin()
                },
                (i * j) as f64 / 500.,
            )
        })
        .unwrap();
        for step in 0..5 {
            if step == 2 {
                a.data[123].re += 3.;
            }
            let x = Matrix::new(19, step + 1, |i, j| {
                Z::new((i + j + step) as f64, j as f64 - 1.)
            })
            .unwrap();
            let b = a.clone().binary("*", x.clone()).unwrap();
            let actual = cache
                .binary(Data::Num(a.clone()), "\\", Data::Num(b))
                .unwrap()
                .matrix()
                .unwrap();
            assert_eq!(actual.cols, x.cols);
            assert!(actual
                .data
                .iter()
                .zip(&x.data)
                .all(|(u, v)| (*u - *v).norm() < 1e-11));
            assert!(same(&cache.elimination.as_ref().unwrap().0, &a));
        }
        let zero = Matrix::new(19, 19, |_, _| 0.).unwrap();
        assert!(cache
            .binary(Data::Num(zero), "\\", Data::Num(a.clone()))
            .is_err());
        assert!(same(&cache.elimination.as_ref().unwrap().0, &a));
    }
    #[test]
    fn grids_share_storage_after_admission_but_not_mutations() {
        let mut cache = Cache::default();
        let first = cache.grid(4., -0.5, 256).unwrap();
        let mut second = cache.grid(4., -0.5, 256).unwrap();
        cache.grid(1., 1., 512).unwrap();
        let third = cache.grid(4., -0.5, 256).unwrap();
        assert_ne!(first.data.as_ptr(), second.data.as_ptr());
        assert_eq!(second.data.as_ptr(), third.data.as_ptr());
        second.data[0].re = 99.;
        assert!(same(&first, &cache.grid(4., -0.5, 256).unwrap()));
        for (start, step, n) in [(5., -0.5, 256), (4., 0.5, 256), (4., -0.5, 257)] {
            assert!(!same(&first, &cache.grid(start, step, n).unwrap()));
        }
        assert!(!cache.grid(1., 1., 255).unwrap().data.shared());
    }

    #[test]
    fn product_hit_requires_both_snapshots_and_shape() {
        let mut cache = Cache::default();
        let mut x = Matrix::new(1, 256, |_, j| j as f64).unwrap();
        let mut y = Matrix::new(1, 256, |_, _| 2.).unwrap();
        let mut mul = |l: &Matrix, r: &Matrix| {
            cache
                .binary(Data::Num(l.clone()), ".*", Data::Num(r.clone()))
                .unwrap()
                .matrix()
                .unwrap()
        };
        let mut first = mul(&x, &y);
        assert_eq!(mul(&x, &y).data.as_ptr(), first.data.as_ptr());
        first.data[19].re = -1.;
        assert_eq!(mul(&x, &y).data[19].re, 38.);
        y.data[19].re = 3.;
        assert_eq!(mul(&x, &y).data[19].re, 57.);
        x.data[19].re = -5.;
        assert_eq!(mul(&x, &y).data[19].re, -15.);
        x.rows = 16;
        x.cols = 16;
        y.rows = 16;
        y.cols = 16;
        assert_eq!(mul(&x, &y).rows, 16);
    }

    #[test]
    fn classification_is_invalidated_only_for_the_detached_writer() {
        let a = Matrix::new(1, 512, |_, i| i as f64).unwrap();
        let mut b = a.clone();
        assert!(!a.complex());
        b.data[333].im = 2.;
        assert!(b.complex() && !a.complex());
        let c = b.clone();
        b.data.truncate(128);
        assert!(!b.complex() && c.complex());
    }

    #[test]
    fn signed_zero_and_shape_are_part_of_the_key() {
        let m = Matrix::new(1, 2, |_, _| 0.0).unwrap();
        let mut n = m.clone();
        assert!(same(&m, &n));
        n.data[1].im = -0.;
        assert!(!same(&m, &n));
        n.data[1].im = 0.;
        n.rows = 2;
        n.cols = 1;
        assert!(!same(&m, &n));

        let large = Matrix::new(1, 4096, |_, _| 0.).unwrap();
        let mut edited = large.clone();
        edited
            .data
            .assign(&[4095], &[crate::matrix::Z::new(0., -0.)], false);
        assert!(!same(&edited, &large));
        edited
            .data
            .assign(&[4095], &[crate::matrix::Z::from(0.)], false);
        assert!(same(&edited, &large));
        edited.data[0].re = -0.;
        assert!(!same(&edited, &large));
    }
}
