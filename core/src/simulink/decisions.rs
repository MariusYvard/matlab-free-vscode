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
            if let Some(result) = parallel(sys, chart)
                .or_else(|| compile(sys, chart))
                .or_else(|| machine(sys, chart))
            {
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

// Exclusive states only. Each region selects one default child and
// transitions stay within that sibling group. Composite states have no actions.
fn region(
    node: &Node,
    parent: &str,
    output: &str,
    states: &mut Vec<Value>,
    edges: &mut BTreeMap<(String, usize), Value>,
    depth: usize,
) -> Option<String> {
    if depth > 8 {
        return None;
    }
    let mut ids = BTreeSet::new();
    let mut initial = None;
    let items = &child(node, "Children")?.children;
    for item in items {
        match item.kind.as_str() {
            "state" => {
                let id = item.prop("SSID");
                if id.is_empty() || !ids.insert(id) || !matches!(item.prop("type"), "" | "OR_STATE")
                {
                    return None;
                }
                let label = item.prop("labelString").trim();
                let mut row = json!({"id":id,"parent":parent,"name":label.lines().next()?.trim()});
                if child(item, "Children").is_some_and(|c| !c.children.is_empty()) {
                    if !crate::script::valid_name(label)
                        || !matches!(item.prop("decomposition"), "" | "CLUSTER_STATE")
                    {
                        return None;
                    }
                    row["default"] = json!(region(item, id, output, states, edges, depth + 1)?)
                } else {
                    let (name, action) = label.split_once('\n')?;
                    let (key, expr) = action.trim().split_once(':')?;
                    if !matches!(key.trim(), "entry" | "en")
                        || !crate::script::valid_name(name.trim())
                    {
                        return None;
                    }
                    let (dest, rhs) = expr.trim().trim_end_matches(';').split_once('=')?;
                    if dest.trim() != output {
                        return None;
                    }
                    row["value"] = json!(rhs.trim().parse::<f64>().ok().filter(|v| v.is_finite())?)
                }
                if states.len() >= 32 {
                    return None;
                }
                states.push(row)
            }
            "transition" => {}
            "data" if depth == 0 => {}
            _ => return None,
        }
    }
    for item in items.iter().filter(|i| i.kind == "transition") {
        let src = child(item, "src")?.prop("SSID");
        let dst = child(item, "dst")?.prop("SSID");
        let label = item.prop("labelString").trim();
        if !ids.contains(dst) {
            return None;
        }
        if src.is_empty() {
            if !label.is_empty() || initial.replace(dst.to_owned()).is_some() {
                return None;
            }
            continue;
        }
        if !ids.contains(src) || edges.len() >= 128 {
            return None;
        }
        let guard = if label.is_empty() {
            ""
        } else {
            label.strip_prefix('[')?.strip_suffix(']')?
        };
        let order = item.prop("executionOrder").parse::<usize>().ok()?;
        if edges
            .insert(
                (src.into(), order),
                json!({"src":src,"dst":dst,"guard":guard}),
            )
            .is_some()
        {
            return None;
        }
    }
    initial
}
// Independent AND regions share one sampled input. Each owns a distinct
// output port and a private hierarchy of exclusive states.
fn parallel(sys: &Value, chart: &Node) -> Option<Value> {
    if chart.prop("decomposition") != "SET_STATE" {
        return None;
    }
    let mut input = None;
    let mut outputs = BTreeSet::new();
    let mut regions = BTreeMap::new();
    for item in &child(chart, "Children")?.children {
        match item.kind.as_str() {
            "data" => {
                let name = item.prop("name");
                if !crate::script::valid_name(name) {
                    return None;
                }
                match item.prop("scope") {
                    "INPUT_DATA" if input.is_none() => input = Some(name),
                    "OUTPUT_DATA" if outputs.insert(name) => {}
                    _ => return None,
                }
            }
            "state"
                if item.prop("type") == "AND_STATE"
                    && matches!(item.prop("decomposition"), "" | "CLUSTER_STATE") =>
            {
                let order = item.prop("executionOrder").parse::<usize>().ok()?;
                if !crate::script::valid_name(item.prop("labelString").trim())
                    || regions.insert(order, item).is_some()
                {
                    return None;
                }
            }
            _ => return None,
        }
    }
    if regions.len() != outputs.len() || !(2..=8).contains(&outputs.len()) {
        return None;
    }
    let input = input?;
    let raw = sys["blocks"].as_array()?;
    let mut src = raw
        .iter()
        .find(|b| b["type"] == "Inport" && b["name"] == input)?
        .clone();
    src["id"] = json!("in");
    let mut blocks = vec![src];
    let mut links = vec![];
    for (i, node) in regions.values().enumerate() {
        let mut matched = None;
        for &name in &outputs {
            let mut states = Vec::new();
            let mut edges = BTreeMap::new();
            if let Some(initial) = region(node, "", name, &mut states, &mut edges, 0) {
                let table = json!({"initial":initial,"input":input,"states":states,"edges":edges.into_values().collect::<Vec<_>>()});
                if matched.replace((name, table)).is_some() {
                    return None;
                }
            }
        }
        let (out, table) = matched?;
        outputs.remove(out);
        let mut dst = raw
            .iter()
            .find(|b| b["type"] == "Outport" && b["name"] == out)?
            .clone();
        dst["id"] = json!(format!("out{i}"));
        let y = 40 + 100 * i;
        dst["pos"] = json!([420, y, 500, y + 50]);
        let name = node.prop("labelString").trim();
        blocks.push(json!({"id":format!("machine{i}"),"name":name,"type":"StateMachine","machine":table,"params":{},"pos":[170,y,320,y+50]}));
        blocks.push(dst);
        links.push(json!({"from":"in#out:1","to":format!("machine{i}#in:1")}));
        links.push(json!({"from":format!("machine{i}#out:1"),"to":format!("out{i}#in:1")}));
    }
    Some(
        json!({"name":sys["name"],"stateChart":true,"parallel":true,"parameters":[],"blocks":blocks,"links":links}),
    )
}

fn machine(sys: &Value, chart: &Node) -> Option<Value> {
    if !matches!(chart.prop("decomposition"), "" | "CLUSTER_STATE") {
        return None;
    }
    let (mut input, mut output) = (None, None);
    for item in child(chart, "Children")?
        .children
        .iter()
        .filter(|x| x.kind == "data")
    {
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
    let (input, output) = (input?, output?);
    let mut states = Vec::new();
    let mut edges = BTreeMap::new();
    let initial = region(chart, "", output, &mut states, &mut edges, 0)?;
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
    let table = json!({"initial":initial,"input":input,"states":states,"edges":edges.into_values().collect::<Vec<_>>()});
    let control = json!({"id":"machine","name":"États","type":"StateMachine","machine":table,"params":{},"pos":[170,90,300,150]});
    Some(
        json!({"name":sys["name"],"stateChart":true,"parameters":[],"blocks":[src,control,dst],
        "links":[{"from":"in#out:1","to":"machine#in:1"},{"from":"machine#out:1","to":"out#in:1"}]}),
    )
}
