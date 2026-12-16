use mfv_core::{diagram, simulate, ssc};
use serde_json::{json, Value};
use std::f64::consts::{PI, TAU};

fn rotor() -> Value {
    let mut system =
        diagram(include_bytes!("../../examples/torsion.mdl")).unwrap()["systems"][0].take();
    system["solver"] = json!("stiff");
    system
}

#[test]
fn torsional_oscillator_with_initial_speed_and_preload() {
    let mut system = rotor();
    for angle in [0., 30.] {
        system["blocks"][0]["params"]["InitialAngle"] = json!(angle.to_string());
        system["blocks"][0]["params"]["InitialAngle_unit"] = json!("deg");
        let out = simulate(&system, 2., 0.005, 0.).unwrap();
        assert_eq!(out["method"], "Rotation · TR-BDF2");
        assert_eq!(out["traces"][0]["source"], "Vitesse (rad/s)");
        let s = 3f64.sqrt();
        for (i, y) in out["traces"][0]["values"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let t = i as f64 * 0.005;
            let w = (-t).exp()
                * (TAU * (s * t).cos() - (TAU + 4. * angle * PI / 180.) * (s * t).sin() / s);
            assert!((y.as_f64().unwrap() - w).abs() < 0.0001, "{t} {y} {w}");
        }
    }
}

#[test]
fn torque_step_between_grid_points_and_angular_momentum() {
    let mut sys = rotor();
    sys["blocks"][0]["params"] = json!({"SourceType":"Ideal Torque Source"});
    sys["blocks"][1]["params"] = json!({"SourceType":"Ideal Torque Sensor"});
    sys["blocks"][2]["params"]["InitialSpeed"] = json!("0");
    sys["blocks"][6]["params"]["NumInputPorts"] = json!("2");
    sys["blocks"].as_array_mut().unwrap().extend([
        json!({"id":"8","type":"Step","params":{"Time":"0.035","After":"8"}}),
        json!({"id":"9","type":"Reference","params":{"SourceType":"Simulink-PS Converter","Unit":"N*m"}}),
        json!({"id":"10","type":"Reference","params":{"SourceType":"PS-Simulink Converter","Unit":"N*m"}})
    ]);
    let links = sys["links"].as_array_mut().unwrap();
    links.drain(0..4);
    for (from, to) in [
        ("4#lconn:1", "1#lconn:1"),
        ("1#rconn:2", "2#lconn:1"),
        ("2#rconn:2", "3#lconn:1"),
        ("9#rconn:1", "1#rconn:1"),
        ("2#rconn:1", "10#lconn:1"),
    ] {
        links.push(json!({"from":from,"to":to,"physical":true}));
    }
    links.push(json!({"from":"8#out:1","to":"9#in:1"}));
    links.push(json!({"from":"10#out:1","to":"7#in:2"}));
    let out = simulate(&sys, 1., 0.01, 0.).unwrap();
    assert_eq!(out["traces"][1]["source"], "Amortisseur (N*m)");
    for i in 0..=100 {
        let t = i as f64 * 0.01;
        let speed = out["traces"][0]["values"][i].as_f64().unwrap();
        let torque = out["traces"][1]["values"][i].as_f64().unwrap();
        assert!((2. * speed - 8. * (t - 0.035).max(0.)).abs() < 1e-10);
        assert!((torque - if t < 0.035 { 0. } else { 8. }).abs() < 1e-10);
    }
}

#[test]
fn rotation_rejects_bad_units_mixed_domains_and_conflicting_shaft_speeds() {
    for (block, key, value, reason) in [
        (0, "spr_rate", "-5", "positive"),
        (1, "D", "0", "positive"),
        (1, "SourceType", "Translational Damper", "incompatible"),
        (2, "inertia_unit", "kg", "kg*m^2"),
        (2, "InitialSpeed_unit", "m/s", "rad/s"),
        (5, "Unit", "N*m", "rad/s"),
    ] {
        let mut sys = rotor();
        sys["blocks"][block]["params"][key] = json!(value);
        let error = simulate(&sys, 1., 0.01, 0.).unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
    let mut sys = rotor();
    sys["blocks"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"8","type":"Reference","params":{"SourceType":"Inertia","inertia":"1"}}));
    sys["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"8#lconn:1","to":"3#lconn:1","physical":true}));
    assert!(simulate(&sys, 1., 0.01, 0.)
        .unwrap_err()
        .contains("Vitesses initiales incompatibles"));
}

#[test]
fn viscous_ssc_requires_a_rotational_constitutive_law() {
    let source = include_str!("../../examples/Viscous.ssc");
    let parsed = ssc::compile(source).unwrap();
    assert_eq!(parsed["kind"], "Rotational Damper");
    assert_eq!(parsed["value"], 4.);
    assert!(ssc::compile(&source.replace("rotor.t", "rotor.f")).is_err());
    assert!(ssc::compile(&source.replace("N*m/(rad/s)", "N*s/m")).is_err());
    assert!(ssc::compile(&source.replace("D * speed", "D + speed")).is_err());
}
