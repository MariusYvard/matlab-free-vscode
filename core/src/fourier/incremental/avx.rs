//! Decimation in frequency, N = 8 * m. A changed input at j affects
//! exactly column j mod m before the m-point transforms. Keep those
//! columns in row-major order so RustFFT can process all eight rows in
//! one immutable call. At m=512 retain two extra levels to write the
//! final bins directly, with at most 320 KiB of coefficients per session.
use super::{phase, with_plan, Z};
mod cascade;

pub(super) struct Columns {
    rotated: Box<[Z]>,
    work: Box<[Z]>,
    phases: Box<[[Z; 7]]>,
    cascade: Option<Box<cascade::Cascade>>,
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
        })
    }

    pub(super) fn len(&self) -> usize {
        self.work.len()
    }
    pub(super) fn work(&mut self) -> &mut [Z] {
        &mut self.work
    }

    fn column(&mut self, src: &[Z], k: usize) {
        let m = self.phases.len();
        let at = |r: usize| src[k + r * m];
        let even = four(at(0), at(2), at(4), at(6));
        let mut odd = four(at(1), at(3), at(5), at(7));
        // W8^r for r=1,2,3. Group additions before multiplication to
        // reproduce the arithmetic of the AVX mixed-radix dispatch.
        let s = std::f64::consts::FRAC_1_SQRT_2;
        odd[1] = Z::new((odd[1].im + odd[1].re) * s, (odd[1].im - odd[1].re) * s);
        odd[2] = Z::new(odd[2].im, -odd[2].re);
        odd[3] = Z::new((odd[3].im - odd[3].re) * s, (-odd[3].re - odd[3].im) * s);
        self.rotated[k] = even[0] + odd[0];
        for (r, w) in (1..8).zip(self.phases[k]) {
            let z = if r < 4 {
                even[r] + odd[r]
            } else {
                even[r - 4] - odd[r - 4]
            };
            self.rotated[k + r * m] = Z::new(
                w.re.mul_add(z.re, -(w.im * z.im)),
                w.re.mul_add(z.im, w.im * z.re),
            );
        }
    }

    pub(super) fn refresh(&mut self, src: &[Z], dst: &mut [Z], changes: Option<&[u16]>) -> bool {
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
        if let Some(cascade) = &mut self.cascade {
            // SAFETY: Columns::new requires both AVX and FMA.
            unsafe { cascade.refresh(&self.rotated, dst, changes) };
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
