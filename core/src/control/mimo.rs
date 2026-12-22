//! Dense real state-space responses. Channels are ordered output-first, then input.
use super::{column, period, record, vector, Matrix, Result, Spectrum, Value, V, Z};
use nalgebra::DMatrix as M;
use serde_json::json;
use std::ops::AddAssign;

mod multirate;

pub(crate) fn multi(value: Option<&V>) -> bool {
    matches!(value, Some(V::Record(r)) if r.contains_key("A") &&
        (r.get("B").is_some_and(|v|v.shape().1>1) || r.get("C").is_some_and(|v|v.shape().0>1)))
}
fn dense(m: Matrix) -> Result<M<f64>> {
    if m.data.iter().any(|z| !z.is_finite()) {
        return Err("Matrice réelle finie attendue".into());
    }
    Ok(M::from_column_slice(m.rows, m.cols, &m.real_data()?))
}
fn numeric(m: &M<f64>) -> Result<V> {
    Ok(V::Num(Matrix::new(m.nrows(), m.ncols(), |i, j| m[(i, j)])?))
}
pub(super) struct System {
    a: M<f64>,
    b: M<f64>,
    c: M<f64>,
    d: M<f64>,
    ts: f64,
}
impl System {
    pub(super) fn new(a: Matrix, b: Matrix, c: Matrix, d: Matrix, ts: f64) -> Result<Self> {
        let (n, p, q) = (a.rows, c.rows, b.cols);
        if !(1..=16).contains(&n)
            || !(1..=16).contains(&p)
            || !(1..=16).contains(&q)
            || a.cols != n
            || b.rows != n
            || c.cols != n
            || d.rows != p
            || d.cols != q
        {
            return Err(
                "ss attend A(n,n), B(n,m), C(p,n), D(p,m) avec 1 à 16 états, entrées et sorties"
                    .into(),
            );
        }
        if ts != 0. {
            period(ts)?;
        }
        Ok(Self {
            a: dense(a)?,
            b: dense(b)?,
            c: dense(c)?,
            d: dense(d)?,
            ts,
        })
    }
    fn read(value: V) -> Result<Self> {
        let V::Record(mut r) = value else {
            return Err("Modèle ss attendu".into());
        };
        let ts = r.remove("Ts").map(V::number).transpose()?.unwrap_or(0.);
        let mut get = |name: &str| {
            r.remove(name)
                .ok_or_else(|| format!("Champ {name} absent"))?
                .matrix()
        };
        Self::new(get("A")?, get("B")?, get("C")?, get("D")?, ts)
    }
    pub(super) fn export(&self) -> Result<V> {
        Ok(record(
            vec![
                ("A", numeric(&self.a)?),
                ("B", numeric(&self.b)?),
                ("C", numeric(&self.c)?),
                ("D", numeric(&self.d)?),
            ],
            self.ts,
        ))
    }
    fn checked(self) -> Result<Self> {
        if [&self.a, &self.b, &self.c, &self.d]
            .iter()
            .any(|m| m.iter().any(|x| !x.is_finite()))
        {
            return Err("Connexion MIMO non finie".into());
        }
        Ok(self)
    }
    // series(P,Q) means Q after P, with states ordered [x_P; x_Q].
    fn cascade(&self, next: Self) -> Result<Self> {
        let (n, k) = (self.a.nrows(), next.a.nrows());
        if self.ts != next.ts || n + k > 16 || next.b.ncols() != self.c.nrows() {
            return Err(
                "Connexion série MIMO incompatible (dimensions, période ou 16 états)".into(),
            );
        }
        let mut a = M::zeros(n + k, n + k);
        a.view_mut((0, 0), (n, n)).copy_from(&self.a);
        a.view_mut((n, 0), (k, n)).copy_from(&(&next.b * &self.c));
        a.view_mut((n, n), (k, k)).copy_from(&next.a);
        let mut b = M::zeros(n + k, self.b.ncols());
        b.rows_mut(0, n).copy_from(&self.b);
        b.rows_mut(n, k).copy_from(&(&next.b * &self.d));
        let mut c = M::zeros(next.c.nrows(), n + k);
        c.columns_mut(0, n).copy_from(&(&next.d * &self.c));
        c.columns_mut(n, k).copy_from(&next.c);
        Self {
            a,
            b,
            c,
            d: &next.d * &self.d,
            ts: self.ts,
        }
        .checked()
    }

    // Close u = r + sign*(Ck*z + Dk*y) and y = C*x + D*u.
    // Solve once for the external inputs and both sets of state columns.
    fn dynamic_feedback(&self, controller: Self, sign: f64) -> Result<Self> {
        let (p, m) = self.d.shape();
        let (n, k) = (self.a.nrows(), controller.a.nrows());
        if controller.d.shape() != (m, p)
            || sign.abs() != 1.
            || n + k > 16
            || self.ts != controller.ts
        {
            return Err(
                "Retour dynamique MIMO incompatible (signe, dimensions, période ou 16 états)"
                    .into(),
            );
        }
        let eye = M::identity(m, m);
        let direct = &eye - (&controller.d * &self.d) * sign;
        let mut u = M::zeros(m, m + n + k);
        u.columns_mut(0, m).copy_from(&eye);
        u.columns_mut(m, n)
            .copy_from(&((&controller.d * &self.c) * sign));
        u.columns_mut(m + n, k).copy_from(&(controller.c * sign));
        if direct.iter().any(|x| !x.is_finite()) || !direct.lu().solve_mut(&mut u) {
            return Err("Boucle algébrique MIMO singulière".into());
        }
        let mut y = &self.d * &u;
        y.columns_mut(m, n).add_assign(&self.c);
        let mut states = M::zeros(n + k, m + n + k);
        states.rows_mut(0, n).copy_from(&(&self.b * u));
        states.rows_mut(n, k).copy_from(&(controller.b * &y));
        states.view_mut((0, m), (n, n)).add_assign(&self.a);
        states
            .view_mut((n, m + n), (k, k))
            .add_assign(&controller.a);
        Self {
            a: states.columns(m, n + k).into_owned(),
            b: states.columns(0, m).into_owned(),
            c: y.columns(m, n + k).into_owned(),
            d: y.columns(0, m).into_owned(),
            ts: self.ts,
        }
        .checked()
    }

    // Eliminate u = r + sign*K*(C*x + D*u) with a single pivoted solve.
    fn feedback(&self, gain: M<f64>, sign: f64) -> Result<Self> {
        let (outputs, inputs) = self.d.shape();
        if gain.shape() != (inputs, outputs) || sign.abs() != 1. {
            return Err("Dimensions ou signe de rétroaction MIMO invalides".into());
        }
        let k = gain * sign;
        let identity = M::identity(inputs, inputs);
        let direct = &identity - &k * &self.d;
        let mut rhs = M::zeros(inputs, inputs + self.a.nrows());
        rhs.columns_mut(0, inputs).copy_from(&identity);
        rhs.columns_mut(inputs, self.a.nrows())
            .copy_from(&(&k * &self.c));
        if direct.iter().any(|x| !x.is_finite()) || !direct.lu().solve_mut(&mut rhs) {
            return Err("Boucle algébrique MIMO singulière".into());
        }
        let external = rhs.columns(0, inputs);
        let internal = rhs.columns(inputs, self.a.nrows());
        Self {
            a: &self.a + &self.b * internal,
            b: &self.b * external,
            c: &self.c + &self.d * internal,
            d: &self.d * external,
            ts: self.ts,
        }
        .checked()
    }

    fn zoh(mut self, ts: f64) -> Result<Self> {
        if self.ts != 0. {
            return Err("Système continu attendu".into());
        }
        let (n, m) = self.b.shape();
        let mut block = M::zeros(n + m, n + m);
        block.view_mut((0, 0), (n, n)).copy_from(&self.a);
        block.view_mut((0, n), (n, m)).copy_from(&self.b);
        if block.amax() * ts > 1e5 {
            return Err("Pas ou coefficients trop grands pour c2d".into());
        }
        let e = (block * ts).exp();
        if e.iter().any(|v| !v.is_finite()) {
            return Err("Discrétisation non finie".into());
        }
        self.a = e.view((0, 0), (n, n)).into_owned();
        self.b = e.view((0, n), (n, m)).into_owned();
        self.ts = ts;
        Ok(self)
    }
    fn spectra(&self, w: Vec<f64>) -> Result<Vec<Spectrum>> {
        let n = self.a.nrows();
        let size = self.d.len();
        if w.len() * size > crate::matrix::MAX
            || w.len() * n * n * (n + self.b.ncols()) > 50_000_000
        {
            return Err("Grille fréquentielle MIMO trop grande".into());
        }
        let mut channels: Vec<_> = (0..size)
            .map(|_| Spectrum {
                w: w.clone(),
                h: Vec::with_capacity(w.len()),
            })
            .collect();
        let (a, b, c, d) = (
            self.a.map(Z::from),
            self.b.map(Z::from),
            self.c.map(Z::from),
            self.d.map(Z::from),
        );
        for v in w {
            let z = if self.ts == 0. {
                Z::new(0., v)
            } else {
                Z::from_polar(1., v * self.ts)
            };
            let x = (M::identity(n, n) * z - &a)
                .lu()
                .solve(&b)
                .ok_or("Pôle sur la fréquence demandée")?;
            for (s, &h) in channels.iter_mut().zip((&c * x + &d).iter()) {
                if !h.is_finite() {
                    return Err("Réponse non finie".into());
                }
                s.h.push(h)
            }
        }
        Ok(channels)
    }
    fn time(&self, name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        let (n, m) = self.b.shape();
        let p = self.c.nrows();
        let u = if name == "lsim" {
            Some(dense(args.remove(0).matrix()?)?)
        } else {
            None
        };
        let times = super::times(name, &mut args, self.ts)?;
        let nt = times.len();
        let pages = if u.is_some() { 1 } else { m };
        if nt * pages * (n + p) > crate::matrix::MAX {
            return Err("Réponse MIMO trop grande".into());
        }
        if u.as_ref().is_some_and(|v| v.shape() != (nt, m)) {
            return Err("lsim attend une ligne par instant et une colonne par entrée".into());
        }
        let mut x = M::zeros(n, pages);
        if let Some(initial) = args.pop() {
            let v = vector(initial)?;
            if v.len() != n {
                return Err("Dimension de l’état initial incorrecte".into());
            }
            x.column_mut(0).copy_from_slice(&v);
        }
        if name == "impulse" && self.ts == 0. {
            if self.d.amax() != 0. {
                return Err("Impulsion continue avec terme direct non prise en charge".into());
            }
            x.copy_from(&self.b);
        }
        let input = |k: usize| match &u {
            Some(data) => M::from_fn(m, 1, |i, _| data[(k, i)]),
            None if name == "step" => M::identity(m, m),
            None if k == 0 && self.ts > 0. => M::identity(m, m) / self.ts,
            _ => M::zeros(m, m),
        };
        let mut y = M::zeros(nt, p * pages);
        let mut states = if nout == 3 {
            Some(M::zeros(nt, n * pages))
        } else {
            None
        };
        if self.ts > 0. {
            // Fixed shapes for the entire discrete response. Keep both
            // products separate to preserve the addition order, and compute
            // y[k] from x[k] before swapping in the next state.
            let mut command = input(0);
            let mut next = M::zeros(n, pages);
            let mut driven = M::zeros(n, pages);
            let mut out = M::zeros(p, pages);
            let mut direct = M::zeros(p, pages);
            for k in 0..nt {
                if let Some(data) = &u {
                    for i in 0..m {
                        command[(i, 0)] = data[(k, i)];
                    }
                } else if name == "impulse" && k == 1 {
                    command.fill(0.);
                }
                out.gemm(1., &self.c, &x, 0.);
                direct.gemm(1., &self.d, &command, 0.);
                out += &direct;
                if x.iter().chain(out.iter()).any(|v| !v.is_finite()) {
                    return Err("Réponse non finie".into());
                }
                y.row_mut(k).copy_from_slice(out.as_slice());
                if let Some(hist) = &mut states {
                    hist.row_mut(k).copy_from_slice(x.as_slice());
                }
                if k + 1 < nt {
                    next.gemm(1., &self.a, &x, 0.);
                    driven.gemm(1., &self.b, &command, 0.);
                    next += &driven;
                    std::mem::swap(&mut x, &mut next);
                }
            }
        } else {
            let mut prev = input(0);
            for (k, &t) in times.iter().enumerate() {
                let curr = input(k);
                if k > 0 {
                    let h = t - times[k - 1];
                    let left = &self.b * &prev;
                    let right = &self.b * &curr;
                    let mid = (&left + &right) * 0.5;
                    let k1 = &self.a * &x + left;
                    let k2 = &self.a * (&x + &k1 * (h / 2.)) + &mid;
                    let k3 = &self.a * (&x + &k2 * (h / 2.)) + mid;
                    let k4 = &self.a * (&x + &k3 * h) + right;
                    x += (k1 + (k2 + k3) * 2. + k4) * (h / 6.);
                }
                let out = &self.c * &x + &self.d * &curr;
                if x.iter().chain(out.iter()).any(|v| !v.is_finite()) {
                    return Err("Réponse non finie".into());
                }
                y.row_mut(k).copy_from_slice(out.as_slice());
                if let Some(hist) = &mut states {
                    hist.row_mut(k).copy_from_slice(x.as_slice())
                }
                prev = curr;
            }
        }
        let pages_of = |mat: M<f64>, cols| {
            V::shaped(
                vec![nt, cols, pages],
                Matrix::new(nt, cols * pages, |i, j| mat[(i, j)])?,
            )
        };
        let mut out = vec![pages_of(y, p)?];
        if nout >= 2 {
            out.push(column(&times)?)
        }
        if let Some(states) = states {
            out.push(pages_of(states, n)?)
        }
        Ok(out)
    }
}
pub(super) fn call(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let sys = System::read(args.remove(0))?;
    match (name, args.len(), nout) {
        ("mfv_multirate", 3..=6, 1..=4) => multirate::simulate(&sys, args, nout),
        ("series", 1, 1) => Ok(vec![sys
            .cascade(System::read(args.remove(0))?)?
            .export()?]),
        ("feedback", 1 | 2, 1) => {
            let sign = if args.len() == 2 {
                args.pop().unwrap().number()?
            } else {
                -1.
            };
            let feedback = args.remove(0);
            let result = if matches!(feedback, V::Record(_)) {
                sys.dynamic_feedback(System::read(feedback)?, sign)?
            } else {
                sys.feedback(dense(feedback.matrix()?)?, sign)?
            };
            Ok(vec![result.export()?])
        }
        ("ss", 0, 1) => Ok(vec![sys.export()?]),
        ("ssdata", 0, 1..=5) => {
            let mut out = vec![
                numeric(&sys.a)?,
                numeric(&sys.b)?,
                numeric(&sys.c)?,
                numeric(&sys.d)?,
                V::scalar(sys.ts),
            ];
            out.truncate(nout);
            Ok(out)
        }
        ("c2d", 1 | 2, 1) => {
            if args.len() == 2 && !args.pop().unwrap().text()?.eq_ignore_ascii_case("zoh") {
                return Err("Seule la méthode zoh est disponible".into());
            }
            Ok(vec![sys
                .zoh(period(args.remove(0).number()?)?)?
                .export()?])
        }
        ("dcgain", 0, 1) | ("freqresp", 0 | 1, 1 | 2) | ("bode" | "nyquist", 0 | 1, 1..=3) => {
            let w = if name == "dcgain" {
                vec![0.]
            } else {
                super::frequencies(sys.ts, args.pop())?
            };
            let spectra = sys.spectra(w.clone())?;
            let (p, m) = sys.d.shape();
            let array = |values: Vec<Vec<Z>>| {
                V::shaped(
                    vec![p, m, w.len()],
                    Matrix::new(p, m * w.len(), |i, j| values[i + p * (j % m)][j / m])?,
                )
            };
            let mut out = if matches!(name, "freqresp" | "dcgain") {
                vec![array(spectra.into_iter().map(|s| s.h).collect())?]
            } else {
                let (x, y): (Vec<_>, Vec<_>) = spectra
                    .iter()
                    .map(|s| {
                        if name == "bode" {
                            s.polar()
                        } else {
                            s.cartesian()
                        }
                    })
                    .unzip();
                [x, y]
                    .into_iter()
                    .map(|a| {
                        array(
                            a.into_iter()
                                .map(|row| row.into_iter().map(Z::from).collect())
                                .collect(),
                        )
                    })
                    .collect::<Result<Vec<_>>>()?
            };
            out.push(column(&w)?);
            out.truncate(nout);
            Ok(out)
        }
        ("step" | "impulse", 0 | 1, 1..=3) | ("lsim", 2 | 3, 1..=3) => sys.time(name, args, nout),
        _ => Err(format!("Signature MIMO non prise en charge pour {name}")),
    }
}

pub(super) fn plots(name: &str, mut args: Vec<V>) -> Result<Vec<Value>> {
    let sys = System::read(args[0].clone())?;
    let (p, m) = sys.d.shape();
    let commands = if name == "lsim" { 1 } else { m };
    let per = if name == "bode" { 2 } else { 1 };
    if p * commands * per > 8 {
        return Err("Huit courbes maximum. Utilisez les sorties numériques.".into());
    }
    let mut plots = vec![];
    if matches!(name, "bode" | "nyquist") {
        if args.len() > 2 {
            return Err("Système et fréquences facultatives attendus".into());
        }
        let w = super::frequencies(sys.ts, if args.len() == 2 { args.pop() } else { None })?;
        for spec in sys.spectra(w)? {
            plots.extend(super::draw_spectrum(name, spec)?);
        }
    } else {
        let mut result = call(name, args, 2)?;
        let t = vector(result.pop().unwrap())?;
        let data = match result.pop().unwrap() {
            V::Num(m) | V::Tensor(_, m) => m,
            _ => unreachable!(),
        };
        for channel in data.data.chunks_exact(t.len()) {
            let y = channel.iter().map(|v| v.re).collect::<Vec<_>>();
            plots.push(
                json!({"kind":if sys.ts>0.{"stairs"}else{"plot"},"x":t,"y":y,"xlabel":"Temps (s)"}),
            );
        }
    }
    for (k, plot) in plots.iter_mut().enumerate() {
        let input = k / per / p;
        let output = k / per % p;
        let slot = (output * per + k % per) * commands + input + 1;
        let title = plot["title"].as_str().unwrap_or(match name {
            "impulse" => "Impulsion",
            "step" => "Échelon",
            _ => "Réponse",
        });
        let channel = if name == "lsim" {
            format!("y{}", output + 1)
        } else {
            format!("u{} → y{}", input + 1, output + 1)
        };
        plot["title"] = json!(format!("{channel} · {title}"));
        plot["layout"] = json!([p * per, commands, slot]);
    }
    Ok(plots)
}

#[cfg(test)]
mod tests053 {
    use super::*;
    fn plant() -> System {
        System {
            a: -M::identity(2, 2),
            b: M::identity(2, 2),
            c: M::identity(2, 2),
            d: M::identity(2, 2),
            ts: 0.,
        }
    }
    #[test]
    fn dynamic_feedback_checks_poles_direct_loops_and_periods() {
        let diagonal = |rate, feed, ts| System {
            a: M::identity(2, 2) * rate,
            b: M::identity(2, 2),
            c: M::identity(2, 2),
            d: M::identity(2, 2) * feed,
            ts,
        };
        let plant = diagonal(-2., 0., 0.);
        let closed = plant.dynamic_feedback(diagonal(-3., 0., 0.), -1.).unwrap();
        assert_eq!(closed.a[(0, 2)], -1.);
        assert_eq!(closed.a[(2, 0)], 1.);
        assert_eq!(closed.a[(2, 2)], -3.);
        assert!(plant.dynamic_feedback(diagonal(0.5, 0., 0.1), -1.).is_err());
        assert!(diagonal(-2., 1., 0.)
            .dynamic_feedback(diagonal(-3., 1., 0.), 1.)
            .is_err());
    }

    #[test]
    fn rejects_singular_static_loop_and_checks_feedthrough() {
        assert!(plant().feedback(M::identity(2, 2), 1.).is_err());
        assert!(plant().feedback(M::identity(3, 3), -1.).is_err());
        let sys = plant().feedback(M::identity(2, 2), -1.).unwrap();
        assert_eq!(sys.a, -1.5 * M::identity(2, 2));
        for matrix in [sys.b, sys.c, sys.d] {
            assert_eq!(matrix, 0.5 * M::identity(2, 2));
        }
    }
    #[test]
    fn cascade_checks_period_and_state_order() {
        let mut next = plant();
        next.ts = 0.1;
        assert!(plant().cascade(next).is_err());
        let result = plant().cascade(plant()).unwrap();
        assert_eq!(result.a[(2, 0)], 1.);
        assert_eq!(result.a[(0, 2)], 0.);
        assert_eq!(result.b.shape(), (4, 2));
        assert_eq!(result.c.shape(), (2, 4));
    }
}
