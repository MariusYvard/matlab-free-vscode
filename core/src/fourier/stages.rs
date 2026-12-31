//! Partial refresh for the last radix-4 stages of a NEON or SIMD128 transform.
//! A branch is the FFT of x[4j+r], followed by multiplication by W^(rk).
//! Recompute a changed branch from its samples, never by adding a spectral
//! delta. This preserves the rounding of the full transform on every edit.
use super::{vector, vector_using, Matrix};
use super::{with_plan, Z};

#[derive(Default)]
pub(crate) struct Stages {
    // At most one length per session. A box keeps idle sessions compact.
    radix: Option<Box<Radix4>>,
    // On repeated writes to one branch retain the next level of just
    // that branch. The other three do not need additional storage.
    inner: Option<(usize, Box<Radix4>)>,
    #[cfg(any(target_arch = "wasm32", target_arch = "aarch64"))]
    odd: Option<Box<super::incremental::Stages>>,
    ready: bool,
    disabled: bool,
}

impl Stages {
    // Called on every replacement of the session's cached FFT. The caller
    // certifies positions relative to that cache entry, not an array name.
    pub(crate) fn vector(
        &mut self,
        input: &Matrix,
        inverse: bool,
        spare: Option<Matrix>,
        edits: Option<&[u16]>,
    ) -> Option<Matrix> {
        // Also invalidate on a real packed FFT, unsupported shape, inverse
        // or missing trace. Only a completed complex refresh rearms it.
        let valid = std::mem::take(&mut self.ready);
        let n = input.data.len();
        #[cfg(any(target_arch = "wasm32", target_arch = "aarch64"))]
        {
            if !n.is_multiple_of(2) {
                self.radix = None;
                self.inner = None;
                return self
                    .odd
                    .get_or_insert_with(Default::default)
                    .vector(input, inverse, spare, edits);
            }
            self.odd = None;
            if cfg!(target_arch = "wasm32") && !cfg!(target_feature = "simd128") {
                return vector(input, inverse, spare);
            }
        }
        if self.disabled || inverse || !(1024..=8192).contains(&n) || !n.is_power_of_two() {
            return vector(input, inverse, spare);
        }
        let mask = edits
            .unwrap_or_default()
            .iter()
            .fold(0u8, |bits, i| bits | (1 << (i % 4)));
        if mask == 0 || mask.count_ones() > 2 {
            return vector(input, inverse, spare);
        }
        vector_using(input, false, spare, |src, dst| {
            let same_len = self.radix.as_ref().is_some_and(|r| r.len() == n);
            if !same_len {
                self.inner = None;
                self.radix = Some(Box::new(Radix4::new(n)));
            }
            let radix = self.radix.as_mut().unwrap();
            let reuse = valid && same_len;
            if !reuse && (2048..=4096).contains(&n) {
                let inner = self
                    .inner
                    .get_or_insert_with(|| (0, Box::new(Radix4::new(n / 4))));
                inner.0 = mask.trailing_zeros() as usize;
            }
            let finite = radix.refresh(
                src,
                dst,
                if reuse { mask } else { 15 },
                self.inner.as_mut(),
                edits.filter(|_| reuse),
            );
            if reuse && finite {
                radix.emit(dst);
                self.ready = true;
                return;
            }
            // Return the ordinary full transform on admission. Require an
            // exact match before reusing the decomposition. A different
            // planner, CPU dispatch or twiddle rounding disables this cache.
            with_plan(n, false, |plan| plan.read_into(src, dst));
            if finite {
                self.ready = radix.matches(dst);
                self.disabled = !self.ready;
            }
        })
    }
}

// Seven quarters of n complex values, at most 224 KiB. A second level
// at n<=4096 uses at most 28 KiB plus 4 KiB of samples. No binding, alias,
// or user-visible output is retained by this session-local cache.
pub(super) struct Radix4 {
    branches: [Box<[Z]>; 4],
    phases: [Box<[Z]>; 3],
    // Only the most recently edited inner lane (at most 4 KiB).
    gathered: Option<(usize, Box<[Z]>)>,
}

impl Radix4 {
    pub(super) fn new(n: usize) -> Self {
        let q = n / 4;
        let phase = -std::f64::consts::TAU / n as f64;
        let phases = std::array::from_fn(|r| {
            (0..q)
                .map(|k| {
                    let angle = phase * ((r + 1) * k) as f64;
                    Z::new(angle.cos(), angle.sin())
                })
                .collect()
        });
        Self {
            branches: std::array::from_fn(|_| vec![Z::default(); q].into_boxed_slice()),
            phases,
            gathered: None,
        }
    }

    fn len(&self) -> usize {
        self.branches[0].len() * 4
    }

    pub(super) fn update(&mut self, src: &[Z], dst: &mut [Z], mask: u8) -> bool {
        self.strided::<4, true>(src, dst, mask, 0)
    }

    pub(super) fn refresh(
        &mut self,
        src: &[Z],
        dst: &mut [Z],
        mut mask: u8,
        inner: Option<&mut (usize, Box<Radix4>)>,
        edits: Option<&[u16]>,
    ) -> bool {
        // Every unchanged sample was certified on admission. Validate the
        // complete edit list before touching either level, including edits
        // outside the cached child branch. A failed check drops readiness.
        if let Some(indices) = edits {
            let limit = f64::MAX / (4 * src.len()) as f64;
            if !indices.iter().all(|&i| {
                let z = src[usize::from(i)];
                z.re.abs() < limit && z.im.abs() < limit
            }) {
                return false;
            }
        }
        if let Some((branch, child)) = inner {
            let r = *branch;
            if mask & (1 << r) != 0 {
                let submask = edits.map_or(15, |indices| {
                    indices
                        .iter()
                        .copied()
                        .filter(|&i| usize::from(i) % 4 == r)
                        .fold(0u8, |bits, i| bits | (1 << ((i / 4) % 4)))
                });
                let finite = if let Some(indices) = edits {
                    child.inner_update(src, dst, submask, r, indices)
                } else {
                    child.gathered = None;
                    child.strided::<16, true>(src, dst, submask, r)
                };
                if !finite {
                    return false;
                }
                child.emit(&mut self.branches[r]);
                if r > 0 {
                    Self::rotate(&mut self.branches[r], &self.phases[r - 1]);
                }
                mask &= !(1 << r);
            }
        }
        mask == 0
            || if edits.is_some() {
                self.strided::<4, false>(src, dst, mask, 0)
            } else {
                self.update(src, dst, mask)
            }
    }

    // A second-level butterfly reads every sixteenth complex sample.
    // Repeated edits to the same lane can patch that immutable FFT input
    // directly. Never update a spectrum by adding rounded deltas.
    fn inner_update(
        &mut self,
        src: &[Z],
        dst: &mut [Z],
        mask: u8,
        offset: usize,
        edits: &[u16],
    ) -> bool {
        if mask.count_ones() != 1 {
            self.gathered = None;
            return self.strided::<16, false>(src, dst, mask, offset);
        }
        let r = mask.trailing_zeros() as usize;
        let start = offset + 4 * r;
        let q = self.len() / 4;
        let (previous, lane) = self
            .gathered
            .get_or_insert_with(|| (usize::MAX, vec![Z::default(); q].into_boxed_slice()));
        if *previous == start {
            for &index in edits {
                let i = usize::from(index);
                if i % 16 == start {
                    lane[i / 16] = src[i];
                }
            }
        } else {
            for (to, samples) in lane.iter_mut().zip(src.as_chunks::<16>().0) {
                *to = samples[start];
            }
            *previous = start;
        }
        let output = &mut self.branches[r];
        with_plan(q, false, |plan| plan.read_into(lane, output));
        if r > 0 {
            Self::rotate(output, &self.phases[r - 1]);
        }
        true
    }

    fn strided<const STEP: usize, const CHECK: bool>(
        &mut self,
        src: &[Z],
        dst: &mut [Z],
        mask: u8,
        offset: usize,
    ) -> bool {
        let q = self.len() / 4;
        // The output is still private. Use its first quarter for gathering.
        let lane = &mut dst[..q];
        let limit = f64::MAX / (4 * src.len()) as f64;
        let mut finite = true;
        with_plan(q, false, |plan| {
            for (r, spectrum) in self.branches.iter_mut().enumerate() {
                if mask & (1 << r) == 0 {
                    continue;
                }
                for (to, samples) in lane.iter_mut().zip(src.as_chunks::<STEP>().0) {
                    let z = samples[offset + r * (STEP / 4)];
                    // Leave NaN payloads, infinity and possible intermediate
                    // overflow to the ordinary full-length kernel.
                    if CHECK {
                        finite &= (z.re.abs() < limit) & (z.im.abs() < limit);
                    }
                    *to = z;
                }
                if !finite {
                    return;
                }
                plan.read_into(lane, spectrum);
                if r > 0 {
                    Self::rotate(spectrum, &self.phases[r - 1]);
                }
            }
        });
        finite
    }

    fn rotate(spectrum: &mut [Z], phase: &[Z]) {
        for (z, w) in spectrum.iter_mut().zip(phase) {
            // WebAssembly SIMD uses distinct multiplies and adds.
            // NEON uses two products followed by two FMAs.
            #[cfg(not(target_arch = "wasm32"))]
            let product = Z::new(
                (-z.im).mul_add(w.im, z.re * w.re),
                z.re.mul_add(w.im, z.im * w.re),
            );
            #[cfg(target_arch = "wasm32")]
            let product = Z::new(z.re * w.re + (-z.im) * w.im, z.im * w.re + z.re * w.im);
            *z = product;
        }
    }

    #[inline]
    fn bins(&self) -> impl Iterator<Item = [Z; 4]> + '_ {
        let [a, b, c, d] = &self.branches;
        a.iter()
            .zip(b)
            .zip(c.iter().zip(d))
            .map(|((&a, &b), (&c, &d))| {
                let even = a + c;
                let odd = b + d;
                let diff = a - c;
                let cross = b - d;
                let rotated = Z::new(cross.im, -cross.re);
                [even + odd, diff + rotated, even - odd, diff - rotated]
            })
    }

    fn matches(&self, reference: &[Z]) -> bool {
        let q = self.len() / 4;
        self.bins().enumerate().all(|(k, bins)| {
            bins.iter().enumerate().all(|(r, z)| {
                let other = reference[k + r * q];
                z.re.to_bits() == other.re.to_bits() && z.im.to_bits() == other.im.to_bits()
            })
        })
    }

    // Fuse the first FFT's last radix with the pointwise product, keeping
    // the same multiplication and conjugation order as an in-place pass.
    pub(super) fn emit_convolution(&self, dst: &mut [Z], kernel: &[Z]) {
        let q = self.len() / 4;
        let (first, last) = dst.split_at_mut(2 * q);
        let (a, b) = first.split_at_mut(q);
        let (c, d) = last.split_at_mut(q);
        let (first, last) = kernel.split_at(2 * q);
        let (wa, wb) = first.split_at(q);
        let (wc, wd) = last.split_at(q);
        for (k, [x, y, z, t]) in self.bins().enumerate() {
            a[k] = (x * wa[k]).conj();
            b[k] = (y * wb[k]).conj();
            c[k] = (z * wc[k]).conj();
            d[k] = (t * wd[k]).conj();
        }
    }

    pub(super) fn emit(&self, dst: &mut [Z]) {
        let q = self.len() / 4;
        let (first, last) = dst.split_at_mut(2 * q);
        let (a, b) = first.split_at_mut(q);
        let (c, d) = last.split_at_mut(q);
        for (((a, b), (c, d)), bins) in a
            .iter_mut()
            .zip(b)
            .zip(c.iter_mut().zip(d))
            .zip(self.bins())
        {
            [*a, *b, *c, *d] = bins;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(n: usize) -> Matrix {
        Matrix::new(1, n, |_, i| {
            Z::new((i as f64 / 31.).sin(), (i as f64 / 17.).cos())
        })
        .unwrap()
    }

    fn identical(a: &[Z], b: &[Z]) {
        assert_eq!(a.len(), b.len());
        for (i, (x, y)) in a.iter().zip(b).enumerate() {
            assert_eq!(x.re.to_bits(), y.re.to_bits(), "real part at {i}");
            assert_eq!(x.im.to_bits(), y.im.to_bits(), "imaginary part at {i}");
        }
    }

    #[test]
    fn repeated_lane_reloads_after_multi_lane_changes_and_readmission() {
        let n = 4096;
        let mut x = input(n);
        let mut current = Radix4::new(n);
        let mut inner = (1, Box::new(Radix4::new(n / 4)));
        let mut actual = vec![Z::default(); n];
        assert!(current.refresh(&x.data, &mut actual, 15, Some(&mut inner), None));
        for indices in [
            &[1u16][..],
            &[17, 49, 21],
            &[17],
            &[81, 33],
            &[1, 2],
            &[5],
            &[1],
        ] {
            let mut mask = 0;
            for &index in indices {
                x.data[index as usize].re += 1.;
                mask |= 1 << (index % 4);
            }
            assert!(current.refresh(&x.data, &mut actual, mask, Some(&mut inner), Some(indices)));
            current.emit(&mut actual);
            let mut fresh = Radix4::new(n);
            let mut check = vec![Z::default(); n];
            let mut nested = (1, Box::new(Radix4::new(n / 4)));
            assert!(fresh.refresh(&x.data, &mut check, 15, Some(&mut nested), None));
            fresh.emit(&mut check);
            identical(&actual, &check);
        }
    }

    #[test]
    fn sparse_edits_recompute_only_their_own_decimated_branch() {
        let n = 4096;
        let mut x = input(n);
        let mut radix = Radix4::new(n);
        let mut out = vec![Z::default(); n];
        assert!(radix.update(&x.data, &mut out, 15));
        for i in [0, 1, n - 2, n - 1, 0, 2113] {
            let previous = radix.branches.clone();
            x.data[i] = Z::new(-(i as f64), -0.);
            assert!(radix.update(&x.data, &mut out, 1 << (i % 4)));
            for (r, before) in previous.iter().enumerate() {
                if r != i % 4 {
                    identical(&radix.branches[r], before);
                }
            }
            radix.emit(&mut out);
            let mut fresh = Radix4::new(n);
            let mut scratch = vec![Z::default(); n];
            assert!(fresh.update(&x.data, &mut scratch, 15));
            assert!(fresh.matches(&out));
            let reference = vector(&x, false, None).unwrap();
            assert!(reference
                .data
                .iter()
                .zip(&out)
                .all(|(a, b)| (*a - *b).norm() < 1e-8));
            out[n - 1].im = f64::NAN;
            assert!(!fresh.matches(&out));
        }
    }

    #[test]
    fn unsafe_edits_outside_the_nested_branch_revoke_both_levels() {
        let n = 2048;
        let mut x = input(n);
        let mut out = vec![Z::default(); n];
        let mut cached = Radix4::new(n);
        let mut child = (1, Box::new(Radix4::new(n / 4)));
        assert!(cached.refresh(&x.data, &mut out, 15, Some(&mut child), None));
        let before = child.1.branches.clone();
        let original = x.data[3];
        for bad in [f64::MAX, f64::NAN, f64::INFINITY] {
            x.data[1] = Z::from(77.);
            x.data[3] = Z::new(0., bad);
            assert!(!cached.refresh(&x.data, &mut out, 10, Some(&mut child), Some(&[1, 3])));
            assert_eq!(before, child.1.branches);
        }
        x.data[3] = original;
        assert!(cached.refresh(&x.data, &mut out, 15, Some(&mut child), None));
    }

    #[test]
    fn nested_sparse_branches_follow_exact_edits_and_retain_other_spectra() {
        for n in [2048, 4096] {
            let mut x = input(n);
            let mut actual = vec![Z::default(); n];
            let mut rebuilt = vec![Z::default(); n];
            let mut current = Radix4::new(n);
            let mut fresh = Radix4::new(n);
            for r in 0..4 {
                let mut inner = (r, Box::new(Radix4::new(n / 4)));
                assert!(current.refresh(&x.data, &mut actual, 15, Some(&mut inner), None));
                for j in 0..4 {
                    let old = inner.1.branches.clone();
                    let k = r + 4 * j + 16;
                    let other = (r + 1) % 4;
                    x.data[k] = Z::new((k + 1) as f64, -0.);
                    x.data[other] = Z::new(-2., (k + 1) as f64);
                    let changes = [k as u16, other as u16, k as u16];
                    let mask = (1 << r) | (1 << other);
                    assert!(current.refresh(
                        &x.data,
                        &mut actual,
                        mask,
                        Some(&mut inner),
                        Some(&changes)
                    ));
                    for (i, before) in old.iter().enumerate() {
                        if i != j {
                            identical(&inner.1.branches[i], before);
                        }
                    }
                    current.emit(&mut actual);
                    assert!(fresh.refresh(&x.data, &mut rebuilt, 15, Some(&mut inner), None));
                    fresh.emit(&mut rebuilt);
                    identical(&actual, &rebuilt);
                    let full = vector(&x, false, None).unwrap();
                    assert!(actual
                        .iter()
                        .zip(full.data.iter())
                        .all(|(a, b)| (*a - *b).norm() < 1e-8));
                    #[cfg(any(
                        target_arch = "aarch64",
                        all(target_arch = "wasm32", target_feature = "simd128")
                    ))]
                    identical(&actual, &full.data);
                }
            }
        }
    }

    #[test]
    fn changing_odd_real_complex_and_even_lengths_never_reuses_an_unrelated_stage() {
        let mut stages = Stages::default();
        let mut spare = None;
        for n in [1025, 997, 4096, 997, 1025] {
            let mut x = input(n);
            if n == 1025 {
                for sample in x.data.as_mut_slice() {
                    sample.im = 0.;
                }
            }
            // Small odd vectors acquire an edit trace only once a retired
            // input can be reused. Exercise both the cold and the hot path.
            let mut retired = None;
            for pass in 0..12 {
                let k = (pass * 193 + 7) % n;
                let old = x.clone();
                x.data.detach_cached(&mut retired, 65536, true);
                let imag = if n == 1025 { -0. } else { 0.25 };
                x.data.assign(&[k], &[Z::new(pass as f64, imag)], false);
                let edits = x.data.edits_since(&old.data);
                if pass > 0 {
                    assert_eq!(edits.unwrap(), [k as u16]);
                } else if n % 2 == 1 {
                    assert!(edits.is_none());
                }
                let got = stages.vector(&x, false, spare, edits).unwrap();
                identical(&got.data, &vector(&x, false, None).unwrap().data);
                spare = Some(got);
            }
        }
    }

    #[test]
    fn complete_and_staged_spectra_are_bitwise_equal_after_traced_writes() {
        for n in [1024, 2048, 4096, 8192] {
            let mut stages = Stages::default();
            let mut x = input(n);
            let mut spare = None;
            for pass in 0..24 {
                let old = x.clone();
                let i = (pass * 233) % n;
                let positions = [i, (i + 1) % n, i];
                x.data.assign(
                    &positions[..if pass % 3 == 2 { 3 } else { 1 }],
                    &[Z::new((pass + 1) as f64, -0.)],
                    false,
                );
                let trace = x.data.edits_since(&old.data).unwrap();
                let result = stages.vector(&x, false, spare, Some(trace)).unwrap();
                let full = vector(&x, false, None).unwrap();
                identical(&result.data, &full.data);
                #[cfg(any(
                    target_arch = "aarch64",
                    all(target_arch = "wasm32", target_feature = "simd128")
                ))]
                assert!(stages.ready && !stages.disabled, "n={n}, pass={pass}");
                spare = Some(result);
            }
        }
    }

    #[test]
    fn missing_history_packed_real_inverse_and_nonfinite_data_drop_the_certificate() {
        let mut x = input(4096);
        let mut stages = Stages::default();
        for value in [f64::INFINITY, f64::NAN, f64::MAX] {
            x.data[2047].im = value;
            let answer = stages.vector(&x, false, None, Some(&[2047])).unwrap();
            let full = vector(&x, false, None).unwrap();
            identical(&answer.data, &full.data);
            assert!(!stages.ready);
        }
        let real = Matrix::new(1, 4096, |_, i| i as f64).unwrap();
        for (signal, inverse, edits) in [
            (input(4096), false, None),
            (input(4096), true, Some(&[0u16][..])),
            (real, false, Some(&[1][..])),
            (input(4096), false, Some(&[1, 2, 3][..])),
            (input(315), false, Some(&[2][..])),
            (
                Matrix::new(1, 315, |_, i| (i as f64 / 31.).sin()).unwrap(),
                false,
                Some(&[0][..]),
            ),
        ] {
            stages.ready = true;
            let answer = stages.vector(&signal, inverse, None, edits).unwrap();
            let full = vector(&signal, inverse, None).unwrap();
            identical(&answer.data, &full.data);
            assert!(!stages.ready);
        }
    }
}
