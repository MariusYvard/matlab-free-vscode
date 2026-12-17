use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn system(data: &[u8]) -> Value {
    diagram(data).unwrap()["systems"][0].take()
}

fn at(out: &Value, trace: usize, i: usize) -> f64 {
    out["traces"][trace]["values"][i].as_f64().unwrap()
}

#[test]
fn forced_feedback_matches_analytic_ramp_across_an_off_grid_start() {
    let mdl = include_str!("../../examples/asservissement_rampe.mdl").replace("\r\n", "\n");
    let mut m = system(&save_slx(mdl.as_bytes()).unwrap());
    for mode in ["fixed", "adaptive", "stiff"] {
        m["solver"] = json!(mode);
        let out = simulate(&m, 2., 0.002, 0.).unwrap();
        for i in 0..=1000 {
            let t = (0.002 * i as f64 - 0.125).max(0.);
            let e = (-t).exp();
            let pos = t - 2. + (t + 2.) * e;
            let speed = 1. - (t + 1.) * e;
            let tol = if mode == "stiff" { 5e-7 } else { 1e-10 };
            assert!((at(&out, 0, i) - pos).abs() < tol, "{mode} {i}");
            assert!((at(&out, 1, i) - speed).abs() < tol, "{mode} {i}");
        }
    }
}

#[test]
fn sine_and_bias_use_stage_times_and_do_not_enter_the_jacobian() {
    let mut m = json!({"blocks":[
        {"id":"u","type":"Sin","params":{"Frequency":"2"}},
        {"id":"v","type":"Bias","params":{"Bias":"1"}},
        {"id":"x","type":"Integrator","params":{"InitialCondition":"0"}},
        {"id":"y","type":"Scope"}],
        "links":[{"from":"u","to":"v"},{"from":"v","to":"x"},{"from":"x","to":"y"}]});
    for mode in ["fixed", "adaptive", "stiff"] {
        m["solver"] = json!(mode);
        let out = simulate(&m, 1., 0.001, 0.).unwrap();
        let mut general = m.clone();
        general["blocks"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"clock","type":"Clock","params":{}}));
        let reference = simulate(&general, 1., 0.001, 0.).unwrap();
        for i in 0..=1000 {
            let t = i as f64 * 0.001;
            let exact = t + (1. - (2. * t).cos()) / 2.;
            assert!((at(&out, 0, i) - exact).abs() < 3e-7);
            assert!((at(&out, 0, i) - at(&reference, 0, i)).abs() < 1e-10);
        }
    }
}

#[test]
fn cylinder_table_tracks_the_outer_temperature_and_exact_cooling() {
    let mut tube = system(include_bytes!("../../examples/tube_table.mdl"));
    tube["solver"] = json!("stiff");
    let report = simulate(&tube, 2., 0.001, 0.).unwrap();
    let log = std::f64::consts::LN_2;
    let weight = 2. - 1. / log;
    let g = std::f64::consts::FRAC_PI_2 / log;
    for i in 0..=2000 {
        let e = (-g * i as f64 / 10000.).exp();
        let delta = 60. * e / (1. + 1.2 * weight * (1. - e));
        let flux = g * (1. + 0.02 * weight * delta) * delta;
        assert!((at(&report, 0, i) - 20. - delta).abs() < 1e-5);
        assert!((at(&report, 2, i) - flux).abs() < 5e-5);
    }
    tube["blocks"][1]["params"]["d_in"] = json!("20");
    assert!(simulate(&tube, 2., 0.01, 0.)
        .unwrap_err()
        .contains("Diamètre"));
}

#[test]
fn reversed_tube_in_joule_model_and_thin_wall_limit() {
    let mut m = system(include_bytes!("../../examples/joule_boitier.mdl"));
    let tube = system(include_bytes!("../../examples/tube_table.mdl"));
    m["blocks"][1]["params"] = tube["blocks"][1]["params"].clone();
    m["blocks"][0]["params"]["temperature"] = json!("293.15");
    m["blocks"][2]["params"]["T"] = json!("353.15");
    m["blocks"][10]["params"]["T"] = json!("293.15");
    let log = std::f64::consts::LN_2;
    // The first wall's A terminal is on the ambient side of this model.
    let k = 0.5 + 0.6 * (1. / log - 1.);
    let expected = std::f64::consts::PI * k * 60. / log;
    let out = simulate(&m, 0.01, 0.001, 0.).unwrap();
    assert!((at(&out, 3, 0) - expected).abs() < 1e-8);
    let p = &mut m["blocks"][1]["params"];
    p["d_in"] = json!("1");
    p["d_in_unit"] = json!("m");
    p["d_out"] = json!("1.000000000001");
    p["d_out_unit"] = json!("m");
    p["L"] = json!("1e-12");
    p["L_unit"] = json!("m");
    let out = simulate(&m, 0.01, 0.001, 0.).unwrap();
    let s = (1.000000000001_f64).ln();
    let target = std::f64::consts::TAU * 1e-12 / s * 0.8 * 60.;
    assert!((at(&out, 3, 0) - target).abs() < 1e-8);
}
