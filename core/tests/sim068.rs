use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn bus() -> Value {
    diagram(include_bytes!("../../examples/bus068.mdl")).unwrap()["systems"][0].take()
}
fn feedback() -> Value {
    diagram(include_bytes!("../../examples/loop068.mdl")).unwrap()["systems"][0].take()
}
fn check(m: &Value, reference: impl Fn(f64) -> [f64; 2]) {
    let r = simulate(m, 8., 0.125, 0.).unwrap();
    assert_eq!(r["traces"].as_array().unwrap().len(), 2);
    for tr in r["traces"].as_array().unwrap() {
        let j = match tr["scope"].as_str().unwrap() {
            "Y1" => 0,
            "Y2" => 1,
            _ => panic!(),
        };
        for i in 0..65 {
            let t = i as f64 / 8.;
            assert!((tr["values"][i].as_f64().unwrap() - reference(t)[j]).abs() < 1e-12);
        }
    }
}

#[test]
fn noncontracting_feedback_and_reordering() {
    let mut m = feedback();
    for _ in 0..2 {
        check(&m, |t| {
            let v = if t < 1. { -1. } else { 1. };
            [2. * v, v]
        });
        m["blocks"].as_array_mut().unwrap().reverse();
    }
}

#[test]
fn reject_singular_near_singular_and_nonlinear() {
    let mut m = feedback();
    for k in ["-1", "-1.000000000000001"] {
        m["blocks"][2]["params"]["Gain"] = json!(k);
        assert!(simulate(&m, 1., 0.125, 0.)
            .unwrap_err()
            .contains("singulière"));
    }
    m["blocks"][2]["type"] = json!("Abs");
    assert!(simulate(&m, 1., 0.125, 0.)
        .unwrap_err()
        .contains("non affine"));
}

#[test]
fn named_vector_delayed_feedback() {
    check(&bus(), |t| {
        let mut y = [1., -1.];
        for i in 0..=(t * 8.) as usize {
            y[0] = 0.5 * y[0] + if i < 8 { -1.5 } else { 4.5 };
            y[1] = 0.5 * y[1] + if i < 16 { 1.5 } else { -2.5 };
        }
        y
    });
}

#[test]
fn wrong_feedback_width_or_signal() {
    let mut m = bus();
    m["blocks"][7]["params"]["InitialCondition"] = json!("[1 2 3]");
    assert!(simulate(&m, 1., 0.125, 0.).is_err());
    let mut m = bus();
    m["blocks"][5]["params"]["OutputSignals"] = json!("Missing,Offset");
    assert!(simulate(&m, 1., 0.125, 0.).is_err());
}
