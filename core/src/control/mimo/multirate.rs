//! Two commensurate sampled systems, negative feedback, zero-order holds.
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

    // At coincident ticks solve (I + Dg Dh)y = Cg x + Dg (r - Ch z).
    // Only the right hand side changes. A single factorization suffices.
    let direct = M::identity(p, p) + &g.d * &h.d;
    if direct.iter().any(|v| !v.is_finite()) {
        return Err("Transmission directe multirate non finie".into());
    }
    let lu = direct.lu();
    let mut y = M::zeros(p, 1);
    let mut v = M::zeros(m, 1);
    let mut u = M::zeros(m, 1);
    let mut next_x = M::zeros(n, 1);
    let mut next_z = M::zeros(q, 1);
    let mut outputs = M::zeros(nt, p);
    let mut states = (nout >= 3).then(|| M::zeros(nt, n + q));
    let mut returns = (nout >= 4).then(|| M::zeros(nt, m));
    for k in 0..nt {
        let (sample_g, sample_h) = (k % sg == 0, k % sh == 0);
        if sample_h {
            v.gemm(1., &h.c, &z, 0.);
        }
        if sample_g {
            for j in 0..m {
                u[j] = references[(k, j)] - v[j];
            }
            y.gemm(1., &g.c, &x, 0.);
            y.gemm(1., &g.d, &u, 1.);
            if sample_h && !lu.solve_mut(&mut y) {
                return Err("Boucle algébrique multirate singulière".into());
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
        outputs.row_mut(k).copy_from_slice(y.as_slice());
        if let Some(hist) = &mut states {
            hist.view_mut((k, 0), (1, n)).copy_from_slice(x.as_slice());
            hist.view_mut((k, n), (1, q)).copy_from_slice(z.as_slice());
        }
        if let Some(hist) = &mut returns {
            hist.row_mut(k).copy_from_slice(v.as_slice());
        }
        if k + 1 == nt {
            break;
        }
        if sample_g {
            for j in 0..m {
                u[j] = references[(k, j)] - v[j];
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
