use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

const MODEL: &str = include_str!("../../examples/filter060.mdl");

fn read(bytes: &[u8]) -> Value {
    diagram(bytes).unwrap()["systems"][0].take()
}

fn outputs(out: &Value, k: usize) -> [f64; 2] {
    [0, 1].map(|i| out["traces"][i]["values"][k].as_f64().unwrap())
}

#[test]
fn direct_form_two_matches_each_delay_and_survives_slx() {
    let source = MODEL.replace("\r\n", "\n");
    let mdl = read(source.as_bytes());
    let slx = read(&save_slx(source.as_bytes()).unwrap());
    let expected = simulate(&mdl, 2., 0.01, 0.).unwrap();
    assert_eq!(expected["states"], 5);
    assert_eq!(expected["traces"][0]["scope"], "First");
    assert_eq!(expected["traces"][1]["scope"], "Second");
    assert_eq!(outputs(&expected, 0), [0.5, 0.15625]);
    for solver in ["fixed", "adaptive", "stiff"] {
        let mut imported = slx.clone();
        imported["solver"] = json!(solver);
        let got = simulate(&imported, 2., 0.01, 0.).unwrap();
        assert_eq!(got["traces"], expected["traces"]);
    }
    let mut x = [1., -2.];
    let mut z = [0.25, -0.125, 0.5];
    for k in 0..=200 {
        let u = if k < 25 { -0.5 } else { 1.75 };
        let w = (u + x[0] - 0.25 * x[1]) / 2.;
        let first = 0.5 * w + 0.25 * x[0];
        let second = 0.5 * z[0] + 0.25 * z[1] + 0.125 * z[2];
        for (observed, reference) in outputs(&expected, k).into_iter().zip([first, second]) {
            assert!((observed - reference).abs() < 2e-14, "k={k}");
        }
        x = [w, x[0]];
        z = [first + 0.125 * z[0], z[0], z[1]];
    }
}

#[test]
fn fir_coefficients_initial_state_and_slow_clock_are_preserved() {
    let mut sys = read(MODEL.as_bytes());
    sys["blocks"][1]["params"] = json!({
        "Numerator":"taps","Denominator":"1","InitialStates":"initial",
        "SampleTime":"0.02","a0EqualsOne":"on"
    });
    sys["bindings"] = json!({"Coeffs:taps":"[0.5 0.25 0.25]","Matrix:initial":"[1;2]"});
    let out = simulate(&sys, 0.31, 0.01, 0.).unwrap();
    // Two samples at each value. The 250 ms step is read at 260 ms.
    for k in 0..=31 {
        let expected = match k {
            0..=1 => 0.5,
            2..=3 => -0.125,
            4..=25 => -0.5,
            26..=27 => 0.625,
            28..=29 => 1.1875,
            _ => 1.75,
        };
        assert_eq!(outputs(&out, k)[0], expected, "k={k}");
    }
    sys["blocks"][1]["params"] = json!({
        "Numerator":"[2]","Denominator":"[4]","SampleTime":"0.01"
    });
    let gain = simulate(&sys, 0.3, 0.01, 0.).unwrap();
    assert_eq!(outputs(&gain, 25)[0], 0.875);
}

#[test]
fn discrete_filter_rejects_external_sources_wrong_shapes_and_unsupported_arithmetic() {
    let original = read(MODEL.as_bytes());
    for (key, value) in [
        ("Numerator", "[]"),
        ("Numerator", "[1 2; 3 4]"),
        ("Denominator", "[0 1]"),
        ("Denominator", "[]"),
        ("Denominator", "[1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1]"),
        ("InitialStates", "[1 2 3]"),
        ("InitialStates", "[1 2; 3 4]"),
        ("FilterStructure", "Direct form I"),
        ("InputProcessing", "Columns as channels (frame based)"),
        ("NumeratorSource", "Input port"),
        ("DenominatorSource", "Input port"),
        ("InitialStatesSource", "Input port"),
        ("ExternalReset", "rising"),
        ("SampleTime", "0.015"),
        ("a0EqualsOne", "on"),
        ("StateDataTypeStr", "int8"),
        ("NumProductDataTypeStr", "single"),
        ("OutDataTypeStr", "fixdt(1,12,4)"),
    ] {
        let mut sys = original.clone();
        sys["blocks"][1]["params"][key] = json!(value);
        assert!(simulate(&sys, 0.4, 0.01, 0.).is_err(), "{key}={value}");
    }
}
