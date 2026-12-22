//! Two commensurate sampled systems, optional phase offsets, zero-order holds.
//! This is an explicit MATLAB Free operation. Never synthesize a fictitious
//! single-rate state-space model from two different periods.
use super::{column, dense, numeric, vector, Result, System, M, V};

fn stride(ts: f64, dt: f64) -> Result<usize> {
    let ticks = ts / dt;
    if !(1.0..=1e9).contains(&ticks.round()) || (ticks - ticks.round()).abs() > 1e-7 {
        return Err("Chaque période discrète doit être un multiple entier du pas (1 à 10⁹)".into());
    }
    Ok(ticks.round() as usize)
}

fn phase(offset: f64, dt: f64, period: usize) -> Result<usize> {
    let ticks = offset / dt;
    if offset < 0. || ticks.round() >= period as f64 || (ticks - ticks.round()).abs() > 1e-7 {
        return Err(
            "Décalage attendu sur la grille, entre zéro inclus et la période exclue".into(),
        );
    }
    Ok(ticks.round() as usize)
}

// Each action can suppress one scheduled sample, inherit the periodic
// clock, or force one extra tick. Never retime the underlying clocks.
fn events(value: V, times: &[f64]) -> Result<Vec<(f64, i8, i8)>> {
    let rows = value.matrix()?;
    if rows.cols != 3 || !(1..=20000).contains(&rows.rows) {
        return Err("Événements attendus sur 1 à 20 000 lignes [temps procédé retour]".into());
    }
    let rows = dense(rows)?;
    let mut list = Vec::with_capacity(rows.nrows());
    let mut previous = -1.;
    for row in rows.row_iter() {
        let (t, g, h) = (row[0], row[1], row[2]);
        let end = times[times.len() - 1];
        let nearest = (t / times[1]).round() as usize;
        // A few ULPs cover decimal literals vs computed output times.
        let canonical = times
            .get(nearest)
            .copied()
            .filter(|x| (*x - t).abs() <= 8. * f64::EPSILON * x.abs());
        let at = canonical.unwrap_or(t);
        if t < 0.
            || at > end
            || at <= previous
            || !matches!(g, -1. | 0. | 1.)
            || !matches!(h, -1. | 0. | 1.)
            || (g == 0. && h == 0.)
            || (canonical.is_none() && (g < 0. || h < 0.))
        {
            return Err(
                "Événements croissants dans la grille, actions -1, 0 ou 1 attendues".into(),
            );
        }
        list.push((at, g as i8, h as i8));
        previous = at;
    }
    Ok(list)
}

pub(super) fn simulate(g: &System, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let h = System::read(args.remove(0))?;
    let (p, m) = g.d.shape();
    let (n, q) = (g.a.nrows(), h.a.nrows());
    if h.d.shape() != (m, p) || n + q > 16 {
        return Err("Retour multirate incompatible (dimensions ou 16 états cumulés)".into());
    }
    let references = dense(args.remove(0).matrix()?)?;
    let times = super::super::times("lsim", &mut args, 0.)?;
    let nt = times.len();
    let dt = times[1];
    if times
        .iter()
        .enumerate()
        .any(|(i, t)| (t / dt - i as f64).abs() > 1e-7)
        || references.shape() != (nt, m)
    {
        return Err("Grille régulière et une ligne de consigne par instant attendues".into());
    }
    let (sg, sh) = (stride(g.ts, dt)?, stride(h.ts, dt)?);
    let mut schedule = if args.len() == 4 {
        events(args.pop().unwrap(), &times)?
    } else {
        Vec::new()
    }
    .into_iter()
    .peekable();
    let sign = if args.len() == 3 {
        let value = args.pop().unwrap().number()?;
        if value.abs() != 1. {
            return Err("Signe du retour attendu : -1 ou +1".into());
        }
        value
    } else {
        -1.
    };
    let (pg, ph) = if args.len() == 2 {
        let offsets = vector(args.pop().unwrap())?;
        let [a, b] = offsets.as_slice() else {
            return Err("Deux décalages en secondes attendus".into());
        };
        (phase(*a, dt, sg)?, phase(*b, dt, sh)?)
    } else {
        (0, 0)
    };
    let mut x = M::zeros(n, 1);
    let mut z = M::zeros(q, 1);
    if let Some(initial) = args.pop() {
        let v = vector(initial)?;
        if v.len() != n + q {
            return Err("État initial attendu dans l’ordre [procédé ; contrôleur]".into());
        }
        x.copy_from_slice(&v[..n]);
        z.copy_from_slice(&v[n..]);
    }

    // At coincident ticks solve (I - sign Dg Dh)y = Cg x + Dg (r + sign Ch z).
    // Different phases may preclude all coincident ticks, in which case
    // even a structurally singular direct loop need never be solved.
    let mut factors = None;
    let mut y = M::zeros(p, 1);
    let mut v = M::zeros(m, 1);
    let mut u = M::zeros(m, 1);
    let mut next_x = M::zeros(n, 1);
    let mut next_z = M::zeros(q, 1);
    let mut outputs = M::zeros(nt, p);
    let mut states = (nout >= 3).then(|| M::zeros(nt, n + q));
    let mut returns = (nout >= 4).then(|| M::zeros(nt, m));
    let mut k = 0;
    while k < nt {
        let (at, a, b) = schedule
            .next_if(|e| e.0 <= times[k])
            .unwrap_or((times[k], 0, 0));
        let on_grid = at == times[k];
        let ref_row = if on_grid { k } else { k - 1 };
        let sample_g = a == 1 || (a == 0 && on_grid && k % sg == pg);
        let sample_h = b == 1 || (b == 0 && on_grid && k % sh == ph);
        if sample_h {
            v.gemm(1., &h.c, &z, 0.);
        }
        if sample_g {
            for j in 0..m {
                u[j] = references[(ref_row, j)] + sign * v[j];
            }
            y.gemm(1., &g.c, &x, 0.);
            y.gemm(1., &g.d, &u, 1.);
            if sample_h {
                if factors.is_none() {
                    let direct = M::identity(p, p) - (&g.d * &h.d) * sign;
                    if direct.iter().any(|v| !v.is_finite()) {
                        return Err("Transmission directe multirate non finie".into());
                    }
                    factors = Some(direct.lu());
                }
                if !factors.as_ref().unwrap().solve_mut(&mut y) {
                    return Err("Boucle algébrique multirate singulière".into());
                }
            }
        }
        if sample_h {
            v.gemm(1., &h.d, &y, 1.);
        }
        if x.iter()
            .chain(z.iter())
            .chain(y.iter())
            .chain(v.iter())
            .any(|a| !a.is_finite())
        {
            return Err("Réponse multirate non finie".into());
        }
        if on_grid {
            outputs.row_mut(k).copy_from_slice(y.as_slice());
            if let Some(hist) = &mut states {
                hist.view_mut((k, 0), (1, n)).copy_from_slice(x.as_slice());
                hist.view_mut((k, n), (1, q)).copy_from_slice(z.as_slice());
            }
            if let Some(hist) = &mut returns {
                hist.row_mut(k).copy_from_slice(v.as_slice());
            }
            k += 1;
            if k == nt {
                break;
            }
        }
        if sample_g {
            for j in 0..m {
                u[j] = references[(ref_row, j)] + sign * v[j];
            }
            next_x.gemm(1., &g.a, &x, 0.);
            next_x.gemm(1., &g.b, &u, 1.);
            std::mem::swap(&mut x, &mut next_x);
        }
        if sample_h {
            next_z.gemm(1., &h.a, &z, 0.);
            next_z.gemm(1., &h.b, &y, 1.);
            std::mem::swap(&mut z, &mut next_z);
        }
    }
    let mut out = vec![numeric(&outputs)?];
    if nout >= 2 {
        out.push(column(&times)?);
    }
    for history in [states, returns].into_iter().flatten() {
        out.push(numeric(&history)?);
    }
    Ok(out)
}
