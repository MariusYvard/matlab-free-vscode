//! Lower supported junction graphs and sampled OR charts into scalar blocks.
//! Never evaluate source code. Unsupported charts keep their original graph.
use super::{json, BTreeMap, Node, Value};
use std::collections::BTreeSet;

fn child<'a>(node: &'a Node, kind: &str) -> Option<&'a Node> {
    node.children.iter().find(|c| c.kind == kind)
}
pub(super) fn lower(systems: &mut [Value], docs: &[Node]) {
    let mut targets = BTreeMap::new();
    for sys in systems.iter() {
        for block in sys["blocks"].as_array().unwrap() {
            if block["params"]["SFBlockType"] == "Chart" {
                if let (Some(key), Some(name)) = (block["ref"].as_str(), block["name"].as_str()) {
                    targets.insert(key.to_owned(), name.to_owned());
                }
            }
        }
    }
    for sys in systems {
        let Some(name) = targets.get(sys["name"].as_str().unwrap_or_default()) else {
            continue;
        };
        let mut matches = docs
            .iter()
            .filter_map(|d| child(d, "chart"))
            .filter(|c| c.prop("name") == name);
        let Some(chart) = matches.next() else {
            continue;
        };
        if matches.next().is_none() {
            if let Some(result) = compile(sys, chart).or_else(|| machine(sys, chart)) {
                *sys = result
            }
        }
    }
}

struct Edge<'a> {
    order: usize,
    dst: &'a str,
    label: &'a str,
}
#[derive(Default)]
struct Builder {
    blocks: Vec<Value>,
    links: Vec<Value>,
    terms: BTreeMap<String, String>,
    output: String,
    visits: usize,
}
impl Builder {
    fn connect(&mut self, src: &str, dst: &str, pin: usize) {
        self.links.push(
            json!({"from":format!("{src}#out:1"),"to":format!("{dst}#in:{pin}"),"physical":false}),
        );
    }
    fn node(&mut self, kind: &str, params: Value, inputs: &[String]) -> String {
        let i = self.blocks.len();
        let id = format!("decision{i}");
        self.blocks.push(json!({"id":id,"type":kind,"name":format!("{kind} {i}"),"params":params,"ref":null,"pos":null}));
        for (k, input) in inputs.iter().enumerate() {
            self.connect(input, &id, k + 1)
        }
        id
    }
    fn term(&mut self, token: &str) -> Option<String> {
        if token.len() > 80 {
            return None;
        }
        if let Some(id) = self.terms.get(token) {
            return Some(id.clone());
        }
        token.parse::<f64>().ok().filter(|v| v.is_finite())?;
        Some(self.node("Constant", json!({"Value":token}), &[]))
    }
    fn action(&mut self, edge: &Edge, current: Option<String>) -> Option<Option<String>> {
        let mut value = current;
        if !edge.label.is_empty() {
            let text = edge
                .label
                .strip_prefix('{')?
                .strip_suffix('}')?
                .trim()
                .trim_end_matches(';');
            let (lhs, rhs) = text.split_once('=')?;
            if lhs.trim() != self.output {
                return None;
            }
            value = Some(self.term(rhs.trim())?);
        }
        Some(value)
    }
    fn walk(
        &mut self,
        edges: &BTreeMap<&str, Vec<Edge>>,
        key: &str,
        current: Option<String>,
        depth: usize,
    ) -> Option<String> {
        self.visits += 1;
        if depth > 40 || self.visits > 256 || self.blocks.len() > 120 {
            return None;
        }
        let Some(branches) = edges.get(key) else {
            return current;
        };
        match &branches[..] {
            [edge] => {
                let value = self.action(edge, current)?;
                self.walk(edges, edge.dst, value, depth + 1)
            }
            [test, other] if test.order < other.order => {
                let cond = test.label.strip_prefix('[')?.strip_suffix(']')?;
                let op = ["<=", ">=", "==", "~=", "<", ">"]
                    .into_iter()
                    .find(|x| cond.contains(x))?;
                let (a, b) = cond.split_once(op)?;
                let operands = [self.term(a.trim())?, self.term(b.trim())?];
                let flag = self.node("RelationalOperator", json!({"Operator":op}), &operands);
                let yes = self.walk(edges, test.dst, current.clone(), depth + 1)?;
                let fallback = self.action(other, current)?;
                let no = self.walk(edges, other.dst, fallback, depth + 1)?;
                Some(self.node("Switch", json!({"Criteria":"u2 ~= 0"}), &[yes, flag, no]))
            }
            _ => None,
        }
    }
}

fn compile(sys: &Value, chart: &Node) -> Option<Value> {
    let data = &child(chart, "Children")?.children;
    if data.len() > 256 {
        return None;
    }
    let mut builder = Builder::default();
    let mut ports = BTreeMap::new();
    for b in sys["blocks"].as_array()? {
        if matches!(b["type"].as_str()?, "Inport" | "Outport")
            && ports.insert(b["name"].as_str()?, b.clone()).is_some()
        {
            return None;
        }
    }
    let mut output = None;
    let mut edges = BTreeMap::<&str, Vec<Edge>>::new();
    let mut nodes = BTreeSet::new();
    let mut names = BTreeSet::new();
    for item in data {
        match item.kind.as_str() {
            "junction" if item.prop("type") == "CONNECTIVE_JUNCTION" => {
                let id = item.prop("SSID");
                if id.is_empty() || !nodes.insert(id) {
                    return None;
                }
            }
            "transition" => {
                let src = child(item, "src")?.prop("SSID");
                edges.entry(src).or_default().push(Edge {
                    order: item.prop("executionOrder").parse().ok()?,
                    dst: child(item, "dst")?.prop("SSID"),
                    label: item.prop("labelString").trim(),
                });
            }
            "data" => {
                let name = item.prop("name");
                if !crate::script::valid_name(name) || !names.insert(name) {
                    return None;
                }
                match item.prop("scope") {
                    "INPUT_DATA" | "OUTPUT_DATA" => {
                        let port = ports.remove(name)?;
                        let id = format!("port{}", builder.blocks.len());
                        let mut port = port;
                        port["id"] = json!(id);
                        port["pos"] = Value::Null;
                        if item.prop("scope") == "INPUT_DATA" && port["type"] == "Inport" {
                            builder.terms.insert(name.to_string(), id);
                        } else if item.prop("scope") == "OUTPUT_DATA"
                            && port["type"] == "Outport"
                            && output.is_none()
                        {
                            output = Some(id);
                            builder.output = name.to_string();
                        } else {
                            return None;
                        }
                        builder.blocks.push(port);
                    }
                    "PARAMETER_DATA" => {
                        let id = builder.node("Constant", json!({"Value":name}), &[]);
                        builder.terms.insert(name.to_string(), id);
                    }
                    _ => return None,
                }
            }
            _ => return None,
        }
    }
    if !ports.is_empty() || !edges.contains_key("") {
        return None;
    }
    for (key, branches) in &mut edges {
        if (!key.is_empty() && !nodes.contains(key))
            || branches.iter().any(|e| !nodes.contains(e.dst))
        {
            return None;
        }
        branches.sort_by_key(|e| e.order)
    }
    let result = builder.walk(&edges, "", None, 0)?;
    builder.connect(&result, &output?, 1);
    let params = crate::simulation::parameters(&builder.blocks);
    Some(
        json!({"name":sys["name"],"blocks":builder.blocks,"links":builder.links,"parameters":params,"decisionChart":true}),
    )
}

// Exactly one scalar input/output, flat OR states, constant entry actions.
// Refuse nested states, events with code, and ambiguous priorities.
fn machine(sys: &Value, chart: &Node) -> Option<Value> {
    let data = &child(chart, "Children")?.children;
    if data.len() > 164 {
        return None;
    }
    let mut input = None;
    let mut output = None;
    let mut initial = None;
    let mut edges = BTreeMap::new();
    let mut states = Vec::new();
    for item in data {
        match item.kind.as_str() {
            "data" => {
                let name = item.prop("name");
                if !crate::script::valid_name(name) {
                    return None;
                }
                match item.prop("scope") {
                    "INPUT_DATA" if input.is_none() => input = Some(name),
                    "OUTPUT_DATA" if output.is_none() => output = Some(name),
                    _ => return None,
                }
            }
            "state" => {}
            "transition" => {
                let src = child(item, "src")?.prop("SSID");
                let dst = child(item, "dst")?.prop("SSID");
                let label = item.prop("labelString").trim();
                if src.is_empty() {
                    if !label.is_empty() || initial.replace(dst).is_some() {
                        return None;
                    }
                    continue;
                }
                let guard = if label.is_empty() {
                    ""
                } else {
                    label.strip_prefix('[')?.strip_suffix(']')?
                };
                let order = item.prop("executionOrder").parse::<usize>().ok()?;
                if edges
                    .insert((src, order), json!({"src":src,"dst":dst,"guard":guard}))
                    .is_some()
                {
                    return None;
                }
            }
            _ => return None,
        }
    }
    let (input, output) = (input?, output?);
    for state in data.iter().filter(|x| x.kind == "state") {
        if child(state, "Children").is_some() || !matches!(state.prop("type"), "" | "OR_STATE") {
            return None;
        }
        let (name, action) = state.prop("labelString").split_once('\n')?;
        let (key, expr) = action.trim().split_once(':')?;
        if !matches!(key.trim(), "entry" | "en") || !crate::script::valid_name(name.trim()) {
            return None;
        }
        let (dest, rhs) = expr.trim().trim_end_matches(';').split_once('=')?;
        if dest.trim() != output {
            return None;
        }
        let value = rhs.trim().parse::<f64>().ok().filter(|v| v.is_finite())?;
        states.push(json!({"id":state.prop("SSID"),"value":value}))
    }
    let blocks = sys["blocks"].as_array()?;
    let port = |kind: &str, name: &str| {
        blocks
            .iter()
            .find(|b| b["type"] == kind && b["name"] == name)
            .cloned()
    };
    let mut src = port("Inport", input)?;
    let mut dst = port("Outport", output)?;
    src["id"] = json!("in");
    dst["id"] = json!("out");
    let table = json!({"initial":initial?,"input":input,"states":states,"edges":edges.into_values().collect::<Vec<_>>()});
    let control = json!({"id":"machine","name":"États","type":"StateMachine","machine":table,"params":{},"pos":[170,90,300,150]});
    Some(
        json!({"name":sys["name"],"stateChart":true,"parameters":[],"blocks":[src,control,dst],
        "links":[{"from":"in#out:1","to":"machine#in:1"},{"from":"machine#out:1","to":"out#in:1"}]}),
    )
}
