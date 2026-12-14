use mfv_core::{diagram, simulate};
use serde_json::{json, Value};
use std::io::{Cursor, Write};
fn graph(nodes: &[(&str, Value)], links: &[(usize, usize, usize)]) -> Value {
    let blocks:Vec<_>=nodes.iter().enumerate().map(|(i,(kind,params))|json!({"id":i.to_string(),"type":kind,"name":format!("b{i}"),"params":params})).collect();
    let links: Vec<_> = links
        .iter()
        .map(|(a, b, p)| json!({"from":a.to_string(),"to":format!("{b}#in:{p}")}))
        .collect();
    json!({"blocks":blocks,"links":links})
}
#[test]
fn discontinuities_choose_right_limit_and_split_rk4() {
    let mut system = graph(
        &[
            (
                "Reference",
                json!({"SourceBlock":"SignalEditorBlockLib/Signal Editor","Interpolate":"on"}),
            ),
            ("Integrator", json!({})),
            ("Scope", json!({})),
            ("Scope", json!({})),
        ],
        &[(0, 1, 1), (0, 2, 1), (1, 3, 1)],
    );
    assert!(simulate(&system, 2., 0.5, 1.).is_err());
    system["bindings"] = json!({"Signal:b0":"0:0 0.25:0 0.25:1 1:1 1:-1 2:1"});
    let out = simulate(&system, 2., 0.5, 1.).unwrap();
    assert_eq!(out["traces"][0]["values"], json!([0., 1., -1., 0., 1.]));
    assert_eq!(
        out["traces"][1]["values"],
        json!([0., 0.25, 0.75, 0.5, 0.75])
    );
    for bad in [
        "",
        "1:2",
        "0:1 -1:2",
        "0:0 1:NaN",
        "0:1 2:1 1:2",
        "0:eval(x)",
    ] {
        system["bindings"]["Signal:b0"] = json!(bad);
        assert!(simulate(&system, 2., 0.5, 1.).is_err());
    }
}

#[test]
fn sampled_pi_clamps_and_recovers() {
    let mut s = graph(
        &[
            ("Step", json!({"Before":"2","After":"-0.25","Time":"0.5"})),
            (
                "DiscretePIDController",
                json!({"Controller":"PI","P":"1","I":"2","LimitOutput":"on","AntiWindupMode":"clamping","UpperSaturationLimit":"1","LowerSaturationLimit":"-1"}),
            ),
            ("Scope", json!({})),
        ],
        &[(0, 1, 1), (1, 2, 1)],
    );
    assert_eq!(
        simulate(&s, 1., 0.25, 0.).unwrap()["traces"][0]["values"],
        json!([1., 1., -0.25, -0.375, -0.5])
    );
    s["blocks"][1]["params"]["AntiWindupMode"] = json!("back-calculation");
    s["blocks"][1]["params"]["Kb"] = json!("4");
    assert_eq!(
        simulate(&s, 1., 0.25, 0.).unwrap()["traces"][0]["values"][2],
        -0.25
    );
}

#[test]
fn vector_selection_delay_and_digital_stop() {
    let mut s = graph(
        &[
            (
                "Inport",
                json!({"PortDimensions":"3","SampleTime":"[0.1,0]"}),
            ),
            ("Selector", json!({"Indices":"[2]","InputPortWidth":"3"})),
            ("Delay", json!({"DelayLength":"2","InitialCondition":"-1"})),
            ("Scope", json!({})),
            ("DigitalClock", json!({"SampleTime":"0.2"})),
            ("CompareToConstant", json!({"relop":">","const":"0.25"})),
            ("Stop", json!({})),
        ],
        &[(0, 1, 1), (1, 2, 1), (2, 3, 1), (4, 5, 1), (5, 6, 1)],
    );
    s["bindings"] = json!({"In:b0[1]":1,"In:b0[2]":7,"In:b0[3]":3});
    let result = simulate(&s, 1., 0.1, 1.).unwrap();
    assert_eq!(result["traces"][0]["values"], json!([-1., -1., 7., 7., 7.]));
    s["blocks"][1]["params"]["Indices"] = json!("[4]");
    assert!(simulate(&s, 1., 0.1, 1.).is_err());
}
fn sample_chart(action: &str) -> Vec<u8> {
    let mut file = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let parts=[
        ("systems/system_root",r#"<System><Block BlockType="SubSystem" Name="pick" SID="1"><P Name="SFBlockType">Chart</P><System Ref="system_1"/></Block></System>"#.into()),
        ("systems/system_1",r#"<System><Block BlockType="Inport" Name="x" SID="1"/><Block BlockType="Outport" Name="y" SID="2"/><Block BlockType="S-Function" Name="untouched" SID="3"/></System>"#.into()),
        ("stateflow/chart_1",format!(r#"<chart><P Name="name">pick</P><Children>
        <data name="x"><P Name="scope">INPUT_DATA</P></data><data name="y"><P Name="scope">OUTPUT_DATA</P></data>
        <junction SSID="1"><P Name="type">CONNECTIVE_JUNCTION</P></junction>
        <junction SSID="2"><P Name="type">CONNECTIVE_JUNCTION</P></junction>
        <junction SSID="3"><P Name="type">CONNECTIVE_JUNCTION</P></junction>
        <transition><src/><dst><P Name="SSID">1</P></dst><P Name="executionOrder">1</P></transition>
        <transition><src><P Name="SSID">1</P></src><dst><P Name="SSID">2</P></dst><P Name="labelString">[x &gt;= 0]</P><P Name="executionOrder">1</P></transition>
        <transition><src><P Name="SSID">1</P></src><dst><P Name="SSID">3</P></dst><P Name="labelString">{{y=0;}}</P><P Name="executionOrder">2</P></transition>
        <transition><src><P Name="SSID">2</P></src><dst><P Name="SSID">3</P></dst><P Name="labelString">{{y={action};}}</P><P Name="executionOrder">1</P></transition>
        </Children></chart>"#))];
    for (name, data) in parts {
        file.start_file(
            format!("simulink/{name}.xml"),
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        file.write_all(data.as_bytes()).unwrap();
    }
    file.finish().unwrap().into_inner()
}
#[test]
fn stateless_junctions_only() {
    let m = diagram(&sample_chart("x")).unwrap();
    let chart = &m["systems"][1];
    assert_eq!(chart["decisionChart"], true);
    for value in [2., -3.] {
        let r = simulate(chart, 1., 0.1, value).unwrap();
        assert_eq!(r["traces"][0]["values"][0], value.max(0.));
    }
    let unsupported = diagram(&sample_chart("arbitrary(x)")).unwrap();
    assert!(simulate(&unsupported["systems"][1], 1., 0.1, 2.).is_err());
}

#[test]
fn sampled_chart_remembers_edges_and_elapsed_ticks() {
    let mut s = graph(
        &[
            ("Step", json!({"Time":"0.2","Before":"0","After":"1"})),
            ("StateMachine", json!({})),
            ("Scope", json!({})),
        ],
        &[(0, 1, 1), (1, 2, 1)],
    );
    s["blocks"][1]["machine"] = json!({"input":"u","initial":"idle","states":[{"id":"idle","value":-1},{"id":"active","value":5}],"edges":[
        {"src":"idle","dst":"active","guard":"rise(u)"},{"src":"active","dst":"idle","guard":"after(3,tick)"}
    ]});
    for solver in ["adaptive", "fixed"] {
        s["solver"] = json!(solver);
        let y = simulate(&s, 0.8, 0.1, 1.).unwrap();
        assert_eq!(
            y["traces"][0]["values"],
            json!([-1., -1., 5., 5., 5., -1., -1., -1., -1.])
        )
    }
    s["blocks"][1]["machine"]["edges"][0]["guard"] = json!("f(u)");
    assert!(simulate(&s, 0.8, 0.1, 1.).is_err());
}
#[test]
fn adaptive_substeps_preserve_observation_grid() {
    let mut s = graph(
        &[
            ("Step", json!({"Time":"0.125"})),
            (
                "TransferFcn",
                json!({"Numerator":"[20]","Denominator":"[1 20]"}),
            ),
            ("Scope", json!({})),
        ],
        &[(0, 1, 1), (1, 2, 1)],
    );
    s["solver"] = json!("adaptive");
    let y = simulate(&s, 1., 0.25, 0.).unwrap();
    assert_eq!(y["time"], json!([0., 0.25, 0.5, 0.75, 1.]));
    assert!(y["substeps"].as_u64().unwrap() > 8);
    for i in 1..=4 {
        let exact = 1. - (-20. * (i as f64 * 0.25 - 0.125)).exp();
        assert!((y["traces"][0]["values"][i].as_f64().unwrap() - exact).abs() < 2e-6);
    }
}
