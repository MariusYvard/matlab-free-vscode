use mfv_core::{diagram, simulate, ssc, Session};
use serde_json::{json, Value};

fn chain(source: &str, params: Value, kind: &str, options: Value) -> Value {
    json!({"blocks":[
        {"id":"a","name":"source","type":source,"params":params},
        {"id":"b","name":"block","type":kind,"params":options},
        {"id":"c","name":"result","type":"Scope","params":{}}
    ],"links":[{"from":"a","to":"b"},{"from":"b","to":"c"}]})
}
#[test]
fn transport_history_and_backlash() {
    let mut m = chain(
        "Clock",
        json!({}),
        "TransportDelay",
        json!({"DelayTime":"0.375","InitialOutput":"-1"}),
    );
    assert_eq!(
        simulate(&m, 1., 0.25, 0.).unwrap()["traces"][0]["values"],
        json!([-1., -1., 0.125, 0.375, 0.625])
    );
    m["blocks"][1]["params"]["DelayTime"] = json!("0.125");
    assert!(simulate(&m, 1., 0.25, 0.).is_err());
    let m = chain(
        "Clock",
        json!({}),
        "Backlash",
        json!({"BacklashWidth":"0.5"}),
    );
    assert_eq!(
        simulate(&m, 1., 0.25, 0.).unwrap()["traces"][0]["values"],
        json!([0., 0., 0.25, 0.5, 0.75])
    );
}
#[test]
fn relay_holds_state_and_source_obeys_period() {
    let mut m = chain(
        "FromWorkspace",
        json!({"VariableName":"v"}),
        "Relay",
        json!({"OnSwitchValue":"2","OffSwitchValue":"0.5","OnOutputValue":"3","OffOutputValue":"0"}),
    );
    m["bindings"] = json!({"Signal:v":"0:0 0.5:2 1:0"});
    assert_eq!(
        simulate(&m, 1., 0.25, 0.).unwrap()["traces"][0]["values"],
        json!([0., 0., 3., 3., 0.])
    );
    m["blocks"][0]["params"]["SampleTime"] = json!("0.5");
    m["blocks"][1]["type"] = json!("Gain");
    m["blocks"][1]["params"] = json!({"Gain":"1"});
    assert_eq!(
        simulate(&m, 1., 0.25, 0.).unwrap()["traces"][0]["values"],
        json!([0., 0., 2., 2., 0.])
    );
    let m = chain(
        "Step",
        json!({"Time":"0.25","After":"2"}),
        "RateLimiter",
        json!({"RisingSlewLimit":"0.5"}),
    );
    assert_eq!(
        simulate(&m, 1., 0.25, 0.).unwrap()["traces"][0]["values"],
        json!([0., 0.125, 0.25, 0.375, 0.5])
    );
}
#[test]
fn named_transfer_functions_match_analytic_response() {
    let mut session = Session::default();
    session.run("G=tf(1,[1 2]);d=[1 2];n=1;").unwrap();
    let bindings = session
        .model_bindings(&["Coeffs:n".into(), "Coeffs:d".into(), "LTI:G".into()])
        .unwrap();
    for (kind, options) in [
        (
            "Reference",
            json!({"SourceBlock":"cstblocks/LTI System","sys":"G"}),
        ),
        ("TransferFcn", json!({"Denominator":"d","Numerator":"n"})),
    ] {
        let mut m = chain("Constant", json!({"Value":"1"}), kind, options);
        m["bindings"] = bindings.clone();
        let y = simulate(&m, 1., 0.01, 0.).unwrap()["traces"][0]["values"][100]
            .as_f64()
            .unwrap();
        assert!((y - (1. - (-2f64).exp()) / 2.).abs() < 1e-8)
    }
}
#[test]
fn atomic_numeric_exchange() {
    let mut s = Session::default();
    let mut sys =
        diagram(include_bytes!("../../examples/atelier.mdl")).unwrap()["systems"][0].take();
    s.run(include_str!("../../examples/atelier.m")).unwrap();
    sys["bindings"] = s
        .model_bindings(&serde_json::from_value::<Vec<String>>(sys["parameters"].clone()).unwrap())
        .unwrap();
    let mut sim = simulate(&sys, 2., 0.01, 0.).unwrap();
    sim["traces"][1]["variable"] = json!("other");
    assert!(s.import_traces(&sim).is_err());
    sim["traces"][1]["variable"] = json!("mesures");
    s.import_traces(&sim).unwrap();
    assert_eq!(s.run("disp(mesures(101,:))").unwrap()["text"], "1\t1\t4\n");
    assert!(s.import_traces(&sim).is_err());
}
#[test]
fn rounding_and_isolated_action() {
    let mut s = Session::default();
    let a = s
        .action(
            "a=round(-1.25,1);b=round(124,-1);c=round(1234,2,'significant');",
            &["a".into(), "b".into(), "c".into()],
        )
        .unwrap();
    assert_eq!(a["outputs"], json!([-1.3, 120., 1200.]));
    assert!(s.run("disp(a)").is_err());
    assert!(s.run("round(4,0,'significant')").is_err());
}
#[test]
fn two_terminal_laws_check_orientation_and_units() {
    let raw = include_str!("../../examples/Conductance.ssc");
    let r = ssc::compile(raw).unwrap();
    assert_eq!(r["value"], 4.);
    assert_eq!(r["unit"], "Ohm");
    for bad in [
        raw.replace("left.i", "right.i"),
        raw.replace("'S'", "'Ohm'"),
        raw.replace("0.25", "0"),
        raw.replace(" - ", " + "),
    ] {
        assert!(ssc::compile(&bad).is_err())
    }
    let thermal = raw
        .replace("electrical.electrical", "thermal.thermal")
        .replace(".i", ".Q")
        .replace(".v", ".T")
        .replace("'V'", "'K'")
        .replace("'A'", "'W'")
        .replace("'S'", "'W/K'");
    assert_eq!(ssc::compile(&thermal).unwrap()["unit"], "K/W");
}
