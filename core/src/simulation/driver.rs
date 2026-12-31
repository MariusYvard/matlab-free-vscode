//! Separate grid construction and integration from topology and operator parsing.
use super::*;

pub(super) struct Prepared {
    model: Network,
    initial: Vec<f64>,
}

fn grid(duration: f64, step: f64, input: f64) -> Result<Vec<f64>> {
    if !duration.is_finite()
        || !step.is_finite()
        || !input.is_finite()
        || duration <= 0.
        || step <= 0.
        || step > duration
        || duration / step > 20000.
    {
        return Err("Durée et pas positifs attendus, 1 à 20 000 pas".into());
    }
    let mut time = Vec::with_capacity((duration / step).ceil() as usize + 1);
    time.push(0.);
    for i in 1..(duration / step).ceil() as usize {
        let t = i as f64 * step;
        if t < duration {
            time.push(t)
        }
    }
    time.push(duration);
    Ok(time)
}

impl Prepared {
    // Only the continuous, stateless operator plan enters this path. Never carry
    // an internal solver stage or a prior terminal sample across two requests.
    pub(super) fn restart(
        &mut self,
        system: &Value,
        duration: f64,
        step: f64,
        input: f64,
        columns: &mut Vec<Vec<f64>>,
    ) -> Result<Value> {
        let time = grid(duration, step, input)?;
        self.model.values.fill(0.);
        integrate(
            system,
            duration,
            step,
            time,
            self.initial.clone(),
            &mut self.model,
            Some(columns),
        )
    }
}

pub fn simulate(system: &Value, duration: f64, step: f64, input: f64) -> Result<Value> {
    simulate_into(system, duration, step, input, None)
}

pub(crate) fn simulate_into(
    system: &Value,
    duration: f64,
    step: f64,
    input: f64,
    columns: Option<&mut Vec<Vec<f64>>>,
) -> Result<Value> {
    compile_and_run(system, duration, step, input, columns, None)
}

pub(super) fn compile_and_run(
    system: &Value,
    duration: f64,
    step: f64,
    input: f64,
    columns: Option<&mut Vec<Vec<f64>>>,
    save: Option<&mut Option<Prepared>>,
) -> Result<Value> {
    let time = grid(duration, step, input)?;
    if let Some(error) = system["expansionError"].as_str() {
        return Err(error.to_string());
    }
    if system["expanded"].is_object() {
        let mut flat = system["expanded"].clone();
        flat["bindings"] = system["bindings"].clone();
        flat["solver"] = system["solver"].clone();
        if system["stepCounts"] == true {
            flat["stepCounts"] = json!(true);
        }
        return simulate_into(&flat, duration, step, input, columns);
    }
    if system["links"]
        .as_array()
        .is_some_and(|links| links.iter().any(|l| l["physical"] == true))
    {
        return crate::electrical::simulate(system, &time, step, input);
    }
    if let Some(flat) = routes::expand(system)? {
        return simulate_into(&flat, duration, step, input, columns);
    }
    let mut x = vec![];
    let mut model = Network::new(system, &mut x, input, step)?;
    // The coupled graph contains only continuous operators without latches.
    // Expanded, routed and physical graphs returned above are never retained.
    if let Some(slot) = save.filter(|_| model.coupled.is_some() && system["solver"] != "stiff") {
        let report = integrate(system, duration, step, time, x.clone(), &mut model, columns)?;
        *slot = Some(Prepared { model, initial: x });
        return Ok(report);
    }
    integrate(system, duration, step, time, x, &mut model, columns)
}

fn integrate(
    system: &Value,
    duration: f64,
    step: f64,
    mut time: Vec<f64>,
    mut x: Vec<f64>,
    model: &mut Network,
    mut columns: Option<&mut Vec<Vec<f64>>>,
) -> Result<Value> {
    // External initial states may depend on feedthrough blocks, but must not depend
    // on other externally initialized states. Refuse ambiguous initialization loops.
    if model
        .blocks
        .iter()
        .any(|b| matches!(b.op, Op::Bounded { .. }) && b.inputs.len() == 2)
    {
        let mut depends = vec![false; model.blocks.len()];
        for &idx in &model.order {
            let b = &model.blocks[idx];
            depends[idx] = matches!(b.op, Op::Bounded { .. }) && b.inputs.len() == 2
                || b.feedthrough() && b.inputs.iter().any(|&src| depends[src]);
        }
        model.eval(0., 0., &x, Some(0));
        for b in &model.blocks {
            if let Op::Bounded { start, low, high } = b.op {
                if let Some(&src) = b.inputs.get(1) {
                    let u = model.values[src];
                    if depends[src] || !u.is_finite() || !(low..=high).contains(&u) {
                        return Err("Initialisation externe ambiguë ou hors limites".into());
                    }
                    x[start] = u;
                }
            }
        }
    }
    let mut signals = vec![];
    let mut strides = BTreeMap::new();
    let mut events = vec![];
    for (i, b) in model.blocks.iter().enumerate() {
        if let Op::Signal(ref signal) = b.op {
            events.extend(
                signal
                    .points
                    .iter()
                    .map(|p| p.0)
                    .filter(|t| *t > 0. && *t < duration),
            );
            if events.len() > 20000 {
                return Err("Trop de ruptures dans les signaux".into());
            }
        }
        if let Op::Pulse(p) = b.op {
            p.events(duration, &mut events)?;
        }
        if let Op::Square(_, half) = b.op {
            let transitions = (duration / half).floor();
            if transitions > 20000. || events.len() + transitions as usize > 20000 {
                return Err("Trop de transitions du générateur".into());
            }
            events.extend(
                (1..=transitions as usize)
                    .map(|k| k as f64 * half)
                    .filter(|v| *v < duration),
            );
        }
        if let Op::Step(t, _, _) | Op::Ramp(t, _, _) = b.op {
            if t > 0. && t < duration {
                events.push(t)
            }
        }
        let kind = &system["blocks"][i]["type"];
        if matches!(kind.as_str(), Some("Scope" | "Outport" | "ToWorkspace")) {
            let label = if kind == "ToWorkspace" {
                let key = signal_name(&system["blocks"][i]);
                if strides.insert(key, b.log_stride).is_some() {
                    return Err(format!("Destination To Workspace dupliquée · {key}"));
                }
                format!("Workspace · {}", signal_name(&system["blocks"][i]))
            } else {
                b.name.clone()
            };
            for (j, &source) in b.inputs.iter().enumerate() {
                let var =
                    (kind == "ToWorkspace").then(|| signal_name(&system["blocks"][i]).to_owned());
                signals.push((label.clone(), j + 1, source, Vec::new(), var));
            }
        }
    }
    if signals.is_empty() {
        // Block probes are read-only and do not alter the signal graph.
        for (i, b) in model.blocks.iter().enumerate() {
            if matches!(
                b.op,
                Op::Motor(_)
                    | Op::Dynamic { .. }
                    | Op::Filter(_)
                    | Op::Bounded { .. }
                    | Op::ContinuousPi { .. }
            ) {
                signals.push(("Sonde".to_owned(), signals.len() + 1, i, Vec::new(), None));
            }
        }
    }
    if signals.is_empty() || signals.len() > 16 {
        return Err("Reliez 1 à 16 signaux à un Scope ou Outport".into());
    }
    for (_, _, _, values, _) in &mut signals {
        values.reserve_exact(time.len());
    }
    let mut relays = relay::Locator::new(model, x.len(), duration, &mut events, &system["solver"])?;
    events.sort_by(f64::total_cmp);
    events.dedup();
    let mut event = 0;
    let mut start = 0.;
    let stiff = system["solver"] == "stiff";
    if stiff && x.len().saturating_mul(x.len()).saturating_mul(time.len()) > 2_000_000 {
        return Err("Trop de calculs implicites. Augmentez le pas.".into());
    }
    let adaptive = system["solver"] == "adaptive";
    let mut solver = crate::adaptive::Integrator::new(4);
    let stops: Vec<_> = model
        .blocks
        .iter()
        .filter(|b| matches!(b.op, Op::Stop))
        .map(|b| b.inputs[0])
        .collect();
    let mut count = 0;
    let mut idle = 0usize;
    let mut stationary = false;
    for (sample, &t) in time.iter().enumerate() {
        // The last output can itself be an edge excluded from events.
        if stationary && sample + 1 < time.len() && (event == events.len() || events[event] > t) {
            idle += 1;
            for (_, _, source, values, _) in &mut signals {
                values.push(model.values[*source]);
            }
            count += 1;
            start = t;
            continue;
        }
        let previous_event = event;
        let sampled = start;
        let mut integrate = |from, to| {
            if let Some(locator) = &mut relays {
                locator.advance(model, &mut x, from, to, &mut solver)
            } else if adaptive && !x.is_empty() {
                solver.advance(
                    &mut x,
                    from,
                    to,
                    |state, a, b| model.step(state, a, b, false),
                    |v| *v,
                )
            } else {
                // If rounding moves the midpoint onto the next discontinuity,
                // retain the original event-side selection.
                model.interval(
                    &mut x,
                    from,
                    to,
                    stiff,
                    from == sampled && from + (to - from) / 2. < to,
                )
            }
        };
        // Split each interval at discontinuities, sample the right limit.
        while event < events.len() && events[event] <= t {
            let at = events[event];
            if start < at {
                integrate(start, at)?
            }
            start = at;
            event += 1;
        }
        if t > start {
            integrate(start, t)?
        }
        start = t;
        let tick = ((t / step - sample as f64).abs() < 1e-8).then_some(sample);
        model.eval(t, t, &x, tick);
        if let Some(i) = tick.filter(|_| model.independent.is_none() && model.coupled.is_none()) {
            if let Some(locator) = &mut relays {
                locator.observe(model, t)?;
            }
            model.latch(&mut x, i, t)
        }
        if !model.values.iter().chain(&x).all(|v| v.is_finite()) {
            return Err("Signal non fini. Vérifiez le modèle et le pas.".into());
        }
        for (_, _, source, values, _) in &mut signals {
            values.push(model.values[*source])
        }
        count += 1;
        if stops.iter().any(|&i| model.values[i] != 0.) {
            break;
        }
        if sample == 0 || previous_event != event {
            stationary = !adaptive
                && !stiff
                && relays.is_none()
                && model
                    .coupled
                    .as_ref()
                    .is_some_and(|plan| plan.stationary(&model.blocks, &model.values, &x));
        }
    }
    time.truncate(count);
    // The binary path moves complete columns without constructing a JSON
    // value per sample. Keep the public simulate() representation unchanged.
    let time = if let Some(out) = &mut columns {
        out.push(time);
        Value::Null
    } else {
        json!(time)
    };
    let traces: Vec<_> = signals
        .into_iter()
        .map(|(scope, port, i, values, var)| {
            let mut tr = json!({"scope":scope,"port":port,"source":model.blocks[i].name});
            if let Some(out) = &mut columns {
                out.push(values);
            } else {
                tr["values"] = json!(values);
            }
            if let Some(name) = var {
                tr["variable"] = json!(name);
                tr["stride"] = json!(strides[&name.as_str()]);
                tr["gridStep"] = json!(step)
            }
            tr
        })
        .collect();
    let sampled = model.conditional.is_some()
        || model.blocks.iter().any(|b| {
            matches!(b.op, Op::Pwm(_))
                || matches!(b.op,Op::Dynamic{stride,..} if stride>0)
                || matches!(
                    b.op,
                    Op::Relay { .. }
                        | Op::Slew { .. }
                        | Op::Machine(_)
                        | Op::Detector(_)
                        | Op::Limited(_)
                        | Op::Filter(_)
                        | Op::Transport { .. }
                        | Op::Backlash { .. }
                        | Op::SampledSource(..)
                        | Op::LinearHold { .. }
                        | Op::DigitalClock(..)
                        | Op::Delay(..)
                )
        });
    let mut report = json!({"time":time,"traces":traces,"states":x.len(),"substeps":solver.accepted,"method":if stiff && !x.is_empty(){if sampled{"TR-BDF2 + échantillonnage"}else{"TR-BDF2"}}else if adaptive && !x.is_empty(){if sampled{"RK4 adaptatif + échantillonnage"}else{"RK4 adaptatif"}}else if sampled{"RK4 + échantillonnage"}else{"RK4"}});
    // Count output intervals, not RK stages, adaptive trials or event splits.
    // The sample at t=0 initializes the network without advancing time.
    if system["stepCounts"] == true {
        report["stepCounts"] = json!({"idle":idle,"active":count - 1 - idle});
    }
    if let Some(locator) = relays {
        report["relayEvents"] = Value::Array(locator.changes);
    }
    Ok(report)
}
