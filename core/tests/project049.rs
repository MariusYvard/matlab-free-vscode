use mfv_core::Session;
use std::collections::BTreeMap;

#[test]
fn package_calls_are_distinct_and_objects_win() {
    let mut s = Session::default();
    let src = "[a,b]=lab.signal.gain(6); c=other.gain(6); disp(a+b+c+gain(6));";
    let files = BTreeMap::from([
        (
            "lab.signal.gain".into(),
            "function [a,b]=gain(x)\na=x; b=2*x;\nend".into(),
        ),
        (
            "other.gain".into(),
            "function y=gain(x)\ny=3*x;\nend".into(),
        ),
        ("gain".into(), "function y=gain(x)\ny=x;\nend".into()),
    ]);
    assert_eq!(
        s.project(src, &BTreeMap::new()).unwrap()["missing"],
        "lab.signal.gain"
    );
    assert_eq!(s.project(src, &files).unwrap()["text"], "42\n");
    let src = "other.gain=[4 5]; disp(other.gain(2));";
    assert_eq!(s.project(src, &files).unwrap()["text"], "5\n");
    assert!(s.run("a.b.c.d.e.f(2)").is_err());
}

#[test]
fn private_functions_belong_to_the_calling_file() {
    let mut s = Session::default();
    let src = "disp(gain(6)+lab.apply(6));";
    let mut files = BTreeMap::from([
        (":".into(), "".into()),
        (":gain".into(), "function y=gain(x)\ny=x*2;\nend".into()),
        (
            "lab.apply".into(),
            "function y=apply(x)\ny=gain(x);\nend".into(),
        ),
    ]);
    assert_eq!(s.project(src, &files).unwrap()["missing"], "lab.apply:gain");
    files.insert(
        "lab.apply:gain".into(),
        "function y=gain(x)\ny=x*5;\nend".into(),
    );
    assert_eq!(s.project(src, &files).unwrap()["text"], "42\n");
    files.remove(":gain");
    assert_eq!(s.project(src, &files).unwrap()["missing"], "gain");
}
