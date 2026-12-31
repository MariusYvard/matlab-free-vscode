//! Real matrices with two columns or two rows. A single Householder step
//! leaves a triangular 2-by-2 problem, without forming normal equations.
use super::M;

pub(super) struct Pair {
    pub first: f64,
    pub last: f64,
    pub inverse: Option<[f64; 4]>,
}

pub(super) fn reduce(m: &M) -> Option<Pair> {
    if m.rows.min(m.cols) != 2 {
        return None;
    }
    // Squaring and taking a reciprocal are safe within these ranges.
    let range = if m.single {
        1e-14..=1e14
    } else {
        1e-100..=1e100
    };
    if m.data
        .iter()
        .any(|z| z.re != 0. && !range.contains(&z.re.abs()))
    {
        return None;
    }
    Some(if m.single { single(m) } else { double(m) })
}

// Round intermediate products in the input precision, particularly the
// small trailing residual of a nearly dependent pair.
macro_rules! factor {
    ($name:ident,$ty:ty) => {
        fn $name(m: &M) -> Pair {
            let n = m.rows.max(m.cols);
            let at = |i, j| {
                if m.cols == 2 {
                    m.get(i, j).re as $ty
                } else {
                    m.get(j, i).re as $ty
                }
            };
            let head = at(0, 0);
            // Normalize the tail before summing its squares. Divide each entry
            // directly, without rounding a reciprocal to the input precision.
            let peak = (1..n).map(|i| at(i, 0).abs()).fold(0. as $ty, <$ty>::max);
            let tail = if peak == 0. {
                0.
            } else {
                peak * (1..n)
                    .map(|i| (at(i, 0) / peak).powi(2))
                    .sum::<$ty>()
                    .sqrt()
            };
            let mut second: Vec<_> = (0..n).map(|i| at(i, 1)).collect();
            let mut q = [1., 0., 1.];
            let diag = if tail == 0. {
                head
            } else {
                let large = head.abs().max(tail);
                let ratio = head.abs().min(tail) / large;
                let beta = -(large * (1. + ratio * ratio).sqrt()).copysign(head);
                let tau = (beta - head) / beta;
                let v = |i| at(i, 0) / (head - beta);
                // MATLAB's MKL "auto" and "AVX512_E1" probes differ on
                // dependent columns. Choose one scalar order for all hosts:
                // adding left-to-right and rounding the rank-one product
                // before subtraction matches the "auto" reference here.
                let dot = (1..n).fold(second[0], |acc, i| acc + v(i) * second[i]);
                let correction = tau * dot;
                second[0] -= correction;
                for (i, s) in second.iter_mut().enumerate().skip(1) {
                    *s -= correction * v(i);
                }
                if n == 2 {
                    let t = v(1);
                    q = [1. - tau, -tau * t, 1. - tau * t * t];
                }
                beta
            };
            let off = second[0];
            let end = second[1..].iter().fold(0. as $ty, |norm, &s| norm.hypot(s));
            let (a, b) = (diag.abs().max(end), diag.abs().min(end));
            let first = 0.5 * ((a + b).hypot(off) + (a - b).hypot(off));
            // The product is |det(R)|. Form a bounded ratio first.
            let last = if first == 0. { 0. } else { b * (a / first) };
            let inverse = if n == 2 && diag != 0. && second[1] != 0. {
                let l = q[1] / second[1];
                let r = q[2] / second[1];
                let entries =
                    [(q[0] - off * l) / diag, l, (q[1] - off * r) / diag, r].map(f64::from);
                entries.iter().all(|z| z.is_finite()).then_some(entries)
            } else {
                None
            };
            Pair {
                first: f64::from(first),
                last: f64::from(last),
                inverse,
            }
        }
    };
}
factor!(single, f32);
factor!(double, f64);
