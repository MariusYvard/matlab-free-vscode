//! Decimation in frequency, N = 8 * m. A changed input at j affects
//! exactly column j mod m before the m-point transforms. Keep those
//! columns in row-major order so RustFFT can process all eight rows in
//! one immutable call. At m=512 retain two extra levels to write the
//! final bins directly, with at most 320 KiB of coefficients per session.
use super::{phase, with_plan, Z};
pub(super) use chirp::Layout;
mod cascade;
mod chirp;
mod quinary;

// MinGW's scalar fma can double-round through extended precision when
// the caller isn't compiled with FMA. Use the same single rounding as
// the dispatched AVX butterflies even for a non-inlined debug call.
#[inline(always)]
fn fused(x: f64, y: f64, z: f64) -> f64 {
    #[cfg(all(target_os = "windows", target_env = "gnu"))]
    {
        libm::fma(x, y, z)
    }
    #[cfg(not(all(target_os = "windows", target_env = "gnu")))]
    {
        x.mul_add(y, z)
    }
}

pub(super) struct Columns {
    rotated: Box<[Z]>,
    work: Box<[Z]>,
    phases: Box<[[Z; 7]]>,
    cascade: Option<Box<cascade::Cascade<512, 128>>>,
    small: Option<Box<cascade::Cascade<256, 64>>>,
}

impl Columns {
    pub(super) fn eligible(n: usize) -> bool {
        (1024..=4096).contains(&n) && n.is_power_of_two()
    }

    pub(super) fn new(n: usize) -> Option<Self> {
        if !is_x86_feature_detected!("avx") || !is_x86_feature_detected!("fma") {
            return None;
        }
        let phases = (0..n / 8)
            .map(|column| std::array::from_fn(|r| phase((r + 1) * column, n)))
            .collect();
        Some(Self {
            rotated: vec![Z::default(); n].into_boxed_slice(),
            work: vec![Z::default(); n].into_boxed_slice(),
            phases,
            cascade: (n == 4096).then(|| Box::new(cascade::Cascade::new())),
            small: (n == 2048).then(|| Box::new(cascade::Cascade::new())),
        })
    }

    pub(super) fn len(&self) -> usize {
        self.work.len()
    }
    pub(super) fn work(&mut self) -> &mut [Z] {
        &mut self.work
    }

    #[inline(always)]
    fn column(&mut self, src: &[Z], k: usize) {
        let m = self.phases.len();
        let at = |r: usize| src[k + r * m];
        let column = eight(at);
        self.rotated[k] = column[0];
        for (r, w) in (1..8).zip(self.phases[k]) {
            let z = column[r];
            self.rotated[k + r * m] = Z::new(
                fused(w.re, z.re, -(w.im * z.im)),
                fused(w.re, z.im, w.im * z.re),
            );
        }
    }

    // SAFETY: this layout is constructed only on CPUs supporting AVX and FMA.
    #[target_feature(enable = "avx,fma")]
    unsafe fn prepare(&mut self, src: &[Z], changes: Option<&[u16]>) {
        let m = self.phases.len();
        if let Some(changes) = changes {
            for &index in changes {
                self.column(src, usize::from(index) % m);
            }
        } else {
            for k in 0..m {
                self.column(src, k);
            }
        }
    }

    pub(super) fn refresh(&mut self, src: &[Z], dst: &mut [Z], changes: Option<&[u16]>) -> bool {
        // SAFETY: Columns::new requires both AVX and FMA.
        unsafe { self.prepare(src, changes) };
        let m = self.phases.len();
        if let Some(cascade) = &mut self.cascade {
            // SAFETY: Columns::new requires both AVX and FMA.
            unsafe { cascade.refresh(&self.rotated, dst, changes) };
            return true;
        }
        if let Some(small) = &mut self.small {
            // SAFETY: Columns::new requires both AVX and FMA.
            unsafe { small.refresh(&self.rotated, dst, changes) };
            return true;
        }
        with_plan(m, false, |p| p.read_into(&self.rotated, &mut self.work));
        // Establish the eight equally sized slices once. No multiply or
        // per-bin division is needed when interleaving the row spectra.
        let output = dst.as_chunks_mut::<8>().0;
        let mut rows = self.work.chunks_exact(output.len());
        let [a, b, c, d, e, f, g, h] = std::array::from_fn(|_| rows.next().unwrap());
        for (k, out) in output.iter_mut().enumerate() {
            *out = [a[k], b[k], c[k], d[k], e[k], f[k], g[k], h[k]];
        }
        true
    }
}

#[inline]
fn four(a: Z, b: Z, c: Z, d: Z) -> [Z; 4] {
    let plus = a + c;
    let minus = a - c;
    let sum = b + d;
    let delta = b - d;
    let turn = Z::new(delta.im, -delta.re);
    [plus + sum, minus + turn, plus - sum, minus - turn]
}

#[inline(always)]
fn eight(at: impl Fn(usize) -> Z) -> [Z; 8] {
    let even = four(at(0), at(2), at(4), at(6));
    let mut odd = four(at(1), at(3), at(5), at(7));
    let s = std::f64::consts::FRAC_1_SQRT_2;
    odd[1] = Z::new((odd[1].im + odd[1].re) * s, (odd[1].im - odd[1].re) * s);
    odd[2] = Z::new(odd[2].im, -odd[2].re);
    odd[3] = Z::new((odd[3].im - odd[3].re) * s, (-odd[3].re - odd[3].im) * s);
    std::array::from_fn(|r| {
        if r < 4 {
            even[r] + odd[r]
        } else {
            even[r - 4] - odd[r - 4]
        }
    })
}
