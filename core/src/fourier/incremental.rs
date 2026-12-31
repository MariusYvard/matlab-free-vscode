//! A session may retain a single intermediate FFT layout. Edit evidence is
//! always relative to the preceding cache key. No input aliases are retained.
use super::{vector, vector_using, with_plan, Matrix, Z};

#[cfg(target_arch = "x86_64")]
mod avx;
#[cfg(any(test, target_arch = "wasm32", target_arch = "aarch64"))]
mod odd;

#[cfg(target_arch = "x86_64")]
use avx::Layout;
#[cfg(any(target_arch = "wasm32", target_arch = "aarch64"))]
use odd::Odd as Layout;

#[derive(Default)]
pub(crate) struct Stages {
    layout: Option<Box<Layout>>,
    ready: bool,
    rejected: usize,
}

impl Stages {
    pub(crate) fn vector(
        &mut self,
        input: &Matrix,
        inverse: bool,
        spare: Option<Matrix>,
        edits: Option<&[u16]>,
    ) -> Option<Matrix> {
        // Packed, inverse, dense, or unrelated transforms all break the
        // certified history, even if they happen to have the same size.
        let previous = std::mem::take(&mut self.ready);
        let changes = edits.unwrap_or_default();
        let n = input.data.len();
        if cfg!(all(target_arch = "wasm32", not(target_feature = "simd128")))
            || inverse
            || changes.is_empty()
            || changes.len() > 8
            || self.rejected == n
            || !Layout::eligible(n)
        {
            return vector(input, inverse, spare);
        }
        vector_using(input, false, spare, |src, dst| {
            let full = |out: &mut [Z]| with_plan(n, false, |p| p.read_into(src, out));
            let same_shape = self.layout.as_ref().is_some_and(|p| p.len() == n);
            if !same_shape {
                self.layout = None;
                let Some(plan) = Layout::new(n) else {
                    self.rejected = n;
                    return full(dst);
                };
                self.layout = Some(Box::new(plan));
            }
            let plan = self.layout.as_mut().unwrap();
            let reuse = previous && same_shape;
            let indices = reuse.then_some(changes);
            // Bound intermediate magnitudes, including the two inner
            // transforms in a Bluestein convolution. Inspect unchanged
            // samples only on first admission or after a broken trace.
            // Four powers of the largest allowed length leave headroom
            // for all sums and complex products, even before cancellation.
            const LIMIT: f64 = f64::MAX / (1_u64 << 48) as f64;
            let safe = |z: Z| z.re.abs() < LIMIT && z.im.abs() < LIMIT;
            let regular = match indices {
                Some(indices) => indices.iter().all(|&i| safe(src[usize::from(i)])),
                None => src.iter().copied().all(safe),
            };
            if !regular || !plan.refresh(src, dst, indices) {
                return full(dst);
            }
            if !reuse {
                // Check every component against the actual dispatcher on
                // this platform. Reuse the consumed work area for the check.
                let reference = &mut plan.work()[..n];
                full(reference);
                if !equal_bits(dst, reference) {
                    dst.copy_from_slice(reference);
                    self.rejected = n;
                    self.layout = None;
                    return;
                }
            }
            self.ready = true;
        })
    }
}

fn equal_bits(a: &[Z], b: &[Z]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.re.to_bits() == y.re.to_bits() && x.im.to_bits() == y.im.to_bits())
}

fn phase(index: usize, n: usize) -> Z {
    let a = (-std::f64::consts::TAU / n as f64) * index as f64;
    Z::new(a.cos(), a.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signal(n: usize) -> Matrix {
        Matrix::new(1, n, |_, k| {
            Z::new((k as f64 / 31.).sin(), (k as f64 / 17.).cos())
        })
        .unwrap()
    }

    #[test]
    fn independent_odd_branches_match_rebuilding_after_nonlocal_edits() {
        for n in [997, 1025, 1075] {
            assert!(odd::Odd::eligible(n));
            let mut cached = odd::Odd::new(n).unwrap();
            assert_eq!(cached.len(), n);
            let mut input = signal(n);
            if n == 1025 {
                for z in input.data.as_mut_slice() {
                    z.im = 0.;
                }
            }
            let mut out = vec![Z::default(); n];
            assert!(cached.refresh(&input.data, &mut out, None));
            let address = cached.work().as_ptr();
            for i in [0, 1, 2, 3, n / 2, n - 1, 0, n / 3] {
                input.data[i] = Z::new((i as f64 + 1.) / 8., -0.);
                // Admission reused this area for the full reference FFT.
                cached.work().fill(Z::new(f64::NAN, f64::INFINITY));
                assert!(cached.refresh(&input.data, &mut out, Some(&[i as u16])));
                assert_eq!(address, cached.work().as_ptr());
                let mut fresh = odd::Odd::new(n).unwrap();
                let mut check = vec![Z::default(); n];
                assert!(fresh.refresh(&input.data, &mut check, None));
                assert!(equal_bits(&check, &out));
                let full = vector(&input, false, None).unwrap();
                assert!(full
                    .data
                    .iter()
                    .zip(&out)
                    .all(|(a, b)| (*a - *b).norm() < 1e-8));
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                assert!(equal_bits(&out, &full.data));
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn cascade_matches_the_full_dispatcher_for_all_residues() {
        let Some(mut rows) = avx::Columns::new(4096) else {
            return;
        };
        let mut x = signal(4096);
        let mut output = vec![Z::default(); 4096];
        assert!(rows.refresh(&x.data, &mut output, None));
        let mut expected = vec![Z::default(); 4096];
        for r in 0..32usize {
            let k = r + 512 * (r % 8) + 32 * (r % 16);
            let opposite = 4095 - k;
            let positions = [k, k ^ 32, opposite, k];
            let samples = [
                Z::new(-0., 0.),
                Z::new(f64::from_bits(3), -0.),
                Z::new(3.75 - r as f64, r as f64 / 19.),
                Z::new(-(r as f64), 0.125),
            ];
            x.data.assign(&positions, &samples, false);
            let edits = positions.map(|i| i as u16);
            output.fill(Z::new(f64::NAN, f64::NAN));
            assert!(rows.refresh(&x.data, &mut output, Some(&edits)));
            with_plan(4096, false, |p| p.read_into(&x.data, &mut expected));
            assert!(equal_bits(&output, &expected), "column residue {r}");
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn odd_avx_bands_cover_residues_and_the_single_bin_tail() {
        if !is_x86_feature_detected!("avx2") || !is_x86_feature_detected!("fma") {
            return;
        }
        for n in (973..=1023).chain((825..=2025).step_by(25)) {
            let Some(mut plan) = Layout::new(n) else {
                continue;
            };
            let mut x = signal(n);
            let mut dst = vec![Z::default(); n];
            let mut expected = dst.clone();
            for turn in 0..=32 {
                let k = turn * 29 % n;
                let offsets = [k, (k + 1) % n, n - 1, k];
                x.data.assign(
                    &offsets,
                    &[
                        Z::new(0., -0.),
                        Z::new(-1., 0.25),
                        Z::new(0.3, -1.7),
                        Z::from(turn as f64),
                    ],
                    false,
                );
                let edits = offsets.map(|i| i as u16);
                plan.work().fill(Z::new(f64::NAN, f64::INFINITY));
                assert!(plan.refresh(
                    &x.data,
                    &mut dst,
                    if turn == 0 { None } else { Some(&edits) }
                ));
                with_plan(n, false, |p| p.read_into(&x.data, &mut expected));
                assert!(
                    equal_bits(&dst, &expected),
                    "n={n} pass={turn} mismatch {:?}",
                    dst.iter().zip(&expected).position(|(z, w)| z != w)
                );
            }
        }
    }

    #[test]
    fn sparse_fft_matches_dispatcher_and_reuses_work_after_admission() {
        let mut stages = Stages::default();
        #[cfg(target_arch = "x86_64")]
        let sizes = [997, 1024, 1025, 1075, 2048, 4096];
        #[cfg(any(target_arch = "wasm32", target_arch = "aarch64"))]
        let sizes = [997, 1025, 1075];
        for n in sizes {
            let mut input = signal(n);
            let mut output = None;
            let mut store = None;
            let mut address = None;
            for (j, k) in [0, 1, n - 1, n / 8, n / 2, 93, 0, n - 7]
                .into_iter()
                .enumerate()
            {
                let snapshot = input.clone();
                input.data.detach_cached(&mut store, 65536, true);
                input
                    .data
                    .assign(&[k], &[Z::new((j + 1) as f64, -0.)], false);
                let edits = input.data.edits_since(&snapshot.data);
                let result = stages.vector(&input, false, output, edits).unwrap();
                let full = vector(&input, false, None).unwrap();
                assert!(equal_bits(&result.data, &full.data), "n={n} pass={j}");
                if j > 0 {
                    #[cfg(target_arch = "x86_64")]
                    let enabled = is_x86_feature_detected!("avx")
                        && is_x86_feature_detected!("fma")
                        && (!n.is_multiple_of(25) || is_x86_feature_detected!("avx2"));
                    #[cfg(any(target_arch = "wasm32", target_arch = "aarch64"))]
                    let enabled = cfg!(target_feature = "simd128") || cfg!(target_arch = "aarch64");
                    if enabled {
                        assert!(stages.ready, "not admitted for n={n} at pass {j}");
                        let ptr = stages.layout.as_mut().unwrap().work().as_ptr();
                        assert_eq!(*address.get_or_insert(ptr), ptr);
                    }
                }
                output = Some(result);
            }
            // Breaking the proof must not leak a previous transform into
            // the next call, even if the new edits touch the old index.
            let mut unrelated = signal(n);
            unrelated.data[n - 2] = Z::new(9., -31.);
            let out = stages.vector(&unrelated, false, output, None).unwrap();
            assert!(!stages.ready);
            assert!(equal_bits(
                &out.data,
                &vector(&unrelated, false, None).unwrap().data
            ));
            unrelated.data[1] = Z::from(f64::INFINITY);
            let nonfinite = stages
                .vector(&unrelated, false, Some(out), Some(&[1]))
                .unwrap();
            assert!(!stages.ready);
            assert!(equal_bits(
                &nonfinite.data,
                &vector(&unrelated, false, None).unwrap().data
            ));
            let restored = signal(n);
            let inverse = stages.vector(&restored, true, None, Some(&[1])).unwrap();
            assert!(!stages.ready);
            assert!(equal_bits(
                &inverse.data,
                &vector(&restored, true, None).unwrap().data
            ));
        }
    }
}
