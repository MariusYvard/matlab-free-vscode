//! Small real SISO subset shared with the continuous block solver.
use crate::{
    matrix::Matrix,
    simulation::{advance, Transfer},
    value::Data as V,
    Result, Workspace,
};

fn vector(v: V) -> Result<Vec<f64>> {
    let m = v.matrix()?;
    if m.rows.min(m.cols) != 1 || m.data.len() > 20001 || !m.data.iter().all(|v| v.is_finite()) {
        return Err("Vecteur fini attendu (20 001 valeurs maximum)".into());
    }
    m.real_data()
}
fn column(v: &[f64]) -> Result<V> {
    Ok(V::Num(Matrix::new(v.len(), 1, |i, _| v[i])?))
}
fn tf(num: Vec<f64>, den: Vec<f64>) -> Result<V> {
    Transfer::new(num.clone(), den.clone())?;
    let mut r = Workspace::new();
    for (name, data) in [("Numerator", num), ("Denominator", den)] {
        r.insert(
            name.into(),
            V::Num(Matrix::new(1, data.len(), |_, j| data[j])?),
        );
    }
    Ok(V::Record(r))
}
fn system(v: V) -> Result<(Vec<f64>, Vec<f64>)> {
    if let V::Record(mut r) = v {
        let a = vector(r.remove("Numerator").ok_or("Numérateur absent")?)?;
        let b = vector(r.remove("Denominator").ok_or("Dénominateur absent")?)?;
        Transfer::new(a.clone(), b.clone())?;
        Ok((a, b))
    } else {
        Ok((vec![v.number()?], vec![1.]))
    }
}
fn product(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut out = vec![0.; a.len() + b.len() - 1];
    for (i, u) in a.iter().enumerate() {
        for (j, v) in b.iter().enumerate() {
            out[i + j] += u * v
        }
    }
    out
}
fn filter(mut args: Vec<V>) -> Result<V> {
    let x = args.pop().unwrap();
    let (r, c) = x.shape();
    let x = vector(x)?;
    let a = vector(args.pop().unwrap())?;
    let b = vector(args.pop().unwrap())?;
    if a[0] == 0. || (a.len() + b.len()) * x.len() > 5000000 {
        return Err("Filtre trop grand ou a(1) nul".into());
    }
    let mut y = vec![0.; x.len()];
    for i in 0..x.len() {
        let feed: f64 = b
            .iter()
            .take(i + 1)
            .enumerate()
            .map(|(j, n)| n * x[i - j])
            .sum();
        let back: f64 = a
            .iter()
            .take(i + 1)
            .enumerate()
            .skip(1)
            .map(|(j, n)| n * y[i - j])
            .sum();
        y[i] = (feed - back) / a[0];
    }
    Ok(V::Num(Matrix::new(r, c, |i, j| y[i + j * r])?))
}
pub fn call(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    match (name, args.len(), nout) {
        ("filter", 3, 1) => return Ok(vec![filter(args)?]),
        ("tf", 2, 1) => {
            let den = vector(args.pop().unwrap())?;
            return Ok(vec![tf(vector(args.pop().unwrap())?, den)?]);
        }
        ("feedback", 2 | 3, 1) => {
            let sign = if args.len() == 3 {
                args.pop().unwrap().number()?
            } else {
                -1.
            };
            if sign.abs() != 1. {
                return Err("Signe de rétroaction ±1 attendu".into());
            }
            let (c, d) = system(args.pop().unwrap())?;
            let (a, b) = system(args.pop().unwrap())?;
            let mut den = product(&b, &d);
            let loop_num = product(&a, &c);
            for (p, q) in den.iter_mut().rev().zip(loop_num.iter().rev()) {
                *p -= sign * q
            }
            return Ok(vec![tf(product(&a, &d), den)?]);
        }
        ("dcgain", 1, 1) => {
            let (a, b) = system(args.pop().unwrap())?;
            if *b.last().unwrap() == 0. {
                return Err("Gain statique non défini à zéro".into());
            }
            return Ok(vec![V::scalar(a.last().unwrap() / b.last().unwrap())]);
        }
        ("step" | "impulse", 2, 1 | 2) | ("lsim", 3, 1 | 2) => {}
        _ => return Err(format!("Signature non prise en charge pour {name}")),
    }
    let time = vector(args.pop().unwrap())?;
    if time.len() < 2 || time[0] != 0. || time.windows(2).any(|p| p[1] <= p[0]) {
        return Err("Temps croissants à partir de zéro attendus".into());
    }
    let u = match name {
        "lsim" => vector(args.pop().unwrap())?,
        "step" => vec![1.; time.len()],
        _ => vec![0.; time.len()],
    };
    if u.len() != time.len() {
        return Err("La commande et le temps doivent avoir la même longueur".into());
    }
    let (a, b) = system(args.pop().unwrap())?;
    let tf = Transfer::new(a, b)?;
    let mut x = vec![0.; tf.order()];
    if name == "impulse" {
        if tf.direct != 0. {
            return Err("Réponse impulsionnelle avec terme direct non prise en charge".into());
        }
        if let Some(last) = x.last_mut() {
            *last = 1.
        }
    }
    let mut y = vec![];
    for (i, &t) in time.iter().enumerate() {
        if i > 0 {
            advance(&mut x, t - time[i - 1], |f, x, dx| {
                tf.derivative(x, (1. - f) * u[i - 1] + f * u[i], dx)
            })?;
        }
        y.push(tf.output(&x, u[i]))
    }
    let mut out = vec![column(&y)?];
    if nout == 2 {
        out.push(column(&time)?)
    }
    Ok(out)
}
