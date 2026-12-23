use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn read(src: &[u8]) -> Value {
    diagram(src).unwrap()["systems"][0].take()
}
fn circuit() -> Value {
    read(include_bytes!("../../examples/joule061.mdl"))
}
fn filter() -> Value {
    read(include_bytes!("../../examples/filter061.mdl"))
}
fn sample(out: &Value, j: usize, k: usize) -> f64 {
    out["traces"][j]["values"][k].as_f64().unwrap()
}

#[test]
fn instrumented_network_tracks_the_housing_and_is_independent_of_block_order() {
    let mut m = circuit();
    m["blocks"].as_array_mut().unwrap().reverse();
    m["links"].as_array_mut().unwrap().reverse();
    let out = simulate(&m, 0.05, 0.00005, 0.).unwrap();
    assert_eq!(out["states"], 2);
    for (j, name) in ["Temperature", "Current", "Loss", "Case"]
        .iter()
        .enumerate()
    {
        assert_eq!(out["traces"][j]["scope"], *name);
    }
    for k in 0..=1000 {
        let v = if k <= 250 { 2. } else { 8. };
        let temp = sample(&out, 0, k);
        let housing = sample(&out, 3, k);
        assert!((sample(&out, 1, k) - v / (1. + 5e-5 * (temp - 298.15))).abs() < 1e-10);
        assert!((sample(&out, 2, k) - (housing - 293.15)).abs() < 1e-10);
    }
    assert!(sample(&out, 0, 1000) > sample(&out, 3, 1000));
}

#[test]
fn probe_polarity_units_and_metadata_follow_the_wires() {
    let mut m = circuit();
    let original = simulate(&m, 0.05, 0.00005, 0.).unwrap();
    for link in m["links"].as_array_mut().unwrap() {
        for key in ["from", "to"] {
            let from = link[key].as_str().unwrap();
            let mapped = match from {
                "5#lconn:1" => "5#lconn:2",
                "5#rconn:2" => "5#lconn:1",
                "4#lconn:1" => "4#rconn:2",
                "4#rconn:2" => "4#lconn:1",
                "10#lconn:1" => "10#rconn:2",
                "10#rconn:2" => "10#lconn:1",
                _ => continue,
            };
            link[key] = json!(mapped);
        }
    }
    m["blocks"][4]["params"]["InternalSimscapePortConfiguration"] =
        json!(r#"{"Left":[{"id":"H"},{"id":"p"}],"Right":[{"id":"n"}]}"#);
    m["blocks"][18]["params"]["Unit"] = json!("kW");
    m["blocks"][20]["params"]["Unit"] = json!("mA");
    let reversed = simulate(&m, 0.05, 0.00005, 0.).unwrap();
    for k in [0, 250, 251, 1000] {
        assert_eq!(sample(&original, 0, k), sample(&reversed, 0, k));
        assert!((sample(&original, 1, k) + sample(&reversed, 1, k) * 0.001).abs() < 1e-12);
        assert!((sample(&original, 2, k) + sample(&reversed, 2, k) * 1000.).abs() < 1e-12);
    }
    m["blocks"][18]["params"]["Unit"] = json!("A");
    assert!(simulate(&m, 0.05, 0.00005, 0.).is_err());
    let mut invalid = circuit();
    invalid["links"][3]["from"] = json!("4#lconn:1");
    assert!(simulate(&invalid, 0.05, 0.00005, 0.).is_err());
}

#[test]
fn coefficients_on_ports_and_reset_work_in_both_serializations() {
    let src = include_str!("../../examples/filter061.mdl").replace("\r\n", "\n");
    let slx = save_slx(src.as_bytes()).unwrap();
    let expected = simulate(&filter(), 2., 0.01, 0.).unwrap();
    let replay = simulate(&read(&slx), 2., 0.01, 0.).unwrap();
    assert_eq!(expected["traces"], replay["traces"]);
    let mut x = [1., -2.];
    for k in 0..=200 {
        if k == 42 {
            x = [1., -2.]
        }
        let u = if k < 25 { -0.5 } else { 1.75 };
        let w = u + 0.5 * x[0] - 0.125 * x[1];
        assert!((sample(&expected, 0, k) - 0.5 * w - 0.25 * x[0]).abs() < 1e-13);
        x = [w, x[0]];
    }
    let mut sys = filter();
    sys["blocks"][2]["params"]["Value"] = json!("[9 -0.5 0.125]");
    assert_eq!(
        simulate(&sys, 2., 0.01, 0.).unwrap()["traces"],
        expected["traces"]
    );
    sys["blocks"][4]["params"]["a0EqualsOne"] = json!("off");
    assert!(simulate(&sys, 2., 0.01, 0.).is_err());
}

#[test]
fn scalar_gain_is_sampled_and_restart_distinguishes_level_from_level_hold() {
    let mut sys = filter();
    sys["blocks"][1]["type"] = json!("Step");
    sys["blocks"][1]["params"] = json!({"Time":"0.02","Before":"1","After":"2"});
    sys["blocks"][3]["params"] = json!({"Time":"0.03","Before":"1","After":"0"});
    for (mode, reset) in [
        ("Level", true),
        ("Level hold", false),
        ("Falling", true),
        ("Either", true),
        ("Rising", false),
    ] {
        sys["blocks"][4]["params"]["ExternalReset"] = json!(mode);
        let response = simulate(&sys, 0.1, 0.01, 0.).unwrap();
        assert_eq!(sample(&response, 0, 0), 0.25);
        if mode.starts_with("Level") {
            assert_eq!(sample(&response, 0, 2), 0.5)
        }
        assert_eq!(sample(&response, 0, 3) == 0.5, reset, "{mode}");
    }
}
