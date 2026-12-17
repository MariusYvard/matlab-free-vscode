use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn system(mdl: &[u8]) -> Value {
    diagram(mdl).unwrap()["systems"][0].take()
}

fn value(out: &Value, i: usize) -> f64 {
    out["traces"][0]["values"][i].as_f64().unwrap()
}

#[test]
fn nonlinear_feedback_recomputes_the_product_at_each_stage() {
    let mdl = include_str!("../../examples/croissance.mdl").replace("\r\n", "\n");
    let mut m = system(&save_slx(mdl.as_bytes()).unwrap());
    for mode in ["fixed", "adaptive", "stiff"] {
        m["solver"] = json!(mode);
        let out = simulate(&m, 2., 0.001, 0.).unwrap();
        for i in 0..=2000 {
            let expected = 1. / (1. + 7. * (-0.002 * i as f64).exp());
            let tolerance = if mode == "stiff" { 2e-8 } else { 1e-10 };
            assert!((value(&out, i) - expected).abs() < tolerance, "{mode} {i}");
        }
    }
}

#[test]
fn electrothermal_solution_matches_an_independent_integral_and_si_conversions() {
    let mut m = system(include_bytes!("../../examples/joule_variable.mdl"));
    let reference = simulate(&m, 2., 0.001, 0.).unwrap();
    // dT/dt = 10/(1+T/40) - T/4, where T denotes the rise above ambient.
    // The following primitive of dt/dT uses the two roots of T²+40T-1600.
    let (a, b) = (20. * (5f64.sqrt() - 1.), -20. * (5f64.sqrt() + 1.));
    for i in 0..=2000 {
        let u = value(&reference, i) - 290.;
        let t = -4. * ((a + 40.) * (-u / a).ln_1p() - (b + 40.) * (-u / b).ln_1p()) / (a - b);
        assert!((t - i as f64 * 0.001).abs() < 2e-8);
    }
    let p = &mut m["blocks"][2]["params"];
    p["mass"] = json!("2000");
    p["mass_unit"] = json!("g");
    p["sp_heat"] = json!("0.001");
    p["sp_heat_unit"] = json!("kJ/(kg*K)");
    assert_eq!(reference, simulate(&m, 2., 0.001, 0.).unwrap());
    m["blocks"][2]["params"]["mass_unit"] = json!("lb");
    assert!(simulate(&m, 2., 0.001, 0.).is_err());
}

#[test]
fn heat_capacity_units_are_shared_by_thermal_and_joule_networks() {
    let mut m = system(include_bytes!("../../examples/tube_table.mdl"));
    m["solver"] = json!("stiff");
    let reference = simulate(&m, 0.2, 0.01, 0.).unwrap();
    let p = &mut m["blocks"][2]["params"];
    p["mass"] = json!("1000000");
    p["mass_unit"] = json!("mg");
    p["sp_heat"] = json!("0.01");
    p["sp_heat_unit"] = json!("J/(g*K)");
    assert_eq!(reference, simulate(&m, 0.2, 0.01, 0.).unwrap());
    m["blocks"][2]["params"]["sp_heat"] = json!("0");
    assert!(simulate(&m, 0.2, 0.01, 0.).is_err());
}

#[test]
fn one_input_scalar_product_preserves_the_signal() {
    let m = json!({"blocks":[
        {"id":"a","type":"Constant","params":{"Value":"-7"}},
        {"id":"p","type":"Product","params":{"Inputs":"1"}},
        {"id":"y","type":"Scope"}],
        "links":[{"from":"a","to":"p"},{"from":"p","to":"y"}]});
    assert_eq!(value(&simulate(&m, 1., 0.1, 0.).unwrap(), 0), -7.);
}
