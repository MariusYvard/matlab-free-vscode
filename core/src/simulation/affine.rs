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
    // Open the loop at one limiter and treat its output z as independent.
    // Elimination then gives its input u = bias + B*x + g*z.
    let mut limiter = None;
    let last = n + 1 + ext.len();
    let mut a = vec![vec![0.; last + 1]; n];
    // [I - G | bias | B], accumulating repeated wires.
    for (r, &i) in group.iter().enumerate() {
        let b = &blocks[i];
        let weights: &[f64] = match &b.op {
            Op::Saturate(lo, hi) if limiter.is_none() => {
                limiter = Some((i, b.inputs[0], *lo, *hi));
                a[r][r] = 1.;
                a[r][last] = 1.;
                continue;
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
    if let Some((id, input, lo, hi)) = limiter {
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
