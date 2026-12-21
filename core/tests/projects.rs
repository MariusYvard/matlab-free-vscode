use mfv_core::{diagram, diagram_project, simulate, Session};
use serde_json::json;
use std::collections::BTreeMap;

const PARENT: &[u8] = include_bytes!("../../examples/assembly.mdl");
const CHILD: &[u8] = include_bytes!("../../examples/Regulateur.mdl");

#[test]
fn referenced_virtual_loop_matches_nested_loop() {
    let partial = diagram(PARENT).unwrap();
    assert_eq!(partial["missingModels"], json!(["Regulateur"]));
    assert!(simulate(&partial["systems"][0], 1., 0.01, 0.).is_err());
    let joined = diagram_project(PARENT, |key| {
        assert_eq!(key, "Regulateur");
        Some(CHILD.to_vec())
    })
    .unwrap();
    assert_eq!(joined["systems"].as_array().unwrap().len(), 3);
    let nested = diagram(include_bytes!("../../examples/nested.mdl")).unwrap();
    let run = |m: &serde_json::Value| simulate(&m["systems"][0], 2., 0.01, 1.).unwrap();
    assert_eq!(run(&nested), run(&joined));
}
#[test]
fn references_are_local_bounded_and_cycle_checked() {
    let unsafe_name = String::from_utf8(PARENT.to_vec())
        .unwrap()
        .replace("Regulateur", "../other");
    let bad = diagram_project(unsafe_name.as_bytes(), |_| panic!("path requested")).unwrap();
    assert!(bad["systems"][0]["expansionError"].is_string());
    let recursive = diagram_project(PARENT, |_| Some(PARENT.to_vec())).unwrap();
    assert!(recursive["systems"][0]["expansionError"]
        .as_str()
        .unwrap()
        .contains("cyclique"));
}
#[test]
fn multichannel_shapes_and_figures() {
    let mut s = Session::default();
    let report = s.run(include_str!("../../examples/mimo.m")).unwrap();
    assert_eq!(report["plots"][2]["layout"], json!([2, 2, 2]));
    assert_eq!(report["plots"][1]["title"], "u1 → y2 · Échelon");
    let plots = s.run("bode(G,[0.1 1 10])").unwrap();
    assert_eq!(plots["plots"].as_array().unwrap().len(), 8);
    let log = s.run("disp(size(Y));disp(size(H))").unwrap();
    assert_eq!(
        log["text"]
            .as_str()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>(),
        ["301", "2", "2", "2", "2", "81"]
    );
    // A compatible dynamic return path is valid since 0.54. At DC,
    // the closed-loop gain must satisfy (I + K*K)*F = K.
    s.run("f=feedback(G,G);").unwrap();
    s.run("K=dcgain(G);F=dcgain(f);assert(norm((eye(2)+K*K)*F-K)<1e-10);")
        .unwrap();
    for code in [
        "H=ss([1 0;0 1],[1;2],eye(2),0);",
        "y=lsim(G,[1 2],t);",
        "y=step(Gd,[0 0.3]);",
        "x=c2d(Gd,0.2);",
        "f=feedback(G,Gd);",
        "f=feedback(G,G,0);",
        "J=ss(A,B,C,eye(2));f=feedback(J,J,1);",
        "y=lsim(G,zeros(301,2),t,[1 2 3]);",
    ] {
        assert!(s.run(code).is_err(), "{code}");
    }
}
#[test]
fn value_classes_and_measurements() {
    let mut s = Session::default();
    let src = include_str!("../../examples/calibration.m");
    let files = BTreeMap::from([(
        "Capteur".into(),
        include_str!("../../examples/Capteur.m").into(),
    )]);
    assert_eq!(
        s.project(src, &BTreeMap::new()).unwrap()["missing"],
        "Capteur"
    );
    let report = s.project(src, &files).unwrap();
    let plot = &report["plots"][0];
    assert!((plot["intervals"]["lower"][0].as_f64().unwrap() - 2.17).abs() < 1e-10);
    assert_eq!(
        s.run("disp(sonde.Gain);disp(copie.Gain);disp(class(sonde))")
            .unwrap()["text"],
        "1.05\n0.95\nCapteur\n"
    );
    assert_eq!(
        s.project("disp(sonde.mesurer(2))", &BTreeMap::new())
            .unwrap()["missing"],
        "Capteur"
    );
    let report = s
        .project("disp(sonde.mesurer(2));disp(mesurer(copie,2))", &files)
        .unwrap();
    let values = report["text"]
        .as_str()
        .unwrap()
        .lines()
        .map(|x| x.parse::<f64>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(values.len(), 2);
    assert!((values[0] - 2.3).abs() < 1e-12 && (values[1] - 2.1).abs() < 1e-12);
    assert!(s.run("sonde.Unknown=2;").is_err());
    assert!(s.run("errorbar([1 2],-0.1)").is_err());
    assert!(s.save().is_err());
    assert!(s
        .project(
            "b=Capteur(2,1);",
            &BTreeMap::from([("Capteur".into(), "classdef Capteur < handle\nend".into())])
        )
        .is_err());
}

#[test]
fn prescribed_speed_produces_periodic_open_circuit_voltage() {
    let mut blocks = Vec::new();
    for (id, kind) in [
        ("m", "BLDC"),
        ("u", "Inport"),
        ("drive", "Simulink-PS Converter"),
        ("rot", "Ideal Angular Velocity Source"),
        ("v", "Voltage Sensor"),
        ("scope", "Scope"),
        ("sense", "PS-Simulink Converter"),
        ("g", "Electrical Reference"),
        ("base", "Mechanical Rotational Reference"),
        ("b", "Open Circuit"),
        ("c", "Open Circuit"),
    ] {
        let ty = if matches!(kind, "Inport" | "Scope") {
            kind
        } else {
            "Reference"
        };
        blocks.push(json!({"type":ty,"name":id,"id":id,"params":{"SourceType":kind}}));
    }
    blocks[0]["params"] = json!({"SourceType":"BLDC","nPolePairs":"2","pm_flux_linkage":"0.05","pm_flux_linkage_unit":"Wb","theta_constant":"60","theta_constant_unit":"deg","rotor_param":"1","axes_param":"1","winding_type":"ee.enum.statorconnection.wye"});
    let mut links = vec![];
    for (left, right) in [
        ("m#lconn:1", "v#lconn:1"),
        ("m#lconn:2", "b#lconn:1"),
        ("m#lconn:3", "c#lconn:1"),
        ("m#lconn:4", "g#lconn:1"),
        ("v#rconn:2", "g#lconn:1"),
        ("m#rconn:1", "rot#lconn:1"),
        ("m#rconn:2", "base#lconn:1"),
        ("rot#rconn:2", "base#lconn:1"),
        ("drive#rconn:1", "rot#rconn:1"),
        ("sense#lconn:1", "v#rconn:1"),
        ("u#out:1", "drive#in:1"),
        ("sense#out:1", "scope#in:1"),
    ] {
        links.push(json!({"from":left,"to":right,"physical":left.contains("conn")}));
    }
    let mut m = json!({"blocks":blocks,"links":links});
    let r = simulate(&m, 1., 0.005, std::f64::consts::TAU).unwrap();
    let y = &r["traces"][0]["values"];
    for (k, v) in [(0, 0.), (25, -0.48), (75, 0.48), (125, -0.48)] {
        assert!((y[k].as_f64().unwrap() - v).abs() < 1e-10);
    }
    m["blocks"][0]["params"]["rotor_param"] = json!("3");
    assert!(simulate(&m, 1., 0.01, 2.).is_err());
}
