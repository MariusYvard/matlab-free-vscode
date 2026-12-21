//! Fixed-step RK4. Preserve stage and arithmetic order across all targets.
use crate::Result;

pub(crate) fn advance(
    x: &mut [f64],
    h: f64,
    mut rhs: impl FnMut(f64, &[f64], &mut [f64]),
) -> Result<()> {
    // A one-state model only needs one scalar per stage vector.
    // Reuse k if a sampled state does not write its derivative.
    if let [state] = x {
        let mut k = [0.];
        let mut tmp = *state;
        let mut sum = 0.;
        for (t, weight, next) in [(0., 1., 0.5), (0.5, 2., 0.5), (0.5, 2., 1.), (1., 1., 0.)] {
            rhs(t, &[tmp], &mut k);
            sum += weight * k[0];
            tmp = *state + h * next * k[0];
        }
        *state += sum * h / 6.;
        return if state.is_finite() {
            Ok(())
        } else {
            Err("État non fini. Réduisez le pas ou vérifiez le modèle.".into())
        };
    }
    // Many closed loops have two states. Fixed arrays avoid the general
    // slice setup and the 48-double scratch clear on every solver interval.
    if let [a, b] = x {
        let mut k = [0.; 2];
        let mut tmp = [*a, *b];
        let mut sum = [0.; 2];
        for (t, weight, next) in [(0., 1., 0.5), (0.5, 2., 0.5), (0.5, 2., 1.), (1., 1., 0.)] {
            rhs(t, &tmp, &mut k);
            sum[0] += weight * k[0];
            sum[1] += weight * k[1];
            tmp[0] = *a + h * next * k[0];
            tmp[1] = *b + h * next * k[1];
        }
        *a += sum[0] * h / 6.;
        *b += sum[1] * h / 6.;
        return if a.is_finite() && b.is_finite() {
            Ok(())
        } else {
            Err("État non fini. Réduisez le pas ou vérifiez le modèle.".into())
        };
    }
    // Keep the three RK4 work vectors off the heap for small systems.
    // k must start at zero for any discrete state not written by rhs.
    let mut local = [0.; 3 * 16];
    let mut large;
    let n = 3 * x.len();
    let scratch = if n <= local.len() {
        &mut local[..n]
    } else {
        large = vec![0.; n];
        &mut large[..]
    };
    let (tmp, tail) = scratch.split_at_mut(x.len());
    let (k, sum) = tail.split_at_mut(x.len());
    tmp.copy_from_slice(x);
    for (t, weight, next) in [(0., 1., 0.5), (0.5, 2., 0.5), (0.5, 2., 1.), (1., 1., 0.)] {
        rhs(t, tmp, k);
        for i in 0..x.len() {
            sum[i] += weight * k[i];
            tmp[i] = x[i] + h * next * k[i];
        }
    }
    for (v, &s) in x.iter_mut().zip(sum.iter()) {
        *v += s * h / 6.;
        if !v.is_finite() {
            return Err("État non fini. Réduisez le pas ou vérifiez le modèle.".into());
        }
    }
    Ok(())
}
