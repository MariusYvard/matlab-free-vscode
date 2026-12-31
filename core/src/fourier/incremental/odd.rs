//! Odd lengths on the SIMD worker and NEON. A small coprime factor gives independent
//! first-pass transforms. For primes, use a cached, zero-padded chirp
//! convolution only when RustFFT uses a power-of-two Bluestein plan.
use super::super::stages::Radix4;
use super::{phase, with_plan, Z};

pub(super) enum Odd {
    Mixed(Mixed),
    Chirp(Chirp),
}

fn divisor(n: usize) -> Option<usize> {
    (2..)
        .take_while(|d| d * d <= n)
        .find(|d| n.is_multiple_of(*d))
}

impl Odd {
    pub(super) fn eligible(n: usize) -> bool {
        (385..=2048).contains(&n) && !n.is_multiple_of(2) && !n.is_multiple_of(3)
    }

    pub(super) fn new(n: usize) -> Option<Self> {
        if let Some(base) = divisor(n) {
            // Restrict the split to one prime power and a larger prime.
            // These have an unambiguous width / height in the SIMD planner.
            let mut height = n;
            while height.is_multiple_of(base) {
                height /= base;
            }
            let width = n / height;
            if width <= 32 && height > 32 && divisor(height).is_none() {
                return Some(Self::Mixed(Mixed::new(width, height)));
            }
            return None;
        }
        let m = (2 * n - 1).next_power_of_two();
        if m > 2048 || 3 * m / 4 >= 2 * n - 1 {
            return None;
        }
        // Smooth n-1 means a Rader transform, with a different factorization.
        let mut factor = n - 1;
        for prime in [2, 3, 5, 7, 11, 13, 17, 19, 23] {
            while factor.is_multiple_of(prime) {
                factor /= prime;
            }
        }
        (factor > 1).then(|| Self::Chirp(Chirp::new(n, m)))
    }

    pub(super) fn len(&self) -> usize {
        match self {
            Self::Mixed(p) => p.columns.len(),
            Self::Chirp(p) => p.phase.len(),
        }
    }

    pub(super) fn work(&mut self) -> &mut [Z] {
        match self {
            Self::Mixed(p) => &mut p.work,
            Self::Chirp(p) => &mut p.work,
        }
    }

    pub(super) fn refresh(&mut self, src: &[Z], dst: &mut [Z], changes: Option<&[u16]>) -> bool {
        match self {
            Self::Mixed(p) => p.refresh(src, dst, changes),
            Self::Chirp(p) => p.refresh(src, dst, changes),
        }
    }
}

// Store the twiddled first pass already transposed for the second batch.
// At most 3 * 2048 complex64s. Use dst itself for one strided input lane.
pub(super) struct Mixed {
    width: usize,
    columns: Box<[Z]>,
    phase: Box<[Z]>,
    work: Box<[Z]>,
}

impl Mixed {
    fn new(width: usize, height: usize) -> Self {
        let n = width * height;
        Self {
            width,
            columns: vec![Z::default(); n].into_boxed_slice(),
            phase: (0..n)
                .map(|k| phase((k % height) * (k / height), n))
                .collect(),
            work: vec![Z::default(); n].into_boxed_slice(),
        }
    }

    fn refresh(&mut self, src: &[Z], dst: &mut [Z], changes: Option<&[u16]>) -> bool {
        let width = self.width;
        let height = src.len() / width;
        let mask = changes.map_or(u32::MAX, |index| {
            index
                .iter()
                .fold(0u32, |bits, &i| bits | (1 << (usize::from(i) % width)))
        });
        with_plan(height, false, |p| {
            let lane = &mut dst[..height];
            for (r, row) in self.phase.chunks_exact(height).enumerate() {
                if mask & (1 << r) == 0 {
                    continue;
                }
                for (to, &from) in lane.iter_mut().zip(src[r..].iter().step_by(width)) {
                    *to = from;
                }
                p.run(lane);
                for ((&z, &w), to) in lane
                    .iter()
                    .zip(row)
                    .zip(self.columns[r..].iter_mut().step_by(width))
                {
                    *to = z * w;
                }
            }
        });
        // The intermediate layout is immutable between edits. RustFFT can
        // read these lanes directly without copying the entire n-point slab.
        with_plan(width, false, |p| p.read_into(&self.columns, &mut self.work));
        for (r, lane) in dst.chunks_exact_mut(height).enumerate() {
            for (to, &from) in lane.iter_mut().zip(self.work[r..].iter().step_by(width)) {
                *to = from;
            }
        }
        true
    }
}

// At most 168 KiB per session including the four partial spectra. Only
// changed samples are modulated again. The zero tail stays untouched.
pub(super) struct Chirp {
    phase: Box<[Z]>,
    kernel: Box<[Z]>,
    modulated: Box<[Z]>,
    work: Box<[Z]>,
    first: Radix4,
}

impl Chirp {
    fn new(n: usize, m: usize) -> Self {
        let chirps: Box<[Z]> = (0..n).map(|i| phase(i * i % (2 * n), 2 * n)).collect();
        let mut kernel = vec![Z::default(); m].into_boxed_slice();
        let scale = 1. / m as f64;
        for (i, z) in chirps.iter().enumerate() {
            let v = z.conj() * scale;
            kernel[i] = v;
            if i != 0 {
                kernel[m - i] = v;
            }
        }
        with_plan(m, false, |p| p.run(&mut kernel));
        Self {
            phase: chirps,
            kernel,
            modulated: vec![Z::default(); m].into_boxed_slice(),
            work: vec![Z::default(); m].into_boxed_slice(),
            first: Radix4::new(m),
        }
    }

    fn refresh(&mut self, src: &[Z], dst: &mut [Z], changes: Option<&[u16]>) -> bool {
        let mask = if let Some(changes) = changes {
            let mut mask = 0u8;
            for &i in changes {
                let k = usize::from(i);
                self.modulated[k] = src[k] * self.phase[k];
                mask |= 1 << (k % 4);
            }
            mask
        } else {
            for ((to, &x), &w) in self.modulated.iter_mut().zip(src).zip(&self.phase) {
                *to = x * w;
            }
            15
        };
        // The zero padding and unchanged modulated samples were already
        // certified. Recheck only newly modulated values after admission.
        if !self
            .first
            .refresh(&self.modulated, &mut self.work, mask, None, changes)
        {
            return false;
        }
        self.first.emit_convolution(&mut self.work, &self.kernel);
        with_plan(self.work.len(), false, |p| p.run(&mut self.work));
        for ((to, &z), &w) in dst.iter_mut().zip(&self.work).zip(&self.phase) {
            *to = z.conj() * w;
        }
        true
    }
}
