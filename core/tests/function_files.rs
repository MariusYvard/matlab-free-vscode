use mfv_core::Session;
use std::collections::BTreeMap;

#[test]
fn separate_files_can_close_at_eof_after_complete_branches() {
    let files = BTreeMap::from([
        (
            "lengths".into(),
            "% Sensor samples\nfunction y=lengths(x)\ny=sqrt(sum(x.^2));".into(),
        ),
        (
            "last".into(),
            "function y=last(x)\nif numel(x)>1\ny=x(end);\nelse\ny=0;\nend\n".into(),
        ),
    ]);
    let r = Session::default()
        .project("a=lengths([3 5;4 12]); disp(last(a));", &files)
        .unwrap();
    assert_eq!(r["text"], "13\n");
}

#[test]
fn file_boundary_never_closes_unfinished_blocks() {
    for s in [
        "if true\ny=5;",
        "for k=1:2\ny=k;",
        "y=[x;",
        "y=x;\nfunction z=g(x)\nz=x;\nend",
    ] {
        let files = BTreeMap::from([("f".into(), format!("function y=f(x)\n{s}"))]);
        assert!(Session::default().project("f(1)", &files).is_err());
    }
    assert!(Session::default()
        .run("f(3)\nfunction y=f(x)\ny=x;")
        .is_err());
}

#[test]
fn assertion_aborts_the_whole_transaction_and_preserves_shadowing() {
    let mut s = Session::default();
    s.run("a=42; assert(true); assert(1+eps>1,'precision');")
        .unwrap();
    let err = s
        .run("a=0;assert(a>eps,'sensor:small','too small');")
        .unwrap_err();
    assert!(err.contains("sensor:small") && err.contains("too small"));
    assert_eq!(
        s.run("disp(a); eps=5; assert=[2 3]; disp(eps+assert(1));")
            .unwrap()["text"],
        "42\n7\n"
    );
    assert!(Session::default().run("assert([true false]);").is_err());
}
