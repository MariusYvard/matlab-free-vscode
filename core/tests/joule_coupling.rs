use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn model() -> Value {
    diagram(include_bytes!("../../examples/joule_mixte.mdl")).unwrap()["systems"][0].take()
}

fn sample(out: &Value, trace: usize, n: usize) -> f64 {
    out["traces"][trace]["values"][n].as_f64().unwrap()
}

#[test]
fn heating_with_resistance_feedback_matches_the_analytic_transient() {
    let mut system = model();
    system["blocks"].as_array_mut().unwrap().pop();
    system["links"].as_array_mut().unwrap().drain(0..2);
    // Let x = T - 300 K. 100 dx/dt = 229.5 + 0.405 x - 2 x.
    let rate = 1.595 / 100.;
    let limit = 229.5 / 1.595;
    for mode in ["fixed", "adaptive"] {
        system["solver"] = json!(mode);
        let out = simulate(&system, 100., 0.1, 0.).unwrap();
        assert_eq!(out["traces"].as_array().unwrap().len(), 9);
        assert_eq!(out["traces"][0]["source"], "Température (°C)");
        for i in 0..=1000 {
            let t = i as f64 * 0.1;
            let x = limit * (1. - (-t * rate).exp());
            let integrated = limit * t - x / rate;
            let joule = 229.5 * t + 0.405 * integrated;
            let lost = 2. * integrated;
            let expected = [
                26.85 + x,
                229.5 + 0.405 * x,
                0.,
                2. * x,
                0.,
                joule,
                lost,
                100. * x,
                0.,
            ];
            for (j, expected) in expected.into_iter().enumerate() {
                let tol = if j < 5 { 5e-5 } else { 0.01 };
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
fn parallel_radiative_and_convective_equilibrium() {
    let mut system = model();
    let warming = simulate(&system, 600., 0.5, 0.).unwrap();
    assert!((sample(&warming, 1, 0) - 229.5).abs() < 1e-10);
    assert!((sample(&warming, 0, 1200) - 126.85).abs() < 0.0001);
    system["blocks"][2]["params"]["T"] = json!("400");
    // P=270 W, convection=200 W, radiation=4e-9*(400^4 - 300^4)=70 W.
    let equilibrium = simulate(&system, 20., 0.2, 0.).unwrap();
    let expected = [126.85, 270., 0., 200., 70., 5400., 5400., 0., 0.];
    for (j, value) in expected.into_iter().enumerate() {
        assert!((sample(&equilibrium, j, 100) - value).abs() < 1e-8);
    }
    // An additional parallel 2 K/W path carries 50 W. Use 80 V across 20 ohms.
    system["blocks"][8]["params"] = json!({"SourceType":"DC Voltage Source","v0":"80"});
    system["blocks"][9]["params"]["R"] = json!("20");
    system["blocks"].as_array_mut().unwrap().push(json!({
        "id":"12","type":"Reference","params":{"SourceType":"Thermal Resistance","R":"2"}
    }));
    for (from, to) in [("12#lconn:1", "1#lconn:1"), ("12#rconn:1", "3#lconn:1")] {
        system["links"]
            .as_array_mut()
            .unwrap()
            .push(json!({"from":from,"to":to,"physical":true}));
    }
    let three = simulate(&system, 20., 0.2, 0.).unwrap();
    assert!((sample(&three, 1, 100) - 320.).abs() < 1e-8);
    assert!((sample(&three, 2, 100) - 50.).abs() < 1e-8);
    assert!(sample(&three, 8, 100).abs() < 1e-8);
}

#[test]
fn sensor_conversion_and_optional_balance_preserve_the_temperature() {
    let mut system = model();
    let with = simulate(&system, 5., 0.1, 0.).unwrap();
    system["blocks"][3]["params"]["EnergyBalance"] = json!("off");
    let without = simulate(&system, 5., 0.1, 0.).unwrap();
    assert_eq!(without["traces"].as_array().unwrap().len(), 1);
    assert_eq!(with["traces"][0], without["traces"][0]);
    system["blocks"][5]["params"]["Unit"] = json!("degF");
    system["blocks"][2]["params"]["T"] = json!("80.33");
    system["blocks"][2]["params"]["T_unit"] = json!("degF");
    // The one-terminal ambient source is equivalent to an explicit reference.
    system["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["from"] != "1#rconn:1");
    let f = simulate(&system, 5., 0.1, 0.).unwrap();
    for i in 0..=50 {
        assert!((sample(&f, 0, i) - (1.8 * sample(&with, 0, i) + 32.)).abs() < 1e-8);
    }
}

#[test]
fn rejects_miswired_paths_and_nonphysical_inputs() {
    for (i, key, value) in [
        (1, "heat_tr_coeff", "0"),
        (10, "rad_tr_coeff_unit", "W/K"),
        (0, "temperature", "-274"),
        (3, "EnergyBalance", "yes"),
        (5, "AffineConversion", "off"),
        (9, "alpha", "0.1"),
    ] {
        let mut system = model();
        system["blocks"][i]["params"][key] = json!(value);
        assert!(simulate(&system, 1., 0.1, 0.).is_err(), "{key}");
    }
    let mut system = model();
    system["links"][0]["to"] = json!("4#lconn:1");
    assert!(simulate(&system, 1., 0.1, 0.)
        .unwrap_err()
        .contains("entre la masse"));
}
