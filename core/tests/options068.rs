use mfv_core::Session;
const OPTIONS: &str = include_str!("../../examples/options068.m");
#[test]
fn syntax_defaults_overrides_and_membership() {
    Session::default()
        .run(&OPTIONS.replace(
            "function y",
            "assert(a068(64)==64);assert(b068(32)==-189);assert(c068(16)==123);\nfunction y",
        ))
        .unwrap();
}

#[test]
fn absent_fields_and_unambiguous_names() {
    Session::default()
        .run(
            "a=f(); b=f('gai',2); assert(a==0);assert(b==2);
function y=f(o)
arguments
 o.Gain (1,1) double
 o.Gravity (1,1) double = 4
end
y=0;
if isfield(o,'Gain')
y=o.Gain;
end
end",
        )
        .unwrap();
}

#[test]
fn rejects_bad_sets_unknown_names_and_odd_pairs() {
    for bad in ["Stride=3", "Mode='other'", "Typo=1", "'Gain'", "Gain=4,1"] {
        assert!(Session::default()
            .run(&OPTIONS.replace("adjust068(x068);", &format!("adjust068(x068,{bad});")))
            .is_err());
    }
}

#[test]
fn all_elements_must_belong() {
    let code =
        "a=f([2 -1]);function y=f(x)\narguments\nx {mustBeMember(x,[-1,2,4])}\nend\ny=x;\nend";
    Session::default().run(code).unwrap();
    assert!(Session::default()
        .run(&code.replace("[2 -1]", "[2 0]"))
        .is_err());
}
