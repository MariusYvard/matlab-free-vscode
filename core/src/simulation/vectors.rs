//! Compile bounded real vector paths to scalar operators once. Solver stages,
//! delay states and event latches are then identical to a wired scalar graph.
use super::{coefficients, endpoint, vector, BTreeMap, Result, Value};
use serde_json::json;

fn kind(b: &Value) -> &str {
    if b["type"] == "Reference" {
        let path = b["params"]["SourceBlock"]
            .as_str()
            .unwrap_or("")
            .split_whitespace()
            .collect::<String>();
        match path.as_str() {
            "simulink/MathOperations/DotProduct" => return "DotProduct",
            "simulink/SignalAttributes/Width" => return "Width",
            "simulink/MathOperations/MinMax" => return "MinMax",
            "simulink/MathOperations/Sum" => return "Sum",
            s if s.starts_with("simulink/LogicandBitOperations/Detect") => return "Detector",
            _ => {}
        }
    }
    b["type"].as_str().unwrap_or("")
}

fn split(spec: &str, n: usize) -> Result<Vec<usize>> {
    if let Ok(count) = spec.trim().parse::<usize>() {
        if count == 0 || count > n {
            return Err("Nombre de sorties Demux invalide".into());
        }
        return Ok((0..count)
            .map(|i| n / count + usize::from(i < n % count))
            .collect());
    }
    let sizes = vector(spec)?;
    if sizes.is_empty()
        || sizes.len() > 32
        || sizes
            .iter()
            .any(|&v| v != -1. && (!(1.0..=32.).contains(&v) || v.fract() != 0.))
    {
        return Err("Largeurs de sorties Demux invalides".into());
    }
    let missing = sizes.iter().filter(|&&v| v == -1.).count();
    let used = sizes.iter().filter(|&&v| v > 0.).sum::<f64>() as usize;
    if used > n
        || (missing == 0 && used != n)
        || (missing != 0 && (n - used < missing || !(n - used).is_multiple_of(missing)))
    {
        return Err("Largeur Demux incompatible".into());
    }
    Ok(sizes
        .into_iter()
        .map(|v| {
            if v < 0. {
                (n - used) / missing
            } else {
                v as usize
            }
        })
        .collect())
}

type Lanes = Vec<String>;
#[derive(Default)]
struct Plan {
    blocks: Vec<Value>,
    links: Vec<Value>,
}
impl Plan {
    fn emit(&mut self, mut b: Value, src: &[String]) -> Result<String> {
        if self.blocks.len() >= 256 || self.links.len() + src.len() > 1024 {
            return Err("Décomposition vectorielle trop grande".into());
        }
        let id = format!("v{}", self.blocks.len());
        b["id"] = json!(id);
        for (i, pin) in src.iter().enumerate() {
            self.links
                .push(json!({"from":format!("{pin}#out:1"),"to":format!("{id}#in:{}",i+1)}));
        }
        self.blocks.push(b);
        Ok(id)
    }

    fn lower(
        &mut self,
        b: &Value,
        inputs: Vec<Lanes>,
        bindings: &Value,
        initial_width: usize,
    ) -> Result<Vec<Lanes>> {
        let k = kind(b);
        let p = &b["params"];
        let name = b["name"].as_str().unwrap_or("");
        let one = |x: String| vec![vec![x]];
        let width = inputs.iter().map(Vec::len).max().unwrap_or(1);
        let arity = |n| {
            if inputs.len() == n {
                Ok(())
            } else {
                Err(format!("{k} attend {n} entrées"))
            }
        };
        match k {
            "Mux" | "Concatenate" => {
                let concat = k == "Concatenate";
                if concat && p["Mode"].as_str().is_some_and(|s| s != "Vector") {
                    return Err("Concaténation vectorielle attendue".into());
                }
                let count = p[if concat { "NumInputs" } else { "Inputs" }]
                    .as_str()
                    .unwrap_or("2")
                    .parse::<usize>()
                    .map_err(|_| "Nombre d’entrées du multiplexeur invalide")?;
                arity(count)?;
                let values = inputs.concat();
                if !(1..=32).contains(&values.len()) {
                    return Err("Mux de 1 à 32 voies attendu".into());
                }
                return Ok(vec![values]);
            }
            "Demux" => {
                arity(1)?;
                let mut start = 0;
                let mut result = Vec::new();
                for n in split(p["Outputs"].as_str().unwrap_or("2"), width)? {
                    result.push(inputs[0][start..start + n].to_vec());
                    start += n;
                }
                return Ok(result);
            }
            "Selector" => {
                arity(1)?;
                if p["IndexOptions"]
                    .as_str()
                    .is_some_and(|s| s != "Index vector (dialog)")
                    || p["NumberOfDimensions"].as_str().is_some_and(|s| s != "1")
                {
                    return Err("Sélection vectorielle par indices fixes attendue".into());
                }
                let base = match p["IndexMode"].as_str().unwrap_or("One-based") {
                    "One-based" => 1.,
                    "Zero-based" => 0.,
                    _ => return Err("Base d’indexation inconnue".into()),
                };
                let declared = p["InputPortWidth"].as_str().unwrap_or("-1");
                if declared != "-1" && declared.parse::<usize>().ok() != Some(width) {
                    return Err("Largeur du Selector incohérente".into());
                }
                let indices = vector(p["Indices"].as_str().unwrap_or("[1]"))?;
                if !(1..=32).contains(&indices.len()) {
                    return Err("Un à 32 indices attendus".into());
                }
                let mut selected = vec![];
                for index in indices {
                    if index < base || index.fract() != 0. {
                        return Err("Indice du Selector invalide".into());
                    }
                    selected.push(
                        inputs[0]
                            .get((index - base) as usize)
                            .ok_or("Indice hors vecteur")?
                            .clone(),
                    );
                }
                return Ok(vec![selected]);
            }
            "Width" => {
                arity(1)?;
                return Ok(one(self.emit(
                    json!({"type":"Constant","name":name,"params":{"Value":width.to_string()}}),
                    &[],
                )?));
            }
            "DotProduct" => {
                arity(2)?;
                if inputs[0].len() != inputs[1].len() {
                    return Err("Produit scalaire de deux vecteurs de même longueur attendu".into());
                }
                let mut terms = vec![];
                for (u, v) in inputs[0].iter().zip(&inputs[1]) {
                    terms.push(self.emit(
                        json!({"type":"Product","params":{"Inputs":"2"}}),
                        &[u.clone(), v.clone()],
                    )?);
                }
                return Ok(one(self.emit(
                    json!({"type":"Sum","name":name,"params":{"Inputs":width.to_string()}}),
                    &terms,
                )?));
            }
            "Scope" | "Outport" | "ToWorkspace" => {
                arity(
                    p["NumInputPorts"]
                        .as_str()
                        .unwrap_or("1")
                        .parse::<usize>()
                        .map_err(|_| "Nombre de ports Scope invalide")?,
                )?;
                let src = inputs.concat();
                let mut node = b.clone();
                node["params"]["NumInputPorts"] = json!(src.len().to_string());
                self.emit(node, &src)?;
                return Ok(vec![]);
            }
            "Inport"
                if p["PortDimensions"]
                    .as_str()
                    .is_some_and(|s| !matches!(s, "-1" | "1")) =>
            {
                arity(0)?;
                let n = p["PortDimensions"]
                    .as_str()
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|n| (2..=32).contains(n))
                    .ok_or("Dimensions de port invalides")?;
                let mut pins = vec![];
                for i in 1..=n {
                    let val = bindings[format!("In:{name}[{i}]")]
                        .as_f64()
                        .ok_or("Composante vectorielle d’entrée absente")?;
                    let mut node = b.clone();
                    node["type"] = json!("Constant");
                    node["params"]["Value"] = json!(val.to_string());
                    pins.push(self.emit(node, &[])?);
                }
                return Ok(vec![pins]);
            }
            _ => {}
        }
        let mut lanes = width.max(initial_width);
        let mut columns = vec![];
        let fields: &[&str] = match k {
            "Constant" => &["Value"],
            "Step" => &["Before", "After"],
            "Bias" => &["Bias"],
            "Gain" => &["Gain"],
            "Delay" | "UnitDelay" | "DiscreteIntegrator" | "Integrator" => &["InitialCondition"],
            "Saturate" => &["UpperLimit", "LowerLimit"],
            "DeadZone" => &["UpperValue", "LowerValue"],
            s if s.starts_with("Detect") => &["vinit"],
            _ => &[],
        };
        for &field in fields {
            if let Some(raw) = p[field].as_str().filter(|s| s.trim().starts_with('[')) {
                let values = coefficients(raw, bindings)?;
                if !(1..=32).contains(&values.len()) {
                    return Err("Paramètre vectoriel invalide".into());
                }
                lanes = lanes.max(values.len());
                columns.push((field, values));
            }
        }
        if lanes > 1
            && p["Multiplication"]
                .as_str()
                .is_some_and(|s| !s.starts_with("Element-wise"))
        {
            return Err("Multiplication vectorielle élément par élément attendue".into());
        }
        if width > 1
            && inputs.len() == 1
            && matches!(k, "Sum" | "Add" | "Product" | "MinMax" | "Logic")
            && !(k == "Logic" && p["Operator"] == "NOT")
        {
            let signs = p["Inputs"].as_str().unwrap_or("2").replace('|', "");
            let spec = match (k, signs.as_str()) {
                ("Sum" | "Add", "-") => "-".repeat(width),
                ("Product", "/") => "/".repeat(width),
                ("Sum" | "Add", "+") | ("Product", "*") | (_, "1") => width.to_string(),
                _ => return Err("Réduction vectorielle à une entrée attendue".into()),
            };
            let mut node = b.clone();
            node["params"]["Inputs"] = json!(spec);
            return Ok(one(self.emit(node, &inputs[0])?));
        }
        if lanes > 1
            && (inputs.iter().any(|u| u.len() != 1 && u.len() != lanes)
                || columns
                    .iter()
                    .any(|(_, v)| v.len() != 1 && v.len() != lanes))
        {
            return Err("Largeurs vectorielles incompatibles".into());
        }
        if lanes > 1
            && fields.is_empty()
            && !matches!(
                k,
                "Sum"
                    | "Add"
                    | "Product"
                    | "MinMax"
                    | "Logic"
                    | "UnaryMinus"
                    | "Abs"
                    | "Signum"
                    | "RelationalOperator"
                    | "Switch"
                    | "Math"
                    | "Trigonometry"
                    | "Sqrt"
                    | "Rounding"
                    | "Quantizer"
                    | "RateTransition"
                    | "ZeroOrderHold"
                    | "DiscreteDerivative"
                    | "CompareToConstant"
                    | "CompareToZero"
                    | "IntervalTest"
                    | "IntervalTestDynamic"
                    | "DeadZoneDynamic"
                    | "SaturationDynamic"
                    | "Terminator"
                    | "Relay"
                    | "WrapToZero"
                    | "Polynomial"
            )
        {
            return Err(format!("Bloc vectoriel non pris en charge · {k}"));
        }
        let mut output = vec![];
        for i in 0..lanes {
            let mut node = b.clone();
            if lanes > 1 {
                node["name"] = json!(format!("{name}[{}]", i + 1))
            }
            for (field, values) in &columns {
                node["params"][*field] = json!(values[i % values.len()].to_string());
            }
            let wires = inputs
                .iter()
                .map(|u| u[i % u.len()].clone())
                .collect::<Lanes>();
            output.push(self.emit(node, &wires)?);
        }
        Ok(vec![output])
    }
}

pub(super) fn expand(system: &Value) -> Result<Option<Value>> {
    let blocks = system["blocks"].as_array().ok_or("Blocs absents")?;
    let links = system["links"].as_array().ok_or("Connexions absentes")?;
    if blocks.len() > 256 || links.len() > 1024 {
        return Err("Réseau vectoriel trop grand".into());
    }
    let mut ids = BTreeMap::new();
    for (i, b) in blocks.iter().enumerate() {
        let id = b["id"]
            .as_str()
            .filter(|v| !v.is_empty())
            .ok_or("Identifiant vide")?;
        if !b["params"].is_null() && !b["params"].is_object() {
            return Err("Paramètres de bloc invalides".into());
        }
        if ids.insert(id, i).is_some() {
            return Err("Identifiant dupliqué".into());
        }
    }
    let mut incoming = vec![BTreeMap::new(); blocks.len()];
    for l in links {
        let (src, port) = endpoint(l["from"].as_str().ok_or("Source absente")?, "out:")?;
        let (dst, pin) = endpoint(l["to"].as_str().ok_or("Destination absente")?, "in:")?;
        let source = *ids.get(src).ok_or("Source inconnue")?;
        let index = *ids.get(dst).ok_or("Destination inconnue")?;
        if pin >= 32 || port >= 32 || incoming[index].insert(pin, (source, port)).is_some() {
            return Err("Port invalide ou dupliqué".into());
        }
    }
    let mut nodes = vec![None::<Vec<Lanes>>; blocks.len()];
    let mut plan = Plan::default();
    let mut order = vec![];
    // An explicit vector initial state fixes the output width before
    // the feedback path has been lowered. Wire its input in a second pass.
    let mut delayed = vec![];
    for (i, b) in blocks.iter().enumerate() {
        if kind(b) == "UnitDelay"
            && candidate(b)
            && vector(b["params"]["InitialCondition"].as_str().unwrap())?.len() > 1
        {
            let start = plan.blocks.len();
            nodes[i] = Some(plan.lower(b, vec![], &system["bindings"], 1)?);
            order.extend((start..plan.blocks.len()).map(|_| i));
            delayed.push(i);
        }
    }
    for _ in 0..blocks.len() {
        let mut progress = false;
        for (i, b) in blocks.iter().enumerate() {
            if nodes[i].is_some() || incoming[i].values().any(|(s, _)| nodes[*s].is_none()) {
                continue;
            }
            let mut inputs = vec![];
            for (&pin, &(src, port)) in &incoming[i] {
                if pin != inputs.len() {
                    return Err("Port d’entrée absent".into());
                }
                inputs.push(
                    nodes[src]
                        .as_ref()
                        .unwrap()
                        .get(port)
                        .ok_or("Sortie vectorielle absente")?
                        .clone(),
                );
            }
            let n = plan.blocks.len();
            nodes[i] = Some(plan.lower(b, inputs, &system["bindings"], 1)?);
            order.extend((n..plan.blocks.len()).map(|_| i));
            progress = true;
        }
        if nodes.iter().all(Option::is_some) {
            break;
        }
        if progress {
            continue;
        }
        // Infer a scalar-initialised delay only from an already compiled
        // vector on a width-preserving path. A single-input Sum reduces
        // lanes, so it must never transport a width constraint upstream.
        for (i, b) in blocks.iter().enumerate() {
            if nodes[i].is_some() || kind(b) != "UnitDelay" {
                continue;
            }
            let mut seen = vec![false; blocks.len()];
            let mut stack: Vec<_> = incoming[i].values().copied().collect();
            let mut width = 1;
            while let Some((j, pin)) = stack.pop() {
                if let Some(outputs) = &nodes[j] {
                    width = width.max(outputs.get(pin).ok_or("Sortie vectorielle absente")?.len());
                } else if !seen[j] && pin == 0 {
                    seen[j] = true;
                    let k = kind(&blocks[j]);
                    if matches!(
                        k,
                        "Gain" | "Bias" | "Saturate" | "UnitDelay" | "Abs" | "UnaryMinus"
                    ) || (incoming[j].len() > 1
                        && matches!(k, "Sum" | "Add" | "Product" | "MinMax"))
                    {
                        stack.extend(incoming[j].values().copied());
                    }
                }
            }
            if width > 1 {
                let start = plan.blocks.len();
                nodes[i] = Some(plan.lower(b, vec![], &system["bindings"], width)?);
                order.extend((start..plan.blocks.len()).map(|_| i));
                delayed.push(i);
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }
    if nodes.iter().any(Option::is_none) {
        return Err("Rétroaction vectorielle de largeur non résolue".into());
    }
    for i in delayed {
        let &(src, port) = incoming[i].get(&0).ok_or("Entrée de retard absente")?;
        let source = nodes[src]
            .as_ref()
            .unwrap()
            .get(port)
            .ok_or("Port source de retard absent")?;
        let target = &nodes[i].as_ref().unwrap()[0];
        if incoming[i].len() != 1
            || source.len() != target.len()
            || plan.links.len() + target.len() > 1024
        {
            return Err("Rétroaction vectorielle incompatible".into());
        }
        for (from, to) in source.iter().zip(target) {
            plan.links
                .push(json!({"from":format!("{from}#out:1"),"to":format!("{to}#in:1")}));
        }
    }
    let mut rows: Vec<_> = order.into_iter().zip(plan.blocks).collect();
    rows.sort_by_key(|r| r.0);
    let mut flat = system.clone();
    flat["blocks"] = Value::Array(rows.into_iter().map(|r| r.1).collect());
    flat["links"] = Value::Array(plan.links);
    Ok(Some(flat))
}

pub(super) fn candidate(b: &Value) -> bool {
    let fields: &[&str] = match kind(b) {
        "DotProduct" | "Width" | "Mux" | "Concatenate" | "Demux" => return true,
        "UnitDelay" => &["InitialCondition"],
        "Step" => &["After", "Before"],
        "Constant" => &["Value"],
        "Gain" => &["Gain"],
        "Bias" => &["Bias"],
        "Inport" => {
            return b["params"]["PortDimensions"]
                .as_str()
                .and_then(|v| v.parse::<usize>().ok())
                .is_some_and(|n| (2..=32).contains(&n))
        }
        _ => return false,
    };
    fields.iter().any(|key| {
        b["params"][*key]
            .as_str()
            .is_some_and(|s| s.trim().starts_with('['))
    })
}
