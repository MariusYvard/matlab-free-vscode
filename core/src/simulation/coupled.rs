//! A compact, topologically sorted plan for continuous scalar feedback.
//! Keep the original operation order. No substitution of matrix products
//! across blocks, no change to RK4 stage times or event selection.
use super::{linear_rhs, Block, Op};

enum Signal {
    Constant(f64),
    Step(f64, f64, f64),
    Ramp(f64, f64, f64),
    Sine(f64, f64, f64, f64),
    Bias(usize, f64),
    Nonlinear,
    Gain(usize, f64),
    Sum2(usize, usize, f64, f64),
    Sum3(usize, usize, usize, f64, f64, f64),
    Scalar(usize, usize, f64, f64),
    State,
}

enum Rate {
    Scalar(usize, usize, f64, f64),
    State(usize),
}

pub(super) struct Plan {
    outputs: Vec<(usize, Signal)>,
    rates: Vec<Rate>,
    nonlinear: bool,
}

impl Plan {
    // Test only at the start of a constant-forcing span. Exact zero rates
    // imply identical RK4 stages until the next edge, at any step length.
    pub(super) fn stationary(&self, blocks: &[Block], values: &[f64], x: &[f64]) -> bool {
        if self.nonlinear
            || x.len() > 16
            || x.iter().any(|v| v.to_bits() == (-0_f64).to_bits())
            || self
                .outputs
                .iter()
                .any(|(_, signal)| matches!(signal, Signal::Ramp(..) | Signal::Sine(..)))
        {
            return false;
        }
        let mut dx = [0.; 16];
        self.rhs(blocks, values, x, &mut dx[..x.len()]);
        dx[..x.len()].iter().all(|v| *v == 0.)
    }

    pub(super) fn compile(blocks: &[Block], order: &[usize]) -> Option<Self> {
        let mut outputs = Vec::with_capacity(order.len());
        let mut rates = Vec::new();
        let mut nonlinear = false;
        for &i in order {
            let b = &blocks[i];
            let signal = match &b.op {
                Op::Constant(n) => Signal::Constant(*n),
                Op::Step(t, lo, hi) => Signal::Step(*t, *lo, *hi),
                Op::Ramp(t, slope, start) => Signal::Ramp(*t, *slope, *start),
                Op::Sine(a, w, p, b) => Signal::Sine(*a, *w, *p, *b),
                Op::Formula(super::operators::Formula::Bias(value)) => {
                    Signal::Bias(b.inputs[0], *value)
                }
                Op::Formula(super::operators::Formula::MinMax(_)) if b.inputs.len() == 1 => {
                    Signal::Gain(b.inputs[0], 1.)
                }
                Op::Formula(_) | Op::Saturate(..) | Op::DeadZone(..) => {
                    nonlinear = true;
                    Signal::Nonlinear
                }
                Op::Gain(g) => Signal::Gain(b.inputs[0], *g),
                Op::Sum(weights) => match (b.inputs.as_slice(), weights.as_slice()) {
                    (&[a], &[p]) => Signal::Gain(a, p),
                    (&[a, b], &[p, q]) => Signal::Sum2(a, b, p, q),
                    (&[a, b, c], &[p, q, r]) => Signal::Sum3(a, b, c, p, q, r),
                    _ => return None,
                },
                Op::Dynamic {
                    sys,
                    start,
                    stride: 0,
                    load,
                    ..
                } => {
                    if sys.order() == 1 && load.is_none() {
                        let u = b.inputs[0];
                        rates.push(Rate::Scalar(*start, u, sys.a[(0, 0)], sys.b[0]));
                        Signal::Scalar(*start, u, sys.c[0], sys.direct)
                    } else {
                        rates.push(Rate::State(i));
                        Signal::State
                    }
                }
                // Sinks stay zero and are not legal sources.
                Op::Sink | Op::Stop => continue,
                _ => return None,
            };
            outputs.push((i, signal));
        }
        (!rates.is_empty()).then_some(Self {
            outputs,
            rates,
            nonlinear,
        })
    }

    /// With every exogenous input set to zero, the response to each unit
    /// state vector gives one column of A without finite differences.
    pub(super) fn linear_solver(&self, blocks: &[Block], n: usize) -> Option<crate::stiff::Linear> {
        if self.nonlinear || !(1..=32).contains(&n) {
            return None;
        }
        let mut a = nalgebra::DMatrix::zeros(n, n);
        let mut x = vec![0.; n];
        let mut v = vec![0.; blocks.len()];
        for i in 0..n {
            x[i] = 1.;
            self.signals::<true>(blocks, &mut v, &x, 0., 0.);
            self.rhs(blocks, &v, &x, a.column_mut(i).as_mut_slice());
            x[i] = 0.;
        }
        // A step has a fixed side for this entire interval, selected by
        // the event probe. Ramps and sinusoids use the actual stage time.
        let held = !self
            .outputs
            .iter()
            .any(|(_, signal)| matches!(signal, Signal::Ramp(..) | Signal::Sine(..)));
        a.iter()
            .all(|v| v.is_finite())
            .then(|| crate::stiff::Linear::new(a, held))
    }

    pub(super) fn eval(&self, blocks: &[Block], v: &mut [f64], x: &[f64], t: f64, event: f64) {
        self.signals::<false>(blocks, v, x, t, event);
    }

    fn signals<const HOMOGENEOUS: bool>(
        &self,
        blocks: &[Block],
        v: &mut [f64],
        x: &[f64],
        t: f64,
        event: f64,
    ) {
        for &(i, ref signal) in &self.outputs {
            v[i] = match *signal {
                Signal::Constant(_) | Signal::Step(..) | Signal::Ramp(..) | Signal::Sine(..)
                    if HOMOGENEOUS =>
                {
                    0.
                }
                Signal::Bias(src, bias) => {
                    if HOMOGENEOUS {
                        v[src]
                    } else {
                        v[src] + bias
                    }
                }
                Signal::Ramp(start, slope, initial) => initial + slope * (t - start).max(0.),
                Signal::Sine(a, w, p, b) => a * (w * t + p).sin() + b,
                Signal::Constant(value) => value,
                Signal::Step(t, lo, hi) => {
                    if event < t {
                        lo
                    } else {
                        hi
                    }
                }
                Signal::Gain(src, g) => v[src] * g,
                Signal::Nonlinear => {
                    let b = &blocks[i];
                    match &b.op {
                        Op::Formula(formula) => formula.apply(&b.inputs, v),
                        Op::Saturate(lo, hi) => v[b.inputs[0]].clamp(*lo, *hi),
                        Op::DeadZone(lo, hi) => {
                            let u = v[b.inputs[0]];
                            u - u.clamp(*lo, *hi)
                        }
                        _ => unreachable!(),
                    }
                }
                Signal::Sum2(a, b, p, q) => p * v[a] + q * v[b],
                Signal::Sum3(a, b, c, p, q, r) => p * v[a] + q * v[b] + r * v[c],
                Signal::Scalar(k, u, c, d) => {
                    // A strictly proper system breaks the feedback cycle.
                    // Its input may not yet be defined at this stage.
                    let input = if d == 0. { 0. } else { v[u] };
                    d * input + c * x[k]
                }
                Signal::State => {
                    let b = &blocks[i];
                    let Op::Dynamic { sys, start, .. } = &b.op else {
                        unreachable!()
                    };
                    let input = if sys.direct == 0. { 0. } else { v[b.inputs[0]] };
                    sys.output(&x[*start..], input)
                }
            };
        }
    }

    pub(super) fn rhs(&self, blocks: &[Block], v: &[f64], x: &[f64], dx: &mut [f64]) {
        for rate in &self.rates {
            match *rate {
                Rate::Scalar(k, u, a, b) => dx[k] = b * v[u] + a * x[k],
                Rate::State(i) => linear_rhs(&blocks[i], v, x, dx),
            }
        }
    }
}
