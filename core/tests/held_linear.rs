use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn model(src: &[u8]) -> Value {
    let mut m = diagram(src).unwrap()["systems"][0].take();
    m["solver"] = json!("stiff");
    m
}

fn sample(out: &Value, i: usize) -> f64 {
    out["traces"][0]["values"][i].as_f64().unwrap()
}

#[test]
fn unary_feedback_and_single_input_reductions_survive_slx() {
    let source = include_str!("../../examples/retour_inverse.mdl").replace("\r\n", "\n");
    let mut m = model(source.as_bytes());
    let slx = model(&save_slx(source.as_bytes()).unwrap());
    for mode in ["fixed", "adaptive", "stiff"] {
        m["solver"] = json!(mode);
        let out = simulate(&m, 2., 0.001, 0.).unwrap();
        if mode == "stiff" {
            assert_eq!(
                out["traces"],
                simulate(&slx, 2., 0.001, 0.).unwrap()["traces"]
            );
        }
        for i in 0..=2000 {
            assert!((sample(&out, i) - (-0.001 * i as f64).exp()).abs() < 2e-8);
        }
    }
    for (i, name) in [(1, "Unary Minus"), (2, "Sum"), (3, "MinMax")] {
        m["blocks"][i]["type"] = json!("Reference");
        m["blocks"][i]["params"]["SourceBlock"] = json!(format!("simulink/Math Operations/{name}"));
    }
    m["blocks"][3]["params"]["Function"] = json!("max");
    assert!((sample(&simulate(&m, 1., 0.001, 0.).unwrap(), 1000) - (-1f64).exp()).abs() < 2e-8);
    for i in [2, 3] {
        m["blocks"][i]["params"]["Inputs"] = json!("0");
        assert!(simulate(&m, 1., 0.01, 0.).is_err());
        m["blocks"][i]["params"]["Inputs"] = json!("1");
    }
}

#[test]
fn thermal_resistance_converts_across_both_domains() {
    let source = include_bytes!("../../examples/refroidissement_compact.mdl");
    let mut m = model(source);
    let expected = simulate(
        &model(include_bytes!("../../examples/thermique.mdl")),
        2.,
        0.001,
        0.,
    )
    .unwrap();
    assert_eq!(simulate(&m, 2., 0.001, 0.).unwrap(), expected);
    for i in 0..=2000 {
        let exact = 290. + 20. * (-0.0005 * i as f64).exp();
        assert!((sample(&expected, i) - exact).abs() < 0.01);
    }
    for (unit, value) in [("mK/W", "1000"), ("K/mW", "0.001")] {
        m["blocks"][1]["params"]["R"] = json!(value);
        m["blocks"][1]["params"]["R_unit"] = json!(unit);
        assert_eq!(simulate(&m, 2., 0.001, 0.).unwrap(), expected);
    }
    let mut joule = model(include_bytes!("../../examples/joule_variable.mdl"));
    let reference = simulate(&joule, 1., 0.01, 0.).unwrap();
    joule["blocks"][1]["params"]["R"] = json!("2000");
    joule["blocks"][1]["params"]["R_unit"] = json!("K/kW");
    assert_eq!(simulate(&joule, 1., 0.01, 0.).unwrap(), reference);
    for (unit, value) in [("W/K", "1"), ("K/W", "0"), ("K/mW", "1e307")] {
        joule["blocks"][1]["params"]["R"] = json!(value);
        joule["blocks"][1]["params"]["R_unit"] = json!(unit);
        assert!(simulate(&joule, 1., 0.01, 0.).is_err());
    }
}

#[test]
fn heat_flow_units_preserve_the_power_sign() {
    let mut m = model(include_bytes!("../../examples/refroidissement_compact.mdl"));
    for (unit, value) in [("W", "-2"), ("kW", "-0.002"), ("mW", "-2000"), ("W", "2")] {
        m["blocks"][0]["params"] =
            json!({"SourceType":"Heat Flow Rate Source", "heat_flow":value, "heat_flow_unit":unit});
        let out = simulate(&m, 1., 0.01, 0.).unwrap();
        let expected = if value.starts_with('-') { 311. } else { 309. };
        assert!((sample(&out, 100) - expected).abs() < 1e-8);
    }
    m["blocks"][0]["params"]["heat_flow_unit"] = json!("J");
    assert!(simulate(&m, 1., 0.01, 0.).is_err());
}
