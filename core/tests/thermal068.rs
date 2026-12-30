use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn model() -> Value {
    diagram(include_bytes!("../../examples/thermal068.mdl")).unwrap()["systems"][0].take()
}

fn params<'a>(system: &'a mut Value, id: &str) -> &'a mut Value {
    &mut system["blocks"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|b| b["id"] == id)
        .unwrap()["params"]
}

// Upper / lower heater, plate, two bridge junctions, shield, measured flux.
fn sample(out: &Value, i: usize) -> [f64; 7] {
    let read = |j: usize| out["traces"][j]["values"][i].as_f64().unwrap();
    [
        read(24),
        read(25),
        read(26),
        read(31) + 273.15,
        (read(32) + 459.67) / 1.8,
        read(34),
        read(35),
    ]
}

fn verify([a, b, p, u, v, w, q]: [f64; 7], conductance: f64) {
    let return_flow = conductance * (w - v);
    for watts in [
        a - u + (v - u) / 2. + (p - u) / 2. - q,
        b - v + (u - v) / 2. + (p - v) / 4. + return_flow,
        q - return_flow - 2e-9 * (w.powi(4) - p.powi(4)),
        q - 4e-9 * (u.powi(4) - w.powi(4)),
    ] {
        assert!(watts.abs() < 1e-9, "residual {watts:e} W");
    }
    let lo = a.min(b).min(p) - 1e-9;
    let hi = a.max(b).max(p) + 1e-9;
    assert!([u, v, w].iter().all(|t| (lo..=hi).contains(t)));
}

#[test]
fn nonlinear_shield_preserves_states_and_matches_independent_solution() {
    let mut system = model();
    system["blocks"].as_array_mut().unwrap().reverse();
    system["links"].as_array_mut().unwrap().reverse();
    for block in system["blocks"].as_array_mut().unwrap() {
        block["name"] = json!(format!("component{}", block["id"].as_str().unwrap()));
    }
    let out = simulate(&system, 0.05, 0.00005, 0.).unwrap();
    assert_eq!(out["states"], 10);
    assert_eq!(out["networks"].as_array().unwrap().len(), 2);
    assert_eq!(out["traces"].as_array().unwrap().len(), 36);
    for i in 0..=1000 {
        verify(sample(&out, i), 0.8);
    }
    // test/parity/thermal068.py: DOP853 and MINPACK, with separate
    // integration intervals on either side of the 0.012525 s switch.
    for (i, temp, flux) in [
        (250, 300.18967446658274, 0.006446247026176453),
        (251, 300.2122255768852, 0.007593807476810456),
        (500, 310.10560532228754, 0.08572218089086915),
        (1000, 326.8853628639637, 0.0861757644001236),
    ] {
        let [.., w, q] = sample(&out, i);
        assert!((w - temp).abs() < 1e-4, "{i}: {w} K");
        assert!((q - flux).abs() < 1e-4, "{i}: {q} W");
    }
}

#[test]
fn removing_the_return_reduces_to_two_radiators_in_series() {
    let mut system = model();
    system["blocks"]
        .as_array_mut()
        .unwrap()
        .retain(|b| b["id"] != "161");
    system["links"].as_array_mut().unwrap().retain(|l| {
        ["from", "to"]
            .iter()
            .all(|&key| !l[key].as_str().unwrap().starts_with("161#"))
    });
    system["solver"] = json!("adaptive");
    let out = simulate(&system, 0.03, 0.0005, 0.).unwrap();
    for i in 0..=60 {
        let values = sample(&out, i);
        verify(values, 0.);
        let [_, _, p, u, _, w, q] = values;
        let weighted = (2. * u.powi(4) + p.powi(4)) / 3.;
        assert!((w - weighted.sqrt().sqrt()).abs() < 1e-9);
        assert!((q - 4e-9 / 3. * (u.powi(4) - p.powi(4))).abs() < 1e-9);
    }
}

#[test]
fn tabulated_wall_crosses_a_knot_between_radiative_junctions() {
    let mut system = model();
    *params(&mut system, "161") = json!({
        "SourceType":"Conductive Heat Transfer", "thermal_type":"Tabulated data",
        "thickness":"10", "thickness_unit":"mm", "area":"100", "area_unit":"cm^2",
        "temp_TLU":"[290 310 350]", "th_cond_TLU":"[0.65 0.75 1.15]"
    });
    let out = simulate(&system, 0.05, 0.00025, 0.).unwrap();
    let mut crossed = [false; 2];
    for i in 0..=200 {
        let values = sample(&out, i);
        let mean = (values[4] + values[5]) / 2.;
        crossed[usize::from(mean >= 310.)] = true;
        let slope = if mean < 310. { 0.005 } else { 0.01 };
        verify(values, 0.75 + slope * (mean - 310.));
    }
    assert!(crossed.into_iter().all(|seen| seen));
}

#[test]
fn invalid_radiation_and_incomplete_contacts_fail_before_export() {
    for (key, value) in [("area", "0"), ("rad_tr_coeff", "-0.1"), ("area_unit", "s")] {
        let mut system = model();
        params(&mut system, "160")[key] = json!(value);
        assert!(simulate(&system, 0.001, 0.0001, 0.).is_err(), "{key}");
    }
    let mut system = model();
    system["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["from"] != "162#rconn:1");
    assert!(simulate(&system, 0.001, 0.0001, 0.).is_err());
}

#[test]
fn equivalent_si_factor_orders_exported_by_simscape() {
    let mut system = model();
    let reference = simulate(&system, 0.001, 0.0001, 0.).unwrap();
    for unit in ["W/(K^4*m^2)", "W/(m^2*K^4)", "W/m^2/K^4"] {
        params(&mut system, "160")["rad_tr_coeff_unit"] = json!(unit);
        assert_eq!(simulate(&system, 0.001, 0.0001, 0.).unwrap(), reference);
    }
    params(&mut system, "160")["rad_tr_coeff_unit"] = json!("W/(K*m^2)");
    assert!(simulate(&system, 0.001, 0.0001, 0.).is_err());
}
