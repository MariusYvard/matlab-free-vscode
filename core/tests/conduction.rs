use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn tube() -> Value {
    let mut system =
        diagram(include_bytes!("../../examples/conduction_tube.mdl")).unwrap()["systems"][0].take();
    system["solver"] = json!("stiff");
    system
}

fn sample(report: &Value, trace: usize, n: usize) -> f64 {
    report["traces"][trace]["values"][n].as_f64().unwrap()
}

#[test]
fn tube_in_mixed_units_follows_fourier_cooling_with_a_flow_meter() {
    let mut system = tube();
    let g = std::f64::consts::FRAC_PI_2 / std::f64::consts::LN_2;
    for bound in [false, true] {
        if bound {
            system["blocks"][1]["params"]["d_in"] = json!("inside");
            system["bindings"] = json!({"inside":10});
        }
        let out = simulate(&system, 10., 0.01, 0.).unwrap();
        for i in 0..=1000 {
            let delta = 60. * (-g * i as f64 / 1000.).exp();
            for (j, value) in [20. + delta, 1.8 * delta, g * delta]
                .into_iter()
                .enumerate()
            {
                let got = sample(&out, j, i);
                assert!((got - value).abs() < 0.0001, "{i} {j} {got} vs {value}");
            }
        }
    }
}

#[test]
fn joule_case_accepts_plane_contact_and_both_cylindrical_cooling_paths() {
    let mut system =
        diagram(include_bytes!("../../examples/joule_boitier.mdl")).unwrap()["systems"][0].take();
    system["blocks"][11]["params"] = json!({
        "SourceType":"Conductive Heat Transfer","area":"100","area_unit":"cm^2",
        "thickness":"1","thickness_unit":"mm","th_cond":"10","th_cond_unit":"W/(K*m)"
    });
    for idx in [1, 12] {
        system["blocks"][idx]["params"] = tube()["blocks"][1]["params"].take();
    }
    let g = std::f64::consts::FRAC_PI_2 / std::f64::consts::LN_2;
    let out = simulate(&system, 1., 0.0005, 0.).unwrap();
    for i in 0..=2000 {
        let t = i as f64 / 2000.;
        let rise = |rate: f64| 10. * (1. - (-t * rate).exp()) / rate;
        let (mean, half_diff) = (rise(g), rise(g + 200.));
        assert!((sample(&out, 0, i) - 300. - mean - half_diff).abs() < 2e-5);
        assert!((sample(&out, 1, i) - 300. - mean + half_diff).abs() < 2e-5);
        assert!((sample(&out, 3, i) - 2. * g * mean).abs() < 1e-5);
        assert!((sample(&out, 10, i) - 200. * half_diff).abs() < 0.004);
        assert!(sample(&out, 9, i).abs() < 1e-5);
    }
}

#[test]
fn reject_reversed_diameters_nonconstant_modes_and_wrong_units() {
    for (name, value, reason) in [
        ("d_out", "1", "Diamètre"),
        ("d_out", "0.1", "Diamètre"),
        ("d_in", "-10", "Longueur"),
        ("L", "0", "Longueur"),
        ("L_unit", "s", "Unité"),
        ("th_cond", "0", "Conductivité"),
        ("th_cond_unit", "W/K", "Unité"),
        ("thermal_type", "Variable input", "constante"),
        ("thermal_type", "Tabulated data", "constante"),
        ("wall_geometry", "Spherical", "Géométrie"),
    ] {
        let mut system = tube();
        system["blocks"][1]["params"][name] = json!(value);
        let error = simulate(&system, 1., 0.01, 0.).unwrap_err();
        assert!(error.contains(reason), "{name} {error}");
    }
}
