use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn events() -> Value {
    diagram(include_bytes!("../../examples/events065.mdl")).unwrap()["systems"][0].take()
}
#[test]
fn detect_all_zero_boundary_cases_and_static_dynamic_limits() {
    let source = events();
    let result = simulate(&source, 8., 0.125, 0.).unwrap();
    let levels = [
        -2., -1., 0., 1., 2., 3., 1., 0., -2., -1., 1., -3., 0., 2., -1., 0., 1.,
    ];
    let yes = |b| if b { 1. } else { 0. };
    for k in 0usize..=64 {
        let u: f64 = levels[k / 4];
        let last = levels[k.saturating_sub(1) / 4];
        let expected = [
            yes(u != last),
            yes(k == 0 || u > last),
            yes(k == 0 || u < last),
            yes(last <= 0. && u > 0.),
            yes(last < 0. && u >= 0.),
            yes(last >= 0. && u < 0.),
            yes(last > 0. && u <= 0.),
            yes(u >= 0.),
            yes(u > -1. && u <= 1.),
            yes(u >= -1. && u < if k < 32 { 2. } else { 1. }),
            if u > 2. { 0. } else { u },
            if u == 0. {
                0.
            } else {
                u * 2. + u.signum() / 2.
            },
            2. * u.powi(3) - u * u + 4.,
        ];
        for (i, y) in expected.iter().enumerate() {
            assert_eq!(
                result["traces"][i]["values"][k].as_f64(),
                Some(*y),
                "tick {k}, Y{}",
                i + 1
            );
        }
    }
}

#[test]
fn stride_is_inherited_and_edges_hold_until_the_next_sample() {
    let mut m = json!({"blocks":[
        {"id":"a","type":"Step","params":{"Before":"-1","After":"1","Time":"0.375","SampleTime":"0.5"}},
        {"id":"b","type":"DetectRisePositive"},
        {"id":"c","type":"Outport","name":"Edge"}
    ],"links":[{"from":"a#out:1","to":"b#in:1"},{"from":"b#out:1","to":"c#in:1"}]});
    let y = simulate(&m, 1.125, 0.125, 0.).unwrap();
    assert_eq!(
        y["traces"][0]["values"],
        json!([0., 0., 0., 0., 1., 1., 1., 1., 0., 0.])
    );
    m["blocks"][1]["params"] = json!({"vinit":"2"});
    assert!(simulate(&m, 1., 0.125, 0.).is_err());
    m["blocks"][1]["params"] = json!({"InputProcessing":"Columns as channels (frame based)"});
    assert!(simulate(&m, 1., 0.125, 0.).is_err());
}
#[test]
fn polynomial_and_interval_bindings_do_not_evaluate_matlab_code() {
    let mut m = events();
    let p = m["blocks"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|b| b["name"] == "Polynomial")
        .unwrap();
    p["params"]["coefs"] = json!("pol");
    m["bindings"] = json!({"Coeffs:pol":"3 0 -1"});
    let out = simulate(&m, 1., 0.125, 0.).unwrap();
    assert_eq!(out["traces"][12]["values"][0], 11.);
    m["bindings"]["Coeffs:pol"] = json!("1 system('echo') 3");
    assert!(simulate(&m, 1., 0.125, 0.).is_err());
}

fn measurements() -> Value {
    let mut m =
        diagram(include_bytes!("../../examples/joule064.mdl")).unwrap()["systems"][0].take();
    let stages = [
        ("PS Gain", json!({"gain":"-2","gain_unit":"1"})),
        ("PS Abs", json!({})),
        ("PS Bias", json!({"bias":"-50","bias_unit":"mA"})),
        (
            "PS Saturation",
            json!({"lower_limit":"0","lower_limit_unit":"A","upper_limit":"1.4","upper_limit_unit":"A"}),
        ),
    ];
    let mut source = "90#rconn:1".to_string();
    for (i, (kind, params)) in stages.into_iter().enumerate() {
        let id = format!("ps{i}");
        m["blocks"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type":kind,"id":id,"params":params}));
        m["links"]
            .as_array_mut()
            .unwrap()
            .push(json!({"physical":true,"from":source,"to":format!("{id}#lconn:1")}));
        source = format!("{id}#rconn:1");
    }
    let link = m["links"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|l| l["to"] == "99#lconn:1")
        .unwrap();
    link["from"] = json!(source);
    m
}
#[test]
fn non_loading_sensor_processing_respects_si_units_before_milliamp_conversion() {
    let out = simulate(&measurements(), 0.05, 0.00005, 0.).unwrap();
    let mut clipped = 0;
    for k in 0..=1000 {
        let value = |i: usize| out["traces"][i]["values"][k].as_f64().unwrap();
        let amp = value(19);
        assert_eq!(value(23), amp);
        let expected = (2. * amp.abs() - 0.05).clamp(0., 1.4) * 1000.;
        assert!((value(22) - expected).abs() < 1e-10);
        if expected == 1400. {
            clipped += 1;
        }
    }
    assert!(clipped > 0 && clipped < 1001);
}
#[test]
fn physical_signal_branches_reject_bad_units_loops_and_inverted_limits() {
    for (id, key, value) in [
        ("ps0", "gain_unit", "m"),
        ("ps2", "bias_unit", "V"),
        ("ps3", "upper_limit", "-1"),
    ] {
        let mut m = measurements();
        let block = m["blocks"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|b| b["id"] == id)
            .unwrap();
        block["params"][key] = json!(value);
        assert!(simulate(&m, 0.01, 0.001, 0.).is_err());
    }
    let mut m = measurements();
    m["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"physical":true,"from":"ps3#rconn:1","to":"ps0#lconn:1"}));
    assert!(simulate(&m, 0.01, 0.001, 0.).is_err());
}

#[test]
fn serialized_polyval_uses_the_same_coefficients_as_the_library_reference() {
    // SLX serializes the Polynomial library block as a primitive Polyval
    // with an upper-case Coefs field. Exercise both forms with a renamed block.
    let mdl = include_str!("../../examples/events065.mdl")
        .replace("\r\n", "\n")
        .replace(
            "BlockType Reference\n      Name \"Polynomial\"",
            "BlockType Polyval\n      Name \"P\"",
        )
        .replace("SourceBlock \"simulink/Math Operations/Polynomial\"", "")
        .replace("coefs \"[2 -1 0 4]", "Coefs \"[2 -1 0 4]");
    assert!(mdl.contains("BlockType Polyval"));
    let source = diagram(mdl.as_bytes()).unwrap()["systems"][0].take();
    let result = simulate(&source, 8., 0.125, 0.).unwrap();
    assert_eq!(
        result["traces"][12]["values"],
        simulate(&events(), 8., 0.125, 0.).unwrap()["traces"][12]["values"]
    );
}
