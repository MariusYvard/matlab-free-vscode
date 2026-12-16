use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn system() -> Value {
    diagram(include_bytes!("../../examples/moteur_charge.mdl")).unwrap()["systems"][0].take()
}

// For R=L=J=K=f=1 the homogeneous response is exp(-t) times a rotation.
fn reference(t: f64) -> (f64, f64) {
    let d = (t - 0.5).max(0.);
    let a = |z: f64| 1. - (-z).exp() * (z.cos() + z.sin());
    let b = |z: f64| 1. - (-z).exp() * (z.cos() - z.sin());
    (6. * b(t) + a(d), 6. * a(t) - b(d))
}

#[test]
fn torque_step_matches_both_states_and_survives_slx() {
    let source = include_str!("../../examples/moteur_charge.mdl").replace("\r\n", "\n");
    let slx = save_slx(source.as_bytes()).unwrap();
    let mut m = diagram(&slx).unwrap()["systems"][0].take();
    for (signal, current) in [
        ("speed", false),
        ("current", true),
        ("torque", true),
        ("backEmf", false),
    ] {
        m["blocks"][2]["params"]["MotorOutput"] = json!(signal);
        // The load step falls inside an interval. The event must split RK4.
        let output = simulate(&m, 2., 0.007, 0.).unwrap();
        for (i, t) in output["time"].as_array().unwrap().iter().enumerate() {
            let (amp, speed) = reference(t.as_f64().unwrap());
            let y = output["traces"][0]["values"][i].as_f64().unwrap();
            assert!(
                (y - if current { amp } else { speed }).abs() < 1e-8,
                "{signal} at {t}"
            );
        }
    }
}

#[test]
fn static_drives_match_general_network_and_validate_connections() {
    let mut fixed = system();
    fixed["blocks"][1]["type"] = json!("Constant");
    fixed["blocks"][1]["params"] = json!({"Value":"2"});
    let mut general = system();
    general["blocks"][1]["params"]["Time"] = json!("-1");
    for mode in ["fixed", "adaptive", "stiff"] {
        fixed["solver"] = json!(mode);
        general["solver"] = json!(mode);
        let a = simulate(&fixed, 2., 0.01, 0.).unwrap();
        let b = simulate(&general, 2., 0.01, 0.).unwrap();
        assert_eq!(a, b, "{mode}");
        let y = a["traces"][0]["values"][200].as_f64().unwrap();
        let (s, c) = 2f64.sin_cos();
        let exact = 5. - (-2f64).exp() * (5. * c + 7. * s);
        assert!((y - exact).abs() < 1e-4);
    }
    fixed["links"].as_array_mut().unwrap().remove(1);
    assert!(simulate(&fixed, 1., 0.01, 0.)
        .unwrap_err()
        .contains("connectée"));
}

#[test]
fn independent_linear_bank_preserves_large_state_vectors() {
    let mut m = system();
    m["blocks"][1]["type"] = json!("Constant");
    m["blocks"][1]["params"] = json!({"Value":"0"});
    for j in 1..10 {
        let mut drive = m["blocks"][2].clone();
        drive["id"] = json!(format!("d{j}"));
        drive["name"] = json!(format!("Motor {j}"));
        m["blocks"].as_array_mut().unwrap().push(drive);
        for i in [0, 1] {
            let mut link = m["links"][i].clone();
            link["to"] = json!(format!("d{j}#in:{}", i + 1));
            m["links"].as_array_mut().unwrap().push(link);
        }
    }
    let large = simulate(&m, 2., 0.01, 0.).unwrap();
    assert_eq!(large["states"], 20);
    let single = diagram(include_bytes!("../../examples/moteur.mdl")).unwrap()["systems"][0].take();
    let small = simulate(&single, 2., 0.01, 0.).unwrap();
    assert_eq!(large["traces"][0]["values"], small["traces"][0]["values"]);
}
