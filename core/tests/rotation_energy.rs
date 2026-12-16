use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn model() -> Value {
    let mut system =
        diagram(include_bytes!("../../examples/bilan_rotation.mdl")).unwrap()["systems"][0].take();
    system["solver"] = json!("stiff");
    system
}

fn sample(out: &Value, trace: usize, index: usize) -> f64 {
    out["traces"][trace]["values"][index].as_f64().unwrap()
}

#[test]
fn analytic_torsional_step_with_work_and_damping() {
    let output = simulate(&model(), 4., 0.002, 0.).unwrap();
    assert_eq!(output["traces"].as_array().unwrap().len(), 6);
    assert_eq!(output["traces"][0]["source"], "Vitesse (rad/s)");
    assert_eq!(output["traces"][5]["source"], "Résidu énergétique (J)");
    for i in 0..=2000 {
        let t = (i as f64 * 0.002 - 0.035).max(0.);
        // J=1, D=2, k=2, torque=4. Independent analytic step response.
        let speed = 4. * (-t).exp() * t.sin();
        let angle = 2. * (1. - (-t).exp() * (t.cos() + t.sin()));
        let kinetic = 0.5 * speed * speed;
        let elastic = angle * angle;
        let work = 4. * angle;
        let loss = work - kinetic - elastic;
        for (j, expected) in [speed, kinetic, elastic, loss, work, 0.]
            .into_iter()
            .enumerate()
        {
            let actual = sample(&output, j, i);
            assert!(
                (actual - expected).abs() < 2e-5,
                "t={t} trace={j} {actual} vs {expected}"
            );
        }
        if i > 0 {
            assert!(sample(&output, 3, i) >= sample(&output, 3, i - 1));
        }
    }
}

#[test]
fn braking_step_does_not_apply_work_before_the_event() {
    let mut system = model();
    system["blocks"][2]["params"]["InitialSpeed"] = json!("2");
    system["blocks"][7]["params"]["After"] = json!("-1");
    system["blocks"].as_array_mut().unwrap().drain(0..2);
    system["links"].as_array_mut().unwrap().drain(0..4);
    for at in [0.035, 0.04, 1.] {
        system["blocks"][5]["params"]["Time"] = json!(at.to_string());
        for solver in ["stiff", "adaptive", "fixed"] {
            system["solver"] = json!(solver);
            let output = simulate(&system, 1., 0.01, 0.).unwrap();
            for i in 0..=100 {
                let speed = 2. - (i as f64 * 0.01 - at).max(0.);
                let work = 0.5 * speed * speed - 2.;
                assert!((sample(&output, 4, i) - work).abs() < 1e-10);
                assert!(sample(&output, 5, i).abs() < 1e-10);
            }
        }
    }
}

#[test]
fn observation_preserves_the_original_speed_trace_and_exposes_integration_error() {
    let mut system = model();
    system["solver"] = json!("fixed");
    let audit = simulate(&system, 2., 0.1, 0.).unwrap();
    assert!(sample(&audit, 5, 20).abs() > 1e-3);
    system["blocks"][3]["params"]["EnergyBalance"] = json!("off");
    let plain = simulate(&system, 2., 0.1, 0.).unwrap();
    assert_eq!(plain["traces"].as_array().unwrap().len(), 1);
    assert_eq!(plain["traces"][0], audit["traces"][0]);
    system["blocks"][3]["params"]["EnergyBalance"] = json!("enabled");
    assert!(simulate(&system, 1., 0.1, 0.)
        .unwrap_err()
        .contains("EnergyBalance"));
}
