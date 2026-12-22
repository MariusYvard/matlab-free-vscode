use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn circuit() -> Value {
    diagram(include_bytes!("../../examples/joule060.mdl")).unwrap()["systems"][0].take()
}

fn sample(out: &Value, trace: usize, k: usize) -> f64 {
    out["traces"][trace]["values"][k].as_f64().unwrap()
}

#[test]
fn integrated_heat_capacity_matches_a_linear_current_driven_transient() {
    // At 2 A with R0 = 5 ohms, alpha = .01/K and T0 = 300 K,
    // power = 20 + .2*x, Q = x where x = T - 300 K.
    // The resistor stores 2 J/K through K_d * tc.
    let mut sys = circuit();
    sys["blocks"][0]["params"]["temperature"] = json!("300");
    sys["blocks"][7]["params"] = json!({"SourceType":"DC Current Source", "i0":"2"});
    sys["blocks"][8]["params"] = json!({
        "SourceType":"Thermal Resistor","R0":"5","T0":"300","T":"300","alpha":"0.01",
        "K_d":"200","K_d_unit":"mW/K","tc":"10000","tc_unit":"ms"
    });
    for solver in ["fixed", "adaptive"] {
        sys["solver"] = json!(solver);
        let out = simulate(&sys, 10., 0.01, 0.).unwrap();
        assert_eq!(out["states"], 1);
        assert_eq!(out["traces"].as_array().unwrap().len(), 9);
        for k in 0..=1000 {
            let t = k as f64 * 0.01;
            let x = 25. * (1. - (-0.4 * t).exp());
            let lost = 25. * t - x / 0.4;
            let work = 20. * t + 0.2 * lost;
            let expected = [300. + x, 20. + 0.2 * x, x, 0., 0., work, lost, 2. * x, 0.];
            for (j, value) in expected.into_iter().enumerate() {
                let tolerance = if j <= 4 { 1e-5 } else { 1e-4 };
                assert!(
                    (sample(&out, j, k) - value).abs() < tolerance,
                    "{solver} t={t} trace={j}"
                );
            }
        }
    }
}

#[test]
fn terminal_voltage_can_heat_or_cool_the_resistor() {
    let mut sys = circuit();
    for volts in [2., 8.] {
        sys["blocks"][7]["params"]["v0"] = json!(volts.to_string());
        let out = simulate(&sys, 0.05, 0.00005, 0.).unwrap();
        let delta = sample(&out, 0, 1000) - 300.;
        assert_eq!(delta > 0., volts == 8.);
        assert!((sample(&out, 7, 1000) - 0.01 * delta).abs() < 1e-12);
        for k in 0..=1000 {
            let t = sample(&out, 0, k);
            let power = volts * volts / (1. + 5e-5 * (t - 298.15));
            assert!((sample(&out, 1, k) - power).abs() < 1e-10);
            assert!((sample(&out, 2, k) - (t - 293.15)).abs() < 1e-10);
            assert!(sample(&out, 8, k).abs() < 3e-6);
        }
    }
}

#[test]
fn reject_ambiguous_capacity_nonphysical_units_and_invalid_wiring() {
    for (index, key, value) in [
        (8, "tc", "0"),
        (8, "K_d", "-1"),
        (8, "tc_unit", "W/K"),
        (8, "K_d_unit", "s"),
        (8, "R0", "0"),
        (8, "T0", "-1"),
        (8, "T", "-1"),
        (8, "alpha", "-1"),
        (8, "mass", "2"),
        (8, "cp", "380"),
        (1, "R", "1"),
        (1, "resistance_unit", "K"),
    ] {
        let mut sys = circuit();
        sys["blocks"][index]["params"][key] = json!(value);
        assert!(simulate(&sys, 0.01, 0.001, 0.).is_err(), "{key}");
    }
    let mut sys = circuit();
    sys["links"][4]["to"] = json!("10#rconn:1");
    assert!(simulate(&sys, 0.01, 0.001, 0.).is_err());
}
