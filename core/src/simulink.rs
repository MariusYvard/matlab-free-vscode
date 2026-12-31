//! Read block geometry, connectivity and a whitelist of scalar model parameters. Resolve only model bytes explicitly supplied by the host.
use crate::Result;
use quick_xml::{events::Event, Reader};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
};

mod decisions;
mod export;
pub use export::save_slx;
const PARAMETERS: &[&str] = &[
    "EnergyBalance",
    "B_min",
    "B_min_unit",
    "NumberOfTableDimensions",
    "Table",
    "BreakpointsForDimension1",
    "BreakpointsForDimension2",
    "BreakpointsForDimension1FirstPoint",
    "BreakpointsForDimension2FirstPoint",
    "BreakpointsForDimension1Spacing",
    "BreakpointsForDimension2Spacing",
    "InterpMethod",
    "ExtrapMethod",
    "DataSpecification",
    "BreakpointsSpecification",
    "TableSource",
    "BreakpointsForDimension1Source",
    "BreakpointsForDimension2Source",
    "UseOneInputPortForAllInputData",
    "DiagnosticForOutOfRangeInput",
    "SupportTunableSize",
    "mass",
    "thermal_type",
    "wall_geometry",
    "d_in",
    "d_in_unit",
    "d_out",
    "d_out_unit",
    "heat_tr_coeff",
    "heat_tr_coeff_unit",
    "rad_tr_coeff",
    "rad_tr_coeff_unit",
    "AffineConversion",
    "mass_unit",
    "alpha",
    "alpha_unit",
    "T_ref",
    "T_ref_unit",
    "R0",
    "R0_unit",
    "T0",
    "T0_unit",
    "tc",
    "tc_unit",
    "K_d",
    "K_d_unit",
    "resistance",
    "resistance_unit",
    "thermalMassParameterization",
    "cp",
    "sp_heat",
    "sp_heat_unit",
    "T",
    "T_unit",
    "thickness",
    "thickness_unit",
    "area",
    "area_unit",
    "th_cond",
    "th_cond_unit",
    "temp_TLU",
    "temp_TLU_unit",
    "th_cond_TLU",
    "th_cond_TLU_unit",
    "temperature",
    "temperature_unit",
    "heat_flow",
    "heat_flow_unit",
    "v",
    "v_unit",
    "spr_rate",
    "spr_rate_unit",
    "x",
    "x_unit",
    "D_unit",
    "Outputs",
    "OutputSignals",
    "InputSignalNames",
    "OutputAsBus",
    "NonVirtualBus",
    "InheritFromInputs",
    "UseBusObject",
    "BusObject",
    "amp",
    "amp_unit",
    "shift",
    "shift_unit",
    "frequency",
    "frequency_unit",
    "v0",
    "v0_unit",
    "i0",
    "i0_unit",
    "DCVoltage",
    "DCCurrent",
    "DCVoltage_unit",
    "DCCurrent_unit",
    "SFBlockType",
    "Function",
    "Criteria",
    "Threshold",
    "Operator",
    "ApproximationMethod",
    "AlgorithmType",
    "SignedPower",
    "AngleUnit",
    "relop",
    "lowlimit",
    "uplimit",
    "IntervalClosedLeft",
    "IntervalClosedRight",
    "offset",
    "gain",
    "gain_unit",
    "bias",
    "bias_unit",
    "upper_limit",
    "upper_limit_unit",
    "lower_limit",
    "lower_limit_unit",
    "coefs",
    "Coefs",
    "vinit",
    "const",
    "Minimum",
    "Maximum",
    "DelayLength",
    "DelayLengthSource",
    "NumberOfDimensions",
    "Multiplication",
    "IndexOptions",
    "IndexMode",
    "Indices",
    "InputPortWidth",
    "LowerSaturationLimit",
    "UpperSaturationLimit",
    "AntiWindupMode",
    "Kb",
    "UseKiTs",
    "TrackingMode",
    "LimitIntegrator",
    "UpperIntegratorSaturationLimit",
    "LowerIntegratorSaturationLimit",
    "SatLimitsSource",
    "UseExternalTs",
    "FileName",
    "ActiveSignal",
    "ActiveScenario",
    "IsBus",
    "Interpolate",
    "OutputAfterFinalValue",
    "winding_type",
    "rotor_param",
    "pm_flux_linkage",
    "pm_flux_linkage_unit",
    "nPolePairs",
    "theta_constant",
    "theta_constant_unit",
    "axes_param",
    "angular_position",
    "angular_position_unit",
    "angular_position_specify",
    "ModelName",
    "ModelNameDialog",
    "Expr",
    "TreatAsAtomicUnit",
    "GotoTag",
    "TagVisibility",
    "VariableName",
    "MaxDataPoints",
    "Decimation",
    "SaveFormat",
    "sys",
    "IC",
    "PadeOrder",
    "OnSwitchValue",
    "OffSwitchValue",
    "ZeroCross",
    "OnOutputValue",
    "OffOutputValue",
    "RisingSlewLimit",
    "FallingSlewLimit",
    "BacklashWidth",
    "QuantizationInterval",
    "DelayTime",
    "InitialOutput",
    "OutputWhenDisabled",
    "StatesWhenEnabling",
    "TriggerType",
    "PulseType",
    "Period",
    "PulseWidth",
    "PhaseDelay",
    "slope",
    "start",
    "TransDelayFeedthrough",
    "NumInputs",
    "Mode",
    "ConcatenateDimension",
    "OutputSignalType",
    "SwitchingFrequency",
    "PolePairs",
    "StatorR",
    "StatorL",
    "MagnetFlux",
    "LoadTorque",
    "InitialAngle",
    "InitialAngle_unit",
    "InitialD",
    "InitialQ",
    "DCBus",
    "ArmatureR",
    "ArmatureL",
    "Inertia",
    "inertia",
    "inertia_unit",
    "MotorK",
    "Friction",
    "InitialSpeed",
    "InitialSpeed_unit",
    "InitialCurrent",
    "MotorOutput",
    "Gain",
    "Inputs",
    "InitialCondition",
    "Numerator",
    "Denominator",
    "Zeros",
    "Poles",
    "Time",
    "Before",
    "After",
    "Value",
    "Amplitude",
    "Bias",
    "Frequency",
    "Units",
    "WaveForm",
    "Phase",
    "SampleTime",
    "OutPortSampleTime",
    "ExternalReset",
    "InitialConditionSource",
    "LimitOutput",
    "Commented",
    "SineType",
    "TimeSource",
    "NumInputPorts",
    "PortDimensions",
    "InitialConditionForIntegrator",
    "InitialConditionForFilter",
    "UpperLimit",
    "LowerLimit",
    "LowerValue",
    "UpperValue",
    "Port",
    "SourceBlock",
    "SourceType",
    "ComponentPath",
    "InternalSimscapePortConfiguration",
    "FilteringAndDerivatives",
    "P",
    "I",
    "D",
    "N",
    "A",
    "B",
    "C",
    "X0",
    "InitialStates",
    "InitialDenominatorStates",
    "InitialStatesSource",
    "NumeratorSource",
    "DenominatorSource",
    "FilterStructure",
    "InputProcessing",
    "a0EqualsOne",
    "StateDataTypeStr",
    "NumCoefDataTypeStr",
    "DenCoefDataTypeStr",
    "NumProductDataTypeStr",
    "DenProductDataTypeStr",
    "NumAccumDataTypeStr",
    "DenAccumDataTypeStr",
    "OutDataTypeStr",
    "gainval",
    "IntegratorMethod",
    "FilterMethod",
    "Controller",
    "Form",
    "TimeDomain",
    "R",
    "c",
    "l",
    "L",
    "r",
    "g",
    "vc",
    "i_L",
    "V",
    "G",
    "G_unit",
    "R_unit",
    "BodyDiode",
    "Cds",
    "Cds_unit",
    "Vds0",
    "Vds0_unit",
    "Vth",
    "Rds_on",
    "Vth_unit",
    "Rds_on_unit",
    "Vf",
    "Ron",
    "Goff",
    "Vf_unit",
    "Ron_unit",
    "Goff_unit",
    "c_unit",
    "l_unit",
    "L_unit",
    "Unit",
    "vc_unit",
    "r_unit",
    "g_unit",
    "i_L_unit",
    "V_unit",
];

#[derive(Default)]
struct Node {
    kind: String,
    props: BTreeMap<String, String>,
    children: Vec<Node>,
}

impl Node {
    fn prop(&self, name: &str) -> &str {
        self.props.get(name).map_or("", String::as_str)
    }
    fn position(&self) -> Option<Vec<f64>> {
        let p: Vec<_> = self
            .prop("Position")
            .split(|c: char| c.is_whitespace() || "[],".contains(c))
            .filter_map(|s| s.parse::<f64>().ok())
            .collect();
        (p.len() == 4 && p.iter().all(|n| n.abs() < 1e6) && p[2] > p[0] && p[3] > p[1]).then_some(p)
    }
    fn endpoints(&self, ends: &mut Vec<String>) {
        for key in ["Src", "SrcBlock", "Dst", "DstBlock"] {
            let s = self.prop(key);
            if !s.is_empty() {
                let (port, direction) = match key {
                    "SrcBlock" => (self.prop("SrcPort"), "out"),
                    "DstBlock" => (self.prop("DstPort"), "in"),
                    _ => ("", ""),
                };
                ends.push(if port.is_empty() {
                    s.to_string()
                } else {
                    format!("{s}#{direction}:{port}")
                })
            }
        }
        for child in &self.children {
            if child.kind == "Branch" {
                child.endpoints(ends)
            }
        }
    }
    fn collect(&self, label: &str, systems: &mut Vec<Value>) -> Result<()> {
        if self.kind == "System" {
            let mut blocks = vec![];
            let mut links = vec![];
            let by_name = self
                .children
                .iter()
                .any(|l| l.kind == "Line" && !l.prop("SrcBlock").is_empty());
            for b in &self.children {
                if b.kind == "Block" {
                    let id = if b.prop("SID").is_empty() || by_name {
                        b.prop("Name")
                    } else {
                        b.prop("SID")
                    };
                    let nested = b.children.iter().find(|c| c.kind == "System").map(|c| {
                        if c.prop("Ref").is_empty() {
                            format!("{label}/{}", b.prop("Name"))
                        } else {
                            c.prop("Ref").to_owned()
                        }
                    });
                    let params: BTreeMap<_, _> = b
                        .props
                        .iter()
                        .filter(|(k, _)| PARAMETERS.contains(&k.as_str()))
                        .collect();
                    blocks.push(json!({"id":id,"name":b.prop("Name"),"type":b.prop("BlockType"),"pos":b.position(),"ref":nested,"params":params}));
                } else if b.kind == "Line" {
                    let mut ends = vec![];
                    b.endpoints(&mut ends);
                    // Physical connections may only contain Src endpoints.
                    if let Some((origin, destinations)) = ends.split_first() {
                        for target in destinations {
                            if links.len() >= 8000 || origin.len() > 512 {
                                return Err("Trop de connexions".into());
                            }
                            links.push(json!({"from":origin,"to":target,"physical":b.prop("LineType")=="Connection","signal":b.prop("Name")}))
                        }
                    }
                }
            }
            if blocks.len() > 2000 || systems.len() >= 128 {
                return Err("Schéma trop grand".into());
            }
            if !blocks.is_empty() {
                let parameters = crate::simulation::parameters(&blocks);
                systems.push(
                    json!({"name":label,"blocks":blocks,"links":links,"parameters":parameters}),
                );
            }
        }
        let child_path;
        let label = if self.kind == "Block" && !self.prop("Name").is_empty() {
            child_path = format!("{label}/{}", self.prop("Name"));
            &child_path
        } else {
            label
        };
        for child in &self.children {
            child.collect(label, systems)?
        }
        Ok(())
    }
}

fn close(stack: &mut Vec<Node>) -> Result<()> {
    if stack.len() < 2 {
        return Err("Fermeture de bloc inattendue".into());
    }
    let child = stack.pop().unwrap();
    let parent = stack.last_mut().unwrap();
    if child.kind == "P" {
        let key = child.prop("Name");
        if PARAMETERS.contains(&key)
            || matches!(
                key,
                "SSID"
                    | "scope"
                    | "type"
                    | "name"
                    | "decomposition"
                    | "executionOrder"
                    | "labelString"
                    | "Position"
                    | "LineType"
                    | "Src"
                    | "Dst"
                    | "Name"
                    | "SID"
                    | "BlockType"
            )
        {
            parent.props.insert(key.into(), child.prop("value").into());
        }
    } else if child.kind == "PortCounts" && parent.kind == "Block" {
        // SLX may omit a parameter equal to the library default. Fall back
        // to the declared port count without overwriting explicit widths.
        let count = match parent.prop("BlockType") {
            "Mux" | "MinMax" => Some(("Inputs", "in")),
            "Demux" => Some(("Outputs", "out")),
            "Concatenate" => Some(("NumInputs", "in")),
            _ => None,
        };
        if let Some((field, side)) = count {
            if let Some(value) = child.props.get(side) {
                parent
                    .props
                    .entry(field.to_owned())
                    .or_insert_with(|| value.clone());
            }
        }
    } else if child.kind == "InstanceData" && parent.kind == "Block" {
        parent.props.extend(child.props);
    } else if !child.children.is_empty()
        || matches!(
            child.kind.as_str(),
            "Block"
                | "System"
                | "Line"
                | "Branch"
                | "chart"
                | "Children"
                | "src"
                | "dst"
                | "junction"
                | "transition"
                | "data"
                | "state"
                | "event"
                | "function"
        )
    {
        parent.children.push(child);
    }
    Ok(())
}

fn xml(text: &str) -> Result<Node> {
    let mut stack = vec![Node::default()];
    let mut reader = Reader::from_str(text);
    let mut nodes = 0;
    loop {
        let event = reader.read_event().map_err(|e| e.to_string())?;
        let empty = matches!(event, Event::Empty(_));
        match event {
            Event::Start(e) | Event::Empty(e) => {
                nodes += 1;
                if nodes > 100000 || stack.len() > 64 {
                    return Err("XML trop complexe".into());
                }
                let mut node = Node {
                    kind: String::from_utf8_lossy(e.local_name().as_ref()).into_owned(),
                    ..Default::default()
                };
                for attr in e.attributes() {
                    let a = attr.map_err(|e| e.to_string())?;
                    let key = String::from_utf8_lossy(a.key.as_ref()).into_owned();
                    let val = a
                        .decode_and_unescape_value(reader.decoder())
                        .map_err(|e| e.to_string())?;
                    node.props.insert(key, val.into_owned());
                }
                stack.push(node);
                if empty {
                    close(&mut stack)?
                }
            }
            Event::End(_) => close(&mut stack)?,
            Event::Text(t) if stack.last().unwrap().kind == "P" => {
                let value = t.decode().map_err(|e| e.to_string())?;
                stack
                    .last_mut()
                    .unwrap()
                    .props
                    .entry("value".into())
                    .or_default()
                    .push_str(&value);
            }
            // quick-xml separates references from surrounding text (e.g. &gt;=).
            Event::GeneralRef(r) if stack.last().unwrap().kind == "P" => {
                let name = r.decode().map_err(|e| e.to_string())?;
                let escaped = format!("&{name};");
                let value = quick_xml::escape::unescape(&escaped).map_err(|e| e.to_string())?;
                stack
                    .last_mut()
                    .unwrap()
                    .props
                    .entry("value".into())
                    .or_default()
                    .push_str(&value);
            }
            Event::Eof => break,
            Event::DocType(_) => return Err("DTD non prise en charge".into()),
            _ => {}
        }
    }
    if stack.len() != 1 {
        return Err("XML incomplet".into());
    }
    Ok(stack.pop().unwrap())
}

fn mdl(text: &str) -> Result<Node> {
    let mut stack = vec![Node::default()];
    for (i, s) in text.lines().enumerate() {
        if stack.len() > 64 || i > 200000 {
            return Err("MDL trop complexe".into());
        }
        let line = s.trim();
        if line == "}" {
            close(&mut stack)?
        } else if let Some(kind) = line.strip_suffix('{') {
            stack.push(Node {
                kind: kind.trim().into(),
                ..Default::default()
            })
        } else if let Some((k, v)) = line.split_once(char::is_whitespace) {
            stack
                .last_mut()
                .unwrap()
                .props
                .insert(k.into(), v.trim().trim_matches('"').replace("\\n", " "));
        }
    }
    if stack.len() != 1 {
        return Err("MDL incomplet".into());
    }
    Ok(stack.pop().unwrap())
}

fn parse(bytes: &[u8]) -> Result<Vec<Value>> {
    let mut systems = vec![];
    if bytes.starts_with(b"PK") {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "SLX illisible")?;
        let mut charts = vec![];
        let mut left = 16 * 1024 * 1024u64;
        for i in 0..zip.len() {
            let item = zip.by_index(i).map_err(|e| e.to_string())?;
            let name = item.name();
            let chart = name.starts_with("simulink/stateflow/chart_") && name.ends_with(".xml");
            if !chart
                && name != "simulink/blockdiagram.xml"
                && !(name.starts_with("simulink/systems/system_") && name.ends_with(".xml"))
            {
                continue;
            }
            let label = name
                .rsplit('/')
                .next()
                .unwrap()
                .trim_end_matches(".xml")
                .to_owned();
            let mut s = String::new();
            item.take(left + 1)
                .read_to_string(&mut s)
                .map_err(|e| e.to_string())?;
            left = left
                .checked_sub(s.len() as u64)
                .ok_or("Schémas trop grands")?;
            if chart {
                if charts.len() < 128 {
                    if let Ok(doc) = xml(&s) {
                        charts.push(doc)
                    }
                }
            } else {
                xml(&s)?.collect(&label, &mut systems)?;
            }
        }
        decisions::lower(&mut systems, &charts);
        systems.sort_by_key(|s| s["name"] != "system_root");
    } else {
        mdl(std::str::from_utf8(bytes).map_err(|_| "MDL UTF-8 attendu")?)?
            .collect("Model", &mut systems)?
    }
    if systems.is_empty() {
        return Err("Aucun système avec blocs lisibles".into());
    }
    Ok(systems)
}

fn model_name(b: &Value) -> Option<&str> {
    let params = &b["params"];
    let raw = params["ModelNameDialog"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| params["ModelName"].as_str())?;
    let name = raw
        .strip_suffix(".slx")
        .or_else(|| raw.strip_suffix(".mdl"))
        .unwrap_or(raw);
    (name.len() <= 63
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'))
    .then_some(name)
}

/// Parse each dependency once. Each reference has its own state after flattening.
pub fn diagram_project(
    bytes: &[u8],
    mut resolve: impl FnMut(&str) -> Option<Vec<u8>>,
) -> Result<Value> {
    let mut systems = parse(bytes)?;
    let mut remaining = (32usize << 20).saturating_sub(bytes.len());
    let mut roots = BTreeMap::<String, Option<String>>::new();
    let mut requests = Vec::new();
    let mut i = 0;
    while i < systems.len() {
        for j in 0..systems[i]["blocks"].as_array().unwrap().len() {
            let block = &systems[i]["blocks"][j];
            if block["type"] != "ModelReference" {
                continue;
            }
            let Some(name) = model_name(block).map(str::to_owned) else {
                continue;
            };
            if !roots.contains_key(&name) {
                if roots.len() >= 16 {
                    return Err("Seize modèles référencés maximum".into());
                }
                let mut root = None;
                if let Some(data) = resolve(&name) {
                    remaining = remaining
                        .checked_sub(data.len())
                        .ok_or("Projet supérieur à 32 Mio")?;
                    let mut children = parse(&data).map_err(|e| format!("{name} · {e}"))?;
                    if children.len() + systems.len() > 128 {
                        return Err("Projet supérieur à 128 systèmes".into());
                    }
                    for child in &mut children {
                        child["name"] =
                            json!(format!("{name}/{}", child["name"].as_str().unwrap()));
                        for b in child["blocks"].as_array_mut().unwrap() {
                            if let Some(local) = b["ref"].as_str() {
                                b["ref"] = json!(format!("{name}/{local}"));
                            }
                        }
                    }
                    root = Some(children[0]["name"].as_str().unwrap().to_owned());
                    systems.extend(children);
                } else {
                    requests.push(name.clone())
                }
                roots.insert(name.clone(), root);
            }
            systems[i]["blocks"][j]["ref"] = json!(roots[&name]);
        }
        i += 1;
    }
    crate::hierarchy::prepare(&mut systems);
    Ok(json!({"systems":systems,"missingModels":requests}))
}

pub fn diagram(bytes: &[u8]) -> Result<Value> {
    diagram_project(bytes, |_| None)
}

pub(crate) fn bundle(mut buf: &[u8]) -> Result<Value> {
    // name, NUL, little-endian byte count, unmodified model bytes.
    let mut files = BTreeMap::new();
    while !buf.is_empty() {
        let end = buf
            .iter()
            .position(|&b| b == 0)
            .filter(|n| *n <= 63)
            .ok_or("Nom absent")?;
        let key = std::str::from_utf8(&buf[..end]).map_err(|_| "Nom illisible")?;
        let (header, rest) = buf[end + 1..].split_at_checked(4).ok_or("Taille absente")?;
        let size = u32::from_le_bytes(header.try_into().unwrap()) as usize;
        let (data, tail) = rest.split_at_checked(size).ok_or("Modèle incomplet")?;
        if files.len() >= 17 || files.insert(key, data).is_some() {
            return Err("Liste de modèles invalide".into());
        }
        buf = tail;
    }
    diagram_project(files.remove("").ok_or("Modèle principal absent")?, |key| {
        files.remove(key).map(|d| d.to_vec())
    })
}
