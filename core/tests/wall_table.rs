use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn model() -> Value {
    let mut system = diagram(include_bytes!("../../examples/conduction_table.mdl")).unwrap()
        ["systems"][0]
        .take();
    system["solver"] = json!("stiff");
    system
}

fn at(out: &Value, k: usize, i: usize) -> f64 {
    out["traces"][k]["values"][i].as_f64().unwrap()
}

#[test]
fn variable_wall_matches_exact_cooling_curve() {
    let out = simulate(&model(), 10., 0.005, 0.).unwrap();
    for i in 0..=2000 {
        let e = (-(i as f64) / 2000.).exp();
        let delta = 60. * e / (1. + 1.5 * (1. - e));
        let power = delta * (1. + 0.025 * delta);
        for (k, y) in [20. + delta, 1.8 * delta, power].into_iter().enumerate() {
            let value = at(&out, k, i);
            assert!(
                (value - y).abs() < 1e-4,
                "sample {i} trace {k}: {value} vs {y}"
            );
        }
    }
}

#[test]
fn table_knots_nearest_extrapolation_and_reverse_transfer() {
    let mut sys = model();
    let p = &mut sys["blocks"][1]["params"];
    p["temp_TLU"] = json!("[293.15 303.15 323.15]");
    p["temp_TLU_unit"] = json!("K");
    p["th_cond_TLU"] = json!("[1 3 4]");
    for (temp, want) in [(0., -20.), (40., 60.), (60., 140.), (100., 320.)] {
        sys["blocks"][2]["params"]["T"] = json!(temp.to_string());
        sys["blocks"][2]["params"]["T_unit"] = json!("degC");
        let out = simulate(&sys, 0.1, 0.01, 0.).unwrap();
        assert!((at(&out, 2, 0) - want).abs() < 1e-8);
    }
}

#[test]
fn joule_heating_reaches_exact_steady_state_through_tabulated_wall() {
    let mut m =
        diagram(include_bytes!("../../examples/joule_boitier.mdl")).unwrap()["systems"][0].take();
    // Both masses at 40 °C, no internal flow, 30 W to 20 °C air.
    m["blocks"][1]["params"] = model()["blocks"][1]["params"].take();
    m["blocks"][0]["params"]["temperature"] = json!("293.15");
    for i in [2, 10] {
        m["blocks"][i]["params"]["T"] = json!("313.15");
    }
    m["blocks"][8]["params"]["v0"] = json!("15");
    m["blocks"][9]["params"]["R"] = json!("7.5");
    m["blocks"].as_array_mut().unwrap().pop();
    m["links"].as_array_mut().unwrap().drain(2..4);
    for solver in ["adaptive", "fixed"] {
        m["solver"] = json!(solver);
        let out = simulate(&m, 2., 0.01, 0.).unwrap();
        assert!((at(&out, 0, 200) - 313.15).abs() < 1e-8);
        assert!((at(&out, 7, 200) - 60.).abs() < 1e-8);
        assert!(at(&out, 9, 200).abs() < 1e-8);
    }
}

#[test]
fn tabulated_wall_rejects_bad_geometry_or_unphysical_tables() {
    for (key, value) in [
        ("wall_geometry", "Cylindrical"),
        ("temp_TLU", "[0 0 1]"),
        ("temp_TLU", "[-280 10 20]"),
        ("temp_TLU_unit", "s"),
        ("th_cond_TLU", "[1 2]"),
        ("th_cond_TLU", "[1 2 0]"),
        ("th_cond_TLU_unit", "W/K"),
        ("area", "0"),
        ("thickness", "-1"),
    ] {
        let mut m = model();
        m["blocks"][1]["params"][key] = json!(value);
        assert!(simulate(&m, 1., 0.1, 0.).is_err(), "{key} {value}");
    }
}
