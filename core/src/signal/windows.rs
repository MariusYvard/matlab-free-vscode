//! Kaiser window evaluated without forming an overflowing Bessel ratio.
use super::{Result, M};

// I0(x) * exp(-x) for nonnegative x. The power series has positive terms.
// In the large-x expansion each term depends on the preceding odd square.
fn scaled_i0(x: f64) -> f64 {
    let (mut sum, mut term) = (1., 1.);
    if x < 50. {
        for i in 1..=128 {
            term *= (0.5 * x / i as f64).powi(2);
            sum += term;
            if term <= sum * f64::EPSILON {
                break;
            }
        }
        sum * (-x).exp()
    } else {
        for i in 1..=16 {
            let odd = (2 * i - 1) as f64;
            term *= odd * odd / (8. * i as f64) / x;
            sum += term;
            if term <= sum * f64::EPSILON {
                break;
            }
        }
        sum / std::f64::consts::TAU.sqrt() / x.sqrt()
    }
}

pub(super) fn kaiser(n: usize, beta: f64) -> Result<M> {
    if !beta.is_finite() || beta < 0. {
        return Err("Facteur de Kaiser réel, fini et positif ou nul attendu".into());
    }
    let den = scaled_i0(beta);
    M::new(n, 1, |i, _| {
        if n == 1 || beta == 0. {
            return 1.;
        }
        let x = (2 * i).abs_diff(n - 1) as f64 / (n - 1) as f64;
        let root = ((1. - x) * (1. + x)).sqrt();
        let exponent = -beta * x * x / (1. + root);
        exponent.exp() * scaled_i0(beta * root) / den
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kaiser_is_symmetric_even_for_large_parameters() {
        for beta in [0., 0.5, 6., 49.9, 50., 1000., 1e100] {
            let window = kaiser(65, beta).unwrap();
            assert_eq!(window.data[32].re, 1.);
            for (a, b) in window.data.iter().zip(window.data.iter().rev()) {
                assert_eq!(a, b);
                assert!((0. ..=1.).contains(&a.re));
            }
        }
        for beta in [-1., f64::NAN, f64::INFINITY] {
            assert!(kaiser(8, beta).is_err());
        }
    }
}
