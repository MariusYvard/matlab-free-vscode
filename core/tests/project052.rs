use mfv_core::Session;
use std::collections::BTreeMap;

#[test]
fn public_fallback_is_confirmed_for_each_caller() {
    let mut s = Session::default();
    let src = "disp(gain(6)+lab.apply(6));";
    let mut files = BTreeMap::from([
        (":".into(), "v2\n:gain".into()),
        ("gain".into(), "function y=gain(x)\ny=2*x;\nend".into()),
        (
            "lab.apply".into(),
            "function y=apply(x)\ny=gain(x);\nend".into(),
        ),
    ]);
    assert_eq!(s.project(src, &files).unwrap()["missing"], "lab.apply:gain");
    files.insert(
        "lab.apply:gain".into(),
        "function y=gain(x)\ny=5*x;\nend".into(),
    );
    assert_eq!(s.project(src, &files).unwrap()["text"], "42\n");
    files.remove("lab.apply:gain");
    files.insert(":".into(), "v2\nlab.apply:gain".into());
    assert_eq!(s.project(src, &files).unwrap()["missing"], "gain");
    files.insert(":".into(), "v2\nlab.apply:gain\n:gain".into());
    assert_eq!(s.project(src, &files).unwrap()["text"], "24\n");
}

#[test]
fn script_imports_do_not_leak_into_functions_or_the_next_run() {
    let mut s = Session::default();
    let src = "% hello\nimport lab.scale; % calibration\n[a,b]=scale(6); disp(a+b);";
    let files = BTreeMap::from([
        (
            "lab.scale".into(),
            "function [a,b]=scale(x)\na=x; b=6*x;\nend".into(),
        ),
        ("scale".into(), "function y=scale(x)\ny=2*x;\nend".into()),
        ("call".into(), "function y=call(x)\ny=scale(x);\nend".into()),
    ]);
    assert_eq!(
        s.project(src, &BTreeMap::new()).unwrap()["missing"],
        "lab.scale"
    );
    assert_eq!(s.project(src, &files).unwrap()["text"], "42\n");
    let via_call = "import lab.scale\ndisp(call(6));";
    assert_eq!(s.project(via_call, &files).unwrap()["text"], "12\n");
    assert_eq!(
        s.project("disp(scale(6));", &files).unwrap()["text"],
        "12\n"
    );
    assert!(s.run("import lab.*\nx=1;").is_err());
    assert!(s.run("import lab.a\nimport alt.a\nx=1;").is_err());
}
