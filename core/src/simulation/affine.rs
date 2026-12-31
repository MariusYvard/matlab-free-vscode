//! Compile direct-feedthrough affine SCCs once. No fixed-point convergence
//! assumption and no artificial delay, even inside continuous feedback.
use super::{Block, Formula, Op, Result};
use std::collections::BTreeSet;

pub(super) fn resolve(blocks: &mut [Block], edges: &[Vec<usize>]) -> Result<Vec<usize>> {
    let n = blocks.len();
    // Graph size is capped by the model compiler. Traverse iteratively even on WASM.
    let mut reaches = vec![vec![false; n]; n];
    for (i, row) in reaches.iter_mut().enumerate() {
        let mut stack = edges[i].clone();
        while let Some(j) = stack.pop() {
            if !row[j] {
                row[j] = true;
                stack.extend_from_slice(&edges[j]);
            }
        }
    }
    for i in 0..n {
        if reaches[i][i] {
            let group: Vec<_> = (0..n).filter(|&j| reaches[i][j] && reaches[j][i]).collect();
            if group[0] == i {
                reduce(blocks, &group)?;
            }
        }
    }
    let mut order = Vec::with_capacity(n);
    let mut done = vec![false; n];
    while order.len() < n {
        let start = order.len();
        for (i, b) in blocks.iter().enumerate() {
            if !done[i] && (!b.feedthrough() || b.inputs.iter().all(|&j| done[j])) {
                order.push(i);
                done[i] = true;
            }
        }
        if start == order.len() {
            return Err("Boucle algébrique résiduelle".into());
        }
    }
    Ok(order)
}

fn reduce(blocks: &mut [Block], group: &[usize]) -> Result<()> {
    let n = group.len();
    if n > 32 {
        return Err("Boucle algébrique de plus de 32 inconnues".into());
    }
    let ext: Vec<_> = group
        .iter()
        .flat_map(|&i| blocks[i].inputs.iter().copied())
        .filter(|i| !group.contains(i))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    // Open the loop at each limiter and treat the outputs z as independent.
    // Elimination then gives its input u = bias + B*x + g*z.
    let mut limits = Vec::new();
    let mut dead = false;
    let count = group
        .iter()
        .filter(|&&id| matches!(blocks[id].op, Op::Saturate(..) | Op::DeadZone(..)))
        .count();
    if count > MAX_LIMITS {
        return Err("Quatre limiteurs au maximum par boucle algébrique".into());
    }
    let last = n + 1 + ext.len();
    let mut a = vec![vec![0.; last + count]; n];
    // [I - G | bias | B], accumulating repeated wires.
    for (r, &i) in group.iter().enumerate() {
        let b = &blocks[i];
        let weights: &[f64] = match &b.op {
            Op::Saturate(lo, hi) => {
                a[r][last + limits.len()] = 1.;
                limits.push((i, b.inputs[0], *lo, *hi));
                a[r][r] = 1.;
                continue;
            }
            Op::DeadZone(lo, hi) => {
                // y = u - z, where z = clamp(u, lo, hi). Keep the
                // original y as a visible wire and eliminate only z.
                a[r][last + limits.len()] = -1.;
                limits.push((i, b.inputs[0], *lo, *hi));
                dead = true;
                &[1.]
            }
            Op::Gain(k) => std::slice::from_ref(k),
            Op::Sum(w) => w,
            Op::Formula(Formula::Bias(c)) => {
                a[r][n] = *c;
                &[1.]
            }
            _ => {
                return Err(format!(
                    "{} · boucle algébrique non affine ou bloc non pris en charge",
                    b.name
                ))
            }
        };
        a[r][r] = 1.;
        for (&j, &w) in b.inputs.iter().zip(weights) {
            if let Ok(k) = group.binary_search(&j) {
                a[r][k] -= w;
            } else {
                a[r][n + 1 + ext.binary_search(&j).unwrap()] += w;
            }
        }
    }
    let scale = a
        .iter()
        .flat_map(|row| &row[..n])
        .fold(1_f64, |m, v| m.max(v.abs()));
    for k in 0..n {
        let p = (k..n)
            .max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))
            .unwrap();
        a.swap(p, k);
        let pivot = a[k][k];
        if !pivot.is_finite() || pivot.abs() <= 64. * f64::EPSILON * n as f64 * scale {
            return Err("Boucle algébrique singulière ou mal conditionnée".into());
        }
        for x in &mut a[k][k..] {
            *x /= pivot;
        }
        let normalized = a[k][k..].to_vec();
        for (i, row) in a.iter_mut().enumerate() {
            if k != i {
                let c = row[k];
                for (x, y) in row[k..].iter_mut().zip(&normalized) {
                    *x -= c * y;
                }
            }
        }
    }
    if a.iter().flatten().any(|v| !v.is_finite()) {
        return Err("Boucle algébrique non finie".into());
    }
    if count > 1 || dead {
        let mut rows = Vec::with_capacity(count);
        for &(_, input, lo, hi) in &limits {
            let k = group
                .binary_search(&input)
                .map_err(|_| "Entrée de saturation hors boucle")?;
            rows.push(Row {
                bias: a[k][n],
                external: a[k][n + 1..last].to_vec(),
                internal: a[k][last..].to_vec(),
                lo,
                hi,
            });
        }
        let mut boxed = Bounded::compile(rows)?;
        if dead {
            // A dead zone output is not its auxiliary clamp. Reconstruct
            // all original signals from the same constrained solution.
            for (j, &(id, _, _, _)) in limits.iter().enumerate() {
                if matches!(blocks[id].op, Op::DeadZone(..)) {
                    boxed
                        .dead_slots
                        .push((group.binary_search(&id).unwrap(), j));
                }
            }
            boxed.recovery = a.into_iter().map(|r| r[n..].to_vec()).collect();
            let solver = std::sync::Arc::new(boxed);
            for (slot, &i) in group.iter().enumerate() {
                blocks[i].op = Op::BoundedLoop(solver.clone(), slot);
                blocks[i].inputs = ext.clone();
            }
            return Ok(());
        }
        let solver = std::sync::Arc::new(boxed);
        let mut wires = ext.clone();
        wires.extend(limits.iter().map(|l| l.0));
        for (&i, r) in group.iter().zip(&a) {
            if let Some(slot) = limits.iter().position(|l| l.0 == i) {
                blocks[i].op = Op::BoundedLoop(solver.clone(), slot);
                blocks[i].inputs = ext.clone();
            } else {
                blocks[i].op = Op::Affine(r[n], r[n + 1..].to_vec());
                blocks[i].inputs = wires.clone();
            }
        }
        return Ok(());
    }
    if let Some((id, input, lo, hi)) = limits.pop() {
        let row = &a[group
            .binary_search(&input)
            .map_err(|_| "Entrée de saturation hors boucle")?];
        // z = clamp(b + g*z) has a unique solution for g < 1, even
        // when naive fixed point iteration would diverge (g <= -1).
        let divisor = 1. - row[last];
        if divisor <= 64. * f64::EPSILON * n as f64 * scale {
            return Err("Boucle à saturation non monotone ou mal conditionnée".into());
        }
        let mut wires = ext.clone();
        wires.push(id);
        for (&i, r) in group.iter().zip(&a) {
            if i == id {
                blocks[i].op =
                    Op::LimitedAffine(row[n], row[n + 1..last].to_vec(), divisor, lo, hi);
                blocks[i].inputs = ext.clone();
            } else {
                blocks[i].op = Op::Affine(r[n], r[n + 1..].to_vec());
                blocks[i].inputs = wires.clone();
            }
        }
        return Ok(());
    }
    for (&i, row) in group.iter().zip(a) {
        blocks[i].op = Op::Affine(row[n], row[n + 1..last].to_vec());
        blocks[i].inputs = ext.clone();
    }
    Ok(())
}

// z = clamp(b + G z). For a free subset S, solve rows of I-G on S
// and pin remaining rows to their bounds. Positive pivots without row
// exchanges for every S certify positive principal minors (P-matrix),
// hence uniqueness of the box complementarity problem.
const MAX_LIMITS: usize = 4;
type Coefficients = [f64; MAX_LIMITS];
type Inverse = [Coefficients; MAX_LIMITS];
struct Row {
    bias: f64,
    external: Vec<f64>,
    internal: Vec<f64>,
    lo: f64,
    hi: f64,
}
pub(super) struct Bounded {
    rows: Vec<Row>,
    inverses: Vec<Inverse>,
    recovery: Vec<Vec<f64>>,
    dead_slots: Vec<(usize, usize)>,
}

impl Bounded {
    fn compile(rows: Vec<Row>) -> Result<Self> {
        let n = rows.len();
        let mut inverses = Vec::with_capacity(1 << n);
        for free in 0..1 << n {
            let mut a = [[0.; MAX_LIMITS]; MAX_LIMITS];
            let mut inv = a;
            for (i, r) in rows.iter().enumerate() {
                a[i][i] = 1.;
                inv[i][i] = 1.;
                if free & (1 << i) != 0 {
                    for (dst, &g) in a[i].iter_mut().zip(&r.internal) {
                        *dst -= g;
                    }
                }
            }
            let scale = a.iter().flatten().fold(1_f64, |m, v| m.max(v.abs()));
            for k in 0..n {
                let pivot = a[k][k];
                if !pivot.is_finite() || pivot <= 256. * f64::EPSILON * scale {
                    return Err(
                        "Boucle à saturations multiples non monotone ou mal conditionnée".into(),
                    );
                }
                for j in 0..n {
                    a[k][j] /= pivot;
                    inv[k][j] /= pivot;
                }
                for i in 0..n {
                    if i == k {
                        continue;
                    }
                    let factor = a[i][k];
                    for j in 0..n {
                        a[i][j] -= factor * a[k][j];
                        inv[i][j] -= factor * inv[k][j];
                    }
                }
            }
            let norm = inv.iter().flatten().fold(0_f64, |m, v| m.max(v.abs()));
            if inv.iter().flatten().any(|v| !v.is_finite()) || scale * norm > 1e10 {
                return Err("Boucle à saturations multiples mal conditionnée".into());
            }
            inverses.push(inv);
        }
        Ok(Self {
            rows,
            inverses,
            recovery: vec![],
            dead_slots: vec![],
        })
    }

    pub(super) fn eval(&self, slot: usize, inputs: &[usize], v: &[f64]) -> f64 {
        let mut bias = [0.; MAX_LIMITS];
        for (i, row) in self.rows.iter().enumerate() {
            bias[i] = row
                .external
                .iter()
                .zip(inputs)
                .fold(row.bias, |a, (w, &j)| a + w * v[j]);
        }
        let n = self.rows.len();
        // 0 = free, 1 = lower, 2 = upper. Test the interior first.
        for mut code in 0..3_usize.pow(n as u32) {
            let mut rhs = bias;
            let mut free = 0;
            for (i, row) in self.rows.iter().enumerate() {
                match code % 3 {
                    0 => free |= 1 << i,
                    1 => rhs[i] = row.lo,
                    _ => rhs[i] = row.hi,
                }
                code /= 3;
            }
            let z = self.inverses[free].map(|r| r.iter().zip(rhs).map(|(w, x)| w * x).sum::<f64>());
            let valid = self.rows.iter().enumerate().all(|(i, row)| {
                let u = row
                    .internal
                    .iter()
                    .zip(z)
                    .fold(bias[i], |a, (w, x)| a + w * x);
                u.is_finite()
                    && z[i].is_finite()
                    && (u.clamp(row.lo, row.hi) - z[i]).abs()
                        <= 512. * f64::EPSILON * z[i].abs().max(1.)
            });
            if valid {
                // Exact zero on an inactive dead band avoids spurious
                // downstream edge events from cancellation in u - z.
                if self
                    .dead_slots
                    .iter()
                    .any(|&(index, j)| index == slot && free & (1 << j) != 0)
                {
                    return 0.;
                }
                if let Some(row) = self.recovery.get(slot) {
                    let (external, internal) = row[1..].split_at(inputs.len());
                    let value = external
                        .iter()
                        .zip(inputs)
                        .fold(row[0], |a, (w, &j)| a + w * v[j]);
                    return internal
                        .iter()
                        .zip(z)
                        .zip(&self.rows)
                        .fold(value, |a, ((w, u), limit)| {
                            a + w * u.clamp(limit.lo, limit.hi)
                        });
                }
                return z[slot].clamp(self.rows[slot].lo, self.rows[slot].hi);
            }
        }
        // The simulation's non-finite output guard must abort the run.
        f64::NAN
    }
}
