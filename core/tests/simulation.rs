use mfv_core::{diagram, simulate, Session};
use serde_json::{json, Value};

fn model() -> Value {
    diagram(include_bytes!("../../examples/feedback.mdl")).unwrap()["systems"][0].take()
}

#[test]
fn feedback_matches_transfer_with_event_between_samples() {
    let result = simulate(&model(), 3., 0.013, 1.).unwrap();
    let time = result["time"].as_array().unwrap();
    assert_eq!(time.last().unwrap(), 3.);
    assert_eq!(result["states"], 2);
    for (i, t) in time.iter().enumerate() {
        let t = t.as_f64().unwrap();
        let exact = 1. - (-2. * (t - 0.5).max(0.)).exp();
        for j in [0, 1] {
            assert!((result["traces"][j]["values"][i].as_f64().unwrap() - exact).abs() < 2e-9);
        }
        assert_eq!(
            result["traces"][2]["values"][i].as_f64().unwrap(),
            if t >= 0.5 { 1. } else { 0. }
        );
    }
}
#[test]
fn rejects_invalid_models_before_stepping() {
    let mut m = model();
    for h in [-1., 0., 1e-10, 2., f64::NAN] {
        assert!(simulate(&m, 1., h, 0.).is_err())
    }
    m["blocks"][2]["params"]["Gain"] = json!("eval('x')");
    assert!(simulate(&m, 1., 0.01, 0.).unwrap_err().contains("Gain"));
    m["blocks"][2]["params"]["Gain"] = json!("2");
    m["blocks"][3]["type"] = json!("Gain");
    // Make the feedback singular: 1 + 2*(-0.5) = 0.
    m["blocks"][3]["params"]["Gain"] = json!("-0.5");
    assert!(simulate(&m, 1., 0.01, 0.)
        .unwrap_err()
        .contains("algébrique"));
    m["blocks"][3]["type"] = json!("SubSystem");
    assert!(simulate(&m, 1., 0.01, 0.).is_err());
    m["blocks"][3]["type"] = json!("Integrator");
    m["links"][1]["to"] = json!("Erreur#in:1");
    assert!(simulate(&m, 1., 0.01, 0.).is_err());
}
#[test]
fn initial_state_and_static_gain() {
    let mut m = model();
    m["blocks"][3]["params"]["InitialCondition"] = json!("3");
    m["blocks"][4]["params"]["Denominator"] = json!("[4]");
    let r = simulate(&m, 1., 0.01, 1.).unwrap();
    assert_eq!(r["traces"][0]["values"][0], 3.);
    assert_eq!(r["traces"][1]["values"][100], 0.5);
    let s = diagram(include_bytes!("../../test/diagram.mdl")).unwrap();
    let r = simulate(&s["systems"][0], 1., 0.1, 4.).unwrap();
    assert_eq!(r["traces"][0]["values"][10], 4.);
}
#[test]
fn scripts_use_same_continuous_realization() {
    let mut s = Session::default();
    let r = s.run(include_str!("../../examples/control.m")).unwrap();
    assert_eq!(r["plots"].as_array().unwrap().len(), 4);
    let y = |k: usize, i: usize| r["plots"][k]["y"][i].as_f64().unwrap();
    assert!((y(0, 100) - (1. - (-2f64).exp())).abs() < 1e-9);
    assert!((y(1, 100) - 2. * (-2f64).exp()).abs() < 1e-9);
    assert_eq!(y(2, 0), 0.);
    assert!((y(3, 1) - 0.25 * 0.03f64.sin()).abs() < 1e-12);
    for bad in [
        "H=tf(1,[0 1]);",
        "y=step(H,[0 1 1]);",
        "y=impulse(tf([1 2],[1 3]),t);",
        "filter(1,0,t);",
    ] {
        assert!(s.run(bad).is_err(), "{bad}")
    }
}

#[test]
fn named_parameters_are_numeric_only() {
    let mut m = model();
    m["blocks"][2]["params"]["Gain"] = json!("1/R");
    m["blocks"][0]["params"]["After"] = json!("VF");
    m["blocks"][0]["params"]["Before"] = json!("-A");
    assert!(simulate(&m, 1., 0.01, 0.).is_err());
    m["bindings"] = json!({"R":0.5,"VF":1.,"A":0.});
    let r = simulate(&m, 1., 0.01, 0.).unwrap();
    assert!((r["traces"][0]["values"][100].as_f64().unwrap() - (1. - (-1f64).exp())).abs() < 1e-8);
    m["bindings"]["R"] = json!(0);
    assert!(simulate(&m, 1., 0.01, 0.).is_err());
}
