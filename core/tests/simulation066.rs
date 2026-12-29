use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn signal() -> Value {
    diagram(include_bytes!("../../examples/sim066.mdl")).unwrap()["systems"][0].take()
}
fn thermal() -> Value {
    diagram(include_bytes!("../../examples/thermal_sim066.mdl")).unwrap()["systems"][0].take()
}

#[test]
fn dynamic_lanes_keep_their_own_delay_and_previous_sample() {
    let mut m = signal();
    m["links"].as_array_mut().unwrap().reverse();
    let out = simulate(&m, 4., 0.125, 0.).unwrap();
    let mut previous = [0.; 4];
    for i in 0..=32 {
        let [a, b, c, d] = [
            if i < 4 { -5. } else { 5. },
            if i < 8 { 1. } else { -3. },
            if i < 12 { -1. } else { 3. },
            if i < 16 { 7. } else { 1. },
        ];
        let u = [a, b, c, d];
        let [p, q, r, s] = previous;
        let expected = [
            2. * p - q + 3. * r - 2. * s,
            a + b + c + d,
            a * b * c * d,
            u.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            a + b,
            c + d,
        ];
        for k in 0..10 {
            let value = if k < 6 {
                expected[k]
            } else {
                u8::from(u[k - 6] != previous[k - 6]) as f64
            };
            assert_eq!(out["traces"][k]["values"][i], value, "lane {k}, tick {i}");
        }
        previous = u;
    }
}

#[test]
fn indexed_permutations_broadcast_and_width_use_wiring_not_names() {
    let mut m = json!({"blocks":[
        {"id":"a","type":"Outport","name":"read"},
        {"id":"b","type":"Selector","params":{"Indices":"[2 0 2]","IndexMode":"Zero-based"}},
        {"id":"c","type":"Gain","params":{"Gain":"[1 -1 2]"}},
        {"id":"x","type":"Step","params":{"Time":"0.25","Before":"[3 2 4]","After":"[-1 1 3]"}},
        {"id":"w","type":"Width"},{"id":"s","type":"Scope"}],
        "links":[{"from":"c","to":"a"},{"from":"b","to":"c"},{"from":"x","to":"b"},{"from":"b","to":"w"},{"from":"w","to":"s"}]});
    let out = simulate(&m, 0.5, 0.25, 0.).unwrap();
    for (j, values) in [[4., 3., 3.], [-3., 1., 1.], [8., 6., 6.], [3., 3., 3.]]
        .iter()
        .enumerate()
    {
        assert_eq!(out["traces"][j]["values"], json!(values));
    }
    m["blocks"][1]["params"]["Indices"] = json!("[2 3 2]");
    assert!(simulate(&m, 0.5, 0.25, 0.).is_err());
    m["blocks"][1]["params"]["Indices"] = json!("[2 1]");
    assert!(simulate(&m, 0.5, 0.25, 0.).is_err());
}

#[test]
fn vector_shapes_and_malformed_demux_are_not_silently_truncated() {
    for (id, key, value) in [
        ("9", "Value", "[1 2]"),
        ("14", "Outputs", "[2 3]"),
        ("14", "Outputs", "[1 -1 -1]"),
        ("6", "Multiplication", "Matrix(K*u)"),
    ] {
        let mut m = signal();
        m["blocks"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|b| b["id"] == id)
            .unwrap()["params"][key] = json!(value);
        assert!(simulate(&m, 1., 0.125, 0.).is_err(), "{id}: {value}");
    }
}

#[test]
fn two_massless_contacts_conserve_flux_and_do_not_add_state() {
    let mut m = thermal();
    m["blocks"].as_array_mut().unwrap().reverse();
    m["links"].as_array_mut().unwrap().reverse();
    for solver in ["fixed", "adaptive"] {
        m["solver"] = json!(solver);
        let y = simulate(&m, 0.025, 0.00025, 0.).unwrap();
        assert_eq!(y["states"], 10);
        assert_eq!(y["traces"].as_array().unwrap().len(), 34);
        for i in 0..=100 {
            let read = |k: usize| y["traces"][k]["values"][i].as_f64().unwrap();
            let (a, b, p) = (read(24), read(25), read(26));
            let (u, v) = (read(31) + 273.15, (read(32) + 459.67) / 1.8);
            assert!((a - u + (v - u) / 2. + (p - u) / 2.).abs() < 1e-10);
            assert!((b - v + (u - v) / 2. + (p - v) / 4.).abs() < 1e-10);
            assert!((read(33) - (u - v) * 1000.).abs() < 1e-8);
        }
    }
}

#[test]
fn massless_contacts_reject_a_dangling_end_and_nonthermal_nodes() {
    let mut m = thermal();
    m["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["to"] != "142#lconn:1");
    assert!(simulate(&m, 0.001, 0.0001, 0.).is_err());
    let mut m = thermal();
    m["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"141#rconn:1","to":"107#lconn:1","physical":true}));
    assert!(simulate(&m, 0.001, 0.0001, 0.).is_err());
}
