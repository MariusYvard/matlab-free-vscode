//! Continuous scalar signal graphs. No source evaluation or external dependencies.
use crate::Result;
use serde_json::{json, Value};
use std::collections::{BTreeMap, VecDeque};

pub(crate) struct Transfer {
    pub direct: f64,
    a: Vec<f64>,
    c: Vec<f64>,
}
impl Transfer {
    pub fn new(mut num: Vec<f64>, den: Vec<f64>) -> Result<Self> {
        if num.is_empty()
            || den.is_empty()
            || den.len() > 17
            || den[0] == 0.
            || num.len() > den.len()
            || !num.iter().chain(&den).all(|n| n.is_finite())
        {
            return Err("Fonction de transfert propre attendue, ordre 0 à 16 et premier coefficient du dénominateur non nul".into());
        }
        // Controllable companion realization, coefficients supplied in descending powers.
        num.reverse();
        num.resize(den.len(), 0.);
        let direct = num.pop().unwrap() / den[0];
        let a: Vec<_> = den[1..].iter().rev().map(|d| d / den[0]).collect();
        let c = num
            .iter()
            .zip(&a)
            .map(|(b, k)| b / den[0] - direct * k)
            .collect();
        Ok(Self { direct, a, c })
    }
    pub fn order(&self) -> usize {
        self.a.len()
    }
    pub fn output(&self, x: &[f64], u: f64) -> f64 {
        self.direct * u + self.c.iter().zip(x).map(|(c, v)| c * v).sum::<f64>()
    }
    pub fn derivative(&self, x: &[f64], u: f64, dx: &mut [f64]) {
        let n = self.order();
        if n > 0 {
            dx[..n - 1].copy_from_slice(&x[1..n]);
            dx[n - 1] = u - self.a.iter().zip(x).map(|(a, v)| a * v).sum::<f64>();
        }
    }
}

pub(crate) fn advance(
    x: &mut [f64],
    h: f64,
    mut rhs: impl FnMut(f64, &[f64], &mut [f64]),
) -> Result<()> {
    let mut tmp = x.to_vec();
    let mut k = vec![0.; x.len()];
    let mut sum = vec![0.; x.len()];
    for (t, weight, next) in [(0., 1., 0.5), (0.5, 2., 0.5), (0.5, 2., 1.), (1., 1., 0.)] {
        rhs(t, &tmp, &mut k);
        for i in 0..x.len() {
            sum[i] += weight * k[i];
            tmp[i] = x[i] + h * next * k[i];
        }
    }
    for (v, s) in x.iter_mut().zip(sum) {
        *v += s * h / 6.;
        if !v.is_finite() {
            return Err("État non fini. Réduisez le pas ou vérifiez le modèle.".into());
        }
    }
    Ok(())
}

enum Op {
    Constant(f64),
    Clock,
    Step(f64, f64, f64),
    Sine(f64, f64, f64, f64),
    Gain(f64),
    Sum(Vec<f64>),
    Dynamic(Transfer, usize),
    Sink,
}
struct Block {
    op: Op,
    inputs: Vec<usize>,
    name: String,
}
impl Block {
    fn feedthrough(&self) -> bool {
        match &self.op {
            Op::Dynamic(tf, _) => tf.direct != 0.,
            Op::Gain(_) | Op::Sum(_) => true,
            _ => false,
        }
    }
}
// Restricted syntax only. Never interpret MATLAB code in a model parameter.
fn symbolic(s: &str) -> Option<(&str, f64, bool)> {
    let s = s.trim();
    let (name, factor, reciprocal) = if let Some((n, k)) = s.split_once('/') {
        (k.trim(), n.trim().parse::<f64>().ok()?, true)
    } else if let Some((n, k)) = s.split_once('*') {
        (k.trim(), n.trim().parse::<f64>().ok()?, false)
    } else if let Some(name) = s.strip_prefix('-') {
        (name, -1., false)
    } else {
        (s, 1., false)
    };
    if !factor.is_finite()
        || !crate::script::valid_name(name)
        || name.eq_ignore_ascii_case("inf")
        || name.eq_ignore_ascii_case("nan")
    {
        return None;
    }
    Some((name, factor, reciprocal))
}

pub(crate) fn parameters(blocks: &[Value]) -> Vec<String> {
    let mut keys = std::collections::BTreeSet::new();
    for b in blocks {
        for key in [
            "Gain",
            "Value",
            "Time",
            "Before",
            "After",
            "Amplitude",
            "Bias",
            "Frequency",
            "Phase",
            "InitialCondition",
        ] {
            if let Some((name, _, _)) = b["params"][key].as_str().and_then(symbolic) {
                keys.insert(name.to_string());
            }
        }
    }
    keys.into_iter().collect()
}
fn number(s: &str) -> Result<f64> {
    s.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| "Nombre réel fini attendu".into())
}
fn scalar(s: &str, bindings: &Value) -> Result<f64> {
    let Some((name, factor, reciprocal)) = symbolic(s) else {
        return number(s);
    };
    let v = bindings[name]
        .as_f64()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("Renseignez le paramètre {name}"))?;
    let result = if reciprocal { factor / v } else { factor * v };
    if !result.is_finite() {
        return Err(format!("Valeur invalide pour {name}"));
    }
    Ok(result)
}
fn vector(s: &str) -> Result<Vec<f64>> {
    let s = s.trim();
    let raw = if s.starts_with('[') {
        s.strip_prefix('[')
            .and_then(|v| v.strip_suffix(']'))
            .ok_or("Vecteur incomplet")?
    } else {
        s
    };
    if raw.len() > 1024 || raw.contains(';') {
        return Err("Vecteur ligne de coefficients attendu".into());
    }
    raw.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|v| !v.is_empty())
        .map(number)
        .collect()
}
fn parse(b: &Value, bindings: &Value, state: &mut Vec<f64>, input: f64) -> Result<Block> {
    let p = &b["params"];
    let prop = |k: &str| p[k].as_str();
    let num = |key: &str, fallback: f64| {
        prop(key)
            .map(|s| scalar(s, bindings))
            .unwrap_or(Ok(fallback))
    };
    let name = b["name"].as_str().unwrap_or("").to_string();
    let kind = b["type"].as_str().unwrap_or("");
    for (key, expected) in [
        ("ExternalReset", "none"),
        ("InitialConditionSource", "internal"),
        ("LimitOutput", "off"),
        ("Commented", "off"),
        ("SineType", "Time based"),
        ("TimeSource", "Use simulation time"),
    ] {
        if prop(key).is_some_and(|s| !s.eq_ignore_ascii_case(expected)) {
            return Err(format!("Option {key} non prise en charge"));
        }
    }
    let fixed_constant =
        kind == "Constant" && prop("SampleTime").is_some_and(|s| s.eq_ignore_ascii_case("inf"));
    if !fixed_constant && !matches!(num("SampleTime", -1.)?, -1. | 0.) {
        return Err("Seuls les blocs continus sont pris en charge".into());
    }
    if kind == "Inport" && !matches!(num("PortDimensions", -1.)?, -1. | 1.) {
        return Err("Entrée scalaire attendue".into());
    }
    let (op, n) = match kind {
        "Inport" => (Op::Constant(input), 0),
        "Constant" => (Op::Constant(num("Value", 1.)?), 0),
        "Clock" => (Op::Clock, 0),
        "Step" => (
            Op::Step(num("Time", 1.)?, num("Before", 0.)?, num("After", 1.)?),
            0,
        ),
        "Sin" | "SineWave" => (
            Op::Sine(
                num("Amplitude", 1.)?,
                num("Frequency", 1.)?,
                num("Phase", 0.)?,
                num("Bias", 0.)?,
            ),
            0,
        ),
        "Gain" => (Op::Gain(num("Gain", 1.)?), 1),
        "Sum" | "Add" => {
            let signs = prop("Inputs").unwrap_or("++").trim();
            let weights = if let Ok(n) = signs.parse::<usize>() {
                if !(2..=32).contains(&n) {
                    return Err("Somme de 2 à 32 entrées scalaires attendue".into());
                }
                vec![1.; n]
            } else {
                signs
                    .chars()
                    .filter(|&c| c != '|')
                    .map(|c| match c {
                        '+' => Ok(1.),
                        '-' => Ok(-1.),
                        _ => Err("Signes + et − attendus"),
                    })
                    .collect::<std::result::Result<Vec<_>, _>>()?
            };
            let n = weights.len();
            if !(1..=32).contains(&n) {
                return Err("Nombre d’entrées invalide".into());
            }
            (Op::Sum(weights), n)
        }
        "Integrator" | "TransferFcn" => {
            let start = state.len();
            let tf = if kind == "Integrator" {
                state.push(num("InitialCondition", 0.)?);
                Transfer::new(vec![1.], vec![1., 0.])?
            } else {
                let tf = Transfer::new(
                    vector(prop("Numerator").unwrap_or("[1]"))?,
                    vector(prop("Denominator").unwrap_or("[1 1]"))?,
                )?;
                state.resize(start + tf.order(), 0.);
                tf
            };
            (Op::Dynamic(tf, start), 1)
        }
        "Scope" => {
            let count = prop("NumInputPorts")
                .unwrap_or("1")
                .parse::<usize>()
                .map_err(|_| "Nombre de ports Scope invalide")?;
            if !(1..=16).contains(&count) {
                return Err("Scope limité à 16 ports".into());
            }
            (Op::Sink, count)
        }
        "Outport" | "Terminator" => (Op::Sink, 1),
        _ => {
            return Err(format!(
                "Bloc {kind} non pris en charge par le simulateur continu"
            ))
        }
    };
    Ok(Block {
        op,
        inputs: vec![usize::MAX; n],
        name,
    })
}

fn endpoint<'a>(s: &'a str, direction: &str) -> Result<(&'a str, usize)> {
    if let Some((id, suffix)) = s.rsplit_once('#') {
        let port = suffix
            .strip_prefix(direction)
            .and_then(|v| v.parse::<usize>().ok())
            .and_then(|v| v.checked_sub(1))
            .ok_or("Port non numérique ou de sens incorrect")?;
        Ok((id, port))
    } else {
        Ok((s, 0))
    }
}

struct Network {
    blocks: Vec<Block>,
    order: Vec<usize>,
    values: Vec<f64>,
}
impl Network {
    fn new(sys: &Value, state: &mut Vec<f64>, input: f64) -> Result<Self> {
        let raw = sys["blocks"].as_array().ok_or("Blocs absents")?;
        let links = sys["links"].as_array().ok_or("Connexions absentes")?;
        if raw.is_empty() || raw.len() > 256 || links.len() > 1024 {
            return Err("Limite de 256 blocs et 1024 connexions".into());
        }
        let mut ids = BTreeMap::new();
        let mut blocks = Vec::new();
        for (i, b) in raw.iter().enumerate() {
            let id = b["id"].as_str().ok_or("Identifiant absent")?;
            if id.is_empty() || ids.insert(id, i).is_some() {
                return Err("Identifiant vide ou dupliqué".into());
            }
            blocks.push(
                parse(b, &sys["bindings"], state, input)
                    .map_err(|e| format!("{} · {e}", b["name"].as_str().unwrap_or(id)))?,
            );
        }
        let mut successors = vec![Vec::new(); blocks.len()];
        let mut degree = vec![0usize; blocks.len()];
        for link in links {
            if link["physical"] == true {
                return Err("Liaisons physiques non prises en charge".into());
            }
            let (src, port) = endpoint(link["from"].as_str().ok_or("Source absente")?, "out:")?;
            let (dst, pin) = endpoint(link["to"].as_str().ok_or("Destination absente")?, "in:")?;
            let a = *ids.get(src).ok_or("Source inconnue")?;
            let b = *ids.get(dst).ok_or("Destination inconnue")?;
            if port != 0 || matches!(blocks[a].op, Op::Sink) {
                return Err("Port de sortie invalide".into());
            }
            let slot = blocks[b]
                .inputs
                .get_mut(pin)
                .ok_or("Port d’entrée invalide")?;
            if *slot != usize::MAX {
                return Err("Plusieurs sources sur la même entrée".into());
            }
            *slot = a;
            if blocks[b].feedthrough() {
                successors[a].push(b);
                degree[b] += 1
            }
        }
        let mut ready = VecDeque::new();
        for (i, b) in blocks.iter().enumerate() {
            if b.inputs.contains(&usize::MAX) {
                return Err(format!("{} · entrée non connectée", b.name));
            }
            if degree[i] == 0 {
                ready.push_back(i)
            }
        }
        let mut order = vec![];
        while let Some(i) = ready.pop_front() {
            order.push(i);
            for &j in &successors[i] {
                degree[j] -= 1;
                if degree[j] == 0 {
                    ready.push_back(j)
                }
            }
        }
        if order.len() != blocks.len() {
            return Err(
                "Boucle algébrique sans état. Ajoutez une dynamique ou corrigez les connexions."
                    .into(),
            );
        }
        Ok(Self {
            order,
            values: vec![0.; blocks.len()],
            blocks,
        })
    }
    fn eval(&mut self, t: f64, event_time: f64, x: &[f64]) {
        let v = &mut self.values;
        for &i in &self.order {
            let Block { op, inputs, .. } = &self.blocks[i];
            v[i] = match op {
                Op::Constant(n) => *n,
                Op::Clock => t,
                Op::Step(time, before, after) => {
                    if event_time < *time {
                        *before
                    } else {
                        *after
                    }
                }
                Op::Sine(a, w, p, b) => a * (w * t + p).sin() + b,
                Op::Gain(g) => v[inputs[0]] * g,
                Op::Sum(weights) => weights.iter().zip(inputs).map(|(s, &j)| s * v[j]).sum(),
                Op::Dynamic(tf, k) => {
                    tf.output(&x[*k..], if tf.direct == 0. { 0. } else { v[inputs[0]] })
                }
                Op::Sink => 0.,
            }
        }
    }
    fn step(&mut self, x: &mut [f64], t: f64, end: f64) -> Result<()> {
        let h = end - t;
        advance(x, h, |fraction, state, dx| {
            self.eval(t + fraction * h, t + h / 2., state);
            for b in &self.blocks {
                if let Op::Dynamic(tf, k) = &b.op {
                    tf.derivative(&state[*k..], self.values[b.inputs[0]], &mut dx[*k..]);
                }
            }
        })
    }
}

pub fn simulate(system: &Value, duration: f64, step: f64, input: f64) -> Result<Value> {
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
    let mut x = vec![];
    let mut model = Network::new(system, &mut x, input)?;
    let mut signals = vec![];
    let mut events = vec![];
    for (i, b) in model.blocks.iter().enumerate() {
        if let Op::Step(t, _, _) = b.op {
            if t > 0. && t < duration {
                events.push(t)
            }
        }
        let kind = &system["blocks"][i]["type"];
        if kind == "Scope" || kind == "Outport" {
            for (j, &source) in b.inputs.iter().enumerate() {
                signals.push((b.name.clone(), j + 1, source, Vec::new()));
            }
        }
    }
    if signals.is_empty() || signals.len() > 16 {
        return Err("Reliez 1 à 16 signaux à un Scope ou Outport".into());
    }
    events.sort_by(f64::total_cmp);
    events.dedup();
    let mut time = vec![0.];
    for i in 1..(duration / step).ceil() as usize {
        let t = i as f64 * step;
        if t < duration {
            time.push(t)
        }
    }
    time.push(duration);
    let mut event = 0;
    let mut start = 0.;
    for &t in &time {
        // Split each RK4 interval at discontinuities, sample the right limit.
        while event < events.len() && events[event] <= t {
            let at = events[event];
            if start < at {
                model.step(&mut x, start, at)?
            }
            start = at;
            event += 1;
        }
        if t > start {
            model.step(&mut x, start, t)?
        }
        start = t;
        model.eval(t, t, &x);
        if !model.values.iter().all(|v| v.is_finite()) {
            return Err("Signal non fini. Vérifiez le modèle et le pas.".into());
        }
        for (_, _, source, values) in &mut signals {
            values.push(model.values[*source])
        }
    }
    let traces:Vec<_>=signals.into_iter().map(|(scope,port,i,values)|json!({"scope":scope,"port":port,"source":model.blocks[i].name,"values":values})).collect();
    Ok(json!({"time":time,"traces":traces,"states":x.len()}))
}
