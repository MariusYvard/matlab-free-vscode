//! Explicit four-lane layout changes shared by the engine and the FFT profiler.
use rustfft::num_complex::Complex64 as Z;

pub(super) fn gather(src: &[Z], stride: usize, dst: &mut [Z]) {
    let n = dst.len() / 4;
    let (a, rest) = dst.split_at_mut(n);
    let (b, rest) = rest.split_at_mut(n);
    let (c, d) = rest.split_at_mut(n);
    for ((((a, b), c), d), row) in a.iter_mut().zip(b).zip(c).zip(d).zip(src.chunks(stride)) {
        [*a, *b, *c, *d] = [row[0], row[1], row[2], row[3]];
    }
}
pub(super) fn scatter(src: &[Z], dst: &mut [Z], stride: usize) {
    let n = src.len() / 4;
    let (a, rest) = src.split_at(n);
    let (b, rest) = rest.split_at(n);
    let (c, d) = rest.split_at(n);
    for ((((a, b), c), d), row) in a.iter().zip(b).zip(c).zip(d).zip(dst.chunks_mut(stride)) {
        [row[0], row[1], row[2], row[3]] = [*a, *b, *c, *d];
    }
}
