use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn model() -> Value {
    diagram(include_bytes!("../../examples/joule_boitier.mdl")).unwrap()["systems"][0].take()
}

fn sample(out: &Value, trace: usize, n: usize) -> f64 {
    out["traces"][trace]["values"][n].as_f64().unwrap()
}

#[test]
fn two_time_scales_and_energy_match_the_decoupled_modes() {
    let mut system = model();
    for mode in ["fixed", "adaptive"] {
        system["solver"] = json!(mode);
        let out = simulate(&system, 2., 0.0005, 0.).unwrap();
        assert_eq!(out["states"], 2);
        assert_eq!(out["time"].as_array().unwrap().len(), 4001);
        assert_eq!(out["traces"].as_array().unwrap().len(), 11);
        assert_eq!(out["traces"][1]["source"], "Boîtier (K)");
        for i in 0..=4000 {
            let t = i as f64 * 0.0005;
            // Half-sum and half-difference of the temperature rises.
            let y = 10. * (1. - (-t).exp());
            let z = 10. / 201. * (1. - (-201. * t).exp());
            let expected = [
                300. + y + z,
                300. + y - z,
                20.,
                2. * y,
                0.,
                0.,
                20. * t,
                20. * t - 2. * y,
                2. * y,
                0.,
                200. * z,
            ];
            for (j, expected) in expected.into_iter().enumerate() {
                let tol = match j {
                    0 | 1 => 2e-5,
                    10 => 0.004,
                    _ => 1e-5,
                };
                let actual = sample(&out, j, i);
                assert!(
                    (actual - expected).abs() < tol,
                    "{mode} t={t} trace={j}, {actual} vs {expected}"
                );
            }
        }
    }
}

#[test]
fn coarse_stiff_steps_damp_the_fast_mode() {
    let out = simulate(&model(), 5., 0.1, 0.).unwrap();
    // Each output step spans 20.1 time constants of the fast mode.
    let mean = 310. - 10. * (-5_f64).exp();
    assert!((sample(&out, 0, 50) - mean - 10. / 201.).abs() < 0.001);
    assert!((sample(&out, 1, 50) - mean + 10. / 201.).abs() < 0.001);
    assert!((sample(&out, 10, 50) - 2000. / 201.).abs() < 1e-6);
}

#[test]
fn hot_housing_releases_heat_into_the_body_and_only_the_body_cools_to_air() {
    let mut system = model();
    system["blocks"].as_array_mut().unwrap().pop();
    system["links"].as_array_mut().unwrap().drain(2..4);
    system["blocks"][8]["params"]["v0"] = json!("0");
    system["blocks"][10]["params"]["T"] = json!("310");
    system["blocks"][10]["params"]["mass"] = json!("3");
    system["blocks"][11]["params"]["R"] = json!("1");
    system["blocks"].as_array_mut().unwrap().reverse();
    let out = simulate(&system, 1., 0.001, 0.).unwrap();
    assert_eq!(sample(&out, 10, 0), -10.);
    assert_eq!(sample(&out, 3, 0), 0.);
    for i in 1..=1000 {
        let a = sample(&out, 0, i);
        let b = sample(&out, 1, i);
        assert!(300. < a && a < b && b < 310.);
        assert!((sample(&out, 8, i) - (a - 300.) - 3. * (b - 310.)).abs() < 1e-10);
        assert!(sample(&out, 9, i).abs() < 2e-6);
    }
}

#[test]
fn only_the_housing_cools_with_internal_radiation_and_ambient_convection() {
    let mut system = model();
    system["blocks"][2]["params"]["T"] = json!("400");
    system["blocks"][10]["params"]["T"] = json!("350");
    system["blocks"][11]["params"] = json!({
        "SourceType":"Radiative Heat Transfer","area":"1","rad_tr_coeff":"1e-9"
    });
    system["blocks"][12]["params"] = json!({
        "SourceType":"Convective Heat Transfer","area":"1","heat_tr_coeff":"0.4"
    });
    system["blocks"].as_array_mut().unwrap().remove(1);
    system["links"].as_array_mut().unwrap().retain(|l| {
        !l["from"].as_str().unwrap().starts_with("2#")
            && !l["to"].as_str().unwrap().starts_with("2#")
    });
    let out = simulate(&system, 1., 0.001, 0.).unwrap();
    assert!((sample(&out, 10, 0) - 1e-9 * (400_f64.powi(4) - 350_f64.powi(4))).abs() < 1e-10);
    assert_eq!(sample(&out, 4, 0), 20.);
    assert_eq!(sample(&out, 5, 0), 0.);
    assert!(sample(&out, 9, 1000).abs() < 1e-6);
}

#[test]
fn both_temperatures_follow_the_converter_without_the_optional_balance() {
    let mut system = model();
    system["blocks"][3]["params"]["EnergyBalance"] = json!("off");
    system["blocks"][5]["params"]["Unit"] = json!("degC");
    system["blocks"][5]["params"]["AffineConversion"] = json!("on");
    let out = simulate(&system, 1., 0.1, 0.).unwrap();
    assert_eq!(out["traces"].as_array().unwrap().len(), 2);
    for j in 0..=1 {
        assert!((sample(&out, j, 0) - 26.85).abs() < 1e-10);
    }
}

#[test]
fn rejects_disconnected_shorted_and_unphysical_housing() {
    for (key, value) in [("mass", "0"), ("sp_heat", "-1"), ("T", "-1")] {
        let mut system = model();
        system["blocks"][10]["params"][key] = json!(value);
        assert!(simulate(&system, 1., 0.1, 0.).is_err(), "{key}");
    }
    let mut system = model();
    system["links"][0]["from"] = json!("1#lconn:1");
    assert!(simulate(&system, 1., 0.1, 0.)
        .unwrap_err()
        .contains("les deux masses"));
    let mut system = model();
    system["links"].as_array_mut().unwrap().push(json!({
        "from":"3#lconn:1", "to":"11#lconn:1", "physical":true
    }));
    assert!(simulate(&system, 1., 0.1, 0.)
        .unwrap_err()
        .contains("confondu"));
}
