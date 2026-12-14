//! Step doubling with bounded bisection. The caller splits events and handles
//! sampling outside this routine. Rejected trials cannot advance discrete state.
use crate::Result;
pub(crate) struct Integrator {
    pub trials: usize,
    pub accepted: usize,
    pub order: i32,
}
impl Integrator {
    pub fn new(order: i32) -> Self {
        Self {
            trials: 0,
            accepted: 0,
            order,
        }
    }
    pub fn advance<T: Clone>(
        &mut self,
        state: &mut [T],
        start: f64,
        end: f64,
        mut step: impl FnMut(&mut [T], f64, f64) -> Result<()>,
        value: impl Fn(&T) -> f64,
    ) -> Result<()> {
        let mut pending = vec![(start, end, 0)];
        let scale = 2f64.powi(self.order) - 1.;
        let tol = if self.order == 1 { 1e-5 } else { 1e-7 };
        while let Some((a, b, depth)) = pending.pop() {
            self.trials += 1;
            if self.trials > 60000 {
                return Err("Budget de calcul adaptatif dépassé".into());
            }
            let mid = a + (b - a) * 0.5;
            let mut coarse = state.to_vec();
            let mut fine = coarse.clone();
            let mut ok = step(&mut coarse, a, b).is_ok()
                && step(&mut fine, a, mid).is_ok()
                && step(&mut fine, mid, b).is_ok();
            if ok {
                ok = coarse.iter().zip(&fine).all(|(x, y)| {
                    let (x, y) = (value(x), value(y));
                    (x - y).abs() <= scale * tol * (0.01 + x.abs().max(y.abs()))
                });
            }
            if ok {
                state.clone_from_slice(&fine);
                self.accepted += 2;
            } else {
                if depth >= 18 || mid <= a || mid >= b {
                    return Err("Intégration adaptative non convergente".into());
                }
                pending.push((mid, b, depth + 1));
                pending.push((a, mid, depth + 1))
            }
        }
        Ok(())
    }
}
