use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn system(mdl: &[u8]) -> Value {
    diagram(mdl).unwrap()["systems"][0].take()
}

fn compare_general(mut model: Value) {
    // A continuous clock is deliberately outside the compact plan.
    // Leaving it unconnected changes neither the dynamics nor the probes.
    let mut general = model.clone();
    general["blocks"].as_array_mut().unwrap().push(json!({
        "id":"clock", "name":"clock", "type":"Clock", "params":{}
    }));
    for mode in ["fixed", "adaptive"] {
        model["solver"] = json!(mode);
        general["solver"] = json!(mode);
        let fast = simulate(&model, 2., 0.007, 0.).unwrap();
        let full = simulate(&general, 2., 0.007, 0.).unwrap();
        assert_eq!(fast["time"], full["time"]);
        assert_eq!(fast["traces"], full["traces"]);
    }
}

#[test]
fn plan_matches_general_at_events_and_under_feedback() {
    compare_general(system(include_bytes!("../../examples/feedback.mdl")));
    compare_general(system(include_bytes!("../../examples/moteur_charge.mdl")));
    let mut model = system(include_bytes!("../../examples/asservissement.mdl"));
    compare_general(model.clone());
    // Add a nonzero direct path to the damping branch. Its output must
    // read the current velocity even though the acceleration feeds it back.
    model["blocks"][4]["type"] = json!("TransferFcn");
    model["blocks"][4]["params"] = json!({"Numerator":"[2 3]", "Denominator":"[1 1]"});
    compare_general(model);
}

#[test]
fn repeated_poles_match_closed_loop_position_and_speed() {
    let mdl = include_str!("../../examples/zero_pole.mdl").replace("\r\n", "\n");
    let copy = system(&save_slx(mdl.as_bytes()).unwrap());
    let closed = system(include_bytes!("../../examples/asservissement.mdl"));
    let y = simulate(&copy, 2., 0.01, 0.).unwrap();
    assert_eq!(y["traces"][0]["values"], y["traces"][1]["values"]);
    let feedback = simulate(&closed, 2., 0.01, 0.).unwrap();
    for i in 0..=200 {
        let t = i as f64 * 0.01;
        let position = 1. - (1. + t) * (-t).exp();
        let velocity = t * (-t).exp();
        for data in [&y, &feedback] {
            assert!((data["traces"][0]["values"][i].as_f64().unwrap() - position).abs() < 1e-9);
        }
        assert!((feedback["traces"][1]["values"][i].as_f64().unwrap() - velocity).abs() < 1e-9);
    }
}

#[test]
fn real_roots_bindings_defaults_and_unsupported_shapes() {
    let mut m = system(include_bytes!("../../examples/zero_pole.mdl"));
    m["blocks"][1]["params"] = json!({"Zeros":"[-2]", "Poles":"p", "Gain":"[k]"});
    m["bindings"] = json!({"Coeffs:p":"[-1]", "k":3.});
    let out = simulate(&m, 1., 0.01, 0.).unwrap();
    let y = &out["traces"][0]["values"];
    assert_eq!(y[0], 3.);
    assert!((y[100].as_f64().unwrap() - (6. - 3. / std::f64::consts::E)).abs() < 1e-9);
    m["blocks"][1]["params"] = json!({});
    m["blocks"][2]["params"] = json!({"Numerator":"[1 -1]", "Denominator":"[1 1 0]"});
    let out = simulate(&m, 1., 0.01, 0.).unwrap();
    assert_eq!(out["traces"][0]["values"], out["traces"][1]["values"]);
    for invalid in [
        json!({"Zeros":"[1 2]", "Poles":"[-1]"}),
        json!({"Zeros":"[1; 2]"}),
        json!({"Poles":"[-1+i -1-i]"}),
        json!({"Gain":"[1 2]"}),
        json!({"Zeros":"[]","Poles":"[0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0]"}),
    ] {
        m["blocks"][1]["params"] = invalid;
        assert!(simulate(&m, 1., 0.01, 0.).is_err());
    }
}
