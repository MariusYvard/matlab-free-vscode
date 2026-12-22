//! Two sampled systems, an optional reference clock and interruptible holds.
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

struct Clock {
    period: usize,
    offset: usize,
    enabled: bool,
}

impl Clock {
    fn new(ts: f64, offset: f64, dt: f64) -> Result<Self> {
        let period = stride(ts, dt)?;
        Ok(Self {
            period,
            offset: phase(offset, dt, period)?,
            enabled: true,
        })
    }

    // Pausing gates the clock without rephasing it. Resume takes effect
    // before a coincident periodic tick, with no catch-up for missed ticks.
    fn tick(&mut self, k: usize, on_grid: bool, action: i8) -> Result<bool> {
        match action {
            -2 if self.enabled => self.enabled = false,
            2 if !self.enabled => self.enabled = true,
            -2 | 2 => return Err("Interruption ou reprise d’horloge incohérente".into()),
            1 if !self.enabled => {
                return Err("Déclenchement forcé sur une horloge suspendue".into())
            }
            _ => {}
        }
        Ok(action == 1
            || (action != -1 && self.enabled && on_grid && k % self.period == self.offset))
    }
}

fn events(value: V, times: &[f64], reference_clock: bool) -> Result<Vec<(f64, [i8; 3])>> {
    if reference_clock && matches!(value, V::Empty) {
        return Ok(Vec::new());
    }
    let rows = value.matrix()?;
    if !(rows.cols == 3 || (reference_clock && rows.cols == 4)) || !(1..=20000).contains(&rows.rows)
    {
        return Err(
            "Événements attendus sur 1 à 20 000 lignes [temps procédé retour (consigne)]".into(),
        );
    }
    let rows = dense(rows)?;
    let mut list = Vec::with_capacity(rows.nrows());
    let mut previous = -1.;
    for row in rows.row_iter() {
        let t = row[0];
        let actions = [row[1], row[2], if rows.ncols() == 4 { row[3] } else { 0. }];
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
            || actions
                .iter()
                .any(|a| !matches!(*a, -2. | -1. | 0. | 1. | 2.))
            || actions == [0.; 3]
            || (canonical.is_none() && actions.contains(&-1.))
        {
            return Err(
                "Événements croissants dans l’horizon, actions entières de -2 à 2 attendues".into(),
            );
        }
        list.push((at, actions.map(|a| a as i8)));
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
    let reference_clock = args.len() == 5;
    let mut acquisition = if reference_clock {
        let spec = vector(args.pop().unwrap())?;
        let [ts, offset] = spec.as_slice() else {
            return Err("Horloge de consigne attendue [période décalage]".into());
        };
        Clock::new(*ts, *offset, dt)?
    } else {
        Clock::new(dt, 0., dt)?
    };
    let mut schedule = if args.len() == 4 {
        events(args.pop().unwrap(), &times, reference_clock)?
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
        (*a, *b)
    } else {
        (0., 0.)
    };
    let mut plant = Clock::new(g.ts, pg, dt)?;
    let mut controller = Clock::new(h.ts, ph, dt)?;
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
    let mut ticks = (nout >= 5).then(|| M::zeros(nt, 3));
    let mut reference = vec![0.; m];
    let mut k = 0;
    while k < nt {
        let (at, [a, b, c]) = schedule
            .next_if(|e| e.0 <= times[k])
            .unwrap_or((times[k], [0; 3]));
        let on_grid = at == times[k];
        let sample_r = acquisition.tick(k, on_grid, c)?;
        if sample_r {
            let ref_row = if on_grid { k } else { k - 1 };
            for j in 0..m {
                reference[j] = references[(ref_row, j)];
            }
        }
        let sample_g = plant.tick(k, on_grid, a)?;
        let sample_h = controller.tick(k, on_grid, b)?;
        if let Some(hist) = &mut ticks {
            for (j, hit) in [sample_g, sample_h, sample_r].into_iter().enumerate() {
                if hit {
                    hist[(k, j)] += 1.;
                }
            }
        }
        if sample_h {
            v.gemm(1., &h.c, &z, 0.);
        }
        if sample_g {
            for j in 0..m {
                u[j] = reference[j] + sign * v[j];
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
                u[j] = reference[j] + sign * v[j];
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
    for history in [states, returns, ticks].into_iter().flatten() {
        out.push(numeric(&history)?);
    }
    Ok(out)
}
