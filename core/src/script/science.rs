use super::*;
use crate::value::Handle;

impl Parser<'_> {
    pub(super) fn scientific(
        &mut self,
        name: &str,
        mut args: Vec<V>,
        nout: usize,
    ) -> Result<Vec<V>> {
        if args.is_empty() {
            return Err("Fonction attendue".into());
        }
        let V::Handle(f) = args.remove(0) else {
            return Err("Utilisez @ pour fournir une fonction".into());
        };
        if name == "ode45" && args.len() == 2 && nout == 2 {
            return self.ode(&f, args.remove(0).matrix()?, args.remove(0).matrix()?);
        }
        let mut eval = |x: f64| -> Result<Z> {
            if !x.is_finite() {
                return Err("Abscisse non finie".into());
            }
            let y = self.apply(&f, vec![V::scalar(x)])?.matrix()?;
            if y.data.len() != 1 || !y.data[0].is_finite() {
                return Err("Résultat scalaire fini attendu".into());
            }
            Ok(y.data[0])
        };
        match (name, args.len(), nout) {
            ("integral", 2, 1) => {
                let a = args.remove(0).number()?;
                let b = args.remove(0).number()?;
                Ok(vec![V::scalar(quadrature(&mut eval, a, b)?)])
            }
            ("fzero", 1, 1 | 2) => {
                let range = args.remove(0).matrix()?.real_data()?;
                let mut real = |x| {
                    let z = eval(x)?;
                    if z.im != 0. {
                        return Err("fzero attend une fonction réelle".to_string());
                    }
                    Ok(z.re)
                };
                let (x, y) = root(&mut real, &range)?;
                Ok(vec![V::scalar(x), V::scalar(y)]
                    .into_iter()
                    .take(nout)
                    .collect())
            }
            _ => Err(format!(
                "Signature non prise en charge pour {name}. Utilisez [t,y] pour ode45."
            )),
        }
    }

    fn ode(&mut self, f: &Handle, grid: M, initial: M) -> Result<Vec<V>> {
        let times = grid.real_data()?;
        let n = initial.data.len();
        if grid.rows.min(grid.cols) != 1
            || times.len() < 2
            || times.len() > 10000
            || times.iter().any(|t| !t.is_finite())
            || initial.rows.min(initial.cols) != 1
            || n > 256
            || initial.data.iter().any(|v| !v.is_finite())
        {
            return Err("Grille ou état initial invalide".into());
        }
        let mut t = times[0];
        let span = times[times.len() - 1] - t;
        let dir = span.signum();
        if !span.is_finite() || times.windows(2).any(|s| (s[1] - s[0]) * dir <= 0.) {
            return Err("Temps strictement monotones attendus".into());
        }
        let mut h = span / 20.;
        let mut y = initial.data;
        let mut ts = vec![t];
        let mut ys = y.clone();
        let mut steps = 0;
        // Dormand-Prince 5(4). Bound steps to the next requested output time.
        for &goal in &times[1..] {
            while dir * (goal - t) > 0. {
                steps += 1;
                if steps > 12000 || t + h == t {
                    return Err("ode45 ne converge pas".into());
                }
                let final_step = h.abs() >= (goal - t).abs();
                if final_step {
                    h = goal - t
                }
                let mut k = Vec::<Vec<Z>>::new();
                let mut candidate = vec![];
                for &(c, coeff) in STAGES {
                    candidate = y.clone();
                    for (&b, d) in coeff.iter().zip(&k) {
                        for (v, s) in candidate.iter_mut().zip(d) {
                            *v += *s * (b * h)
                        }
                    }
                    let state = M {
                        rows: n,
                        cols: 1,
                        data: candidate.clone(),
                        logical: false,
                    };
                    let d = self
                        .apply(f, vec![V::scalar(t + c * h), V::Num(state)])?
                        .matrix()?;
                    if d.rows != n || d.cols != 1 || d.data.iter().any(|z| !z.is_finite()) {
                        return Err("Dérivée colonne de taille compatible attendue".into());
                    }
                    k.push(d.data)
                }
                let mut error = 0_f64;
                for i in 0..n {
                    let low = y[i] + LOW.iter().zip(&k).map(|(b, d)| d[i] * (*b * h)).sum::<Z>();
                    let tolerance = 1e-10 + 1e-8 * y[i].norm().max(candidate[i].norm());
                    let ratio = (low - candidate[i]).norm() / tolerance;
                    if !ratio.is_finite() {
                        return Err("Intégration non finie".into());
                    }
                    error = error.max(ratio);
                }
                if error <= 1. {
                    t = if final_step { goal } else { t + h };
                    y = candidate;
                    if times.len() == 2 || final_step {
                        if ys.len() + n > MAX {
                            return Err("Trop de valeurs de solution".into());
                        }
                        ts.push(t);
                        ys.extend_from_slice(&y)
                    }
                }
                h *= (0.9 * error.powf(-0.2)).clamp(0.2, 5.);
            }
        }
        Ok(vec![
            V::Num(M::new(ts.len(), 1, |i, _| ts[i])?),
            V::Num(M::new(ts.len(), n, |i, j| ys[i * n + j])?),
        ])
    }
}
const STAGES: &[(f64, &[f64])] = &[
    (0., &[]),
    (1. / 5., &[1. / 5.]),
    (3. / 10., &[3. / 40., 9. / 40.]),
    (4. / 5., &[44. / 45., -56. / 15., 32. / 9.]),
    (
        8. / 9.,
        &[
            19372. / 6561.,
            -25360. / 2187.,
            64448. / 6561.,
            -212. / 729.,
        ],
    ),
    (
        1.,
        &[
            9017. / 3168.,
            -355. / 33.,
            46732. / 5247.,
            49. / 176.,
            -5103. / 18656.,
        ],
    ),
    (
        1.,
        &[
            35. / 384.,
            0.,
            500. / 1113.,
            125. / 192.,
            -2187. / 6784.,
            11. / 84.,
        ],
    ),
];
const LOW: [f64; 7] = [
    5179. / 57600.,
    0.,
    7571. / 16695.,
    393. / 640.,
    -92097. / 339200.,
    187. / 2100.,
    1. / 40.,
];

fn root(f: &mut impl FnMut(f64) -> Result<f64>, range: &[f64]) -> Result<(f64, f64)> {
    let (mut a, mut b) = match *range {
        [a, b] => (a, b),
        [x] => {
            let y = f(x)?;
            if y == 0. {
                return Ok((x, y));
            }
            let mut dx = x.abs().max(1.) * 0.01;
            let mut bracket = None;
            'search: for _ in 0..48 {
                for t in [x + dx, x - dx] {
                    let v = f(t)?;
                    if v == 0. {
                        return Ok((t, v));
                    }
                    if v.signum() != y.signum() {
                        bracket = Some((x, t));
                        break 'search;
                    }
                }
                dx *= 1.6;
            }
            bracket.ok_or("Aucun changement de signe détecté")?
        }
        _ => return Err("Un point ou deux bornes attendus".into()),
    };
    let fa = f(a)?;
    let fb = f(b)?;
    if fa == 0. {
        return Ok((a, fa));
    }
    if fb == 0. {
        return Ok((b, fb));
    }
    if fa.signum() == fb.signum() {
        return Err("Changement de signe nécessaire".into());
    }
    for _ in 0..128 {
        let m = a.midpoint(b);
        let y = f(m)?;
        if y == 0. || m == a || m == b {
            return Ok((m, y));
        }
        if y.signum() == fa.signum() {
            a = m
        } else {
            b = m
        }
    }
    Err("fzero ne converge pas".into())
}

fn quadrature(f: &mut impl FnMut(f64) -> Result<Z>, a: f64, b: f64) -> Result<Z> {
    // Adaptive Simpson rule, refining subintervals independently.
    let mut stack = vec![(a, b, f(a)?, f(a.midpoint(b))?, f(b)?, 1e-10, 0)];
    let mut sum = Z::default();
    while let Some((l, r, u, v, w, tol, depth)) = stack.pop() {
        let m = l.midpoint(r);
        let x = f(l.midpoint(m))?;
        let y = f(m.midpoint(r))?;
        let coarse = (u + v * 4. + w) * ((r - l) / 6.);
        let fine = (u + (x + y) * 4. + v * 2. + w) * ((r - l) / 12.);
        let delta = (fine - coarse) / 15.;
        if delta.norm() <= tol + 1e-9 * fine.norm() {
            sum += fine + delta
        } else if depth >= 24 {
            return Err("Quadrature non convergente".into());
        } else {
            stack.push((l, m, u, x, v, tol / 2., depth + 1));
            stack.push((m, r, v, y, w, tol / 2., depth + 1))
        }
    }
    Ok(sum)
}
