use mfv_core::{diagram, simulate};
use serde_json::{json, Value};
fn model() -> Value {
    let mut m =
        diagram(include_bytes!("../../examples/joule070.mdl")).unwrap()["systems"][0].take();
    m["blocks"][22]["params"]["EnergyBalance"] = json!("on");
    m
}
fn sample(out: &Value, port: usize, i: usize) -> f64 {
    out["traces"][port]["values"][i].as_f64().unwrap()
}

#[test]
fn series_voltage_constraints_drive_five_thermal_states() {
    let m = model();
    let out = simulate(&m, 0.05, 0.00005, 0.).unwrap();
    assert_eq!(out["states"], 5);
    for k in 0..=1000 {
        let v = |p| sample(&out, p, k);
        let a = if k <= 250 { 2. } else { 8. };
        let b = if k <= 620 { 6. } else { 3. };
        let i1 = v(1);
        let i2 = v(12) * 1e-3;
        let i3 = v(13);
        assert!((i1 + i2 - i3).abs() < 1e-11);
        assert!((v(8) + v(15) * 1e-3 - a).abs() < 1e-11);
        assert!((v(14) - v(8) - b).abs() < 1e-11);
        assert!((v(24) - a * i3).abs() < 1e-10);
        assert!((v(25) - b * i2).abs() < 1e-10);
        assert!((v(16) - v(24) - v(25)).abs() < 1e-10);
        assert!(v(23).abs() < 2e-5);
    }
}

#[test]
fn current_injected_between_nonzero_nodes_preserves_power() {
    let mut m = model();
    m["blocks"][48]["params"]["SourceType"] = json!("Controlled Current Source");
    m["blocks"][47]["params"]["Unit"] = json!("mA");
    m["solver"] = json!("adaptive");
    let out = simulate(&m, 0.05, 0.0005, 0.).unwrap();
    for k in 0..=100 {
        let v = |p| sample(&out, p, k);
        let b = if k <= 62 { 6. } else { 3. };
        assert!((v(12) * 1e-3 - b).abs() < 1e-11);
        assert!((v(25) - (v(14) - v(8)) * b).abs() < 1e-10);
        assert!((v(16) - v(24) - v(25)).abs() < 1e-10);
    }
}

#[test]
fn dependent_voltage_rows_are_rejected_even_when_commands_match() {
    let mut m = model();
    let links = m["links"].as_array_mut().unwrap();
    links
        .iter_mut()
        .find(|l| l["from"] == "49#rconn:2")
        .unwrap()["to"] = json!("6#lconn:1");
    links.push(json!({"from":"3#lconn:1","to":"49#lconn:1","physical":true}));
    for p in ["Time", "Before", "After"] {
        m["blocks"][46]["params"][p] = m["blocks"][0]["params"][p].clone();
    }
    m["blocks"][47]["params"]["Unit"] = json!("V");
    assert!(simulate(&m, 0.05, 0.00005, 0.)
        .unwrap_err()
        .contains("Cycle de sources"));
}
