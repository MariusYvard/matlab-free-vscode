use mfv_core::{diagram, simulate, ssc, toolbox, Session};
use serde_json::json;
use std::collections::BTreeMap;
use std::io::{Cursor, Write};
const QUAD: &str = include_str!("../../examples/extensions/quadratic.c");
const SCALAR: &str = include_str!("../../examples/extensions/hypot2.c");

#[test]
fn mex_arithmetic_gateway_and_rejections() {
    let files = BTreeMap::from([
        ("quadratic".into(), format!("#mfv-mex-c\n{QUAD}")),
        ("hypot2".into(), format!("#mfv-mex-c\n{SCALAR}")),
    ]);
    let mut s = Session::default();
    let r = s
        .project("a = quadratic([-1 0;1 2])\nb = hypot2(3,4)", &files)
        .unwrap();
    assert_eq!(r["text"], "a =\n0\t1\n4\t9\nb =\n5\n");
    for code in [
        "hypot2(3)",
        "quadratic(1i)",
        "hypot2([3 4],0)",
        "quadratic(true)",
    ] {
        assert!(s.project(code, &files).is_err(), "{code}");
    }
    for bad in [
        format!("{QUAD} void other(){{}}"),
        QUAD.replace("x[i]", "x[i+1]"),
        QUAD.replace("i<n", "i<=n"),
        QUAD.replace("x[i]", "foo(i)"),
    ] {
        let files = BTreeMap::from([("f".into(), format!("#mfv-mex-c\n{bad}"))]);
        assert!(s.project("f(1)", &files).is_err());
    }
}
#[test]
fn opaque_files_never_become_function_sources() {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in [
        ("lib/a.mexw64", "untrusted"),
        ("lib/b.p", "opaque"),
        ("lib/quadratic.c", QUAD),
        ("app.mlapp", "zip"),
        (
            "lib/Insulation.ssc",
            include_str!("../../examples/extensions/Insulation.ssc"),
        ),
    ] {
        z.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(data.as_bytes()).unwrap();
    }
    let report = toolbox::read(&z.finish().unwrap().into_inner()).unwrap();
    assert_eq!(report["files"].as_object().unwrap().len(), 1);
    assert_eq!(report["opaque"], json!(["lib/a.mexw64", "lib/b.p"]));
    assert_eq!(report["apps"]["app.mlapp"], "7a6970");
    assert_eq!(report["components"]["Insulation"]["value"], 2.);
}
#[test]
fn scalar_function_compiles_once_and_observes_precedence() {
    let mut sys = json!({"blocks":[
        {"id":"a","name":"input","type":"Constant","params":{"Value":"3"}},
        {"id":"b","name":"formula","type":"Fcn","params":{"Expr":"-u^2 + 2 * u(1) + sin(pi/2)"}},
        {"id":"c","name":"output","type":"Scope","params":{}}
    ],"links":[{"from":"a","to":"b"},{"from":"b","to":"c"}]});
    let result = simulate(&sys, 1., 0.5, 1.).unwrap();
    assert_eq!(result["traces"][0]["values"], json!([-2., -2., -2.]));
    for bad in [
        "u(2)", "eval(u)", "u;1", "sqrt(-u)", "u+", "u^", ".", "u * (1",
    ] {
        sys["blocks"][1]["params"]["Expr"] = json!(bad);
        assert!(simulate(&sys, 1., 0.5, 1.).is_err(), "{bad}")
    }
    let d = diagram(include_bytes!("../../examples/formule.mdl")).unwrap();
    let y = simulate(&d["systems"][0], 5., 0.01, 1.).unwrap();
    assert!(
        (y["traces"][0]["values"][500].as_f64().unwrap() - 3. * (1. - (-4.5f64).exp())).abs()
            < 1e-6
    );
}
#[test]
fn ssc_match_checks_all_equations_and_units() {
    for (src, kind) in [
        (
            include_str!("../../examples/extensions/Ohmic.ssc"),
            "Resistor",
        ),
        (
            include_str!("../../examples/extensions/Insulation.ssc"),
            "Thermal Resistance",
        ),
        (
            include_str!("../../examples/extensions/Storage.ssc"),
            "Capacitor",
        ),
        (
            include_str!("../../examples/extensions/Winding.ssc"),
            "Inductor",
        ),
        (
            include_str!("../../examples/extensions/Friction.ssc"),
            "Translational Damper",
        ),
    ] {
        assert_eq!(ssc::compile(src).unwrap()["kind"], kind);
        for bad in [
            src.replace("==", "!="),
            src.replace("->", "<-"),
            src.replace("{0,", "{1,"),
            format!("{src} equations end"),
        ] {
            assert!(ssc::compile(&bad).is_err())
        }
    }
}
