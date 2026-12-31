//! Arity, options, scalar expansion and shapes shared by three scalar families.
use super::integrals::{beta, gamma, negative_gamma, psi};
use super::{cylindrical, probability, Data, Matrix, Result};

pub(super) fn evaluate(name: &str, mut args: Vec<Data>) -> Result<Data> {
    let is_bessel = matches!(
        name,
        "besseli" | "besselj" | "besselk" | "bessely" | "besselh"
    );
    let mut kind = 1;
    if name == "besselh" && args.len() >= 3 {
        kind = match args.remove(1).number()? {
            1. => 1,
            2. => 2,
            _ => return Err("Espèce de Hankel 1 ou 2 attendue".into()),
        };
    }
    let mut k = 0;
    let mut upper = false;
    let mut scaled = false;
    let arity = match name {
        "betainc" | "betaincinv" => 3,
        "gammainc" | "gammaincinv" => 2,
        "psi" => 1,
        _ if is_bessel => 2,
        _ => probability::options(name, &mut args, &mut upper)?,
    };
    if args.len() == arity + 1 {
        if name == "psi" {
            let order = args.remove(0).number()?;
            if order.fract() != 0.0 || !(0.0..=16.0).contains(&order) {
                return Err("Ordre de psi entier de 0 à 16 attendu".into());
            }
            k = order as i32;
        } else if is_bessel {
            scaled = match args.pop().unwrap().number()? {
                0. => false,
                1. => true,
                _ => return Err("Échelle de Bessel 0 ou 1 attendue".into()),
            };
        } else if matches!(name, "betainc" | "gammainc" | "gammaincinv" | "betaincinv") {
            (upper, scaled) = match args.pop().unwrap().text()?.to_ascii_lowercase().as_str() {
                "lower" => (false, false),
                "upper" => (true, false),
                "scaledlower" if name == "gammainc" => (false, true),
                "scaledupper" if name == "gammainc" => (true, true),
                _ => return Err("Queue ou échelle inconnue".into()),
            }
        }
    }
    if args.len() != arity {
        return Err(format!("Nombre d’arguments incorrect pour {name}"));
    }
    let mut dims = vec![1, 1];
    let mut shape = (1, 1);
    let mut inputs = Vec::new();
    let mut complex_input = false;
    for (i, arg) in args.into_iter().enumerate() {
        // Logical variates are observations 0 and 1. Only a subset of
        // distribution families accepts logical parameters as well.
        let logical = match name {
            "normpdf" | "normcdf" | "raylpdf" | "raylcdf" | "tpdf" | "tcdf" | "tinv"
            | "chi2pdf" | "chi2cdf" | "chi2inv" => true,
            "exppdf" | "expcdf" | "expinv" | "poisspdf" | "poisscdf" | "wblpdf" | "wblcdf" => {
                i == 0
            }
            _ => false,
        };
        let dim = arg.dims();
        if dim != [1, 1] {
            if dims != [1, 1] && dims != dim {
                return Err("Même forme ou expansion scalaire attendue".into());
            }
            dims = dim;
        }
        let m = match arg {
            Data::Empty => {
                shape = (0, 0);
                continue;
            }
            Data::Num(m) | Data::Tensor(_, m) if !m.logical || logical => m,
            _ => return Err("Tableau dense attendu".into()),
        };
        if m.complex() && !(i == 1 && is_bessel) {
            if !matches!(
                name,
                "normpdf"
                    | "normcdf"
                    | "exppdf"
                    | "expcdf"
                    | "raylpdf"
                    | "raylcdf"
                    | "wblpdf"
                    | "wblcdf"
                    | "expinv"
                    | "poisspdf"
                    | "poisscdf"
                    | "tpdf"
                    | "chi2pdf"
                    | "tinv"
                    | "chi2inv"
            ) || i >= 2
            {
                return Err("Argument réel attendu".into());
            }
            complex_input = true;
        }
        if m.data.len() != 1 {
            shape = (m.rows, m.cols)
        }
        inputs.push(m);
    }
    if shape == (0, 0) {
        return Ok(Data::Empty);
    }
    let mut negative_axis = false;
    let mut out = Matrix::new(shape.0, shape.1, |_, _| 0.0)?;
    for (i, y) in out.data.iter_mut().enumerate() {
        let get = |j: usize| {
            let v = &inputs[j].data;
            v[if v.len() == 1 { 0 } else { i }]
        };
        let x = get(0).re;
        *y = match name {
            "betainc" => beta(x, get(1).re, get(2).re, upper)?.into(),
            "gammainc" if x < 0. => {
                negative_axis = true;
                negative_gamma(x, get(1).re, upper, scaled)?
            }
            "gammainc" => gamma(x, get(1).re, upper, scaled)?.into(),
            "psi" => psi(x, k)?.into(),
            "expinv" | "poisspdf" | "poisscdf" | "tpdf" | "chi2pdf" | "tinv" | "chi2inv"
                if complex_input =>
            {
                probability::complex_observation(name, get(0), get(1), upper)?
            }
            "normcdf" if complex_input => {
                let t = get(0) - get(1);
                if t.im != 0. {
                    return Err("Écart réel attendu pour normcdf".into());
                }
                probability::evaluate(name, t.re, 0., get(2).re, upper)?.into()
            }
            "exppdf" | "expcdf" | "raylpdf" | "raylcdf" | "wblpdf" | "wblcdf" if complex_input => {
                let k = if arity == 3 { get(2).re } else { 1. };
                probability::complex_scale(
                    name,
                    get(0),
                    get(1),
                    k,
                    upper,
                    inputs.iter().any(|m| m.single),
                )?
            }
            "normpdf" if complex_input => {
                let sigma = get(2).re;
                if sigma <= 0. || !sigma.is_finite() {
                    f64::NAN.into()
                } else {
                    let z = (get(0) - get(1)) / sigma;
                    (z * z * -0.5).exp() / std::f64::consts::TAU.sqrt() / sigma
                }
            }
            _ if is_bessel => cylindrical::evaluate(name, x, get(1), kind, scaled)?,
            _ => probability::evaluate(
                name,
                x,
                if arity > 1 { get(1).re } else { 0. },
                if arity > 2 { get(2).re } else { 0. },
                upper,
            )?
            .into(),
        }
    }
    if name == "gammainc" {
        // MATLAB keeps the imaginary plane on the negative axis even
        // when all its components are zero. Mark after the last write.
        out = out.precision(inputs.iter().any(|m| m.single));
        if negative_axis {
            out.data.mark_complex();
        }
    }
    Data::shaped(dims, out)
}
