use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn read(src: &[u8]) -> Value {
    diagram(src).unwrap()["systems"][0].take()
}
fn circuit() -> Value {
    read(include_bytes!("../../examples/joule062.mdl"))
}
fn filter() -> Value {
    read(include_bytes!("../../examples/filter062.mdl"))
}
fn sample(out: &Value, j: usize, k: usize) -> f64 {
    out["traces"][j]["values"][k].as_f64().unwrap()
}

#[test]
fn three_mass_mesh_conserves_energy_and_resolves_signed_branch_flows() {
    let mut m = circuit();
    m["blocks"][22]["params"]["EnergyBalance"] = json!("on");
    for mode in ["fixed", "adaptive"] {
        m["solver"] = json!(mode);
        m["blocks"].as_array_mut().unwrap().reverse();
        m["links"].as_array_mut().unwrap().reverse();
        let out = simulate(&m, 0.05, 0.00005, 0.).unwrap();
        assert_eq!(out["states"], 3);
        assert_eq!(out["traces"].as_array().unwrap().len(), 18);
        for k in 0..=1000 {
            let at = |j| sample(&out, j, k);
            let (body, case, sink) = (at(0), at(3), at(4));
            let v = if k <= 250 { 2. } else { 8. };
            assert!((at(2) - (case - 293.15) / 4.).abs() < 1e-10);
            assert!((at(5) - (sink - 293.15) / 2.).abs() < 1e-10);
            assert!((at(6) - (sink - case) / 3.).abs() < 1e-10);
            assert!((at(7) - (body - sink)).abs() < 1e-10);
            assert_eq!(at(8), v);
            assert!((at(9) - (body - case) / 4.).abs() < 1e-10);
            assert!((at(10) - at(8) * at(1)).abs() < 1e-10);
            assert!((at(11) - at(2) - at(5)).abs() < 1e-10);
            let stored = 0.01 * (body - 300.) + 0.02 * (case - 300.) + 0.03 * (sink - 300.);
            assert!((at(16) - stored).abs() < 1e-10);
            assert!((at(17) - stored - at(15) + at(14)).abs() < 1e-10);
            assert!(at(17).abs() < 3.2e-6);
        }
    }
}

#[test]
fn absolute_temperature_and_reversed_voltmeter_follow_component_port_ids() {
    let mut m = circuit();
    m["blocks"][28]["params"]["temperature_measure"] =
        json!("foundation.enum.MeasurementReference.absolute");
    m["blocks"][28]["params"]["InternalSimscapePortConfiguration"] =
        json!(r#"{"Left":[{"id":"A"}],"Right":[{"id":"T"}]}"#);
    m["blocks"][40]["params"]["InternalSimscapePortConfiguration"] =
        json!(r#"{"Left":[{"id":"n"}],"Right":[{"id":"V"},{"id":"p"}]}"#);
    m["blocks"][41]["params"]["Unit"] = json!("mV");
    m["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["from"] != "29#rconn:2");
    let out = simulate(&m, 0.05, 0.00005, 0.).unwrap();
    assert_eq!(sample(&out, 4, 0), 300.);
    assert_eq!(sample(&out, 8, 0), -2000.);
    assert_eq!(sample(&out, 8, 1000), -8000.);
    m["blocks"][28]["params"]["temperature_measure"] = json!("Difference");
    assert!(simulate(&m, 0.05, 0.00005, 0.).is_err());
}

#[test]
fn nonlinear_flux_probe_uses_its_own_oriented_branch() {
    let mut m = circuit();
    m["blocks"][26]["params"] =
        json!({"SourceType":"Radiative Heat Transfer","area":"1","rad_tr_coeff":"2e-9"});
    m["blocks"][27]["params"] =
        json!({"SourceType":"Convective Heat Transfer","area":"2","heat_tr_coeff":"0.25"});
    let out = simulate(&m, 0.05, 0.00005, 0.).unwrap();
    for k in [1, 250, 251, 820, 1000] {
        let case = sample(&out, 3, k);
        let sink = sample(&out, 4, k);
        assert!((sample(&out, 6, k) - 2e-9 * (sink.powi(4) - case.powi(4))).abs() < 1e-10);
        assert!((sample(&out, 5, k) - 0.5 * (sink - 293.15)).abs() < 1e-10);
    }
}

fn subdivided(n: usize) -> Value {
    // Divide the original housing into n parallel equal masses, each
    // receiving 1/n of the contact conductance and air exchange.
    let mut m = read(include_bytes!("../../examples/joule_boitier.mdl"));
    m["links"].as_array_mut().unwrap().drain(0..4);
    let sample = m["blocks"].as_array_mut().unwrap().split_off(10);
    for j in 0..n {
        let i = 11 + 3 * j;
        let mut group = sample.clone();
        group[0]["params"]["mass"] = json!((1. / n as f64).to_string());
        group[1]["params"]["R"] = json!((0.01 * n as f64).to_string());
        group[2]["params"]["R"] = json!(n.to_string());
        for (k, b) in group.iter_mut().enumerate() {
            b["id"] = json!((i + k).to_string());
        }
        m["blocks"].as_array_mut().unwrap().extend(group);
        for (a, b) in [(3, i + 1), (i + 1, i), (i, i + 2), (i + 2, 1)] {
            let side = if a == 3 || a == i { "lconn" } else { "rconn" };
            m["links"].as_array_mut().unwrap().push(json!({
                "from":format!("{a}#{side}:1"),"to":format!("{b}#lconn:1"),"physical":true
            }));
        }
    }
    m
}

#[test]
fn linear_eight_state_star_reduces_to_two_analytic_modes() {
    let out = simulate(&subdivided(7), 1., 0.0005, 0.).unwrap();
    assert_eq!(out["states"], 8);
    for k in 0..=2000 {
        let t = k as f64 * 0.0005;
        let mean = 10. * (1. - (-t).exp());
        let delta = 10. / 201. * (1. - (-201. * t).exp());
        assert!((sample(&out, 0, k) - 300. - mean - delta).abs() < 2e-5);
        assert!((sample(&out, 7, k) - 2. * mean).abs() < 1e-5);
        assert!(sample(&out, 8, k).abs() < 1e-5);
    }
    assert!(simulate(&subdivided(8), 0.01, 0.001, 0.)
        .unwrap_err()
        .contains("8 masses"));
}

#[test]
fn disconnected_islands_and_short_circuits_fail_before_integration() {
    let mut isolated = subdivided(3);
    isolated["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["to"] != "18#lconn:1" && l["from"] != "18#rconn:1");
    isolated["blocks"]
        .as_array_mut()
        .unwrap()
        .retain(|b| b["id"] != "18");
    assert!(simulate(&isolated, 0.05, 0.001, 0.)
        .unwrap_err()
        .contains("chaque masse"));
    let mut short = circuit();
    short["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"9#lconn:1","to":"24#lconn:1","physical":true}));
    assert!(simulate(&short, 0.05, 0.001, 0.)
        .unwrap_err()
        .contains("confondu"));
}

#[test]
fn mux_coefficients_change_independently_across_reset_and_slx_round_trip() {
    let src = include_str!("../../examples/filter062.mdl").replace("\r\n", "\n");
    let slx = save_slx(src.as_bytes()).unwrap();
    let mut m = filter();
    m["links"].as_array_mut().unwrap().reverse();
    let out = simulate(&m, 2., 0.005, 0.).unwrap();
    let replay = simulate(&read(&slx), 2., 0.005, 0.).unwrap();
    assert_eq!(out["traces"], replay["traces"]);
    let mut x = [1., -2.];
    for k in 0..=200 {
        if k == 42 {
            x = [1., -2.];
        }
        let u = if k < 25 { -0.5 } else { 1.75 };
        let b = if k < 32 { 0.5 } else { 0.75 };
        let a = if k < 75 { -0.5 } else { 0.25 };
        let w = u - a * x[0] - 0.125 * x[1];
        assert!((sample(&out, 0, 2 * k) - b * w - 0.25 * x[0]).abs() < 1e-12);
        if k < 200 {
            assert_eq!(sample(&out, 0, 2 * k + 1), sample(&out, 0, 2 * k));
        }
        x = [w, x[0]];
    }
    m["blocks"][3]["params"]["Value"] = json!("9");
    assert_eq!(
        out["traces"],
        simulate(&m, 2., 0.005, 0.).unwrap()["traces"]
    );
}

#[test]
fn a_single_live_polynomial_can_share_the_filter_with_a_constant_vector() {
    for (mux, value) in [(6, "[0.5 0.25]"), (7, "[1 -0.5 0.125]")] {
        let mut m = filter();
        let id = m["blocks"][mux]["id"].as_str().unwrap().to_string();
        m["blocks"][mux]["type"] = json!("Constant");
        m["blocks"][mux]["params"] = json!({"Value":value});
        let prefix = format!("{id}#");
        m["links"]
            .as_array_mut()
            .unwrap()
            .retain(|l| !l["to"].as_str().unwrap().starts_with(&prefix));
        let out = simulate(&m, 2., 0.01, 0.).unwrap();
        let mut history = [1., -2.];
        for k in 0..=200 {
            if k == 42 {
                history = [1., -2.];
            }
            let input = if k < 25 { -0.5 } else { 1.75 };
            let b0 = if mux == 6 || k < 32 { 0.5 } else { 0.75 };
            let a1 = if mux == 7 || k < 75 { -0.5 } else { 0.25 };
            let w = input - a1 * history[0] - 0.125 * history[1];
            assert!((sample(&out, 0, k) - b0 * w - 0.25 * history[0]).abs() < 1e-12);
            history = [w, history[0]];
        }
    }
}

#[test]
fn coefficient_mux_rejects_buses_incomplete_vectors_and_scalar_data_ports() {
    let mut m = filter();
    m["blocks"][6]["type"] = json!("BusCreator");
    assert!(simulate(&m, 2., 0.01, 0.).is_err());
    let mut m = filter();
    m["blocks"][6]["params"]["Inputs"] = json!("3");
    assert!(simulate(&m, 2., 0.01, 0.).is_err());
    let mut m = filter();
    let links = m["links"].as_array_mut().unwrap();
    let (a, b) = (links[5]["from"].clone(), links[6]["from"].clone());
    links[5]["from"] = b;
    links[6]["from"] = a;
    assert!(simulate(&m, 2., 0.01, 0.).is_err());
}
