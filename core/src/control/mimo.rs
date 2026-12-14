//! Dense real state-space responses. Channels are ordered output-first, then input.
use super::{column, period, record, vector, Matrix, Result, Spectrum, Value, V, Z};
use nalgebra::DMatrix as M;
use serde_json::json;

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
        let mut prev = input(0);
        for (k, &t) in times.iter().enumerate() {
            let curr = input(k);
            if k > 0 {
                if self.ts > 0. {
                    x = &self.a * &x + &self.b * &prev;
                } else {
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
