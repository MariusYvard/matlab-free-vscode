//! Forward inheritance on a zero-offset integer grid. A constant imposes
//! no rate. A continuous or unsupported producer forces the base period.
//! Compute the GCD of all reachable clocks, including paths around delays.
use super::{Block, Op, Result};

#[derive(Clone, Copy)]
pub(super) enum Clock {
    Fixed(usize),
    Pass,
    Inherit,
}
impl Clock {
    pub fn classify(op: &Op, sample: f64, stride: usize, free: bool) -> Self {
        match op {
            Op::Constant(_) | Op::Vector(_) if stride == 0 => Self::Fixed(0),
            Op::Gain(_)
            | Op::Formula(_)
            | Op::Sum(_)
            | Op::DeadZone(..)
            | Op::Saturate(..)
            | Op::Select(..) => Self::Pass,
            Op::Dynamic { stride: 1.., .. }
            | Op::Filter(_)
            | Op::Detector(_)
            | Op::Limited(_)
            | Op::Delay(..)
                if free && sample == -1. =>
            {
                Self::Inherit
            }
            _ => Self::Fixed(stride.max(1)),
        }
    }
    pub fn needs_period(self) -> bool {
        matches!(self, Self::Inherit)
    }
}
fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
pub(super) fn resolve(blocks: &[Block]) -> Result<Vec<usize>> {
    let mut ticks: Vec<_> = blocks
        .iter()
        .map(|b| match b.clock {
            Clock::Fixed(k) => k,
            _ => 0,
        })
        .collect();
    // Every reachable source contributes along a simple path of length < N.
    for _ in 0..=blocks.len() {
        let mut changed = false;
        for (i, b) in blocks.iter().enumerate() {
            if matches!(b.clock, Clock::Fixed(_)) {
                continue;
            }
            let new = b
                .inputs
                .iter()
                .fold(ticks[i], |step, &j| gcd(step, ticks[j]));
            if new != ticks[i] {
                ticks[i] = new;
                changed = true;
            }
        }
        if !changed {
            return Ok(ticks);
        }
    }
    Err("Cadences héritées incohérentes".into())
}
