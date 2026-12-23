use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

const HITS: [usize; 14] = [4, 12, 19, 31, 50, 56, 73, 85, 102, 126, 139, 152, 181, 194];
fn read(src: &[u8]) -> Value {
    diagram(src).unwrap()["systems"][0].take()
}
fn circuit() -> Value {
    read(include_bytes!("../../examples/joule064.mdl"))
}
fn sample(out: &Value, j: usize, k: usize) -> f64 {
    out["traces"][j]["values"][k].as_f64().unwrap()
}

#[test]
fn two_junctions_match_current_and_voltage_laws_and_close_the_energy_balance() {
    let mut m = circuit();
    m["blocks"][22]["params"]["EnergyBalance"] = json!("on");
    for mode in ["fixed", "adaptive"] {
        m["solver"] = json!(mode);
        let out = simulate(&m, 0.05, 0.00005, 0.).unwrap();
        assert_eq!(out["states"], 7);
        assert_eq!(out["traces"].as_array().unwrap().len(), 39);
        for k in 0..=1000 {
            let at = |i| sample(&out, i, k);
            let (i1, i2, i3, i4, i5) = (at(1), at(12) * 0.001, at(13), at(18), at(19));
            let (u1, u2, u3, u4, u5) = (at(8), at(14), at(15) * 0.001, at(20), at(21));
            assert!((i1 - i3 - i5).abs() < 1e-10 && (i2 + i5 - i4).abs() < 1e-10);
            assert!((u3 - u4 - u5).abs() < 1e-10);
            assert!((u1 + u3 - if k <= 250 { 2. } else { 8. }).abs() < 1e-10);
            assert!((u2 + u4 - if k <= 620 { 6. } else { 3. }).abs() < 1e-10);
            assert_eq!(at(23), i5);
            assert!((at(22) * 0.001 - i5).abs() < 1e-12);
            assert!((at(24) - u1 * i1 - u2 * i2 - u3 * i3 - u4 * i4 - u5 * i5).abs() < 1e-10);
            assert!((at(24) - at(32) - at(33)).abs() < 1e-10);
            assert!((at(25) - at(2) - at(5)).abs() < 1e-10);
            assert!(at(31).abs() < 3.2e-6);
        }
        assert!(sample(&out, 19, 0) < 0. && sample(&out, 19, 1000) > 0.);
    }
}

#[test]
fn shared_drive_works_before_or_after_the_converter() {
    let mut shared = circuit();
    // Two voltage sources receive the same generator, first through
    // separate converters and then from the same physical output.
    shared["blocks"]
        .as_array_mut()
        .unwrap()
        .retain(|b| b["id"] != "47");
    for b in shared["blocks"].as_array_mut().unwrap() {
        if b["id"] == "48" {
            b["params"]["Unit"] = json!("V");
        }
    }
    for l in shared["links"].as_array_mut().unwrap() {
        if l["from"] == "47#out:1" {
            l["from"] = json!("1#out:1");
        }
    }
    let a = simulate(&shared, 0.05, 0.00005, 0.).unwrap();
    shared["blocks"]
        .as_array_mut()
        .unwrap()
        .retain(|b| b["id"] != "48");
    shared["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["to"] != "48#in:1");
    for l in shared["links"].as_array_mut().unwrap() {
        if l["from"] == "48#rconn:1" {
            l["from"] = json!("2#rconn:1");
        }
    }
    let b = simulate(&shared, 0.05, 0.00005, 0.).unwrap();
    assert_eq!(a["traces"], b["traces"]);
    shared["blocks"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|b| b["id"] == "49")
        .unwrap()["params"]["SourceType"] = json!("Controlled Current Source");
    assert!(simulate(&shared, 0.05, 0.00005, 0.).is_err());
}

#[test]
fn shared_sensor_rejects_bad_units_a_second_driver_and_duplicate_destinations() {
    let mut m = circuit();
    m["blocks"][98]["params"]["Unit"] = json!("mV");
    assert!(simulate(&m, 0.01, 0.001, 0.).is_err());
    let mut m = circuit();
    m["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"90#rconn:1","to":"87#rconn:1","physical":true}));
    assert!(simulate(&m, 0.01, 0.001, 0.).is_err());
    let mut m = circuit();
    m["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"91#out:1","to":"101#in:1"}));
    assert!(simulate(&m, 0.01, 0.001, 0.).is_err());
}

#[test]
fn irregular_hits_and_live_initial_state_survive_slx_round_trip() {
    let mdl = include_str!("../../examples/filter064.mdl").replace("\r\n", "\n");
    let slx = save_slx(mdl.as_bytes()).unwrap();
    let m = read(mdl.as_bytes());
    let out = simulate(&m, 2., 0.01, 0.).unwrap();
    assert_eq!(
        simulate(&read(&slx), 2., 0.01, 0.).unwrap()["traces"],
        out["traces"]
    );
    // External R2025b writes a bare #trigger suffix, whereas our MDL
    // conversion writes #in:trigger. The gate must be the same.
    let mut imported = m.clone();
    let control = imported["links"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|l| l["to"].as_str().is_some_and(|s| s.ends_with("#in:trigger")))
        .unwrap();
    let endpoint = control["to"]
        .as_str()
        .unwrap()
        .replace("#in:trigger", "#trigger");
    control["to"] = json!(endpoint);
    assert_eq!(
        simulate(&imported, 2., 0.01, 0.).unwrap()["traces"],
        out["traces"]
    );
    let mut w = 1.;
    let mut y = 0.;
    let mut strobe = 0.;
    for k in 0..=200 {
        if HITS.contains(&k) {
            strobe = if strobe <= 0. { 1. } else { -1. };
            if k == 73 {
                w = -2.;
            } else if k == 152 {
                w = 0.75;
            }
            let next = if k < 28 { -0.5 } else { 1.75 } + 0.5 * w;
            y = 0.5 * next + 0.25 * w;
            w = next;
        }
        assert_eq!(sample(&out, 1, k), strobe);
        assert!((sample(&out, 0, k) - y).abs() < 1e-12, "k={k}");
    }
}

#[test]
fn enabling_with_reset_reloads_the_live_state_only_on_restart() {
    let mdl = include_str!("../../examples/filter064.mdl")
        .replace("TriggerPort", "EnablePort")
        .replace("TriggerType \"either\"", "StatesWhenEnabling \"reset\"")
        .replace("DstPort \"trigger\"", "DstPort \"enable\"");
    let out = simulate(&read(mdl.as_bytes()), 2., 0.01, 0.).unwrap();
    // The restart at 1.39 reloads 0.75 even though reset input is low.
    assert_eq!(sample(&out, 0, 139), 1.25);
    assert_ne!(sample(&out, 0, 140), 1.25);
    assert_eq!(sample(&out, 0, 145), 1.25);
    assert_eq!(sample(&out, 0, 152), sample(&out, 0, 151));
}

#[test]
fn mux_can_supply_a_vector_of_delays_at_reset_but_not_a_wrong_width() {
    let mut m = read(include_bytes!("../../examples/filter063.mdl"));
    m["blocks"][2]["params"]["InitialStatesSource"] = json!("Input port");
    let dst = format!("{}#in:3", m["blocks"][2]["id"].as_str().unwrap());
    let blocks = m["blocks"].as_array_mut().unwrap();
    blocks.push(json!({"type":"Step","id":"a","params":{"Time":"0.3","Before":"1","After":"3"}}));
    blocks.push(json!({"type":"Constant","id":"b","params":{"Value":"-2"}}));
    blocks.push(json!({"type":"Mux","id":"x0","params":{"Inputs":"2"}}));
    let links = m["links"].as_array_mut().unwrap();
    links.push(json!({"from":"a#out:1","to":"x0#in:1"}));
    links.push(json!({"from":"b#out:1","to":"x0#in:2"}));
    links.push(json!({"from":"x0#out:1","to":dst}));
    let out = simulate(&m, 2., 0.01, 0.).unwrap();
    assert_eq!(sample(&out, 0, 0), 0.75);
    assert_eq!(sample(&out, 0, 42), 3.875);
    m["blocks"][10]["params"]["Inputs"] = json!("3");
    m["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"a#out:1","to":"x0#in:3"}));
    assert!(simulate(&m, 2., 0.01, 0.).is_err());
}
