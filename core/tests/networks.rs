use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn root(bytes: &[u8]) -> Value {
    diagram(bytes).unwrap()["systems"][0].take()
}
#[test]
fn multiport_routes_sum_and_difference() {
    let system = root(include_bytes!("../../examples/melangeur.mdl"));
    let r = simulate(&system, 1., 0.25, 1.).unwrap();
    assert_eq!(
        r["traces"][0]["values"],
        json!([0.25, 0.25, 1.25, 1.25, 1.25])
    );
    assert_eq!(
        r["traces"][1]["values"],
        json!([-0.25, -0.25, 0.75, 0.75, 0.75])
    );
}
#[test]
fn stiff_decay_is_stable_and_respects_the_step() {
    let s = |time: &str| {
        json!({"blocks":[
        {"id":"a","type":"Step","params":{"Time":time,"After":"1"}},
        {"id":"b","type":"TransferFcn","params":{"Numerator":"[1000]","Denominator":"[1 1000]"}},
        {"id":"c","type":"Scope","params":{}}
    ],"links":[{"from":"a","to":"b"},{"from":"b","to":"c"}],"solver":"stiff"})
    };
    let out = simulate(&s("0.2"), 1., 0.1, 0.).unwrap();
    assert_eq!(out["method"], "TR-BDF2");
    let values = out["traces"][0]["values"].as_array().unwrap();
    assert_eq!(values[2], 0.);
    assert!((values[10].as_f64().unwrap() - 1.).abs() < 1e-9);
    assert!(
        (simulate(&s("0.25"), 1., 0.1, 0.).unwrap()["traces"][0]["values"][3]
            .as_f64()
            .unwrap()
            - 1.)
            .abs()
            < 0.1
    );
}
#[test]
fn thermal_and_translational_solutions() {
    let mut system = root(include_bytes!("../../examples/thermique.mdl"));
    system["solver"] = json!("adaptive");
    let r = simulate(&system, 3., 0.01, 0.).unwrap();
    for (i, y) in r["traces"][0]["values"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let t = i as f64 * 0.01;
        assert!((y.as_f64().unwrap() - (290. + 20. * (-0.5 * t).exp())).abs() < 0.011);
    }
    system["blocks"][2]["params"]["mass_unit"] = json!("lb");
    assert!(simulate(&system, 1., 0.1, 0.).is_err());
    let mut system = root(include_bytes!("../../examples/ressort.mdl"));
    system["solver"] = json!("adaptive");
    let r = simulate(&system, 2., 0.02, 0.).unwrap();
    let w = 3f64.sqrt();
    for (i, y) in r["traces"][0]["values"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let t = i as f64 * 0.02;
        let v = (-t).exp() * ((w * t).cos() - (w * t).sin() / w);
        assert!((v - y.as_f64().unwrap()).abs() < 0.002)
    }
    system["blocks"][2]["params"]["mass"] = json!("0");
    assert!(simulate(&system, 1., 0.1, 0.).is_err());
}
#[test]
fn two_thermal_masses_conserve_energy() {
    // Replace the ambient reservoir with a second, isolated body.
    let mut system = root(include_bytes!("../../examples/thermique.mdl"));
    system["blocks"][0]["params"] =
        json!({"SourceType":"Thermal Mass","mass":"1","sp_heat":"1","T":"280"});
    let links = system["links"].as_array_mut().unwrap();
    links.remove(1);
    let mut cold = system.clone();
    cold["links"][2]["from"] = json!("1#lconn:1");
    let run = |s| simulate(s, 5., 0.02, 0.).unwrap()["traces"][0]["values"].take();
    let a = run(&system);
    let b = run(&cold);
    for i in 0..=250 {
        assert!((2. * a[i].as_f64().unwrap() + b[i].as_f64().unwrap() - 900.).abs() < 1e-7);
    }
    assert!((b[250].as_f64().unwrap() - 300.).abs() < 0.02);
}
