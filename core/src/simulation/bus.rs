//! Validate virtual bus declarations before flattening and preserve the
//! identity of named leaves through Bus Selector virtual output ports.
use super::{BTreeMap, BTreeSet, Result, Value};

type Pin<'a> = (&'a str, usize);
type Wiring<'a> = BTreeMap<Pin<'a>, (Pin<'a>, &'a Value)>;
pub(super) type Channels<'a> = Vec<(String, Pin<'a>)>;
pub(super) enum Projection<'a> {
    Leaf(Pin<'a>),
    Group(Channels<'a>),
}

pub(super) fn projected(b: &Value) -> bool {
    b["type"] == "BusSelector" && b["params"]["OutputAsBus"] == "on"
}

pub(super) fn producer(b: &Value) -> bool {
    b["type"] == "BusCreator" || projected(b)
}

// Check even the leaves that the final selector discards. An upstream
// conversion to single, integer or fixed point would silently change the
// calculation if the router merely erased the type. The inherited modes
// below use the engine's existing real double arithmetic.
pub(super) fn validate<'a>(ids: &BTreeMap<&'a str, &Value>, inputs: &Wiring<'a>) -> Result<()> {
    let mut pending = Vec::new();
    for (&id, b) in ids {
        let p = &b["params"];
        if b["type"] == "BusCreator" {
            if p.get("NonVirtualBus").is_some_and(|v| v != "off")
                || p.get("UseBusObject").is_some_and(|v| v != "off")
                || p.get("InheritFromInputs").is_some_and(|v| v != "on")
                || p.get("OutDataTypeStr")
                    .is_some_and(|v| v != "Inherit: auto")
                || p.get("BusObject").is_some_and(|v| v != "") && p["UseBusObject"] != "off"
            {
                return Err(format!("Bus virtuel hérité des entrées attendu · {id}"));
            }
            pending.push(id);
        } else if b["type"] == "BusSelector"
            && p.get("OutputAsBus")
                .is_some_and(|v| v != "on" && v != "off")
        {
            return Err(format!("OutputAsBus attend on ou off · {id}"));
        }
    }
    let mut visited = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        let block = ids[id];
        if block["type"] != "BusCreator" {
            if let Some(t) = block["params"].get("OutDataTypeStr") {
                if !matches!(
                    t.as_str(),
                    Some(
                        "double"
                            | "Inherit: auto"
                            | "Inherit: Same as input"
                            | "Inherit: Same as first input"
                            | "Inherit: Inherit from 'Constant value'"
                            | "Inherit: Inherit from 'Gain'"
                            | "Inherit: Inherit via internal rule"
                    )
                ) {
                    return Err(format!(
                        "Type du signal de bus non pris en charge · {id} · {t}"
                    ));
                }
            }
        }
        for &((src, _), _) in inputs.range((id, 0)..=(id, usize::MAX)).map(|(_, v)| v) {
            pending.push(src);
        }
    }
    Ok(())
}

pub(super) fn project<'a>(b: &Value, channels: &Channels<'a>) -> Result<Projection<'a>> {
    let names = b["params"]["OutputSignals"]
        .as_str()
        .ok_or("Noms de sortie du bus absents")?;
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    let single = !names.contains(',');
    for key in names.split(',').map(str::trim) {
        let name = key.rsplit('.').next().unwrap_or_default();
        if name.is_empty() || !seen.insert(name) {
            return Err("Élément du bus projeté absent ou dupliqué".into());
        }
        if let Some((_, pin)) = channels.iter().find(|(k, _)| k == key) {
            // A single selected element is NOT wrapped in another bus.
            if single {
                return Ok(Projection::Leaf(*pin));
            }
            result.push((name.to_owned(), *pin));
        } else {
            let before = result.len();
            for (label, pin) in channels {
                if let Some(path) = label.strip_prefix(key).and_then(|s| s.strip_prefix('.')) {
                    result.push((
                        if single {
                            path.to_owned()
                        } else {
                            format!("{name}.{path}")
                        },
                        *pin,
                    ));
                }
            }
            if result.len() == before {
                return Err(format!("Signal de bus inconnu · {key}"));
            }
        }
        if result.len() > 32 {
            return Err("32 voies par bus projeté maximum".into());
        }
    }
    Ok(Projection::Group(result))
}
