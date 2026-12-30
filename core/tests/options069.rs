use mfv_core::Session;
const OPTIONS: &str = include_str!("../../examples/options069.m");
#[test]
fn syntax_defaults_overrides_and_membership() {
    Session::default()
        .run(&OPTIONS.replace(
            "function y",
            "assert(a069(64)==64);assert(b069(32)==-189);assert(c069(16)==123);\nfunction y",
        ))
        .unwrap();
}

#[test]
fn rejects_bad_validators_and_ambiguous_names() {
    for (old, new) in [
        ("Stride=2", "Stride=17"),
        ("Stride=2", "Stride=0"),
        ("checkStride069}", "unknownValidator}"),
        ("sampling.Stride (", "sampling.Gain ("),
        ("cal.Offset (", "cal.Origin ("),
        ("function checkStride069", "function x=checkStride069"),
    ] {
        assert!(
            Session::default().run(&OPTIONS.replace(old, new)).is_err(),
            "{new}"
        );
    }
}
#[test]
fn local_output_validation() {
    let s="y=f(-1);function y=f(x)\narguments (Output)\ny {checkValue}\nend\ny=x;\nend\nfunction checkValue(v)\nassert(v>=0);\nend";
    assert!(Session::default().run(s).is_err());
    Session::default().run(&s.replace("-1", "1")).unwrap();
}
