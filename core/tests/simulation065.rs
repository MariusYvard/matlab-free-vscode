use mfv_core::{diagram, handle, simulate, Session};
use serde_json::{json, Value};

fn dual() -> Value {
    diagram(include_bytes!("../../examples/joule065.mdl")).unwrap()["systems"][0].take()
}

#[test]
fn shared_step_and_per_network_energy_survive_binary_transport() {
    let mut m = dual();
    for b in m["blocks"].as_array_mut().unwrap() {
        if b["params"]["SourceType"] == "Thermal Reference" {
            b["params"]["EnergyBalance"] = json!("on");
        }
    }
    for mode in ["fixed", "adaptive"] {
        m["solver"] = json!(mode);
        let request = serde_json::to_vec(&(&m, 0.05, 0.00005, 0.)).unwrap();
        let data = handle(&mut Session::default(), 27, &request).unwrap();
        assert_eq!(&data[..4], b"MFT1");
        let word = |i| u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!((word(8), word(12)), (1001, 58));
        let metadata: Value = serde_json::from_slice(&data[16..16 + word(4)]).unwrap();
        assert_eq!(metadata["states"], 10);
        let traces = metadata["traces"].as_array().unwrap();
        assert_eq!(traces.len(), 57);
        assert_eq!(traces[24]["scope"], "UpperK");
        assert_eq!(traces[24]["network"], 2);
        let first = (16 + word(4)).next_multiple_of(8);
        let residuals: Vec<_> = traces
            .iter()
            .enumerate()
            .filter(|(_, t)| t["source"] == "Résidu énergétique (J)")
            .map(|(i, _)| i)
            .collect();
        assert_eq!(residuals.len(), 2);
        for k in 0..=1000 {
            let at = |i: usize| {
                let pos = first + 8 * ((i + 1) * 1001 + k);
                f64::from_le_bytes(data[pos..pos + 8].try_into().unwrap())
            };
            let v = at(28) + at(29) * 1e-3;
            assert!((v - at(8) - at(15) * 1e-3).abs() < 1e-10);
            assert!((v - if k <= 250 { 2. } else { 8. }).abs() < 1e-10);
            assert!((at(30) * 1e-3 - (at(26) - 293.15) / 4.).abs() < 1e-10);
            for &j in &residuals {
                assert!(at(j).abs() < 3.2e-6);
            }
        }
    }
}

#[test]
fn shared_scope_restores_original_input_numbers_even_with_reversed_wiring() {
    let mut m = dual();
    let reference = simulate(&m, 0.01, 0.001, 0.).unwrap();
    let blocks = m["blocks"].as_array_mut().unwrap();
    blocks.retain(|b| b["id"] != "118");
    let scope = blocks.iter_mut().find(|b| b["id"] == "18").unwrap();
    scope["type"] = json!("Scope");
    scope["params"] = json!({"NumInputPorts":"2"});
    for b in blocks.iter_mut() {
        b["name"] = json!("@42");
    }
    blocks.reverse();
    let links = m["links"].as_array_mut().unwrap();
    links.reverse();
    for l in links {
        if l["to"] == "118#in:1" {
            l["to"] = json!("18#in:2");
        }
    }
    let out = simulate(&m, 0.01, 0.001, 0.).unwrap();
    for (i, j) in [(0, 0), (1, 24), (2, 1), (24, 23), (25, 25)] {
        for k in 0..=10 {
            let diff = out["traces"][i]["values"][k].as_f64().unwrap()
                - reference["traces"][j]["values"][k].as_f64().unwrap();
            assert!(diff.abs() < 1e-9);
        }
    }
    assert_eq!(out["traces"][0]["port"], 1);
    assert_eq!(out["traces"][1]["port"], 2);
    assert_ne!(out["traces"][0]["network"], out["traces"][1]["network"]);
}

#[test]
fn a_fault_in_either_network_rejects_the_whole_model() {
    let m = dual();
    for (id, key, value) in [
        ("118", "Port", "1"),
        ("102", "Unit", "A"),
        ("2", "Unit", "K"),
    ] {
        let mut bad = m.clone();
        let b = bad["blocks"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|b| b["id"] == id)
            .unwrap();
        b["params"][key] = json!(value);
        assert!(simulate(&bad, 0.01, 0.001, 0.).is_err());
    }
    let mut bad = m.clone();
    bad["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"47#out:1","to":"102#in:1"}));
    assert!(simulate(&bad, 0.01, 0.001, 0.)
        .unwrap_err()
        .contains("pilotes"));
    let mut bad = m.clone();
    bad["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"17#out:1","to":"102#in:1"}));
    assert!(simulate(&bad, 0.01, 0.001, 0.).is_err());
    let mut bad = m;
    bad["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["from"] != "108#rconn:1");
    bad["blocks"]
        .as_array_mut()
        .unwrap()
        .retain(|b| b["id"] != "108");
    assert!(simulate(&bad, 0.01, 0.001, 0.)
        .unwrap_err()
        .contains("Solver Configuration"));
}

#[test]
fn adding_a_disjoint_rlc_does_not_change_any_thermal_trace() {
    let mut m = dual();
    let mut rlc =
        diagram(include_bytes!("../../examples/rlc057.mdl")).unwrap()["systems"][0].take();
    let bridge = simulate(&m, 0.05, 0.001, 0.).unwrap();
    let circuit = simulate(&rlc, 0.05, 0.001, 0.).unwrap();
    let blocks = m["blocks"].as_array_mut().unwrap();
    for mut block in rlc["blocks"].as_array_mut().unwrap().drain(..) {
        block["id"] = json!(format!("e{}", block["id"].as_str().unwrap()));
        blocks.push(block);
    }
    blocks.push(
        json!({"type":"Reference","id":"e14","params":{"SourceType":"Solver Configuration"}}),
    );
    let links = m["links"].as_array_mut().unwrap();
    for mut link in rlc["links"].as_array_mut().unwrap().drain(..) {
        for key in ["from", "to"] {
            link[key] = json!(format!("e{}", link[key].as_str().unwrap()));
        }
        links.push(link);
    }
    links.push(json!({"from":"e14#rconn:1","to":"e7#lconn:1","physical":true}));
    let out = simulate(&m, 0.05, 0.001, 0.).unwrap();
    assert_eq!(out["networks"].as_array().unwrap().len(), 3);
    for j in 0..2 {
        assert_eq!(out["traces"][j]["values"], circuit["traces"][j]["values"]);
    }
    for j in 0..31 {
        assert_eq!(out["traces"][j + 2], bridge["traces"][j]);
    }
}
