use mfv_core::{diagram, simulate, Session};
use serde_json::{json, Value};

fn chain(kind: &str, params: Value) -> Value {
    json!({"blocks":[{"id":"s","name":"u","type":"Step","params":{"Time":"0"}},
        {"id":"d","name":"G","type":kind,"params":params},{"id":"out","name":"y","type":"Scope"}],
        "links":[{"from":"s","to":"d"},{"from":"d","to":"out"}]})
}
#[test]
fn delays_hold_and_reject_fractional_clocks() {
    let model = chain(
        "UnitDelay",
        json!({"InitialCondition":"-2","SampleTime":"0.2"}),
    );
    let r = simulate(&model, 0.5, 0.1, 0.).unwrap();
    assert_eq!(r["traces"][0]["values"], json!([-2., -2., 1., 1., 1., 1.]));
    assert!(simulate(&model, 1., 0.03, 0.).is_err());
    let m = chain(
        "DiscreteIntegrator",
        json!({"SampleTime":"0.2","gainval":"2"}),
    );
    assert_eq!(
        simulate(&m, 0.5, 0.1, 0.).unwrap()["traces"][0]["values"],
        json!([0., 0., 0.4, 0.4, 0.8, 0.8])
    );
    let m = chain(
        "DiscreteTransferFcn",
        json!({"SampleTime":"0.1","Numerator":"[1]","Denominator":"[1 -0.5]"}),
    );
    assert_eq!(
        simulate(&m, 0.3, 0.1, 0.).unwrap()["traces"][0]["values"],
        json!([0., 1., 1.5, 1.75])
    );
}
#[test]
fn state_space_and_filtered_pid() {
    let m = chain(
        "StateSpace",
        json!({"A":"-2","B":"1","C":"1","D":"2","X0":"1"}),
    );
    let r = simulate(&m, 1., 0.01, 0.).unwrap();
    assert!(
        (r["traces"][0]["values"][100].as_f64().unwrap() - (2.5 + 0.5 * (-2f64).exp())).abs()
            < 1e-8
    );
    let p = chain("PIDController", json!({"P":"2","I":"3","D":"0.1","N":"10"}));
    let r = simulate(&p, 1., 0.001, 0.).unwrap();
    assert!((r["traces"][0]["values"][1000].as_f64().unwrap() - 5. - (-10f64).exp()).abs() < 1e-8);
    let s = chain(
        "DiscreteStateSpace",
        json!({"A":"0.5","B":"1","C":"2","D":"1","X0":"1","SampleTime":"0.1"}),
    );
    assert_eq!(
        simulate(&s, 0.2, 0.1, 0.).unwrap()["traces"][0]["values"],
        json!([3., 4., 4.5])
    );
}
#[test]
fn two_nested_subsystems_with_feedback() {
    let m = diagram(include_bytes!("../../examples/nested.mdl")).unwrap();
    assert_eq!(m["systems"].as_array().unwrap().len(), 3);
    let r = simulate(&m["systems"][0], 1., 0.01, 0.).unwrap();
    assert_eq!(r["states"], 4);
    let u = &r["traces"][1]["values"];
    assert_eq!(u[4], 0.);
    assert_eq!(u[5], 1.2);
    assert!((u[10].as_f64().unwrap() - 1.225).abs() < 1e-12);
}
#[test]
fn frequency_and_sampled_examples() {
    let mut s = Session::default();
    let r = s.run(include_str!("../../examples/frequency.m")).unwrap();
    assert_eq!(r["plots"].as_array().unwrap().len(), 3);
    assert_eq!(r["plots"][0]["logX"], true);
    assert_eq!(r["plots"][2]["nyquist"], true);
    let r = s.run(include_str!("../../examples/sampled.m")).unwrap();
    assert_eq!(r["plots"][1]["y"].as_array().unwrap().len(), 121);
    for code in [
        "ss([1 2],1,1,1);",
        "c2d(G,0);",
        "t=step(Gd,[0 0.1]);",
        "feedback(Gd,G);",
        "bode(G,[0 1]);",
        "a=step(pid(1,1,1),t);",
    ] {
        assert!(s.run(code).is_err(), "{code}")
    }
}

#[test]
fn separate_pid_methods_and_no_scope_probe() {
    let mut m = chain(
        "DiscretePIDController",
        json!({"P":"2","I":"1","D":"0.2","N":"5","SampleTime":"0.1","IntegratorMethod":"Backward Euler","FilterMethod":"Forward Euler"}),
    );
    m["blocks"][2]["type"] = json!("Terminator");
    let r = simulate(&m, 0.2, 0.1, 0.).unwrap();
    assert_eq!(r["traces"][0]["scope"], "Sonde");
    for (i, y) in [3.1, 2.7, 2.55].iter().enumerate() {
        assert!((r["traces"][0]["values"][i].as_f64().unwrap() - y).abs() < 1e-10)
    }
    m["blocks"][1]["params"]["IntegratorMethod"] = json!("Unknown");
    assert!(simulate(&m, 0.2, 0.1, 0.).is_err());
}
fn electrical(element: &str) -> Value {
    let mut blocks = vec![
        json!({"id":"u","type":"Step","params":{"Time":"0"}}),
        json!({"id":"out","type":"Scope","name":"wave"}),
    ];
    for (id, kind) in [
        ("s", "Controlled Voltage Source"),
        ("in", "Simulink-PS Converter"),
        ("r", "Resistor"),
        ("load", element),
        ("g", "Electrical Reference"),
        ("v", "Voltage Sensor"),
        ("y", "PS-Simulink Converter"),
    ] {
        blocks.push(json!({"id":id,"name":id,"type":"Reference","params":{"SourceType":kind,"R":"2","c":"0.25","l":"1"}}));
    }
    let links: Vec<_> = [
        ("u#out:1", "in#in:1"),
        ("in#rconn:1", "s#rconn:1"),
        ("s#lconn:1", "r#lconn:1"),
        ("r#rconn:1", "load#lconn:1"),
        ("v#lconn:1", "load#lconn:1"),
        ("s#rconn:2", "g#lconn:1"),
        ("g#lconn:1", "load#rconn:1"),
        ("v#rconn:2", "g#lconn:1"),
        ("v#rconn:1", "y#lconn:1"),
        ("y#out:1", "out#in:1"),
    ]
    .into_iter()
    .map(|(from, to)| json!({"from":from,"to":to,"physical":from.contains("conn")}))
    .collect();
    json!({"blocks":blocks,"links":links})
}
#[test]
fn topology_drives_electrical_response() {
    for kind in ["Capacitor", "Inductor"] {
        let m = electrical(kind);
        let r = simulate(&m, 1., 0.001, 0.).unwrap();
        for (i, y) in r["traces"][0]["values"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let decay = (1.002f64).powi(-(i as i32));
            let exact = if kind == "Capacitor" {
                1. - decay
            } else {
                decay
            };
            assert!((y.as_f64().unwrap() - exact).abs() < 1e-10);
        }
    }
    let mut m = electrical("Capacitor");
    m["links"].as_array_mut().unwrap().remove(5);
    m["links"].as_array_mut().unwrap().remove(5);
    m["links"].as_array_mut().unwrap().remove(5);
    assert!(simulate(&m, 1., 0.01, 0.).is_err());
    assert!(simulate(&electrical("Motor"), 1., 0.01, 0.).is_err());
}

#[test]
fn explicit_rate_and_zero_offset_ports() {
    let mut m = chain("RateTransition", json!({"OutPortSampleTime":"0.2"}));
    m["blocks"][0]["type"] = json!("Clock");
    let r = simulate(&m, 0.5, 0.1, 1.).unwrap();
    assert_eq!(
        r["traces"][0]["values"],
        json!([0., 0., 0.2, 0.2, 0.4, 0.4])
    );
    m["blocks"][1]["type"] = json!("Outport");
    m["blocks"][1]["params"] = json!({"SampleTime":"[0.1,0]"});
    m["blocks"].as_array_mut().unwrap().pop();
    m["links"].as_array_mut().unwrap().pop();
    assert!(simulate(&m, 0.5, 0.1, 0.).is_ok());
    m["blocks"][1]["params"]["SampleTime"] = json!("[0.1,0.01]");
    assert!(simulate(&m, 0.5, 0.1, 0.).is_err());
}

#[test]
fn adaptive_dc_and_controlled_networks() {
    let mut m = electrical("Capacitor");
    let exact = 1. - (-2f64).exp();
    let last = |m: &Value| {
        simulate(m, 1., 0.25, 0.).unwrap()["traces"][0]["values"][4]
            .as_f64()
            .unwrap()
    };
    let fixed = last(&m);
    m["solver"] = json!("adaptive");
    assert!((last(&m) - exact).abs() < (fixed - exact).abs() / 20.);
    m["blocks"][2]["params"]["SourceType"] = json!("DC Voltage Source");
    m["blocks"][2]["params"]["v0"] = json!("2000");
    m["blocks"][2]["params"]["v0_unit"] = json!("mV");
    let links = m["links"].as_array_mut().unwrap();
    links.remove(1);
    links[4]["from"] = json!("s#rconn:1");
    assert!((last(&m) - 2. * exact).abs() < 0.003);
    m["blocks"][2]["params"]["SourceType"] = json!("DC Current Source");
    m["blocks"][2]["params"]["i0"] = json!("-0.5");
    assert!((last(&m) - 2.).abs() < 1e-8);
    let mut c = electrical("Capacitor");
    c["blocks"][2]["params"]["SourceType"] = json!("Controlled Current Source");
    assert!((last(&c) + 4.).abs() < 1e-8);
}

#[test]
fn ac_sources_in_series_network() {
    let mut m = electrical("Resistor");
    let links = m["links"].as_array_mut().unwrap();
    links.remove(1);
    links[4]["from"] = json!("s#rconn:1");
    for (kind, unit, scale) in [
        ("AC Voltage Source", "mV", 1.),
        ("AC Current Source", "mA", -4.),
    ] {
        m["blocks"][2]["params"] = json!({"SourceType":kind,"amp":"2000","amp_unit":unit,"frequency":"0.001","frequency_unit":"kHz","shift":"90","shift_unit":"deg"});
        let y = simulate(&m, 1., 0.125, 0.).unwrap();
        for (i, p) in y["traces"][0]["values"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            assert!(
                (p.as_f64().unwrap() - scale * (i as f64 * std::f64::consts::FRAC_PI_4).cos())
                    .abs()
                    < 1e-10
            );
        }
        m["blocks"][2]["params"]["frequency_unit"] = json!("rad/s");
        assert!(simulate(&m, 1., 0.125, 0.).is_err());
    }
}

#[test]
fn dynamic_bounds_preserve_port_order() {
    for (kind, expected) in [
        ("Saturation Dynamic", [0.25, 0.5, 0.75]),
        ("Dead Zone Dynamic", [-0.25, 0., 0.25]),
    ] {
        let model = json!({"blocks":[{"id":"h","type":"Constant","params":{"Value":"0.75"}},
        {"id":"u","type":"Clock"},{"id":"l","type":"Constant","params":{"Value":"0.25"}},
        {"id":"d","type":"Reference","params":{"SourceBlock":format!("simulink/Discontinuities/{kind}")}},
        {"id":"o","type":"Scope","name":"wave"}],
        "links":[{"from":"h#out:1","to":"d#in:1"},{"from":"u#out:1","to":"d#in:2"},
        {"from":"l#out:1","to":"d#in:3"},{"from":"d#out:1","to":"o#in:1"}]});
        assert_eq!(
            simulate(&model, 1., 0.5, 0.).unwrap()["traces"][0]["values"],
            json!(expected)
        );
    }
}

#[test]
fn ramp_splits_integration_at_start() {
    let mut m = chain("Integrator", json!({"InitialCondition":"-1"}));
    m["blocks"][0] = json!({"id":"s","name":"u","type":"Ramp","params":{"start":"0.25","slope":"-2","InitialOutput":"3"}});
    for dt in [0.1, 0.01] {
        let r = simulate(&m, 2., dt, 0.).unwrap();
        for (i, y) in r["traces"][0]["values"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let t = i as f64 * dt;
            let exact = -1. + 3. * t - (t - 0.25).max(0.).powi(2);
            assert!((y.as_f64().unwrap() - exact).abs() < 1e-10);
        }
    }
}
#[test]
fn converters_rescale_both_boundaries_and_validate_dimensions() {
    let mut m = electrical("Resistor");
    m["blocks"][3]["params"]["Unit"] = json!("mV");
    m["blocks"][8]["params"]["Unit"] = json!("uV");
    let r = simulate(&m, 0.1, 0.01, 0.).unwrap();
    assert!((r["traces"][0]["values"][5].as_f64().unwrap() - 500.).abs() < 1e-8);
    m["blocks"][8]["params"]["Unit"] = json!("mA");
    assert!(simulate(&m, 0.1, 0.01, 0.).is_err());
    m["blocks"][8]["params"]["Unit"] = json!("V");
    m["blocks"][3]["params"]["Unit"] = json!("hV");
    assert!(simulate(&m, 0.1, 0.01, 0.).is_err());
}
#[test]
fn spectral_and_convolution_cases_execute() {
    let mut s = Session::default();
    s.run(include_str!("../../test/parity/dsp.m")).unwrap();
    assert_eq!(s.run("disp(tiny)").unwrap()["text"], "5\t10\n13\t22\n");
    assert_eq!(s.run("disp(hilbert(7))").unwrap()["text"], "7\n");
    assert_eq!(
        s.run("disp(conv2([1 2; 3 4],[1 2;3 4],'valid'))").unwrap()["text"],
        "20\n"
    );
    for code in ["conv2(1,2,'other')", "hilbert(1,0)", "ifft([1 2],'bad')"] {
        assert!(s.run(code).is_err());
    }
}
#[test]
fn numeric_literals_preserve_parser_fallback_and_matrix_aliases() {
    let mut s = Session::default();
    let code = "a=[1, 2;3,4]; b=a; c=a*a; disp(b); disp(c); disp([2.5e-2 -3; a(2) 1+2]);";
    assert_eq!(
        s.run(code).unwrap()["text"],
        "1\t2\n3\t4\n7\t10\n15\t22\n0.025\t-3\n3\t3\n"
    );
    assert!(s.run("x=[1 2;3];").is_err());
}

#[test]
fn pulse_edges_split_steps_and_observe_right_limits() {
    let mut m = chain("Integrator", json!({}));
    m["blocks"][0] = json!({"id":"s","type":"DiscretePulseGenerator","name":"wave","params":{"PhaseDelay":"0.05","Period":"0.4","PulseWidth":"25","Amplitude":"3"}});
    for step in [0.1, 0.01] {
        let r = simulate(&m, 2., step, 0.).unwrap();
        let values = r["traces"][0]["values"].as_array().unwrap();
        assert!((values.last().unwrap().as_f64().unwrap() - 1.5).abs() < 1e-10);
    }
    m["blocks"][1]["type"] = json!("Gain");
    m["blocks"][1]["params"] = json!({"Gain":"1"});
    let r = simulate(&m, 2., 0.01, 0.).unwrap();
    for (i, v) in r["traces"][0]["values"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        assert_eq!(
            v.as_f64().unwrap(),
            if (5..15).contains(&(i % 40)) { 3. } else { 0. },
            "at {i}"
        );
    }
    m["blocks"][0]["params"] = json!({"PulseType":"Sample based","SampleTime":"0.1","PhaseDelay":"1","Period":"4","PulseWidth":"2"});
    let r = simulate(&m, 0.6, 0.1, 0.).unwrap();
    assert_eq!(
        r["traces"][0]["values"],
        json!([0., 1., 1., 0., 0., 1., 1.])
    );
    m["blocks"][0]["params"]["Period"] = json!("1.5");
    assert!(simulate(&m, 1., 0.1, 0.).is_err());
    m["blocks"][0]["params"] = json!({"Period":"1e-12"});
    assert!(simulate(&m, 1., 0.1, 0.).is_err());
}

#[test]
fn electrical_controls_are_independent_across_branches() {
    let mut m = electrical("Resistor");
    m["blocks"][0] =
        json!({"id":"u","type":"Ramp","params":{"slope":"2","start":"0.05","InitialOutput":"1"}});
    let blocks = m["blocks"].as_array_mut().unwrap();
    blocks.push(
        json!({"id":"i","type":"Reference","params":{"SourceType":"Controlled Current Source"}}),
    );
    blocks.push(json!({"id":"cin","type":"Reference","params":{"SourceType":"Simulink-PS Converter","Unit":"mA"}}));
    blocks.push(json!({"id":"pulse","type":"DiscretePulseGenerator","params":{"Period":"0.4","PulseWidth":"50","Amplitude":"250"}}));
    let links = m["links"].as_array_mut().unwrap();
    for (from, to) in [
        ("i#rconn:2", "g#lconn:1"),
        ("i#lconn:1", "load#lconn:1"),
        ("cin#rconn:1", "i#rconn:1"),
        ("pulse#out:1", "cin#in:1"),
    ] {
        links.push(json!({"from":from,"to":to,"physical":from.contains("conn")}));
    }
    for solver in ["adaptive", "fixed"] {
        m["solver"] = json!(solver);
        let r = simulate(&m, 0.8, 0.1, 0.).unwrap();
        for (i, v) in r["traces"][0]["values"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            // Both branches have 2 ohms. The load sees V/2 - I * 1 ohm.
            let expected =
                0.5 + (i as f64 * 0.1 - 0.05).max(0.) - if i % 4 < 2 { 0.25 } else { 0. };
            assert!((v.as_f64().unwrap() - expected).abs() < 1e-10);
        }
    }
}

#[test]
fn moving_windows_expire_outliers_and_preserve_dimensions() {
    let mut s = Session::default();
    let run =
        |s: &mut Session, code: &str| s.run(code).unwrap()["text"].as_str().unwrap().to_string();
    assert_eq!(
        run(&mut s, "disp(movmean([1 2 3 4],2))"),
        "1\t1.5\t2.5\t3.5\n"
    );
    assert_eq!(
        run(&mut s, "disp(movsum([1e16 1 1],2))"),
        "10000000000000000\t10000000000000000\t2\n"
    );
    assert_eq!(
        run(
            &mut s,
            "disp(movsum([1 2 3 4; 4 3 2 1],[1 0],2,'Endpoints','discard'))"
        ),
        "3\t5\t7\n7\t5\t3\n"
    );
    assert_eq!(
        run(&mut s, "disp(movmean([1 NaN 3 5],2,'omitnan'))"),
        "1\t1\t3\t4\n"
    );
    assert_eq!(run(&mut s, "disp(diff([1 4 9 16],2))"), "2\t2\n");
    for code in [
        "movsum(1,0)",
        "movmean(1,[-1 1])",
        "diff(1,1.2)",
        "movmean(1,2,3)",
    ] {
        assert!(s.run(code).is_err());
    }
}

#[test]
fn electrical_tr_bdf2_converges_and_damps_fast_modes() {
    for kind in ["Capacitor", "Inductor"] {
        let mut model = electrical(kind);
        model["solver"] = json!("stiff");
        let exact = if kind == "Capacitor" {
            1. - (-2f64).exp()
        } else {
            (-2f64).exp()
        };
        let error = |h| {
            let r = simulate(&model, 1., h, 0.).unwrap();
            assert!(r["method"].as_str().unwrap().contains("TR-BDF2"));
            (r["traces"][0]["values"]
                .as_array()
                .unwrap()
                .last()
                .unwrap()
                .as_f64()
                .unwrap()
                - exact)
                .abs()
        };
        assert!(error(0.1) > 3.8 * error(0.05));
        assert!(error(0.07) < 0.0003);
    }
    let mut m = electrical("Capacitor");
    m["solver"] = json!("stiff");
    let load = m["blocks"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|b| b["id"] == "load")
        .unwrap();
    load["params"]["c"] = json!("1e-6");
    let y = simulate(&m, 1., 0.25, 0.).unwrap();
    assert!((y["traces"][0]["values"][1].as_f64().unwrap() - 1.).abs() < 0.001);
}

#[test]
fn diode_switches_at_forward_threshold_with_leakage() {
    let mut model = electrical("Diode");
    let index = model["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .position(|b| b["id"] == "load")
        .unwrap();
    model["blocks"][index]["params"] =
        json!({"SourceType":"Diode","Vf":"600","Vf_unit":"mV","Ron":"0.25","Goff":"0.01"});
    model["blocks"][0]["params"] = json!({"Time":"0.35","Before":"-1","After":"2"});
    for mode in ["fixed", "stiff", "adaptive"] {
        model["solver"] = json!(mode);
        let y = simulate(&model, 1., 0.1, 0.).unwrap();
        for (i, v) in y["traces"][0]["values"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let expected = if i < 4 {
                -1. / 1.02
            } else {
                (2. * 0.25 + 2. * 0.6 * (1. - 0.25 * 0.01)) / 2.25
            };
            assert!(
                (v.as_f64().unwrap() - expected).abs() < 1e-10,
                "{mode} {i} {v}"
            )
        }
    }
    model["blocks"][index]["params"]["Ron"] = json!("0");
    assert!(simulate(&model, 1., 0.1, 0.).is_err());
}

#[test]
fn diode_clamps_a_charging_capacitor_after_crossing_the_knee() {
    let mut m = electrical("Capacitor");
    m["blocks"].as_array_mut().unwrap().push(json!({"id":"d","name":"d","type":"Reference","params":{"SourceType":"Diode","Vf":"0.6","Ron":"0.25","Goff":"0.01"}}));
    let links = m["links"].as_array_mut().unwrap();
    links.push(json!({"physical":true,"from":"d#lconn:1","to":"load#lconn:1"}));
    links.push(json!({"physical":true,"from":"d#rconn:1","to":"load#rconn:1"}));
    let knee = -0.25 / 0.51 * (1f64 - 0.6 * 1.02).ln();
    let clamped = (0.5 + 0.6 * (4. - 0.01)) / 4.5;
    for (mode, tol) in [("fixed", 0.001), ("adaptive", 0.001), ("stiff", 0.00005)] {
        m["solver"] = json!(mode);
        let y = simulate(&m, 0.8, 0.002, 0.).unwrap();
        for (i, v) in y["traces"][0]["values"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let t = 0.002 * i as f64;
            let expected = if t < knee {
                (1. - (-t * 0.51 / 0.25).exp()) / 1.02
            } else {
                clamped + (0.6 - clamped) * (-18. * (t - knee)).exp()
            };
            assert!(
                (v.as_f64().unwrap() - expected).abs() < tol,
                "{mode} {t} {v} {expected}"
            );
        }
    }
}

#[test]
fn diode_import_preserves_nondefault_coefficients_and_units() {
    let doc = diagram(include_bytes!("../../examples/diode.mdl")).unwrap();
    let sys = &doc["systems"][0];
    let d = sys["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["name"] == "Diode")
        .unwrap();
    assert_eq!(d["params"]["Vf_unit"], "mV");
    assert_eq!(d["params"]["Goff"], "1e-7");
    let expected = (12. * 0.25 + 1000. * 0.65 * (1. - 0.25e-7)) / 1000.25;
    let r = simulate(sys, 0.2, 0.01, 0.).unwrap();
    for y in r["traces"][0]["values"].as_array().unwrap() {
        assert!((y.as_f64().unwrap() - expected).abs() < 1e-10);
    }
}

#[test]
fn electrical_gate_controls_ideal_mosfet_polarity_and_off_leakage() {
    let doc = diagram(include_bytes!("../../examples/mosfet.mdl")).unwrap();
    let mut sys = doc["systems"][0].clone();
    let k = sys["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .position(|b| b["name"] == "Transistor N")
        .unwrap();
    for (name, sign) in [
        ("N-Channel MOSFET (Ideal)", 1.),
        ("P-Channel MOSFET (Ideal)", -1.),
    ] {
        sys["blocks"][k]["params"]["SourceType"] = json!(name);
        for solver in ["fixed", "adaptive", "stiff"] {
            sys["solver"] = json!(solver);
            let r = simulate(&sys, 1., 0.01, 0.).unwrap();
            for (i, y) in r["traces"][0]["values"]
                .as_array()
                .unwrap()
                .iter()
                .enumerate()
            {
                let gate = 5. * (std::f64::consts::TAU * i as f64 / 100.).sin();
                let expected = if sign * gate > 2.5 {
                    24. / 1002.
                } else {
                    12. / 1.0001
                };
                assert!(
                    (y.as_f64().unwrap() - expected).abs() < 1e-9,
                    "{name} {solver} {i} {y}"
                );
            }
        }
    }
    sys["blocks"][k]["params"]["Rds_on"] = json!("0");
    assert!(simulate(&sys, 1., 0.1, 0.).is_err());
}

#[test]
fn mosfet_capacitance_and_body_diode() {
    let doc = diagram(include_bytes!("../../examples/mosfet_rc.mdl")).unwrap();
    let mut sys = doc["systems"][0].clone();
    let find = |name: &str| {
        sys["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .position(|b| b["name"] == name)
            .unwrap()
    };
    let k = find("Transistor N");
    let supply = find("Alimentation");
    // Up to 50 ms the gate stays below threshold. The drain charges
    // through 1 kOhm in parallel with the off-state conductance.
    let r = simulate(&sys, 0.05, 0.0001, 0.).unwrap();
    assert_eq!(r["states"], 1);
    let g = 1.0001f64;
    let expected = 12. / g * (1. - (1. + 0.01 * g).powi(-100));
    assert!((r["traces"][0]["values"][100].as_f64().unwrap() - expected).abs() < 1e-8);
    sys["blocks"][k]["params"]["Cds"] = json!("0");
    for (name, sign) in [
        ("N-Channel MOSFET (Ideal)", -1.),
        ("P-Channel MOSFET (Ideal)", 1.),
    ] {
        sys["blocks"][k]["params"]["SourceType"] = json!(name);
        sys["blocks"][supply]["params"]["v0"] = json!((sign * 12.).to_string());
        let r = simulate(&sys, 0.01, 0.001, 0.).unwrap();
        let actual = r["traces"][0]["values"][0].as_f64().unwrap();
        assert!((actual - sign * 712. / 1001.0001).abs() < 1e-9);
    }
    sys["blocks"][k]["params"]["Cds"] = json!("-1");
    assert!(simulate(&sys, 0.01, 0.001, 0.).is_err());
}

#[test]
fn scoped_routing_respects_subsystem_boundaries() {
    let src = include_str!("../../examples/routage.mdl");
    let run = |text: &str| {
        let doc = diagram(text.as_bytes()).unwrap();
        simulate(&doc["systems"][0], 0.1, 0.01, 0.)
    };
    for mode in ["scoped", "global"] {
        assert_eq!(
            run(&src.replace("scoped", mode)).unwrap()["traces"][0]["values"][1],
            21.
        );
    }
    assert!(run(&src.replace("scoped", "local")).is_err());
    assert!(run(&src.replace("SubSystem", "SubSystem\n      TreatAsAtomicUnit \"on\"")).is_err());
    assert!(run(&src.replace("GotoTagVisibility", "Terminator"))
        .unwrap_err()
        .contains("GotoTagVisibility"));
}

#[test]
fn gated_delays_keep_their_own_clock() {
    let source = include_str!("../../examples/activation.mdl");
    let run = |m: &str| {
        let doc = diagram(m.as_bytes()).unwrap();
        simulate(&doc["systems"][0], 8., 1., 0.).unwrap()["traces"][0]["values"].clone()
    };
    assert_eq!(run(source), json!([-1., 9., 1., 1., 1., 2., 5., 5., 5.]));
    assert_eq!(
        run(&source.replace("held", "reset")),
        json!([-1., 9., 1., -1., -1., 9., 5., -1., -1.])
    );
    let canonical = source
        .replace("\r\n", "\n")
        .replace("\"activation\"", "\"MATLABFreeDiagram\"");
    let slx = mfv_core::save_slx(canonical.as_bytes()).unwrap();
    let doc = diagram(&slx).unwrap();
    assert_eq!(
        simulate(&doc["systems"][0], 8., 1., 0.).unwrap()["traces"][0]["values"],
        run(source)
    );
    let triggered = source
        .replace("EnablePort", "TriggerPort")
        .replace("enable", "trigger")
        .replace("StatesWhenEnabling", "TriggerType");
    let edge = |mode: &str| {
        run(&triggered.replace("TriggerType \"held\"", &format!("TriggerType \"{mode}\"")))
    };
    assert_eq!(edge("rising"), json!([-1., 9., 9., 9., 9., 1., 1., 1., 1.]));
    assert_eq!(
        edge("falling"),
        json!([-1., -1., -1., 9., 9., 9., 9., 3., 3.])
    );
    assert_eq!(edge("either"), json!([-1., 9., 9., 1., 1., 3., 3., 5., 5.]));
}
#[test]
fn averaged_drive_matches_coupled_analytic_solution() {
    let src = include_str!("../../examples/moteur.mdl");
    let run = |m: &str| {
        simulate(&diagram(m.as_bytes()).unwrap()["systems"][0], 2., 0.01, 0.).unwrap()["traces"][0]
            ["values"][200]
            .as_f64()
            .unwrap()
    };
    let t = 2_f64;
    let speed = 6. * (1. - (-t).exp() * (t.cos() + t.sin()));
    let current = 6. * (1. - (-t).exp() * (t.cos() - t.sin()));
    assert!((run(src) - speed).abs() < 1e-7);
    assert!((run(&src.replace("speed", "current")) - current).abs() < 1e-7);
    let reverse = src.replace("0.5", "-2");
    assert!((run(&reverse) + 2. * speed).abs() < 1e-7);
    assert_eq!(run(&reverse.replace("AveragedHBridge", "AveragedBuck")), 0.);
    assert!(simulate(&chain("DCMotor", json!({"Inertia":"0"})), 1., 0.01, 0.).is_err());
}

#[test]
fn nested_gates_sample_edges_only_when_parent_runs() {
    let src = include_str!("../../examples/cascade_active.mdl").replace("\r\n", "\n");
    let run = |bytes: &[u8]| {
        let doc = diagram(bytes).unwrap();
        simulate(&doc["systems"][0], 12., 1., 0.).unwrap()["traces"][0]["values"].clone()
    };
    // Parent runs at 0,1,2 then 6,7,8. The pulse at 4 must not latch.
    let expected = json!([-1., 9., 9., 9., 9., 9., 9., 1., 1., 1., 1., 1., 1.]);
    assert_eq!(run(src.as_bytes()), expected);
    let slx = mfv_core::save_slx(
        src.replace("cascade_active", "MATLABFreeDiagram")
            .as_bytes(),
    )
    .unwrap();
    assert_eq!(run(&slx), expected);
    let reset = src.replace(
        "StatesWhenEnabling \"held\"",
        "StatesWhenEnabling \"reset\"",
    );
    assert_eq!(
        run(reset.as_bytes()),
        json!([-1., 9., 9., 9., 9., 9., -1., 9., 9., 9., 9., 9., -1.])
    );
    // Keeping the trigger high across a pause must not create another edge.
    let constant = src.replacen("PulseWidth \"50\"", "PulseWidth \"100\"", 1);
    assert_eq!(run(constant.as_bytes())[7], 9.);
}

#[test]
fn pwm_samples_duty_once_per_period_and_holds_during_internal_steps() {
    let mut m = chain("PWMBuck", json!({"DCBus":"12","SwitchingFrequency":"10"}));
    m["blocks"][0]["params"] = json!({"Time":"0.02","Before":"0.4","After":"0.2"});
    let out = simulate(&m, 0.15, 0.01, 0.).unwrap();
    assert_eq!(
        out["traces"][0]["values"],
        json!([12., 12., 12., 12., 0., 0., 0., 0., 0., 0., 12., 12., 0., 0., 0., 0.])
    );
    assert!(simulate(&m, 0.15, 0.03, 0.).is_err());
    m["blocks"][1]["type"] = json!("PWMBridge");
    m["blocks"][0]["params"] = json!({"Time":"0","After":"0"});
    m["blocks"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"int","name":"area","type":"Integrator"}));
    m["links"][1]["to"] = json!("int");
    m["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"int","to":"out"}));
    for solver in ["adaptive", "fixed"] {
        m["solver"] = json!(solver);
        let y = simulate(&m, 0.2, 0.01, 0.).unwrap();
        let data = &y["traces"][0]["values"];
        assert!((data[5].as_f64().unwrap() - 0.6).abs() < 1e-10);
        assert!(data[20].as_f64().unwrap().abs() < 1e-10);
    }
}

#[test]
fn three_phase_drive_rejects_bad_parameters_and_cancels_common_mode() {
    let src = include_str!("../../examples/triphase.mdl");
    let run = |s: &str| {
        simulate(
            &diagram(s.as_bytes()).unwrap()["systems"][0],
            0.1,
            0.0005,
            0.,
        )
    };
    let report = run(src).unwrap();
    assert_eq!(report["states"], 4);
    let common = src.replace("BlockType Sin", "BlockType Constant");
    assert_eq!(run(&common).unwrap()["traces"][0]["values"][200], 0.);
    assert!(
        run(&src.replace("BlockType PMSM", "BlockType PMSM\n      PolePairs \"1.5\"")).is_err()
    );
    assert!(run(&src.replace("BlockType PMSM", "BlockType PMSM\n      StatorL \"0\"")).is_err());
}
