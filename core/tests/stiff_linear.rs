use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn system(mdl: &[u8]) -> Value {
    let mut m = diagram(mdl).unwrap()["systems"][0].take();
    m["solver"] = json!("stiff");
    m
}

fn sample(out: &Value, trace: usize, i: usize) -> f64 {
    out["traces"][trace]["values"][i].as_f64().unwrap()
}

#[test]
fn two_time_scales_follow_the_analytic_response() {
    let m = system(include_bytes!("../../examples/raide.mdl"));
    let out = simulate(&m, 2., 0.001, 0.).unwrap();
    assert_eq!(out["method"], "TR-BDF2");
    for i in 0..=2000 {
        let t = i as f64 * 0.001;
        let x = (-t).exp();
        let y = (1000. * x - (-1000. * t).exp()) / 999.;
        assert!((sample(&out, 0, i) - x).abs() < 2e-8);
        assert!((sample(&out, 1, i) - y).abs() < 2e-5);
    }
}

#[test]
fn exact_jacobian_matches_numerical_path_on_grid_and_at_events() {
    for source in [
        include_bytes!("../../examples/feedback.mdl").as_slice(),
        include_bytes!("../../examples/moteur_charge.mdl").as_slice(),
        include_bytes!("../../examples/asservissement.mdl").as_slice(),
        include_bytes!("../../examples/raide.mdl").as_slice(),
    ] {
        let m = system(source);
        let mut general = m.clone();
        // A clock cannot be represented by the constant-input linear plan.
        general["blocks"].as_array_mut().unwrap().push(json!({
            "id":"clock", "name":"clock", "type":"Clock", "params":{}
        }));
        for step in [0.01, 0.007] {
            let a = simulate(&m, 1., step, 0.).unwrap();
            let b = simulate(&general, 1., step, 0.).unwrap();
            assert_eq!(a["time"], b["time"]);
            for trace in 0..a["traces"].as_array().unwrap().len() {
                for i in 0..a["time"].as_array().unwrap().len() {
                    let delta = sample(&a, trace, i) - sample(&b, trace, i);
                    assert!(
                        delta.abs() < 1e-9,
                        "trace {trace}, sample {i}, delta {delta}"
                    );
                }
            }
        }
    }
}

#[test]
fn nonlinear_decay_stays_on_newton_path() {
    let m = json!({"solver":"stiff","blocks":[
        {"id":"x","type":"Integrator","params":{"InitialCondition":"1"}},
        {"id":"rate","type":"Fcn","params":{"Expr":"-1*u^2"}},
        {"id":"y","type":"Scope"}
    ], "links":[{"from":"x","to":"rate"},{"from":"rate","to":"x"},{"from":"x","to":"y"}]});
    let out = simulate(&m, 1., 0.001, 0.).unwrap();
    for i in 0..=1000 {
        let exact = 1. / (1. + i as f64 * 0.001);
        assert!((sample(&out, 0, i) - exact).abs() < 1e-7);
    }
}

#[test]
fn discrete_zero_pole_matches_recurrence_and_holds_between_ticks() {
    let src = include_str!("../../examples/zero_pole_discret.mdl").replace("\r\n", "\n");
    let mut m = system(&save_slx(src.as_bytes()).unwrap());
    for mode in ["fixed", "adaptive", "stiff"] {
        m["solver"] = json!(mode);
        let out = simulate(&m, 1., 0.01, 0.).unwrap();
        assert_eq!(out["traces"][0]["values"], out["traces"][1]["values"]);
        for i in 0..=100 {
            let exact = 1. - 0.8f64.powi((i / 5) as i32);
            assert!((sample(&out, 0, i) - exact).abs() < 1e-12);
        }
    }
    // Equal degrees have direct feedthrough. Inherit the base tick.
    m["blocks"][1]["params"] = json!({"Poles":"[0.5]","Zeros":"[0]","Gain":"1","SampleTime":"-1"});
    let out = simulate(&m, 0.1, 0.01, 0.).unwrap();
    assert_eq!(sample(&out, 0, 0), 1.);
    assert_eq!(sample(&out, 0, 1), 1.5);
    m["blocks"][1]["params"]["SampleTime"] = json!("0.025");
    assert!(simulate(&m, 1., 0.01, 0.).unwrap_err().contains("multiple"));
}
