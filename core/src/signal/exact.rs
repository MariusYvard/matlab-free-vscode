//! Real integer correlations can lose small lags through cancellation.
//! Accumulate exactly and round once if doubles alone could lose a unit.
use super::Z;

pub(crate) fn peak(signal: &[Z]) -> Option<f64> {
    let mut peak = 0.0_f64;
    for z in signal {
        // All supported signed and unsigned 32-bit samples fit. At most
        // 32 million products of two 50-bit samples fit in signed i128.
        if z.im != 0. || z.re.abs() > (1_u64 << 50) as f64 || z.re.fract() != 0. {
            return None;
        }
        peak = peak.max(z.re.abs());
    }
    Some(peak)
}

pub(crate) fn needed(a: Option<f64>, b: Option<f64>, len: usize) -> bool {
    matches!((a,b),(Some(a),Some(b)) if (len as f64)*a*b >= (1_u64<<53) as f64)
}

pub(crate) fn product<'a>(pairs: impl Iterator<Item = (&'a Z, &'a Z)>) -> Z {
    let sum = pairs
        .map(|(x, y)| (x.re as i64 as i128) * (y.re as i64 as i128))
        .sum::<i128>();
    Z::from(sum as f64)
}
