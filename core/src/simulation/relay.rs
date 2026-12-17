//! Bracket a change of Relay branch between scheduled source events.
//! Only a committed interval can update hysteresis. RK4 stages, Newton
//! differences and rejected adaptive trials all use a frozen branch.
use super::{Network, Op, Result, Value};
use crate::adaptive::Integrator;

pub(super) fn next(u: f64, active: bool, on: f64, off: f64) -> bool {
    u >= on || (active && u > off)
}

pub(super) struct Locator {
    relays: Vec<usize>,
    start: Vec<f64>,
    trial: Vec<f64>,
    stiff: bool,
    adaptive: bool,
    probes: usize,
}

impl Locator {
    pub(super) fn new(
        net: &Network,
        n: usize,
        duration: f64,
        events: &mut Vec<f64>,
        solver: &Value,
    ) -> Result<Option<Self>> {
        // Conditional subsystems keep their sampled semantics.
        if net.conditional.is_some() {
            return Ok(None);
        }
        let mut relays = vec![];
        let mut sources = std::collections::BTreeSet::new();
        for &i in &net.order {
            if !matches!(net.blocks[i].op, Op::Relay { locate: true, .. }) {
                continue;
            }
            relays.push(i);
            let input = net.blocks[i].inputs[0];
            // A whole sine period may fall inside one output step. Bracket
            // direct sine inputs on monotonic pieces, including negative w.
            if let Op::Sine(_, w, phase, _) = net.blocks[input].op {
                if w == 0. || !sources.insert(input) {
                    continue;
                }
                let half = std::f64::consts::PI / w.abs();
                let first = (0.5 - phase * w.signum() / std::f64::consts::PI).rem_euclid(1.) * half;
                if duration / half > 20_000. {
                    return Err("Trop de périodes du relais".into());
                }
                for k in 0..=(duration / half).ceil() as usize {
                    let t = first + k as f64 * half;
                    if t > 0. && t < duration {
                        events.push(t);
                        if events.len() > 20_000 {
                            return Err("Trop de ruptures dans les signaux du relais".into());
                        }
                    }
                }
            }
        }
        Ok((!relays.is_empty()).then(|| Self {
            relays,
            start: vec![0.; n],
            trial: vec![0.; n],
            stiff: solver == "stiff",
            adaptive: solver == "adaptive",
            probes: 0,
        }))
    }

    fn crossing(
        &self,
        net: &mut Network,
        t: f64,
        interior: f64,
        x: &[f64],
    ) -> Result<Option<usize>> {
        net.eval(t, interior, x, None);
        for &i in &self.relays {
            let b = &net.blocks[i];
            if let Op::Relay {
                active, on, off, ..
            } = b.op
            {
                let u = net.values[b.inputs[0]];
                if !u.is_finite() {
                    return Err("Entrée de relais non finie".into());
                }
                if next(u, active, on, off) != active {
                    return Ok(Some(i));
                }
            }
        }
        Ok(None)
    }

    pub(super) fn advance(
        &mut self,
        net: &mut Network,
        x: &mut [f64],
        mut a: f64,
        b: f64,
        solver: &mut Integrator,
    ) -> Result<()> {
        let interior = a + (b - a) * 0.5;
        let integrate = |net: &mut Network, solver: &mut Integrator, state: &mut [f64], t, end| {
            if self.adaptive && !state.is_empty() {
                solver.advance(state, t, end, |s, l, r| net.step(s, l, r, false), |v| *v)
            } else {
                net.step(state, t, end, self.stiff)
            }
        };
        let mut changes = 0;
        loop {
            // Apply the right limit of a scheduled source, and propagate
            // simultaneous switches in the graph's feedthrough order.
            while let Some(i) = self.crossing(net, a, interior, x)? {
                changes += 1;
                if changes > 256 {
                    return Err("Commutations de relais trop rapprochées. Vérifiez l’hystérésis ou réduisez le pas.".into());
                }
                if let Op::Relay { active, .. } = &mut net.blocks[i].op {
                    *active = !*active;
                }
            }
            // A threshold reached exactly at the end of a monotone
            // segment must be latched before the next source changes.
            if a == b {
                break;
            }
            self.start.copy_from_slice(x);
            let base = solver.accepted;
            integrate(net, solver, x, a, b)?;
            if self.crossing(net, b, interior, x)?.is_none() {
                break;
            }
            // x always contains the upper bracket. Every trial starts at
            // the same left state, without advancing sampled blocks.
            let (mut lo, mut hi) = (a, b);
            let mut accepted = solver.accepted;
            for _ in 0..48 {
                let mid = lo + (hi - lo) * 0.5;
                if mid <= lo || mid >= hi {
                    break;
                }
                self.probes += 1;
                if self.probes > 200_000 {
                    return Err("Budget de localisation des relais dépassé".into());
                }
                self.trial.copy_from_slice(&self.start);
                solver.accepted = base;
                integrate(net, solver, &mut self.trial, a, mid)?;
                if self.crossing(net, mid, interior, &self.trial)?.is_some() {
                    hi = mid;
                    x.copy_from_slice(&self.trial);
                    accepted = solver.accepted;
                } else {
                    lo = mid;
                }
            }
            solver.accepted = accepted;
            a = hi;
        }
        Ok(())
    }
}
