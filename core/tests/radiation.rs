use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn model() -> Value {
    let mut system =
        diagram(include_bytes!("../../examples/rayonnement.mdl")).unwrap()["systems"][0].take();
    system["solver"] = json!("stiff");
    system
}

fn at(out: &Value, trace: usize, i: usize) -> f64 {
    out["traces"][trace]["values"][i].as_f64().unwrap()
}

#[test]
fn analytic_cooling_to_zero_kelvin() {
    // dT/dt = -k*A*T^4/C. Therefore 1/T^3 is affine in time.
    for (solver, tolerance) in [("stiff", 1e-5), ("adaptive", 0.05), ("fixed", 0.05)] {
        let mut sys = model();
        sys["solver"] = json!(solver);
        let out = simulate(&sys, 10., 0.01, 0.).unwrap();
        assert_eq!(out["traces"][0]["source"], "Température (K)");
        assert_eq!(out["traces"][1]["source"], "Flux (W)");
        for i in 0..=1000 {
            let t = i as f64 * 0.01;
            let exact = 400. / (1. + 0.0768 * t).cbrt();
            let temp = at(&out, 0, i);
            let heat = at(&out, 1, i);
            assert!(
                (temp - exact).abs() < tolerance,
                "{solver} {t}: {temp} vs {exact}"
            );
            assert!((heat - 4e-9 * temp.powi(4)).abs() < 1e-8);
        }
    }
}

#[test]
fn two_bodies_exchange_equal_and_opposite_heat() {
    let mut sys = model();
    sys["blocks"][0]["params"] =
        json!({"SourceType":"Thermal Mass","mass":"0.2","sp_heat":"100","T":"300"});
    let hot = simulate(&sys, 10., 0.02, 0.).unwrap();
    sys["links"][3]["from"] = json!("1#lconn:1");
    let cold = simulate(&sys, 10., 0.02, 0.).unwrap();
    for i in 0..=500 {
        let a = at(&hot, 0, i);
        let b = at(&cold, 0, i);
        assert!((10. * a + 20. * b - 10000.).abs() < 1e-7);
        assert!((at(&hot, 1, i) - 4e-9 * (a.powi(4) - b.powi(4))).abs() < 1e-8);
        assert!(a >= b && b >= 300. - 1e-8);
    }
}

#[test]
fn reversed_flow_equilibrium_and_parallel_paths() {
    let mut sys = model();
    sys["blocks"][1]["params"]["rad_tr_coeff"] = json!("kRad");
    sys["bindings"] = json!({"kRad":4e-8});
    sys["blocks"][0]["params"]["temperature"] = json!("400");
    let steady = simulate(&sys, 1., 0.1, 0.).unwrap();
    assert!((at(&steady, 0, 10) - 400.).abs() < 1e-9);
    assert!(at(&steady, 1, 10).abs() < 1e-9);
    sys["blocks"][0]["params"]["temperature"] = json!("500");
    let mut extra = sys["blocks"][1].clone();
    extra["id"] = json!("12");
    sys["blocks"].as_array_mut().unwrap().push(extra);
    for (from, to) in [("3#lconn:1", "12#lconn:1"), ("12#rconn:1", "10#lconn:1")] {
        sys["links"]
            .as_array_mut()
            .unwrap()
            .push(json!({"from":from,"to":to,"physical":true}));
    }
    let warm = simulate(&sys, 1., 0.01, 0.).unwrap();
    for i in 0..=100 {
        let a = at(&warm, 0, i);
        let q = at(&warm, 1, i);
        assert!(q < 0. && (q - 8e-9 * (a.powi(4) - 500f64.powi(4))).abs() < 1e-8);
    }
}

#[test]
fn algebraic_temperature_with_imposed_power() {
    let mut sys = model();
    sys["blocks"][0]["params"]["temperature"] = json!("300");
    sys["blocks"][2]["params"] = json!({"SourceType":"Heat Flow Rate Source","heat_flow":"-50"});
    sys["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"3#rconn:1","to":"4#lconn:1","physical":true}));
    let steady = simulate(&sys, 1., 0.1, 0.).unwrap();
    let expected = (300f64.powi(4) + 50. / 4e-9).sqrt().sqrt();
    assert!((at(&steady, 0, 0) - expected).abs() < 1e-8);
    assert!((at(&steady, 1, 10) - 50.).abs() < 1e-8);
}

#[test]
fn rejects_dimensionally_invalid_or_unbounded_radiation() {
    for (key, value) in [
        ("area", "0"),
        ("rad_tr_coeff", "-1"),
        ("rad_tr_coeff_unit", "W/K"),
        ("rad_tr_coeff", "1e308"),
    ] {
        let mut sys = model();
        sys["blocks"][1]["params"][key] = json!(value);
        assert!(simulate(&sys, 1., 0.1, 0.).is_err(), "{key} {value}");
    }
}
