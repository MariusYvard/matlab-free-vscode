use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn sample(report: &Value, trace: usize, n: usize) -> f64 {
    report["traces"][trace]["values"][n].as_f64().unwrap()
}

#[test]
fn tanh_and_atan2_round_trip_and_follow_time() {
    let mdl = include_str!("../../examples/trigonometrie.mdl").replace("\r\n", "\n");
    let slx = save_slx(mdl.as_bytes()).unwrap();
    for input in [mdl.as_bytes(), slx.as_slice()] {
        let system = &diagram(input).unwrap()["systems"][0];
        let out = simulate(system, 2., 0.01, 0.).unwrap();
        for i in 0..=200 {
            let t = i as f64 / 100.;
            let exp = (2. * t).exp();
            assert!((sample(&out, 0, i) - (exp - 1.) / (exp + 1.)).abs() < 1e-13);
            assert!((sample(&out, 1, i) - t.atan()).abs() < 1e-13);
        }
    }
}

#[test]
fn hyperbolic_operators_accept_library_references_and_reject_nonreal_outputs() {
    let mut system =
        diagram(include_bytes!("../../examples/trigonometrie.mdl")).unwrap()["systems"][0].take();
    let log2 = std::f64::consts::LN_2;
    system["blocks"][0]["type"] = json!("Constant");
    system["blocks"][2]["type"] = json!("Reference");
    system["blocks"][2]["params"]["SourceBlock"] =
        json!("simulink/Math Operations/Trigonometric Function");
    for (op, x, expected) in [
        ("sinh", log2, 0.75),
        ("cosh", log2, 1.25),
        ("tanh", log2, 0.6),
        ("asinh", -0.75, -log2),
        ("acosh", 1.25, log2),
        ("atanh", 0.6, log2),
    ] {
        system["blocks"][0]["params"]["Value"] = json!(x.to_string());
        system["blocks"][2]["params"]["Operator"] = json!(op);
        let out = simulate(&system, 1., 0.1, 0.).unwrap();
        assert!((sample(&out, 0, 0) - expected).abs() < 1e-14);
    }
    system["blocks"][0]["params"]["Value"] = json!("1");
    assert!(simulate(&system, 1., 0.1, 0.).is_err());
    system["blocks"][2]["params"]["Operator"] = json!("sin");
    for (key, value) in [
        ("AngleUnit", "revolution"),
        ("ApproximationMethod", "CORDIC"),
        ("OutputSignalType", "complex"),
    ] {
        let mut bad = system.clone();
        bad["blocks"][2]["params"][key] = json!(value);
        assert!(simulate(&bad, 1., 0.1, 0.)
            .unwrap_err()
            .contains("Trigonométrie"));
    }
}
