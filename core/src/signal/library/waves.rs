use super::*;

fn parameter(arg: Option<&V>, default: f64) -> Result<f64> {
    let value = match arg {
        None | Some(V::Empty) => default,
        Some(v) => v.clone().number()?,
    };
    if !value.is_finite() {
        return Err("Paramètre réel fini attendu".into());
    }
    Ok(value)
}

fn chirp(t: &mut [Z], mut args: &[V]) -> Result<()> {
    let output = args.last().and_then(|v| v.text().ok());
    if matches!(output, Some("real" | "complex")) {
        args = &args[..args.len() - 1];
    }
    if !(3..=6).contains(&args.len()) {
        return Err("Arguments de chirp incorrects".into());
    }
    let method = args.get(3).map(V::text).transpose()?.unwrap_or("linear");
    let f0 = parameter(
        args.first(),
        if method == "logarithmic" { 1e-6 } else { 0. },
    )?;
    let t1 = parameter(args.get(1), 1.)?;
    let f1 = parameter(args.get(2), 100.)?;
    let phi = parameter(args.get(4), 0.)?.to_radians();
    if t1 <= 0.
        || !matches!(method, "linear" | "quadratic" | "logarithmic")
        || (method == "logarithmic" && (f0 <= 0. || f1 <= 0.))
    {
        return Err("Durée, fréquences ou méthode de chirp incorrectes".into());
    }
    let reflected = match args.get(5).map(V::text).transpose()? {
        None => false,
        Some("convex") if method == "quadratic" => f1 > f0,
        Some("concave") if method == "quadratic" => f1 < f0,
        _ => return Err("Forme de chirp quadratique incorrecte".into()),
    };
    let rate = if method == "logarithmic" {
        (f1 / f0).ln() / t1
    } else {
        0.
    };
    for sample in t {
        let t = sample.re;
        let u = t / t1;
        let cycles = match method {
            "quadratic" if reflected => t * (f0 + (f1 - f0) * u * (1. - u / 3.)),
            "quadratic" => t * (f0 + (f1 - f0) * u * u / 3.),
            "logarithmic" if rate != 0. => f0 * (rate * t).exp_m1() / rate,
            _ => t * (f0 + (f1 - f0) * u / 2.),
        };
        let phase = TAU * cycles + phi;
        *sample = if output == Some("complex") {
            Z::from_polar(1., phase)
        } else {
            Z::from(phase.cos())
        };
    }
    Ok(())
}

pub(super) fn generate(name: &str, mut args: Vec<V>) -> Result<V> {
    let times = args.remove(0);
    let dims = times.dims();
    let mut m = match times {
        V::Num(m) | V::Tensor(_, m) if !m.complex() => m.typed(false),
        _ => return Err("Temps réels attendus".into()),
    };
    if name == "chirp" {
        chirp(&mut m.data, &args)?;
        return V::shaped(dims, m);
    }
    let w = parameter(args.first(), if name == "square" { 50. } else { 1. })?;
    let skew = parameter(args.get(1), 0.)?;
    match name {
        "square" if (0. ..=100.).contains(&w) => {}
        "sawtooth" if (0. ..=1.).contains(&w) => {}
        "tripuls" | "rectpuls" if w > 0. && (-1. ..=1.).contains(&skew) => {}
        _ => return Err("Largeur, asymétrie ou rapport cyclique incorrect".into()),
    }
    for z in m.data.iter_mut() {
        let t = z.re;
        z.re = match name {
            "square" => {
                if t.rem_euclid(TAU) < TAU * (w / 100.) {
                    1.
                } else {
                    -1.
                }
            }
            "sawtooth" => {
                let u = t.rem_euclid(TAU) / TAU;
                if u < w || w == 1. {
                    2. * u / w - 1.
                } else {
                    1. - 2. * (u - w) / (1. - w)
                }
            }
            "rectpuls" => {
                if (-w / 2. ..w / 2.).contains(&t) {
                    1.
                } else {
                    0.
                }
            }
            _ => {
                let u = 2. * t / w;
                if !(-1. ..=1.).contains(&u) {
                    0.
                } else if u == skew {
                    1.
                } else if u < skew {
                    (1. + u) / (1. + skew)
                } else {
                    (1. - u) / (1. - skew)
                }
            }
        };
    }
    V::shaped(dims, m)
}
