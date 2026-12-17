use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn model() -> Value {
    diagram(include_bytes!("../../examples/modulo.mdl")).unwrap()["systems"][0].take()
}

fn point(m: &Value, index: usize) -> f64 {
    simulate(m, 1., 0.1, 0.).unwrap()["traces"][index]["values"][0]
        .as_f64()
        .unwrap()
}

#[test]
fn negative_ramp_remainders_and_signed_root_survive_slx() {
    let src = include_str!("../../examples/modulo.mdl").replace("\r\n", "\n");
    let slx = save_slx(src.as_bytes()).unwrap();
    for data in [src.as_bytes(), slx.as_slice()] {
        let m = &diagram(data).unwrap()["systems"][0];
        let report = simulate(m, 2., 0.125, 0.).unwrap();
        for i in 0..=16 {
            let x = (i as f64) / 4. - 2.;
            for (j, want) in [x - x.floor(), x - x.trunc(), x.signum() * x.abs().sqrt()]
                .into_iter()
                .enumerate()
            {
                assert_eq!(report["traces"][j]["values"][i].as_f64(), Some(want));
            }
        }
    }
}

#[test]
fn scalar_functions_allow_library_references_and_reject_bad_domains() {
    let mut m = model();
    m["blocks"][0]["params"]["InitialOutput"] = json!("1.25");
    m["blocks"][1]["params"]["Value"] = json!("-1");
    m["blocks"][2]["type"] = json!("Reference");
    m["blocks"][2]["params"]["SourceBlock"] = json!("simulink/Math Operations/Math Function");
    assert_eq!(point(&m, 0), -0.75);
    assert_eq!(point(&m, 1), 0.25);
    m["blocks"][1]["params"]["Value"] = json!("0");
    assert!(simulate(&m, 1., 0.1, 0.).is_err()); // rem by zero
    m["blocks"][3]["params"]["Operator"] = json!("hypot");
    assert_eq!(point(&m, 0), 1.25);
    m["blocks"][0]["params"]["InitialOutput"] = json!("3");
    m["blocks"][1]["params"]["Value"] = json!("4");
    assert_eq!(point(&m, 1), 5.);
    m["blocks"][4]["type"] = json!("Math");
    for (op, expected) in [
        ("2^u", 8.),
        ("10^u", 1000.),
        ("square", 9.),
        ("hermitian", 3.),
        ("transpose", 3.),
        ("conj", 3.),
    ] {
        m["blocks"][4]["params"]["Operator"] = json!(op);
        assert_eq!(point(&m, 2), expected);
    }
    m["blocks"][4]["type"] = json!("Reference");
    m["blocks"][4]["params"] =
        json!({"SourceBlock":"simulink/Math Operations/Sqrt","Operator":"rSqrt"});
    m["blocks"][0]["params"]["InitialOutput"] = json!("4");
    assert_eq!(point(&m, 2), 0.5);
    for (key, value) in [
        ("OutputSignalType", "complex"),
        ("AlgorithmType", "Newton-Raphson"),
        ("Operator", "unknown"),
    ] {
        let mut bad = m.clone();
        bad["blocks"][4]["params"][key] = json!(value);
        assert!(simulate(&bad, 1., 0.1, 0.).is_err());
    }
    m["blocks"][0]["params"]["InitialOutput"] = json!("-4");
    m["blocks"][4]["params"]["Operator"] = json!("sqrt");
    assert!(simulate(&m, 1., 0.1, 0.).is_err());
}

#[test]
fn explicit_signed_power_and_legacy_power_keep_distinct_signs() {
    let mut m = model();
    m["blocks"][1]["params"]["Value"] = json!("2");
    m["blocks"][2]["params"]["Operator"] = json!("pow");
    assert_eq!(point(&m, 0), 4.);
    m["blocks"][2]["params"]["SignedPower"] = json!("on");
    assert_eq!(point(&m, 0), -4.);
    m["blocks"][2]["params"]["SignedPower"] = json!("off");
    assert_eq!(point(&m, 0), 4.);
}
