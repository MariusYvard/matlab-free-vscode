//! Real, single-input single-output state models. Time is continuous when Ts is zero.
use crate::{
    matrix::{Matrix, Z},
    simulation::Transfer,
    Result,
};
use nalgebra::{DMatrix as M, DVector as D};
#[derive(Clone)]
pub(crate) struct State {
    pub a: M<f64>,
    pub b: D<f64>,
    pub c: D<f64>,
    pub direct: f64,
}
impl State {
    /// Internal controller states store the integral contribution and filtered input.
    /// Each term can have its own Euler or trapezoidal discretization.
    pub fn sampled_pid(p: f64, i: f64, d: f64, n: f64, h: f64, theta_i: f64, theta_d: f64) -> Self {
        let mut a = vec![];
        let mut b = vec![];
        let mut c = vec![];
        let mut direct = p;
        if i != 0. {
            a.push(1.);
            b.push(h * i);
            c.push(1.);
            direct += theta_i * h * i;
        }
        if d != 0. {
            let gain = h * n / (1. + theta_d * h * n);
            let scale = d * n / (1. + theta_d * h * n);
            a.push(1. - gain);
            b.push(gain);
            c.push(-scale);
            direct += scale;
        }
        Self {
            a: M::from_diagonal(&D::from_vec(a)),
            b: D::from_vec(b),
            c: D::from_vec(c),
            direct,
        }
    }
    pub fn from_matrices(a: Matrix, b: Matrix, c: Matrix, d: f64) -> Result<Self> {
        let n = a.rows;
        if a.cols != n
            || n == 0
            || n > 16
            || b.rows != n
            || b.cols != 1
            || c.rows != 1
            || c.cols != n
            || !d.is_finite()
            || [&a, &b, &c]
                .iter()
                .any(|m| m.data.iter().any(|z| !z.is_finite()))
        {
            return Err(
                "ss attend A carrée (ordre 1 à 16), B colonne, C ligne et D scalaire, réels finis"
                    .into(),
            );
        }
        Ok(Self {
            a: M::from_column_slice(n, n, &a.real_data()?),
            b: D::from_vec(b.real_data()?),
            c: D::from_vec(c.real_data()?),
            direct: d,
        })
    }
    pub fn order(&self) -> usize {
        self.b.len()
    }
    pub fn companion(t: Transfer) -> Self {
        let n = t.order();
        let a = M::from_fn(n, n, |i, j| {
            if i + 1 == n {
                -t.a[j]
            } else if i + 1 == j {
                1.
            } else {
                0.
            }
        });
        let b = D::from_fn(n, |i, _| if i + 1 == n { 1. } else { 0. });
        Self {
            a,
            b,
            c: D::from_vec(t.c),
            direct: t.direct,
        }
    }
    pub fn output(&self, x: &[f64], u: f64) -> f64 {
        self.direct * u + self.c.iter().zip(x).map(|(c, v)| c * v).sum::<f64>()
    }
    pub fn derivative(&self, x: &[f64], u: f64, dx: &mut [f64]) {
        let n = self.order();
        for (i, d) in dx.iter_mut().take(n).enumerate() {
            *d = self.b[i] * u + (0..n).map(|j| self.a[(i, j)] * x[j]).sum::<f64>();
        }
    }
    pub fn zoh(&self, ts: f64) -> Result<Self> {
        let n = self.order();
        if n == 0 {
            return Ok(self.clone());
        }
        let mut m = M::zeros(n + 1, n + 1);
        m.view_mut((0, 0), (n, n)).copy_from(&self.a);
        m.view_mut((0, n), (n, 1)).copy_from(&self.b);
        if m.amax() * ts > 1e5 {
            return Err("Pas ou coefficients trop grands pour c2d".into());
        }
        let exp = (m * ts).exp();
        if !exp.iter().all(|v| v.is_finite()) {
            return Err("Discrétisation non finie".into());
        }
        Ok(Self {
            a: exp.view((0, 0), (n, n)).into_owned(),
            b: exp.column(n).rows(0, n).into_owned(),
            ..self.clone()
        })
    }
    pub fn frequency(&self, z: Z) -> Result<Z> {
        let n = self.order();
        let mat = M::identity(n, n) * z - self.a.map(Z::from);
        let x = mat
            .lu()
            .solve(&self.b.map(Z::from))
            .ok_or("Pôle sur la fréquence demandée")?;
        Ok(self.c.map(Z::from).dot(&x) + self.direct)
    }
    // Faddeev-LeVerrier coefficients for explicit transfer conversions and interconnections.
    pub fn polynomials(&self) -> (Vec<f64>, Vec<f64>) {
        let n = self.order();
        let mut num = vec![self.direct];
        let mut den = vec![1.];
        let id = M::identity(n, n);
        let mut q = id.clone();
        for k in 1..=n {
            let v = self.c.dot(&(&q * &self.b));
            q = &self.a * q;
            let coefficient = -q.trace() / k as f64;
            den.push(coefficient);
            num.push(v + self.direct * coefficient);
            q += &id * coefficient;
        }
        (num, den)
    }
}
pub(crate) fn pid(p: f64, i: f64, d: f64, tf: f64, ts: f64) -> Result<(Vec<f64>, Vec<f64>)> {
    if ![p, i, d, tf, ts].iter().all(|v| v.is_finite()) || tf < 0. || ts < 0. {
        return Err("Paramètres PID invalides".into());
    }
    // Forward Euler: replace s with (z-1)/Ts. Omit unused terms to avoid artificial zero poles.
    let (a, b) = if ts > 0. {
        (1. / ts, -1. / ts)
    } else {
        (1., 0.)
    };
    if d == 0. {
        if i == 0. {
            return Ok((vec![p], vec![1.]));
        }
        return Ok((vec![p * a, p * b + i], vec![a, b]));
    }
    if i == 0. {
        return Ok((
            vec![(p * tf + d) * a, (p * tf + d) * b + p],
            vec![tf * a, tf * b + 1.],
        ));
    }
    let polynomial =
        |x: f64, y: f64, z: f64| vec![x * a * a, 2. * x * a * b + y * a, x * b * b + y * b + z];
    Ok((
        polynomial(p * tf + d, p + i * tf, i),
        polynomial(tf, 1., 0.),
    ))
}
pub(crate) fn trim(mut polynomial: Vec<f64>) -> Vec<f64> {
    let n = polynomial
        .iter()
        .take_while(|&&v| v == 0.)
        .count()
        .min(polynomial.len().saturating_sub(1));
    polynomial.drain(..n);
    polynomial
}
