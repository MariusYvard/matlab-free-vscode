//! Shared directly by the engine and the in-process FFT comparison.
use rustfft::{num_complex::Complex64 as Z, Fft, FftPlanner};
use std::sync::Arc;

// Shared by the kernel, the session and both direct timing harnesses.
// ARM64 medium odd lengths avoid a full input copy. Keep the existing
// in-place path outside the profiled range and for inverse odd lanes.
pub(super) fn immutable_odd(n: usize, inverse: bool) -> bool {
    n % 2 == 1 && (!cfg!(target_arch = "aarch64") || (!inverse && (512..=2048).contains(&n)))
}

pub(super) struct Plan {
    pub(super) fft: Arc<dyn Fft<f64>>,
    pub(super) inverse: bool,
    pub(super) scratch: Vec<Z>,
    inplace_len: usize,
    immutable_len: usize,
    twiddles: Vec<Z>,
    pub(super) lane: Vec<Z>,
}

impl Plan {
    pub(super) fn new(n: usize, inverse: bool) -> Self {
        let mut planner = FftPlanner::<f64>::new();
        let fft = if inverse {
            planner.plan_fft_inverse(n)
        } else {
            planner.plan_fft_forward(n)
        };
        let inplace_len = fft.get_inplace_scratch_len();
        let immutable_len = fft.get_immutable_scratch_len();
        Self {
            fft,
            inverse,
            scratch: Vec::new(),
            inplace_len,
            immutable_len,
            twiddles: Vec::new(),
            lane: Vec::new(),
        }
    }

    pub(super) fn run(&mut self, data: &mut [Z]) {
        self.prepare_inplace();
        self.fft.process_with_scratch(data, &mut self.scratch);
    }

    pub(super) fn prepare_inplace(&mut self) {
        if self.scratch.len() < self.inplace_len {
            self.scratch.resize(self.inplace_len, Z::default());
        }
    }

    pub(super) fn read_into(&mut self, src: &[Z], dst: &mut [Z]) {
        let need = self.immutable_len;
        if self.scratch.len() < need {
            self.scratch.resize(need, Z::default());
        }
        self.fft
            .process_immutable_with_scratch(src, dst, &mut self.scratch);
    }
}

// Pack two real inputs per complex bin. Reject the fast path if any
// coefficient is complex or nonfinite. Signed imaginary zeros are real.
pub(super) fn pack_real(input: &[Z], output: &mut [Z]) -> bool {
    pack::<false>(input, output)
}

// The caller can only elide imaginary checks when the same shared
// allocation has an exact real classification. Finiteness is independent.
pub(super) fn pack_known_real(input: &[Z], output: &mut [Z]) -> bool {
    pack::<true>(input, output)
}

fn pack<const REAL: bool>(input: &[Z], output: &mut [Z]) -> bool {
    debug_assert_eq!(input.len(), output.len() * 2);
    let (blocks, tail) = input.as_chunks::<8>();
    let (packed, rest) = output.as_chunks_mut::<4>();
    for (src, dst) in blocks.iter().zip(packed) {
        let mut imaginary = 0u64;
        let mut finite = true;
        for (pair, z) in src.as_chunks::<2>().0.iter().zip(dst) {
            if !REAL {
                imaginary |= pair[0].im.to_bits() | pair[1].im.to_bits();
            }
            finite &= pair[0].re.is_finite() & pair[1].re.is_finite();
            *z = Z::new(pair[0].re, pair[1].re);
        }
        if imaginary << 1 != 0 || !finite {
            return false;
        }
    }
    for ([a, b], z) in tail.as_chunks::<2>().0.iter().zip(rest) {
        if (!REAL && (a.im != 0. || b.im != 0.)) || !a.re.is_finite() || !b.re.is_finite() {
            return false;
        }
        *z = Z::new(a.re, b.re);
    }
    true
}

pub(super) fn finish_real(plan: &mut Plan, dst: &mut [Z]) {
    let (positive, negative) = dst.split_at_mut(dst.len() / 2);
    negative[0] = packed(plan, positive);
    for (dst, src) in negative[1..].iter_mut().zip(positive[1..].iter().rev()) {
        *dst = src.conj();
    }
}

// Until the Hermitian mirror is formed, the back half of a private
// destination has no live bins. RustFFT accepts arbitrary scratch content.
pub(super) fn finish_real_reusing(plan: &mut Plan, dst: &mut [Z]) {
    let half = dst.len() / 2;
    if plan.inplace_len > half {
        return finish_real(plan, dst);
    }
    let (positive, negative) = dst.split_at_mut(half);
    plan.fft
        .process_with_scratch(positive, &mut negative[..plan.inplace_len]);
    negative[0] = unpack(plan, positive);
    for (dst, src) in negative[1..].iter_mut().zip(positive[1..].iter().rev()) {
        *dst = src.conj();
    }
}

// Each pair gives four output bins. Write the two conjugates while their
// sources are still in registers. The upper half is dead after the FFT.
pub(super) fn finish_real_fused(plan: &mut Plan, dst: &mut [Z]) {
    let half = dst.len() / 2;
    if plan.inplace_len > half {
        return finish_real_reusing(plan, dst);
    }
    let (positive, negative) = dst.split_at_mut(half);
    plan.fft
        .process_with_scratch(positive, &mut negative[..plan.inplace_len]);
    let dc = positive[0];
    positive[0] = Z::from(dc.re + dc.im);
    negative[0] = Z::from(dc.re - dc.im);
    let pairs = (half - 1) / 2;
    let (a, b) = positive[1..].split_at_mut(pairs);
    let (c, d) = negative[1..].split_at_mut(pairs);
    for (((x, y), (v, u)), w) in a
        .iter_mut()
        .zip(b.iter_mut().rev())
        .zip(c.iter_mut().zip(d.iter_mut().rev()))
        .zip(twiddles(plan, half))
    {
        recombine(x, y, *w);
        *v = y.conj();
        *u = x.conj();
    }
    if half.is_multiple_of(2) {
        positive[half / 2].im *= -1.;
        negative[half / 2] = positive[half / 2].conj();
    }
}

// The WASM worker already uses RustFFT's fixed-width SIMD kernels.
// Keep the two components of a complex pair in one register during unpacking.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline(always)]
fn recombine(x: &mut Z, y: &mut Z, w: Z) {
    use std::arch::wasm32::*;
    let a = f64x2(x.re, x.im);
    let b = f64x2(y.re, -y.im);
    let even = f64x2_mul(f64x2_add(a, b), f64x2_splat(0.5));
    let delta = f64x2_sub(a, b);
    let swapped = i64x2_shuffle::<1, 0>(delta, delta);
    let odd = f64x2_add(
        f64x2_mul(delta, f64x2_splat(w.re)),
        f64x2_mul(swapped, f64x2(-w.im, w.im)),
    );
    let left = f64x2_add(even, odd);
    let right = f64x2_sub(even, odd);
    *x = Z::new(f64x2_extract_lane::<0>(left), f64x2_extract_lane::<1>(left));
    *y = Z::new(
        f64x2_extract_lane::<0>(right),
        -f64x2_extract_lane::<1>(right),
    );
}

#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
#[inline(always)]
fn recombine(x: &mut Z, y: &mut Z, w: Z) {
    let v = y.conj();
    let even = (*x + v) * 0.5;
    let odd = (*x - v) * w;
    *x = even + odd;
    *y = (even - odd).conj();
}

// Work only on the independent half-spectrum, returning the Nyquist bin.
// Combining symmetric pairs in disjoint slices avoids scattered mirror writes.
pub(super) fn packed(plan: &mut Plan, data: &mut [Z]) -> Z {
    plan.run(data);
    unpack(plan, data)
}

fn twiddles(plan: &mut Plan, half: usize) -> &[Z] {
    let pairs = (half - 1) / 2;
    if plan.twiddles.is_empty() {
        plan.twiddles = (1..=pairs)
            .map(|k| {
                let (s, c) = (-std::f64::consts::PI * k as f64 / half as f64).sin_cos();
                Z::new(s * 0.5, -c * 0.5)
            })
            .collect();
    }
    &plan.twiddles
}

fn unpack(plan: &mut Plan, data: &mut [Z]) -> Z {
    let half = data.len();
    let pairs = (half - 1) / 2;
    let dc = data[0];
    data[0] = Z::from(dc.re + dc.im);
    let (a, b) = data[1..].split_at_mut(pairs);
    for ((x, y), w) in a
        .iter_mut()
        .zip(b.iter_mut().rev())
        .zip(twiddles(plan, half))
    {
        recombine(x, y, *w);
    }
    if half.is_multiple_of(2) {
        data[half / 2].im *= -1.;
    }
    Z::from(dc.re - dc.im)
}
