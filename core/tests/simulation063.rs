use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn read(src: &[u8]) -> Value {
    diagram(src).unwrap()["systems"][0].take()
}
fn circuit() -> Value {
    read(include_bytes!("../../examples/joule063.mdl"))
}
fn filter() -> Value {
    read(include_bytes!("../../examples/filter063.mdl"))
}
fn sample(out: &Value, j: usize, k: usize) -> f64 {
    out["traces"][j]["values"][k].as_f64().unwrap()
}

#[test]
fn the_two_supplies_exchange_power_and_the_thermal_balance_closes() {
    let mut m = circuit();
    m["blocks"][22]["params"]["EnergyBalance"] = json!("on");
    for solver in ["fixed", "adaptive"] {
        m["solver"] = json!(solver);
        let out = simulate(&m, 0.05, 0.00005, 0.).unwrap();
        assert_eq!(out["states"], 5);
        assert_eq!(out["traces"].as_array().unwrap().len(), 29);
        for k in 0..=1000 {
            let at = |i| sample(&out, i, k);
            let (i1, i2, i3) = (at(1), at(12) * 1e-3, at(13));
            let (u1, u2, u3) = (at(8), at(14), at(15) * 1e-3);
            let v1 = if k <= 250 { 2. } else { 8. };
            let v2 = if k <= 620 { 6. } else { 3. };
            assert!((u1 + u3 - v1).abs() < 1e-12 && (u2 + u3 - v2).abs() < 1e-12);
            assert!((i1 + i2 - i3).abs() < 1e-11);
            assert!((at(24) - v1 * i1).abs() < 1e-10);
            assert!((at(25) - v2 * i2).abs() < 1e-10);
            assert!((at(26) - u1 * i1).abs() < 1e-10);
            assert!((at(27) - u2 * i2).abs() < 1e-10);
            assert!((at(28) - u3 * i3).abs() < 1e-10);
            assert!((at(16) - at(24) - at(25)).abs() < 1e-10);
            assert!((at(17) - at(2) - at(5)).abs() < 1e-10);
            let stored = 0.01 * (at(0) + at(10) + at(11) - 900.)
                + 0.02 * (at(3) - 300.)
                + 0.03 * (at(4) - 300.);
            assert!((at(22) - stored).abs() < 1e-10);
            assert!(at(23).abs() < 3.2e-6);
        }
        assert!(sample(&out, 24, 0) < 0. && sample(&out, 25, 1000) < 0.);
    }
}

#[test]
fn order_and_identical_switch_times_do_not_change_electrical_or_thermal_results() {
    let mut m = circuit();
    m["blocks"][46]["params"]["Time"] = json!("0.012525");
    let expected = simulate(&m, 0.05, 0.00005, 0.).unwrap();
    m["blocks"].as_array_mut().unwrap().reverse();
    m["links"].as_array_mut().unwrap().reverse();
    let reversed = simulate(&m, 0.05, 0.00005, 0.).unwrap();
    for i in 0..16 {
        for k in 0..=1000 {
            assert!((sample(&expected, i, k) - sample(&reversed, i, k)).abs() < 1e-8);
        }
    }
}

#[test]
fn current_drive_and_prescribed_potential_can_share_the_same_return() {
    let mut m = circuit();
    m["blocks"][48]["params"]["SourceType"] = json!("Controlled Current Source");
    m["blocks"][47]["params"]["Unit"] = json!("mA");
    let out = simulate(&m, 0.05, 0.00005, 0.).unwrap();
    for k in [0, 250, 251, 620, 621, 1000] {
        let i2 = sample(&out, 12, k) * 1e-3;
        assert!((i2 - if k <= 620 { 6. } else { 3. }).abs() < 1e-10);
        assert!((sample(&out, 1, k) + i2 - sample(&out, 13, k)).abs() < 1e-10);
    }
}

#[test]
fn shared_heater_temperatures_keep_separate_power_and_one_combined_capacity() {
    let mut m = circuit();
    m["blocks"][22]["params"]["EnergyBalance"] = json!("on");
    let separate = simulate(&m, 0.01, 0.00005, 0.).unwrap();
    assert_eq!(separate["states"], 5);
    assert!((sample(&separate, 0, 200) - sample(&separate, 10, 200)).abs() > 0.1);

    // Directly joining two H ports imposes a common temperature. There
    // is no intervening thermal resistance between these two heaters.
    m["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"5#rconn:2","to":"50#rconn:2","physical":true}));
    let shared = simulate(&m, 0.01, 0.00005, 0.).unwrap();
    assert_eq!(shared["states"], 4);
    for k in 0..=200 {
        let v = |i| sample(&shared, i, k);
        assert_eq!(v(0), v(10));
        assert!((v(26) - v(8) * v(1)).abs() < 1e-10);
        assert!((v(27) - v(14) * v(12) * 1e-3).abs() < 1e-10);
        let stored = 0.02 * (v(0) - 300.)
            + 0.01 * (v(11) - 300.)
            + 0.02 * (v(3) - 300.)
            + 0.03 * (v(4) - 300.);
        assert!((v(22) - stored).abs() < 1e-10);
        assert!(v(23).abs() < 3.2e-6);
    }
    m["blocks"][49]["params"]["T"] = json!("299");
    assert!(simulate(&m, 0.01, 0.001, 0.)
        .unwrap_err()
        .contains("initiales incompatibles"));
}

#[test]
fn malformed_sources_thermal_shorts_and_floating_loads_are_rejected() {
    let mut m = circuit();
    m["blocks"][47]["params"]["Unit"] = json!("mA");
    assert!(simulate(&m, 0.01, 0.001, 0.).is_err());
    for (a, b) in [
        ("3#lconn:1", "49#lconn:1"),
        // Short the actual thermal resistance (block 55) from common to B.
        ("51#rconn:2", "50#rconn:2"),
        ("51#lconn:1", "51#rconn:1"),
    ] {
        let mut m = circuit();
        m["links"]
            .as_array_mut()
            .unwrap()
            .push(json!({"from":a,"to":b,"physical":true}));
        assert!(simulate(&m, 0.01, 0.001, 0.).is_err());
    }
    let mut m = circuit();
    m["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["from"] != "51#rconn:1" || l["to"] != "6#lconn:1");
    assert!(simulate(&m, 0.01, 0.001, 0.).is_err());
}

#[test]
fn two_realizations_observe_their_own_reset_and_clock_after_slx_roundtrip() {
    let mdl = include_str!("../../examples/filter063.mdl").replace("\r\n", "\n");
    let slx = save_slx(mdl.as_bytes()).unwrap();
    let out = simulate(&filter(), 2., 0.01, 0.).unwrap();
    assert_eq!(out["states"], 5);
    assert_eq!(
        simulate(&read(&slx), 2., 0.01, 0.).unwrap()["traces"],
        out["traces"]
    );
    let mut x = [1., -2.];
    let mut s = [0.125, -0.25, 0.5];
    let mut held = [0.; 2];
    for k in 0..=200 {
        if k % 2 == 0 {
            if k == 42 {
                x = [1., -2.];
            }
            let u = if k < 24 { -0.5 } else { 1.75 };
            held[0] = 0.5 * u + x[0];
            x = [0.25 * u + 0.5 * held[0] + x[1], -0.125 * held[0]];
        }
        if k % 5 == 0 {
            if k == 120 {
                s = [0.125, -0.25, 0.5];
            }
            let u = if k < 50 { 0.5 } else { -1. };
            held[1] = 0.25 * u + 0.5 * s[0] + 0.125 * s[1] + 0.25 * s[2];
            s = [u, s[0], held[1]];
        }
        for (i, y) in held.iter().enumerate() {
            assert!((sample(&out, i, k) - y).abs() < 1e-12);
        }
    }
}

#[test]
fn constant_initial_state_port_and_reset_have_distinct_slots() {
    let mut m = filter();
    let expected = simulate(&m, 2., 0.01, 0.).unwrap();
    let dest = format!("{}#in:3", m["blocks"][2]["id"].as_str().unwrap());
    m["blocks"][2]["params"]["InitialStatesSource"] = json!("Input port");
    m["blocks"][2]["params"]["InitialStates"] = json!("0");
    m["blocks"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"init","type":"Constant","params":{"Value":"[1 -2]"}}));
    m["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"init#out:1","to":dest}));
    assert_eq!(
        simulate(&m, 2., 0.01, 0.).unwrap()["traces"],
        expected["traces"]
    );
    m["blocks"][8]["params"]["Value"] = json!("[1 2 3]");
    assert!(simulate(&m, 2., 0.01, 0.).is_err());
}

#[test]
fn both_structures_preserve_live_coefficients_across_a_reset() {
    for structure in ["Direct form I", "Direct form II transposed"] {
        let mut m = read(include_bytes!("../../examples/filter062.mdl"));
        let p = &mut m["blocks"][9]["params"];
        p["FilterStructure"] = json!(structure);
        let first = structure == "Direct form I";
        if first {
            p["InitialStates"] = json!("1");
            p["InitialDenominatorStates"] = json!("[0 -2]");
        }
        let out = simulate(&m, 2., 0.01, 0.).unwrap();
        let mut history = [1., 0., -2.];
        let mut x = [1., -2.];
        for k in 0..=200 {
            if k == 42 {
                history = [1., 0., -2.];
                x = [1., -2.];
            }
            let u = if k < 25 { -0.5 } else { 1.75 };
            let b = if k < 32 { 0.5 } else { 0.75 };
            let a = if k < 75 { -0.5 } else { 0.25 };
            let y = if first {
                b * u + 0.25 * history[0] - a * history[1] - 0.125 * history[2]
            } else {
                b * u + x[0]
            };
            assert!((sample(&out, 0, k) - y).abs() < 1e-12);
            history = [u, y, history[1]];
            x = [0.25 * u - a * y + x[1], -0.125 * y];
        }
    }
}
