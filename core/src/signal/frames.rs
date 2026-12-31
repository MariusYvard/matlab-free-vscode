//! Signal framing, radix permutations and filter parameter conversion.
use super::{count, vector, Result, M, MAX, V, Z};
use std::f64::consts::FRAC_PI_2;

pub(crate) fn call(name: &str, args: &[V], nout: usize) -> Result<Vec<V>> {
    match (name, args, nout) {
        ("bitrevorder", [V::Num(m)], 1..=2) => reverse(m, 2, nout),
        ("digitrevorder", [V::Num(m), r], 1..=2) => reverse(m, count(r.clone().number()?)?, nout),
        ("buffer", [V::Num(x), n, rest @ ..], 1) if rest.len() <= 2 => {
            frame(x, count(n.clone().number()?)?, rest)
        }
        ("db", [V::Num(x), rest @ ..], 1) => db(x, rest),
        ("buttord", [p, s, r, a, rest @ ..], 1..=2) => order(
            p.clone().number()?,
            s.clone().number()?,
            r.clone().number()?,
            a.clone().number()?,
            rest,
            nout,
        ),
        ("eqtflength", [V::Num(b), V::Num(a)], 1..=4) => equalize(b, a, nout),
        _ => Err(format!(
            "Arguments ou nombre de sorties non pris en charge pour {name}"
        )),
    }
}

fn reverse(x: &M, r: usize, nout: usize) -> Result<Vec<V>> {
    if !(2..=36).contains(&r) {
        return Err("Base entière de 2 à 36 attendue".into());
    }
    let row = x.rows == 1;
    let n = if row { x.cols } else { x.rows };
    let mut digits = 0;
    let mut size = n;
    while size > 1 && size.is_multiple_of(r) {
        digits += 1;
        size /= r;
    }
    if size != 1 {
        return Err("La longueur doit être une puissance de la base".into());
    }
    let index: Vec<_> = (0..n)
        .map(|mut i| {
            let mut j = 0;
            for _ in 0..digits {
                j = j * r + i % r;
                i /= r;
            }
            j
        })
        .collect();
    let y = M::new(x.rows, x.cols, |i, j| {
        if row {
            x.get(0, index[j])
        } else {
            x.get(index[i], j)
        }
    })?;
    let mut result = vec![V::Num(y.typed(x.logical).precision(x.single))];
    if nout == 2 {
        result.push(V::Num(M::new(1, n, |_, j| (index[j] + 1) as f64)?))
    }
    Ok(result)
}

fn frame(x: &M, n: usize, rest: &[V]) -> Result<Vec<V>> {
    vector(x)?;
    let overlap = rest.first().map_or(Ok(0.), |p| p.clone().number())?;
    if overlap.fract() != 0. || overlap >= n as f64 || overlap < -(MAX as f64) {
        return Err("Recouvrement entier inférieur à la taille de trame attendu".into());
    }
    let stride = (n as isize - overlap as isize) as usize;
    let mut lead = overlap.max(0.) as usize;
    let mut skip = 0;
    let mut fill = None;
    if let Some(opt) = rest.get(1) {
        if overlap < 0. {
            let k = opt.clone().number()?;
            if k.fract() != 0. || !(0. ..=-overlap).contains(&k) {
                return Err("Décalage initial invalide".into());
            }
            skip = k as usize;
        } else if opt.text().is_ok_and(|s| s.eq_ignore_ascii_case("nodelay")) {
            lead = 0;
        } else if let V::Num(m) = opt {
            vector(m)?;
            if m.single != x.single || m.logical != x.logical {
                return Err("Le préfixe et le signal doivent avoir le même type".into());
            }
            if m.data.len() != lead {
                return Err("Taille de préfixe incompatible".into());
            }
            fill = Some(m);
        } else {
            return Err("Initialisation de trame invalide".into());
        }
    }
    let len = x.data.len();
    let cols = if overlap > 0. && lead == 0 {
        1 + len.saturating_sub(n).div_ceil(stride)
    } else {
        len.saturating_sub(skip).div_ceil(stride)
    };
    if cols == 0 {
        return Ok(vec![V::vacant(
            n,
            0,
            if x.single { "single" } else { "double" },
        )?]);
    }
    let y = M::new(n, cols, |i, j| {
        let k = j * stride + i + skip;
        if k < lead {
            fill.map_or(Z::default(), |m| m.data[k])
        } else {
            x.data.get(k - lead).copied().unwrap_or_default()
        }
    })?;
    Ok(vec![V::Num(y.precision(x.single))])
}

// Reconstruct log10(p) from a fraction on the same side of one as p.
// Split log10(2) so the small remainder is added to the mantissa term
// before the exponent term is rounded. Keep this order across targets.
fn single_power_db(p: f32) -> f32 {
    if p == 0. {
        return f32::NEG_INFINITY;
    }
    if !p.is_finite() {
        return p;
    }
    const HIGH: f32 = f32::from_bits(std::f32::consts::LOG10_2.to_bits() & !0x7f);
    const LOW: f32 = (std::f64::consts::LOG10_2 - HIGH as f64) as f32;
    let (fraction, exponent) = libm::frexpf(p);
    let (m, k) = if exponent > 0 {
        (fraction * 2., (exponent - 1) as f32)
    } else {
        (fraction, exponent as f32)
    };
    let tail = libm::log(f64::from(m)) as f32 * std::f32::consts::LOG10_E;
    let log_power = k * HIGH + (k * LOW + tail);
    // The independent rounding probe reproduces this translation in the
    // input precision, including the loss of small differences near 1 W.
    (10. * log_power + 300.) - 300.
}

fn db(x: &M, rest: &[V]) -> Result<Vec<V>> {
    let (power, r) = match rest {
        [] => (false, 1.),
        [V::Num(r)] => (false, r.number()?),
        [s] if s.text()?.eq_ignore_ascii_case("power") => (true, 1.),
        [s, V::Num(r)] if s.text()?.eq_ignore_ascii_case("power") => (true, r.number()?),
        [s] if s.text()?.eq_ignore_ascii_case("voltage") => (false, 1.),
        [s, r] if s.text()?.eq_ignore_ascii_case("voltage") => (false, r.clone().number()?),
        _ => return Err("Mesure de tension ou de puissance attendue".into()),
    };
    if !r.is_finite() || r <= 0. || power && x.data.iter().any(|z| z.im != 0. || z.re < 0.) {
        return Err("Résistance positive et puissance réelle non négative attendues".into());
    }
    let offset = 10. * r.log10();
    let y = M::new(x.rows, x.cols, |i, j| {
        let z = x.get(i, j);
        if x.single {
            // A single-precision square can overflow or underflow before
            // the load is applied, even when the voltage itself is finite.
            let p = if power {
                z.re as f32
            } else {
                let v = z.norm() as f32;
                v * v / r as f32
            };
            return f64::from(single_power_db(p));
        }
        let level = if power {
            10. * z.re.log10()
        } else {
            20. * z.norm().log10() - offset
        };
        (level + 300.) - 300.
    })?;
    Ok(vec![V::Num(y.precision(x.single))])
}

// Estimate minimum order from the low-pass prototype. Pin the attenuation
// at the stopband edge after rounding the order up to an integer.
fn order(p: f64, s: f64, r: f64, a: f64, rest: &[V], nout: usize) -> Result<Vec<V>> {
    let analog = match rest {
        [] => false,
        [arg] if arg.text()?.eq_ignore_ascii_case("s") => true,
        _ => return Err("Option analogique s attendue".into()),
    };
    if ![p, s, r, a].iter().all(|z| z.is_finite() && *z > 0.)
        || p == s
        || r >= a
        || (!analog && p.max(s) >= 1.)
    {
        return Err("Fréquences ou atténuations incompatibles".into());
    }
    let warp = |f: f64| if analog { f } else { (FRAC_PI_2 * f).tan() };
    let ratio = warp(s).ln() - warp(p).ln();
    let attenuation = |db: f64| (std::f64::consts::LN_10 * db / 10.).exp_m1().ln();
    let n = ((attenuation(a) - attenuation(r)) / (2. * ratio.abs())).ceil();
    if !n.is_finite() || !(1. ..=9007199254740991.).contains(&n) {
        return Err("Ordre non représentable".into());
    }
    let mut out = vec![V::scalar(n)];
    if nout == 2 {
        let c = warp(s) * (-ratio.signum() * attenuation(a) / (2. * n)).exp();
        out.push(V::scalar(if analog { c } else { c.atan() / FRAC_PI_2 }));
    }
    Ok(out)
}

fn equalize(b: &M, a: &M, nout: usize) -> Result<Vec<V>> {
    vector(b)?;
    vector(a)?;
    let order = |x: &M| x.data.iter().rposition(|z| *z != Z::default()).unwrap_or(0);
    let (nb, na) = (order(b), order(a));
    let n = 1 + nb.max(na);
    let mut out = Vec::with_capacity(nout);
    for x in [b, a].into_iter().take(nout) {
        let v = M::new(1, n, |_, j| x.data.get(j).copied().unwrap_or_default())?;
        out.push(V::Num(v.precision(x.single)))
    }
    out.extend(
        [nb, na]
            .into_iter()
            .take(nout.saturating_sub(2))
            .map(|k| V::scalar(k as f64)),
    );
    Ok(out)
}
