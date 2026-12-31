//! Column-wise polynomial detrending, including nonuniform abscissae and
//! continuous or independent segments. No normal equations or n-by-n
//! projection matrix are formed.
use super::{vector, Result, V, Z};
use crate::matrix::householder::Qr;
use nalgebra::DMatrix;
use rustfft::num_complex::Complex32;

// For an unbroken straight line, solve on [0,1] and subtract the
// reconstructed trend. Avoid materialising Q and rounding Q*Q' twice.
// The same two-column basis serves every channel, including N-D pages.
fn linear(y: &mut [Z], n: usize, single: bool) {
    let t = |i: usize| i as f64 / (n - 1) as f64;
    if single {
        let basis = (0..n)
            .map(|_| Complex32::from(1.))
            .chain((0..n).map(|i| Complex32::from(t(i) as f32)))
            .collect();
        let qr = Qr::new(n, basis, f32::EPSILON * n as f32);
        let mut work = vec![Complex32::default(); n];
        let mut fit = [Complex32::default(); 2];
        for col in y.chunks_exact_mut(n) {
            for (dst, src) in work.iter_mut().zip(col.iter()) {
                *dst = Complex32::new(src.re as f32, src.im as f32);
            }
            qr.solve(&mut work, &mut fit);
            for (i, z) in col.iter_mut().enumerate() {
                let trend = fit[0] + fit[1] * (t(i) as f32);
                *z -= Z::new(trend.re as f64, trend.im as f64);
            }
        }
    } else {
        let basis = (0..n)
            .map(|_| Z::from(1.))
            .chain((0..n).map(|i| Z::from(t(i))))
            .collect();
        let qr = Qr::new(n, basis, f64::EPSILON * n as f64);
        let mut work = vec![Z::default(); n];
        let mut fit = [Z::default(); 2];
        for col in y.chunks_exact_mut(n) {
            // Q is bounded but its dot products need headroom. Normalise
            // extreme channels separately, including the final subtraction.
            let peak = col
                .iter()
                .map(|z| z.re.abs().max(z.im.abs()))
                .fold(0., f64::max);
            if peak > 1e290 || (peak != 0. && peak < 1e-290) {
                for (dst, src) in work.iter_mut().zip(col.iter()) {
                    *dst = *src / peak;
                }
                qr.solve(&mut work, &mut fit);
                for (i, z) in col.iter_mut().enumerate() {
                    *z = (*z / peak - (fit[0] + fit[1] * t(i))) * peak;
                }
            } else {
                work.copy_from_slice(col);
                qr.solve(&mut work, &mut fit);
                for (i, z) in col.iter_mut().enumerate() {
                    *z -= fit[0] + fit[1] * t(i);
                }
            }
        }
    }
}

fn degree(value: &V) -> Result<usize> {
    match value {
        v if v.text().is_ok_and(|s| s.eq_ignore_ascii_case("linear")) => Ok(1),
        v if v.text().is_ok_and(|s| s.eq_ignore_ascii_case("constant")) => Ok(0),
        V::Num(m) if !m.logical => {
            let x = m.number()?;
            if (0.0..=32.).contains(&x) && x.fract() == 0. {
                return Ok(x as usize);
            }
            Err("Degré entier de 0 à 32 attendu".into())
        }
        _ => Err("Degré, linear ou constant attendu".into()),
    }
}

struct Trend {
    axis: Vec<f64>,
    knots: Vec<f64>,
    degree: usize,
    continuous: bool,
}

impl Trend {
    fn columns(&self) -> usize {
        self.degree + 1 + self.knots.len() * (self.degree + usize::from(!self.continuous))
    }

    fn design(&self, x: f64, column: usize) -> f64 {
        if column <= self.degree {
            return x.powi(column as i32);
        }
        // A truncated power vanishes on the left. Order zero is a step
        // basis function and is included only for discontinuous fits.
        let span = self.degree + usize::from(!self.continuous);
        let offset = column - self.degree - 1;
        let knot = self.knots[offset / span];
        if x < knot {
            return 0.;
        }
        let exponent = offset % span + usize::from(self.continuous);
        (x - knot).powi(exponent as i32)
    }

    // Scale each basis function before pivoting. Singular columns can
    // arise after NaN omission or where two breakpoints touch.
    fn basis(&self, keep: impl Fn(usize) -> bool) -> (DMatrix<f64>, usize) {
        let n = self.axis.len();
        let k = self.columns();
        let mut design = DMatrix::from_fn(n, k, |i, j| {
            if keep(i) {
                self.design(self.axis[i], j)
            } else {
                0.
            }
        });
        for mut col in design.column_iter_mut() {
            let scale = col.amax();
            if scale > 0. {
                col /= scale;
            }
        }
        let qr = design.col_piv_qr();
        let r = qr.r();
        let limit = n.max(k) as f64 * f64::EPSILON * r[(0, 0)].abs();
        let rank = (0..n.min(k))
            .take_while(|&i| r[(i, i)].abs() > limit)
            .count();
        (qr.q(), rank)
    }
}

pub(super) fn evaluate(mut args: Vec<V>) -> Result<V> {
    let source = args.remove(0);
    let dims = source.dims();
    let mut m = match source {
        V::Num(m) | V::Tensor(_, m) if !m.logical => m,
        _ => return Err("detrend attend un tableau dense single ou double".into()),
    };
    let n = if dims.len() == 2 && dims[0] == 1 {
        dims[1]
    } else {
        dims[0]
    };
    let has_degree = args.first().is_some_and(|v| match v.text() {
        Ok(s) => s.eq_ignore_ascii_case("linear") || s.eq_ignore_ascii_case("constant"),
        Err(_) => true,
    });
    let order = if has_degree {
        degree(&args.remove(0))?
    } else {
        1
    };
    let bp = if has_degree && matches!(args.first(), Some(V::Num(_) | V::Empty)) {
        Some(args.remove(0))
    } else {
        None
    };
    let mut omit = false;
    let mut continuous = true;
    let mut points = None;
    while !args.is_empty() {
        match args.remove(0).text()?.to_ascii_lowercase().as_str() {
            "omitnan" | "omitmissing" => omit = true,
            "includenan" | "includemissing" => omit = false,
            "continuous" if !args.is_empty() => {
                continuous = match args.remove(0).number()? {
                    0. => false,
                    1. => true,
                    _ => return Err("Indicateur Continuous invalide".into()),
                }
            }
            "samplepoints" if !args.is_empty() && points.is_none() => {
                let grid = args.remove(0).matrix()?;
                vector(&grid)?;
                let xs = grid.real_data()?;
                if xs.len() != n
                    || xs.iter().any(|x| !x.is_finite())
                    || xs.windows(2).any(|w| w[0] >= w[1])
                {
                    return Err("SamplePoints doit fournir une abscisse finie strictement croissante par échantillon".into());
                }
                points = Some(xs);
            }
            _ => return Err("Option detrend non prise en charge".into()),
        }
    }
    if n > 1
        && order == 1
        && bp.is_none()
        && points.is_none()
        && m.data
            .iter()
            .all(|z| z.is_finite() && (!m.single || z.norm() < 1e30))
    {
        linear(m.data.as_mut_slice(), n, m.single);
        return V::shaped(dims, m);
    }
    let mut axis = points.unwrap_or_else(|| (1..=n).map(|k| k as f64).collect());
    let mut knots = Vec::new();
    if let Some(V::Num(b)) = bp {
        vector(&b)?;
        if b.logical {
            if b.data.len() != n {
                return Err("Un indicateur de rupture par échantillon est attendu".into());
            }
            knots.extend(
                axis.iter()
                    .zip(b.data.iter())
                    .filter_map(|(&x, z)| (z.re != 0.).then_some(x)),
            );
        } else {
            for x in b.real_data()? {
                if !x.is_finite()
                    || axis
                        .binary_search_by(|y| y.partial_cmp(&x).unwrap())
                        .is_err()
                {
                    return Err("Point de rupture absent des abscisses".into());
                }
                knots.push(x)
            }
        }
        knots.sort_by(f64::total_cmp);
        knots.dedup();
        knots.retain(|&x| x > axis[0] && (!continuous || x < axis[n - 1]));
    }
    // A scaled coordinate in [-1,1] bounds polynomial growth even if
    // the two input endpoints are very large and of opposite signs.
    let center = axis[0] * 0.5 + axis[n - 1] * 0.5;
    let scale = (axis[n - 1] - center).max(center - axis[0]);
    if scale > 0. {
        for x in axis.iter_mut().chain(knots.iter_mut()) {
            *x = (*x - center) / scale;
        }
    }
    let fit = Trend {
        axis,
        knots,
        degree: order,
        continuous,
    };
    let k = fit.columns();
    if k > 128 || n > 2_000_000 / k || m.data.len() > 80_000_000 / k / k {
        return Err("Système de tendance trop grand".into());
    }
    // All complete channels share one factorisation. When omitting missing
    // observations, zero the corresponding design rows and RHS together.
    let mut full = None;
    let mut coeff = vec![Z::default(); k];
    for y in m.data.chunks_exact_mut(n) {
        let missing = y.iter().any(|z| z.is_nan());
        if (missing && !omit) || y.iter().any(|z| z.is_infinite()) {
            y.fill(Z::from(f64::NAN));
            continue;
        }
        if n == 1 {
            if !missing {
                y[0] = Z::default();
            }
            continue;
        }
        let masked;
        let (q, rank): &(DMatrix<f64>, usize) = if missing {
            if y.iter().all(|z| z.is_nan()) {
                continue;
            }
            masked = fit.basis(|i| !y[i].is_nan());
            &masked
        } else {
            full.get_or_insert_with(|| fit.basis(|_| true))
        };
        for (c, col) in coeff.iter_mut().zip(q.column_iter()).take(*rank) {
            *c = col
                .iter()
                .zip(y.iter())
                .filter_map(|(&a, &z)| (!z.is_nan()).then_some(z * a))
                .sum();
        }
        for (i, z) in y.iter_mut().enumerate() {
            if !z.is_nan() {
                let trend: Z = (0..*rank).map(|j| coeff[j] * q[(i, j)]).sum();
                *z -= trend;
            }
        }
    }
    V::shaped(dims, m)
}
