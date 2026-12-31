//! Singular values for real matrices with two columns (or two rows).
//! Reduce once by Householder QR, then solve the 2-by-2 triangular problem.
use super::M;

fn length(x: f64, y: f64) -> f64 {
    let large = x.abs().max(y.abs());
    if large == 0. {
        return 0.;
    }
    let t = x.abs().min(y.abs()) / large;
    large * (1. + t * t).sqrt()
}

pub(super) fn spectrum(m: &M) -> Option<Vec<f64>> {
    let n = m.rows.max(m.cols);
    if m.single
        || m.rows.min(m.cols) != 2
        || n == 2
        || m.data
            .iter()
            .any(|z| z.re != 0. && !(1e-100..=1e100).contains(&z.re.abs()))
    {
        return None;
    }
    let at = |i, j| {
        if m.cols == 2 {
            m.get(i, j).re
        } else {
            m.get(j, i).re
        }
    };
    let head = at(0, 0);
    let tail = (1..n).map(|i| at(i, 0).powi(2)).sum::<f64>().sqrt();
    let mut second: Vec<_> = (0..n).map(|i| at(i, 1)).collect();
    let diag = if tail == 0. {
        head
    } else {
        let beta = -length(head, tail).copysign(head);
        let tau = (beta - head) / beta;
        let scale = 1. / (head - beta);
        let v = |i| at(i, 0) * scale;
        let projection = second[0] + (1..n).map(|i| v(i) * second[i]).sum::<f64>();
        let correction = tau * projection;
        second[0] -= correction;
        for (i, s) in second.iter_mut().enumerate().skip(1) {
            *s -= v(i) * correction;
        }
        beta
    };
    let off = second[0];
    let end = second[1..].iter().fold(0.0_f64, |norm, &s| norm.hypot(s));
    let (a, b) = (diag.abs().max(end), diag.abs().min(end));
    let first = 0.5 * ((a + b).hypot(off) + (a - b).hypot(off));
    // The product is |det(R)|. Form a bounded ratio first.
    let last = if first == 0. { 0. } else { b * (a / first) };
    Some(vec![first, last])
}
