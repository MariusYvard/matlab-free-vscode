//! Real state-space and transfer models for scripts and the block solver.
mod mimo;
use crate::{
    matrix::Matrix,
    simulation::{advance, Transfer},
    value::Data as V,
    Result, Workspace,
};
pub(crate) use mimo::multi;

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
use crate::{
    linear::{self, State},
    matrix::Z,
};
use serde_json::{json, Value};
use std::f64::consts::PI;

fn period(x: f64) -> Result<f64> {
    if x.is_finite() && x > 0. {
        Ok(x)
    } else {
        Err("Période d’échantillonnage strictement positive attendue".into())
    }
}
fn row(v: &[f64]) -> Result<V> {
    Ok(V::Num(Matrix::new(1, v.len(), |_, j| v[j])?))
}
fn record(fields: Vec<(&str, V)>, ts: f64) -> V {
    let mut r: Workspace = fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
    r.insert("Ts".into(), V::scalar(ts));
    V::Record(r)
}
fn tf(num: Vec<f64>, den: Vec<f64>, ts: f64) -> Result<V> {
    let num = linear::trim(num);
    let den = linear::trim(den);
    if num.is_empty()
        || den.is_empty()
        || den[0] == 0.
        || den.len() > 17
        || num.len() > 18
        || !num.iter().chain(&den).all(|n| n.is_finite())
    {
        return Err("Polynômes réels finis attendus, dénominateur non nul d’ordre ≤ 16".into());
    }
    Ok(record(
        vec![("Numerator", row(&num)?), ("Denominator", row(&den)?)],
        ts,
    ))
}
fn ss(s: &State, ts: f64) -> Result<V> {
    let n = s.order();
    if n == 0 {
        return tf(vec![s.direct], vec![1.], ts);
    }
    Ok(record(
        vec![
            ("A", V::Num(Matrix::new(n, n, |i, j| s.a[(i, j)])?)),
            ("B", column(s.b.as_slice())?),
            ("C", row(s.c.as_slice())?),
            ("D", V::scalar(s.direct)),
        ],
        ts,
    ))
}
struct Model {
    num: Vec<f64>,
    den: Vec<f64>,
    ts: f64,
    state: Option<State>,
}
impl Model {
    fn read(value: V) -> Result<Self> {
        let V::Record(mut r) = value else {
            return Ok(Self {
                num: vec![value.number()?],
                den: vec![1.],
                ts: 0.,
                state: None,
            });
        };
        let ts = r.remove("Ts").map(V::number).transpose()?.unwrap_or(0.);
        if ts != 0. {
            period(ts)?;
        }
        let mut get = |key: &str| r.remove(key).ok_or_else(|| format!("Champ {key} absent"));
        if let Ok(a) = get("A") {
            let state = State::from_matrices(
                a.matrix()?,
                get("B")?.matrix()?,
                get("C")?.matrix()?,
                get("D")?.number()?,
            )?;
            let (num, den) = state.polynomials();
            return Ok(Self {
                num,
                den,
                ts,
                state: Some(state),
            });
        }
        let num = vector(get("Numerator")?)?;
        let den = vector(get("Denominator")?)?;
        if den[0] == 0. || den.len() > 17 || num.len() > 18 {
            return Err("Polynômes invalides".into());
        }
        Ok(Self {
            num,
            den,
            ts,
            state: None,
        })
    }
    fn dynamics(self) -> Result<State> {
        if let Some(s) = self.state {
            Ok(s)
        } else {
            Ok(State::companion(Transfer::new(self.num, self.den)?))
        }
    }
    fn at(&self, w: f64) -> Result<Z> {
        let z = if self.ts > 0. {
            Z::from_polar(1., w * self.ts)
        } else {
            Z::new(0., w)
        };
        let poly = |p: &[f64]| p.iter().fold(Z::default(), |acc, &c| acc * z + c);
        let h = if let Some(s) = &self.state {
            s.frequency(z)?
        } else {
            poly(&self.num) / poly(&self.den)
        };
        if !h.is_finite() {
            return Err("Réponse non finie ou pôle sur la fréquence demandée".into());
        }
        Ok(h)
    }
}
fn log_grid(a: f64, b: f64, n: usize) -> Result<Vec<f64>> {
    if !(1..=20000).contains(&n) {
        return Err("1 à 20 000 fréquences attendues".into());
    }
    Ok((0..n)
        .map(|k| {
            10f64.powf(if k + 1 == n {
                b
            } else {
                a + (b - a) * k as f64 / (n - 1) as f64
            })
        })
        .collect())
}
struct Spectrum {
    w: Vec<f64>,
    h: Vec<Z>,
}
fn frequencies(ts: f64, input: Option<V>) -> Result<Vec<f64>> {
    let w = if let Some(w) = input {
        vector(w)?
    } else {
        let end = if ts > 0. { (PI / ts).log10() } else { 3. };
        log_grid(end - 6., end, 401)?
    };
    if w.iter().any(|v| !v.is_finite() || *v < 0.) {
        return Err("Pulsations positives ou nulles attendues".into());
    }
    Ok(w)
}
impl Spectrum {
    fn new(mut args: Vec<V>) -> Result<Self> {
        if !(1..=2).contains(&args.len()) {
            return Err("Système et fréquences facultatives attendus".into());
        }
        let sys = Model::read(args.remove(0))?;
        let w = frequencies(sys.ts, args.pop())?;
        let h = w.iter().map(|&v| sys.at(v)).collect::<Result<_>>()?;
        Ok(Self { w, h })
    }
    fn polar(&self) -> (Vec<f64>, Vec<f64>) {
        let mut phase = Vec::new();
        let mut previous = 0.;
        let mut offset = 0.;
        for (i, z) in self.h.iter().enumerate() {
            let angle = z.arg().to_degrees();
            if i > 0 {
                if angle - previous > 180. {
                    offset -= 360.
                }
                if angle - previous < -180. {
                    offset += 360.
                }
            }
            phase.push(angle + offset);
            previous = angle;
        }
        (self.h.iter().map(|z| z.norm()).collect(), phase)
    }
    fn cartesian(&self) -> (Vec<f64>, Vec<f64>) {
        (
            self.h.iter().map(|v| v.re).collect(),
            self.h.iter().map(|v| v.im).collect(),
        )
    }
}
pub fn plots(name: &str, args: Vec<V>) -> Result<Vec<Value>> {
    if multi(args.first()) {
        return mimo::plots(name, args);
    }
    draw_spectrum(name, Spectrum::new(args)?)
}
fn draw_spectrum(name: &str, response: Spectrum) -> Result<Vec<Value>> {
    if name == "nyquist" {
        let (x, y) = response.cartesian();
        return Ok(vec![
            json!({"kind":"plot","title":"Nyquist","xlabel":"Partie réelle","ylabel":"Partie imaginaire","x":x,"y":y,"nyquist":true,"omega":response.w}),
        ]);
    }
    if response.w[0] <= 0. || response.w.windows(2).any(|p| p[0] >= p[1]) {
        return Err("Bode exige des pulsations croissantes strictement positives".into());
    }
    let (mut gain, phase) = response.polar();
    for v in &mut gain {
        if *v == 0. {
            return Err("Gain nul non représentable en décibels".into());
        }
        *v = 20. * v.log10();
    }
    let plot = |title: &str, y: &[f64], color: &str| json!({"kind":"plot","title":title,"xlabel":"Pulsation (rad/s)","logX":true,"x":response.w,"y":y,"color":color});
    Ok(vec![
        plot("Bode · Gain (dB)", &gain, "#317fee"),
        plot("Bode · Phase (°)", &phase, "#0aa78c"),
    ])
}
fn response(v: &[Z]) -> Result<V> {
    let m = Matrix::new(1, v.len(), |_, j| v[j])?;
    if v.len() == 1 {
        Ok(V::Num(m))
    } else {
        Ok(V::Tensor(vec![1, 1, v.len()], m))
    }
}
pub(crate) fn product(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut out = vec![0.; a.len() + b.len() - 1];
    for (i, u) in a.iter().enumerate() {
        for (j, v) in b.iter().enumerate() {
            out[i + j] += u * v
        }
    }
    out
}
// Transposed direct form II. Each independent lane owns an order-by-one
// delay vector, even when the signal itself runs along the rows.
fn filter(mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let dim = if args.len() == 5 {
        Some(args.pop().unwrap().number()?)
    } else {
        None
    };
    let initial = if args.len() == 4 {
        args.pop().unwrap()
    } else {
        V::Empty
    };
    let mut x = args.pop().unwrap().matrix()?;
    let mut a = args.pop().unwrap().matrix()?;
    let mut b = args.pop().unwrap().matrix()?;
    if [&a, &b].iter().any(|m| {
        m.rows.min(m.cols) != 1 || m.data.len() > 20001 || !m.data.iter().all(|v| v.is_finite())
    }) || a.data[0] == Z::default()
        || (a.data.len() + b.data.len()) * x.data.len() > 5_000_000
    {
        return Err("Coefficients invalides, filtre trop grand ou a(1) nul".into());
    }
    let along_rows = match dim {
        Some(1.) => false,
        Some(2.) => true,
        None => x.rows == 1,
        _ => return Err("Dimension 1 ou 2 attendue".into()),
    };
    let (length, lanes) = if along_rows {
        (x.cols, x.rows)
    } else {
        (x.rows, x.cols)
    };
    let order = a.data.len().max(b.data.len()) - 1;
    let scale = a.data[0];
    for m in [&mut a, &mut b] {
        m.data.resize(order + 1, Z::default());
        for v in &mut m.data {
            *v = if scale.im == 0. {
                *v / scale.re
            } else {
                *v / scale
            }
        }
    }
    let mut delays = match initial {
        V::Empty if order == 0 => None,
        V::Empty => Some(Matrix::new(order, lanes, |_, _| 0.)?),
        V::Num(m) if m.rows == order && m.cols == lanes => Some(m),
        V::Num(m) if lanes == 1 && m.data.len() == order && m.rows.min(m.cols) == 1 => {
            Some(Matrix::new(order, 1, |i, _| m.data[i])?)
        }
        _ => return Err(format!("État initial attendu de taille {order} × {lanes}")),
    };
    x.logical = false;
    // A real biquad with contiguous channels needs just two registers
    // per channel. Read the initial state before updating the output.
    let biquad = order == 2
        && (lanes == 1 || !along_rows)
        && !a.complex()
        && !b.complex()
        && !delays.as_ref().unwrap().complex()
        && x.data.iter().all(|v| v.im == 0. && v.re.is_finite());
    let samples = &mut x.data[..];
    for lane in 0..lanes {
        let state = delays.as_mut().map_or(&mut [][..], |m| {
            &mut m.data[lane * order..(lane + 1) * order]
        });
        if biquad {
            let (mut d1, mut d2) = (state[0].re, state[1].re);
            let (b0, b1, b2) = (b.data[0].re, b.data[1].re, b.data[2].re);
            let (a1, a2) = (a.data[1].re, a.data[2].re);
            for sample in &mut samples[lane * length..(lane + 1) * length] {
                let u = sample.re;
                let y = b0 * u + d1;
                d1 = d2 + b1 * u - a1 * y;
                d2 = b2 * u - a2 * y;
                sample.re = y;
            }
            state[0] = Z::from(d1);
            state[1] = Z::from(d2);
            continue;
        }
        for sample in 0..length {
            let k = if along_rows {
                lane + sample * x.rows
            } else {
                sample + lane * x.rows
            };
            let u = samples[k];
            let y = b.data[0] * u + state.first().copied().unwrap_or_default();
            for j in 0..order {
                state[j] = state.get(j + 1).copied().unwrap_or_default() + b.data[j + 1] * u
                    - a.data[j + 1] * y;
            }
            samples[k] = y;
        }
    }
    let mut result = vec![V::Num(x)];
    if nout == 2 {
        result.push(delays.map_or(V::Empty, |m| V::Num(m.typed(false))))
    }
    Ok(result)
}
// Evaluate at z^-1, keeping leading zeros (pure delays) in the numerator.
fn digital(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let fs = if args.len() == 4 {
        Some(period(args.pop().unwrap().number()?)?)
    } else {
        None
    };
    let n = if args.len() == 3 {
        crate::matrix::count(args.pop().unwrap().number()?)?
    } else {
        512
    };
    let a = vector(args.pop().unwrap())?;
    let b = vector(args.pop().unwrap())?;
    if a[0] == 0. || n > 20001 || n * (a.len() + b.len()) > 5_000_000 {
        return Err("Filtre trop grand ou a(1) nul".into());
    }
    let (v, t) = if name == "impz" {
        let delta = V::Num(Matrix::new(n, 1, |i, _| f64::from(i == 0))?);
        (
            filter(vec![column(&b)?, column(&a)?, delta], 1)?.remove(0),
            Matrix::new(n, 1, |i, _| i as f64 / fs.unwrap_or(1.))?,
        )
    } else {
        let eval = |p: &[f64], z: Z| p.iter().rev().fold(Z::default(), |s, k| s * z + *k);
        let h = Matrix::new(n, 1, |i, _| {
            let z = Z::from_polar(1., -PI * i as f64 / n as f64);
            eval(&b, z) / eval(&a, z)
        })?;
        (
            V::Num(h),
            Matrix::new(n, 1, |i, _| {
                fs.map_or(PI, |f| f * 0.5) * i as f64 / n as f64
            })?,
        )
    };
    Ok(vec![v, V::Num(t)].into_iter().take(nout).collect())
}
pub fn call(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if multi(args.first()) && !matches!(name,"ss" if args.len()>1) {
        return mimo::call(name, args, nout);
    }
    match (name, args.len(), nout) {
        ("freqz", 2..=4, 1 | 2) | ("impz", 3 | 4, 1 | 2) => return digital(name, args, nout),
        ("filter", 3..=5, 1 | 2) => return filter(args, nout),
        ("logspace", 2 | 3, 1) => {
            let n = if args.len() == 3 {
                crate::matrix::count(args.pop().unwrap().number()?)?
            } else {
                50
            };
            let b = args.pop().unwrap().number()?;
            return Ok(vec![row(&log_grid(args.pop().unwrap().number()?, b, n)?)?]);
        }
        ("tf" | "ss", 1, 1) => {
            let m = Model::read(args.remove(0))?;
            let ts = m.ts;
            return Ok(vec![if name == "ss" {
                ss(&m.dynamics()?, ts)?
            } else {
                tf(m.num, m.den, ts)?
            }]);
        }
        ("tf", 2 | 3, 1) => {
            let ts = if args.len() == 3 {
                period(args.pop().unwrap().number()?)?
            } else {
                0.
            };
            let den = vector(args.pop().unwrap())?;
            if den.first() == Some(&0.) {
                return Err("Le premier coefficient du dénominateur doit être non nul".into());
            }
            return Ok(vec![tf(vector(args.pop().unwrap())?, den, ts)?]);
        }
        ("ss", 4 | 5, 1) => {
            let ts = if args.len() == 5 {
                period(args.pop().unwrap().number()?)?
            } else {
                0.
            };
            let s = mimo::System::new(
                args.remove(0).matrix()?,
                args.remove(0).matrix()?,
                args.remove(0).matrix()?,
                args.remove(0).matrix()?,
                ts,
            )?;
            return Ok(vec![s.export()?]);
        }
        ("ssdata", 1, 1..=5) => {
            let m = Model::read(args.remove(0))?;
            let ts = m.ts;
            let V::Record(mut r) = ss(&m.dynamics()?, ts)? else {
                unreachable!()
            };
            return ["A", "B", "C", "D", "Ts"]
                .iter()
                .take(nout)
                .map(|&k| r.remove(k).ok_or("Pas d’état dynamique".into()))
                .collect();
        }
        ("pid", 1..=5, 1) => {
            let mut v = [0.; 5];
            for (i, p) in args.into_iter().enumerate() {
                v[i] = p.number()?;
            }
            let (n, d) = linear::pid(v[0], v[1], v[2], v[3], v[4])?;
            return Ok(vec![tf(n, d, v[4])?]);
        }
        ("c2d", 2 | 3, 1) => {
            if args.len() == 3 && !args.pop().unwrap().text()?.eq_ignore_ascii_case("zoh") {
                return Err("Seule la méthode zoh est disponible".into());
            }
            let ts = period(args.pop().unwrap().number()?)?;
            let m = Model::read(args.remove(0))?;
            if m.ts > 0. {
                return Err("Système continu attendu".into());
            }
            let as_ss = m.state.is_some();
            let discrete = m.dynamics()?.zoh(ts)?;
            if as_ss {
                return Ok(vec![ss(&discrete, ts)?]);
            }
            let (num, den) = discrete.polynomials();
            return Ok(vec![tf(num, den, ts)?]);
        }
        ("series", 2, 1) | ("feedback", 2 | 3, 1) => {
            let sign = if args.len() == 3 {
                args.pop().unwrap().number()?
            } else {
                -1.
            };
            if sign.abs() != 1. {
                return Err("Signe de rétroaction ±1 attendu".into());
            }
            let a = Model::read(args.remove(0))?;
            let b = Model::read(args.remove(0))?;
            if a.ts != b.ts && (a.den.len() > 1 || a.ts > 0.) && (b.den.len() > 1 || b.ts > 0.) {
                return Err("Périodes incompatibles".into());
            }
            let ts = a.ts.max(b.ts);
            let mut den = product(&a.den, &b.den);
            let mut loop_num = product(&a.num, &b.num);
            if name == "series" {
                return Ok(vec![tf(loop_num, den, ts)?]);
            }
            let n = loop_num.len().max(den.len());
            den.reverse();
            den.resize(n, 0.);
            loop_num.reverse();
            for (p, q) in den.iter_mut().zip(loop_num) {
                *p -= sign * q
            }
            den.reverse();
            return Ok(vec![tf(product(&a.num, &b.den), den, ts)?]);
        }
        ("dcgain", 1, 1) => return Ok(vec![V::scalar(Model::read(args.remove(0))?.at(0.)?.re)]),
        ("bode" | "nyquist", 1 | 2, 1..=3) | ("freqresp", 1 | 2, 1 | 2) => {
            let spec = Spectrum::new(args)?;
            let mut out = if name == "freqresp" {
                vec![response(&spec.h)?]
            } else {
                let (x, y) = if name == "bode" {
                    spec.polar()
                } else {
                    spec.cartesian()
                };
                [x, y]
                    .into_iter()
                    .map(|v| response(&v.into_iter().map(Z::from).collect::<Vec<_>>()))
                    .collect::<Result<Vec<_>>>()?
            };
            out.push(column(&spec.w)?);
            out.truncate(nout);
            return Ok(out);
        }
        ("step" | "impulse", 1 | 2, 1..=3) | ("lsim", 3 | 4, 1..=3) => {}
        _ => return Err(format!("Signature non prise en charge pour {name}")),
    }
    let model = Model::read(args.remove(0))?;
    let ts = model.ts;
    let original_state = model.state.is_some();
    let sys = model.dynamics()?;
    let command = if name == "lsim" {
        Some(vector(args.remove(0))?)
    } else {
        None
    };
    let time = times(name, &mut args, ts)?;
    let mut u = command.unwrap_or_else(|| vec![if name == "step" { 1. } else { 0. }; time.len()]);
    if u.len() != time.len() {
        return Err("La commande et le temps doivent avoir la même longueur".into());
    }
    let mut x = if args.is_empty() {
        vec![0.; sys.order()]
    } else {
        if !original_state {
            return Err("Utilisez ss pour fixer l’état initial".into());
        }
        vector(args.remove(0))?
    };
    if x.len() != sys.order() {
        return Err("Dimension de l’état initial incorrecte".into());
    }
    if name == "impulse" {
        if ts > 0. {
            u[0] = 1. / ts
        } else {
            if sys.direct != 0. {
                return Err("Impulsion continue avec terme direct non prise en charge".into());
            }
            x.copy_from_slice(sys.b.as_slice());
        }
    }
    if ts == 0. && nout < 3 && matches!(x.len(), 1 | 2) {
        let y = if x.len() == 1 {
            small_response::<1>(&sys, &x, &time, &u)?
        } else {
            small_response::<2>(&sys, &x, &time, &u)?
        };
        let mut out = vec![column(&y)?];
        if nout >= 2 {
            out.push(column(&time)?);
        }
        return Ok(out);
    }
    let mut y = vec![];
    let mut states = vec![];
    let mut next = x.clone();
    for (i, &t) in time.iter().enumerate() {
        if i > 0 {
            if ts > 0. {
                sys.derivative(&x, u[i - 1], &mut next);
                std::mem::swap(&mut x, &mut next)
            } else {
                advance(&mut x, t - time[i - 1], |f, x, dx| {
                    sys.derivative(x, (1. - f) * u[i - 1] + f * u[i], dx)
                })?
            }
        }
        let v = sys.output(&x, u[i]);
        if !v.is_finite() {
            return Err("Réponse non finie".into());
        }
        y.push(v);
        if nout == 3 {
            states.extend_from_slice(&x)
        }
    }
    let mut out = vec![column(&y)?];
    if nout >= 2 {
        out.push(column(&time)?)
    }
    if nout == 3 {
        if !original_state {
            return Err("La sortie d’état exige un système ss".into());
        }
        out.push(V::Num(Matrix::new(time.len(), x.len(), |i, j| {
            states[i * x.len() + j]
        })?))
    }
    Ok(out)
}

fn times(name: &str, args: &mut Vec<V>, ts: f64) -> Result<Vec<f64>> {
    let mut time = if args.is_empty() {
        vec![if ts > 0. { ts * 100. } else { 10. }]
    } else {
        vector(args.remove(0))?
    };
    if time.len() == 1 && name != "lsim" && time[0] > 0. {
        let stop = time[0];
        let h = if ts == 0. { stop / 1000. } else { ts };
        if stop / h > 20000. {
            return Err("Durée supérieure à 20 000 pas".into());
        }
        time = (0..=(stop / h + 1e-10).floor() as usize)
            .map(|i| i as f64 * h)
            .collect();
    }
    if time.len() < 2
        || time[0] != 0.
        || time
            .windows(2)
            .any(|p| p[1] <= p[0] || (ts > 0. && ((p[1] - p[0]) / ts - 1.).abs() > 1e-7))
    {
        return Err("Temps croissants à partir de zéro, espacés de Ts en discret".into());
    }
    Ok(time)
}

// The SISO transfer path uses the same RK4 stages and linear interpolation
// as advance(). Fixed arrays let LLVM keep the small state in registers.
fn small_response<const N: usize>(
    sys: &State,
    initial: &[f64],
    time: &[f64],
    u: &[f64],
) -> Result<Vec<f64>> {
    let a: [[f64; N]; N] = std::array::from_fn(|i| std::array::from_fn(|j| sys.a[(i, j)]));
    let b: [f64; N] = std::array::from_fn(|i| sys.b[i]);
    let c: [f64; N] = std::array::from_fn(|i| sys.c[i]);
    let mut x: [f64; N] = std::array::from_fn(|i| initial[i]);
    let mut y = Vec::with_capacity(time.len());
    let dot = |row: &[f64; N], z: &[f64; N]| (0..N).map(|j| row[j] * z[j]).sum::<f64>();
    for i in 0..time.len() {
        if i > 0 {
            let h = time[i] - time[i - 1];
            let mut tmp = x;
            let mut sum = [0.; N];
            for (f, w, next) in [(0., 1., 0.5), (0.5, 2., 0.5), (0.5, 2., 1.), (1., 1., 0.)] {
                let input = (1. - f) * u[i - 1] + f * u[i];
                let prev = tmp;
                for j in 0..N {
                    let k = b[j] * input + dot(&a[j], &prev);
                    sum[j] += w * k;
                    tmp[j] = x[j] + h * next * k;
                }
            }
            for j in 0..N {
                x[j] += sum[j] * h / 6.;
                if !x[j].is_finite() {
                    return Err("État non fini. Réduisez le pas ou vérifiez le modèle.".into());
                }
            }
        }
        let v = sys.direct * u[i] + dot(&c, &x);
        if !v.is_finite() {
            return Err("Réponse non finie".into());
        }
        y.push(v);
    }
    Ok(y)
}

#[cfg(test)]
mod response_tests {
    use super::*;
    #[test]
    fn small_siso_matches_general_rk4_on_nonuniform_grid() {
        for n in [1, 2] {
            let sys = State {
                a: nalgebra::DMatrix::from_fn(n, n, |i, j| if i == j { -1.25 } else { 0.37 }),
                b: nalgebra::DVector::from_fn(n, |i, _| 0.5 + i as f64),
                c: nalgebra::DVector::from_fn(n, |i, _| 1. - 1.5 * i as f64),
                direct: -0.75,
            };
            let time: Vec<_> = (0..257).map(|i| (i * i) as f64 * 0.0001).collect();
            for u in [vec![1.; 257], time.iter().map(|t| t.sin()).collect()] {
                let mut x = vec![-0.7; n];
                let y = if n == 1 {
                    small_response::<1>(&sys, &x, &time, &u)
                } else {
                    small_response::<2>(&sys, &x, &time, &u)
                }
                .unwrap();
                for i in 0..time.len() {
                    if i > 0 {
                        advance(&mut x, time[i] - time[i - 1], |f, x, dx| {
                            sys.derivative(x, (1. - f) * u[i - 1] + f * u[i], dx)
                        })
                        .unwrap();
                    }
                    assert_eq!(y[i], sys.output(&x, u[i]));
                }
            }
        }
    }
}
