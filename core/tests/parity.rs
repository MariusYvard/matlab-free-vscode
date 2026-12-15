use mfv_core::{simulate, Session};
use serde_json::{json, Value};

fn chain(source: &str, params: Value, kind: &str, options: Value) -> Value {
    json!({"blocks":[
        {"id":"a","name":"source","type":source,"params":params},
        {"id":"b","name":"block","type":kind,"params":options},
        {"id":"c","name":"result","type":"Scope","params":{}}
    ],"links":[{"from":"a","to":"b"},{"from":"b","to":"c"}]})
}
#[test]
fn filter_lanes_and_streaming() {
    let mut s = Session::default();
    let result = s
        .run("[y,z]=filter([2 1],[2 -1],[1 2; 3 4],[],2);disp(y);disp(z);")
        .unwrap();
    assert_eq!(result["text"], "1\t3\n3\t7\n2.5\t5.5\n");
    assert_eq!(
        s.run("[a,b]=filter([1 1],1,[1 2 3]);disp(filter([1 1],1,[4 5],b))")
            .unwrap()["text"],
        "7\t9\n"
    );
    assert!(s.run("filter(1,[1 1],[1 2;3 4],[1;2],2)").is_err());
    assert!(s.run("filter(1,[0 1],1)").is_err());
    assert!(s.run("filter(1,1,[1 2],[],3)").is_err());
    assert_eq!(
        s.run("disp(real(filter([1 1i],1,[1i 3])))").unwrap()["text"],
        "0\t2\n"
    );
}
#[test]
fn matrices_and_initial_states() {
    let mut s = Session::default();
    s.run("A=[0 1;-1 0]; B=[0;1]; C=[1 0]; x0=[1;0];").unwrap();
    let mut m = chain(
        "Constant",
        json!({"Value":"0"}),
        "StateSpace",
        json!({"A":"A","B":"B","C":"C","D":"0","InitialCondition":"x0"}),
    );
    m["bindings"] = s
        .model_bindings(&[
            "Matrix:A".into(),
            "Matrix:B".into(),
            "Matrix:C".into(),
            "Matrix:x0".into(),
        ])
        .unwrap();
    let result = simulate(&m, 1., 0.01, 0.).unwrap();
    assert!((result["traces"][0]["values"][100].as_f64().unwrap() - 1f64.cos()).abs() < 1e-8);
    m["bindings"]["Matrix:x0"] = json!("1;2;3");
    assert!(simulate(&m, 1., 0.01, 0.).is_err());
}
#[test]
fn external_initial_value_and_saturation_release() {
    let mut m = chain(
        "Step",
        json!({"Before":"1","After":"-1","Time":"0.5"}),
        "Integrator",
        json!({"LimitOutput":"on","LowerSaturationLimit":"0","UpperSaturationLimit":"1","InitialConditionSource":"external"}),
    );
    m["blocks"]
        .as_array_mut()
        .unwrap()
        .push(json!({"type":"Constant","id":"d","name":"IC","params":{"Value":"0.75"}}));
    m["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"d","to":"b#in:2"}));
    for solver in ["fixed", "adaptive", "stiff"] {
        m["solver"] = json!(solver);
        let y = simulate(&m, 1., 0.25, 1.).unwrap();
        for (i, want) in [0.75, 1., 1., 0.75, 0.5].iter().enumerate() {
            assert!((y["traces"][0]["values"][i].as_f64().unwrap() - want).abs() < 1e-7)
        }
    }
    m["links"][2]["from"] = json!("b");
    assert!(simulate(&m, 1., 0.25, 0.).is_err());
}
#[test]
fn periodic_workspace_log_and_sampled_first_order_hold() {
    let mut m = chain(
        "FromWorkspace",
        json!({"VariableName":"u","SampleTime":"0.5"}),
        "FirstOrderHold",
        json!({"InitialOutput":"-2"}),
    );
    m["bindings"] = json!({"Signal:u":"0:0 1:2"});
    let y = simulate(&m, 1., 0.25, 0.).unwrap();
    assert_eq!(y["traces"][0]["values"], json!([-2., 0., 0., 1.5, 2.]));
    m["blocks"][2] = json!({"id":"c","type":"ToWorkspace","name":"log","params":{"VariableName":"saved","SampleTime":"0.5","Decimation":"2"}});
    let report = simulate(&m, 1.1, 0.25, 0.).unwrap();
    let mut s = Session::default();
    s.import_traces(&report).unwrap();
    assert_eq!(s.run("disp(saved)").unwrap()["text"], "0\t-2\n1\t2\n");
}
#[test]
fn continuous_pi_clamping() {
    let m = chain(
        "Step",
        json!({"Before":"2","After":"0","Time":"0.5"}),
        "PIDController",
        json!({"Controller":"PI","P":"1","I":"2","LimitOutput":"on","UpperSaturationLimit":"1","LowerSaturationLimit":"-1","AntiWindupMode":"clamping"}),
    );
    assert_eq!(
        simulate(&m, 1., 0.25, 0.).unwrap()["traces"][0]["values"],
        json!([1., 1., 0., 0., 0.])
    );
}
#[test]
fn quotients_and_waveforms() {
    let mut m = chain(
        "SignalGenerator",
        json!({"Frequency":"1","Units":"Hertz","WaveForm":"square"}),
        "Reference",
        json!({"SourceBlock":"cstblocks/LTI System","sys":"G / H"}),
    );
    m["bindings"] = json!({"LTI:G":"4;1","LTI:H":"2;1"});
    assert_eq!(
        simulate(&m, 1., 0.25, 0.).unwrap()["traces"][0]["values"],
        json!([2., 2., -2., -2., 2.])
    );
    m["bindings"]["LTI:H"] = json!("0;1");
    assert!(simulate(&m, 1., 0.25, 0.).is_err());
}
