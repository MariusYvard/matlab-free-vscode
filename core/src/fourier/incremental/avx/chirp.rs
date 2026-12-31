use super::fused;
use super::quinary::Quinary;
use super::{phase, with_plan, Columns, Z};
pub(in crate::fourier::incremental) enum Layout {
    Radix(Columns),
    Prime(Chirp),
    Mixed(Quinary),
}
impl Layout {
    pub(in crate::fourier::incremental) fn eligible(n: usize) -> bool {
        Columns::eligible(n)
            || Quinary::eligible(n)
            || (973..=1023).contains(&n) && !n.is_multiple_of(2)
    }

    pub(in crate::fourier::incremental) fn new(n: usize) -> Option<Self> {
        if !Self::eligible(n) {
            return None;
        }
        if Columns::eligible(n) {
            return Columns::new(n).map(Self::Radix);
        }
        if Quinary::eligible(n) {
            // AVX2 keeps the independent inner and full planners aligned on
            // their Rader versus Bluestein choice for the remaining prime.
            return (is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma"))
                .then(|| Self::Mixed(Quinary::new(n)));
        }
        // Below 973, a 1944-point Bluestein convolution may fit. Above
        // this boundary the next supported smooth size is 2048. Exclude
        // composite inputs and smooth p-1 lengths (Rader) before admission.
        if (3..=31).step_by(2).any(|p| n.is_multiple_of(p)) {
            return None;
        }
        let mut rest = n - 1;
        for p in [2, 3, 5, 7, 11, 13, 17, 19, 23] {
            while rest.is_multiple_of(p) {
                rest /= p
            }
        }
        if rest == 1 {
            return None;
        }
        Chirp::new(n).map(Self::Prime)
    }
    pub(in crate::fourier::incremental) fn len(&self) -> usize {
        match self {
            Self::Radix(p) => p.len(),
            Self::Mixed(p) => p.len(),
            Self::Prime(p) => p.phase.len(),
        }
    }
    pub(in crate::fourier::incremental) fn work(&mut self) -> &mut [Z] {
        match self {
            Self::Radix(p) => p.work(),
            Self::Mixed(p) => p.work(),
            Self::Prime(p) => p.fft.work(),
        }
    }
    pub(in crate::fourier::incremental) fn refresh(
        &mut self,
        src: &[Z],
        dst: &mut [Z],
        edits: Option<&[u16]>,
    ) -> bool {
        match self {
            Self::Radix(p) => p.refresh(src, dst, edits),
            Self::Mixed(p) => {
                // SAFETY: Layout::new checks AVX and FMA.
                unsafe { p.refresh(src, dst, edits) };
                true
            }
            Self::Prime(p) => p.refresh(src, dst, edits),
        }
    }
}

// A Bluestein transform uses a double-length power-of-two convolution.
// Keep a single forward cascade for the modulated samples. The second FFT
// remains dense, since changing one sample affects every frequency.
pub(in crate::fourier::incremental) struct Chirp {
    fft: Columns,
    phase: Box<[Z]>,
    kernel: Box<[Z]>,
    padded: Box<[Z]>,
}

impl Chirp {
    fn new(n: usize) -> Option<Self> {
        const M: usize = 2048;
        let fft = Columns::new(M)?;
        let phase: Box<[Z]> = (0..n).map(|k| phase(k * k % (2 * n), 2 * n)).collect();
        let mut kernel = vec![Z::default(); M].into_boxed_slice();
        for (k, &w) in phase.iter().enumerate() {
            kernel[k] = w.conj() * (1. / M as f64);
            if k != 0 {
                kernel[M - k] = kernel[k];
            }
        }
        with_plan(M, false, |p| p.run(&mut kernel));
        for w in &mut kernel {
            w.im = -w.im;
        }
        Some(Self {
            fft,
            phase,
            kernel,
            padded: vec![Z::default(); M].into_boxed_slice(),
        })
    }

    fn refresh(&mut self, src: &[Z], dst: &mut [Z], edits: Option<&[u16]>) -> bool {
        let mut modulate = |k: usize| {
            let (z, w) = (src[k], self.phase[k]);
            // RustFFT's odd tail multiplies in reversed argument order.
            let (a, b) = if k + 1 == src.len() { (w, z) } else { (z, w) };
            self.padded[k] = Z::new(
                fused(a.re, b.re, -(a.im * b.im)),
                fused(a.re, b.im, a.im * b.re),
            );
        };
        match edits {
            Some(indices) => indices.iter().for_each(|&k| modulate(k as usize)),
            None => (0..src.len()).for_each(modulate),
        }
        // SAFETY: Columns::new requires AVX and FMA. The padded
        // transform has exactly 2048 samples, so uses the 8 x 256 layout.
        unsafe {
            self.fft.prepare(&self.padded, edits);
            let work = &mut self.fft.work;
            self.fft
                .small
                .as_mut()
                .unwrap()
                .refresh(&self.fft.rotated, work, edits);
            multiply_conjugate(work, &self.kernel);
            with_plan(work.len(), false, |p| p.run(work));
            finish(&work[..src.len()], dst, &self.phase);
        }
        true
    }
}

#[target_feature(enable = "avx,fma")]
unsafe fn multiply_conjugate(data: &mut [Z], phase: &[Z]) {
    assert_eq!(data.len(), phase.len());
    for (z, w) in data.iter_mut().zip(phase) {
        *z = Z::new(
            fused(z.re, w.re, z.im * w.im),
            fused(z.re, w.im, -(z.im * w.re)),
        );
    }
}

#[target_feature(enable = "avx,fma")]
unsafe fn finish(src: &[Z], dst: &mut [Z], phase: &[Z]) {
    assert_eq!(src.len(), phase.len());
    assert_eq!(dst.len(), phase.len());
    for ((to, z), w) in dst.iter_mut().zip(src).zip(phase) {
        *to = Z::new(
            fused(z.re, w.re, z.im * w.im),
            fused(z.re, w.im, -(z.im * w.re)),
        );
    }
}
