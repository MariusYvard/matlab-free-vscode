use mfv_core::Session;
use std::collections::BTreeMap;

fn run(script: &str) {
    Session::default().run(script).unwrap();
}
#[test]
fn defaults_follow_conversion_and_preserve_arity() {
    run(
        "a=measure(16777217); b=measure(3,8); assert(a==16777219);assert(b==10);
function y=measure(x,k)
arguments
 x (1,1) single {mustBeFinite}
 k (1,1) double = double(x)+2
end
y=k+nargin;
end",
    );
}
#[test]
fn skipped_default_never_runs() {
    run("y=f(4);assert(y==4);
function y=f(x)
arguments
 x = nonexistent067()
end
y=x;
end");
}
#[test]
fn defaults_can_contain_nested_delimiters() {
    run("y=f();assert(y==9);
function y=f(x)
arguments (Input)
 x (2,2) double = [1 2; 3 9]
end
y=x(2,2);
end");
}
#[test]
fn numeric_shape_conversion_preserves_imaginary_sign() {
    run(
        "a=f([1+2i;3-4i]); assert(size(a,2)==2);assert(imag(a(1))==2);assert(imag(a(2))==-4);
function y=f(x)
arguments
 x (1,:) double
end
y=x;
end",
    );
}
#[test]
fn output_conversion_after_return() {
    run("v=f(16777217);assert(double(v(2,3))==16777216);
function y=f(x)
arguments (Output)
 y (2,3) single
end
y=x;return;
end");
}
#[test]
fn invalid_inputs_or_outputs_rollback() {
    let mut s = Session::default();
    s.run("a=18;").unwrap();
    for input in ["", "-2", "Inf", "[1 2]", "1i", "NaN", "0", "4"] {
        let code = format!(
            "a=0;z=f({input});
function y=f(x)
arguments
 x (1,1) double {{mustBePositive,mustBeFinite}}
end
arguments (Output)
 y (1,1) double {{mustBeLessThan(y,4)}}
end
y=x;
end"
        );
        assert!(s.run(&code).is_err(), "{input}");
        s.run("assert(a==18);").unwrap();
    }
}
#[test]
fn malformed_declarations_fail_before_body() {
    for fields in [
        "x",
        "z\ny",
        "y\nx",
        "x=2\ny",
        "x\nx",
        "x\ny {unknownValidation}",
        "x\ny=",
        "x\ny (1,2,3)",
        "x\ny=([)]",
        "x\ny\nend\narguments\nx\ny",
    ] {
        let code = format!("z=1;\nfunction z=f(x,y)\narguments\n{fields}\nend\nz=1;\nend");
        assert!(Session::default().run(&code).is_err(), "{fields}");
    }
}
#[test]
fn class_constraints_and_alias_rollback() {
    let mut s = Session::default();
    let files = BTreeMap::from([(
        "Meter067".into(),
        "classdef Meter067 < handle
properties
 Level (1,1) single {mustBeFinite} = 1
 Flag (1,1) logical
end
methods
 function y=adjust(obj,x)
 arguments
  obj Meter067
  x (1,1) double = double(obj.Level)+1
 end
 arguments (Output)
  y (1,1) double {mustBePositive}
 end
 obj.Level=x;
 y=double(obj.Level);
 end
end
end"
        .into(),
    )]);
    s.project("m=Meter067();alias=m; m.Level=16777217;assert(double(alias.Level)==16777216);m.Level=3;v=m.adjust();assert(v==4);",&files).unwrap();
    assert!(s.project("alias.Flag=1; v=m.adjust(-1);", &files).is_err());
    s.project("assert(m.Flag==0);assert(double(alias.Level)==4);", &files)
        .unwrap();
}
#[test]
fn optional_file_function_with_output_and_no_trailing_end() {
    let files = BTreeMap::from([(
        "scale067".into(),
        "function z=scale067(x,y)\narguments\nx\ny (1,1) double=2\nend\nz=x*y;".into(),
    )]);
    Session::default()
        .project("a=scale067(4);assert(a==8);", &files)
        .unwrap();
}

#[test]
fn repeating_pairs() {
    let f = "\nfunction z=multi067(a,x,y)
 arguments
 a (1,1) double
 end
 arguments (Repeating)
 x (1,1) single
 y (1,1) double {mustBePositive}
 end
 z=a;
 for i=1:numel(x)
 z=z+double(x{i})*y{i};
 end
 end";
    for (args, value) in [("2", 2), ("2,3,4", 14), ("2,3,4,5,6", 44)] {
        run(&format!("v=multi067({args});assert(v=={value});{f}"));
    }
    for args in ["2,3", "2,1,-1", "2,[1 2],1"] {
        assert!(Session::default()
            .run(&format!("v=multi067({args});{f}"))
            .is_err());
    }
}
#[test]
fn full_project_reference_path() {
    let files = BTreeMap::from([
        (
            "Probe067".into(),
            include_str!("../../examples/project067/Probe067.m").into(),
        ),
        (
            "readout067".into(),
            include_str!("../../examples/project067/readout067.m").into(),
        ),
        (
            "route067".into(),
            include_str!("../../examples/project067/route067.m").into(),
        ),
    ]);
    Session::default()
        .project(include_str!("../../examples/project067/main067.m"), &files)
        .unwrap();
}

#[test]
fn empty_ranges_keep_row_shape_and_do_not_execute() {
    run("x=1:0; y=1:-1:4; assert(isequal(size(x),[1 0])); assert(isempty(y)); for i=1:0, error('unreachable'); end");
    assert!(Session::default().run("z=1:0:3;").is_err());
}
