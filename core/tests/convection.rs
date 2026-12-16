use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn model() -> Value {
    let mut system =
        diagram(include_bytes!("../../examples/convection.mdl")).unwrap()["systems"][0].take();
    system["solver"] = json!("stiff");
    system
}

fn at(out: &Value, trace: usize, i: usize) -> f64 {
    out["traces"][trace]["values"][i].as_f64().unwrap()
}

#[test]
fn convective_cooling_temperature_difference_and_heat_flow() {
    let output = simulate(&model(), 10., 0.01, 0.).unwrap();
    assert_eq!(output["method"], "Thermique · TR-BDF2");
    assert_eq!(output["traces"][0]["source"], "Température (°C)");
    assert_eq!(output["traces"][1]["source"], "Écart (Δ°F)");
    assert_eq!(output["traces"][2]["source"], "Flux (W)");
    let mut heat = 0.;
    for i in 0..=1000 {
        // m*cp=10 J/K, h*A=2 W/K. Temperature relaxes with a 5 s time constant.
        let decay = (-(i as f64) * 0.01 / 5.).exp();
        let expected = [20. + 60. * decay, 108. * decay, 120. * decay];
        for (trace, value) in expected.into_iter().enumerate() {
            let actual = at(&output, trace, i);
            assert!(
                (actual - value).abs() < 1e-4,
                "{i} {trace} {actual} vs {value}"
            );
        }
        if i > 0 {
            heat += 0.005 * (at(&output, 2, i - 1) + at(&output, 2, i));
        }
        assert!((heat - 10. * (80. - at(&output, 0, i))).abs() < 0.0003);
    }
}

#[test]
fn reversed_heat_flow_and_fahrenheit_offset() {
    let mut system = model();
    system["blocks"][0]["params"]["temperature"] = json!("68");
    system["blocks"][0]["params"]["temperature_unit"] = json!("degF");
    system["blocks"][2]["params"]["T"] = json!("-10");
    system["blocks"][2]["params"]["T_unit"] = json!("degC");
    system["blocks"][5]["params"]["Unit"] = json!("degF");
    system["blocks"][8]["params"]["Unit"] = json!("degC");
    system["blocks"][8]["params"]
        .as_object_mut()
        .unwrap()
        .remove("AffineConversion");
    system["blocks"][1]["params"]["thermal_type"] =
        json!("foundation.enum.constant_variable.constant");
    system["blocks"][1]["params"]["area"] = json!("100000");
    system["blocks"][1]["params"]["area_unit"] = json!("mm^2");
    system["blocks"][1]["params"]["heat_tr_coeff"] = json!("hCoeff");
    system["bindings"] = json!({"hCoeff":20});
    let output = simulate(&system, 5., 0.01, 0.).unwrap();
    assert_eq!(output["traces"][0]["source"], "Température (°F)");
    assert_eq!(output["traces"][1]["source"], "Écart (Δ°C)");
    for i in 0..=500 {
        let delta = -30. * (-(i as f64) * 0.002).exp();
        assert!((at(&output, 0, i) - (68. + delta * 1.8)).abs() < 1e-4);
        assert!((at(&output, 1, i) - delta).abs() < 1e-4);
        assert!((at(&output, 2, i) - 2. * delta).abs() < 1e-4);
    }
}

#[test]
fn incompatible_units_wrong_ports_and_unsupported_convection_are_rejected() {
    for (block, key, value, reason) in [
        (0, "temperature", "-274", "absolue"),
        (2, "T", "-460", "absolue"),
        (1, "heat_tr_coeff_unit", "W/K", "W/(K*m^2)"),
        (1, "area_unit", "m", "m^2"),
        (1, "thermal_type", "Variable", "constante"),
        (1, "heat_tr_coeff", "0", "positifs"),
        (1, "area", "-2", "positifs"),
        (5, "AffineConversion", "true", "AffineConversion"),
        (8, "AffineConversion", "on", "référence thermique"),
        (10, "Unit", "degC", "attendue"),
    ] {
        let mut sys = model();
        sys["blocks"][block]["params"][key] = json!(value);
        let error = simulate(&sys, 1., 0.1, 0.).unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
    let mut sys = model();
    sys["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"2#rconn:2","to":"4#lconn:1","physical":true}));
    assert!(simulate(&sys, 1., 0.1, 0.)
        .unwrap_err()
        .contains("deux bornes"));
}

#[test]
fn heat_extraction_cannot_cross_absolute_zero_silently() {
    let mut sys = model();
    sys["blocks"][0]["params"] = json!({"SourceType":"Heat Flow Rate Source", "heat_flow":"100"});
    sys["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"1#rconn:1","to":"4#lconn:1","physical":true}));
    // At 100 W, the 10 J/K body loses 10 K/s. The colder terminal
    // sits 50 K below the body and crosses 0 K after 30.315 seconds.
    assert!(simulate(&sys, 30., 0.1, 0.).is_ok());
    assert!(simulate(&sys, 31., 0.1, 0.)
        .unwrap_err()
        .contains("zéro absolu"));
}
