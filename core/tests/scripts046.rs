use mfv_core::Session;
use std::collections::BTreeMap;

#[test]
fn session_commands_preserve_selected_values_and_only_clear_current_output() {
    let mut s = Session::default();
    s.run("a=7; b=8; c=9;").unwrap();
    let r = s.run("disp(c);clc;plot([1 2]);close all;clearvars a b -except b;disp([exist('a','var') b c]);").unwrap();
    assert_eq!(r["text"], "0\t8\t9\n");
    assert_eq!(r["plots"].as_array().unwrap().len(), 0);
    assert_eq!(
        s.run("clearvars('-except','b'); disp([b exist('c','var')]);")
            .unwrap()["text"],
        "8\t0\n"
    );
    assert_eq!(
        s.run("clearvars;disp(exist('b','var'));").unwrap()["text"],
        "0\n"
    );
    let r = s.run(include_str!("../../examples/scripts046.m")).unwrap();
    assert_eq!(r["text"], "1\t3\t7\t5\t3\n");
    assert_eq!(r["plots"].as_array().unwrap().len(), 1);
}

#[test]
fn disabled_blocks_are_skipped_lexically_and_keep_physical_line_numbers() {
    let mut s = Session::default();
    let code = "\u{feff}  %{\r\nx='unclosed\r\n%{\r\nfunction f()\r\n %}  \r\nerror('bad')\r\n%}\r\nx=5; %{ not a block\n disp(x)";
    assert_eq!(s.run(code).unwrap()["text"], "5\n");
    assert!(s.run("x=1;\n%{\nanything").unwrap_err().contains("Ligne 2"));
    assert!(s
        .run("%{\n--\n%}\ny=undefined_after_block_046;")
        .unwrap_err()
        .contains("Ligne 4"));
    // missing is now a valid scalar. Keep its original spelling covered
    // alongside the line-number failure for the unbound identifier.
    s.run("%{\n--\n%}\ny=missing;").unwrap();
    assert_eq!(s.run("disp(x);").unwrap()["text"], "5\n");
}

#[test]
fn return_from_nested_script_branch_and_function_are_distinct() {
    let mut s = Session::default();
    let r = s.run("x=f(3);for k=1:3,if k==2,return;end;x=x+k;end;x=0;\nfunction y=f(a),y=a;return;y=0;end").unwrap();
    assert!(r["text"].as_str().unwrap().is_empty());
    assert_eq!(s.run("disp([x k]);").unwrap()["text"], "4\t2\n");
    assert!(s.run("return + 1;").is_err());
}

#[test]
fn variadic_inputs_and_forwarding_match_calibration_reference() {
    let mut s = Session::default();
    s.run(include_str!("../../test/parity/scripts046.m"))
        .unwrap();
    let r = s.run("disp(workspace046);disp(default046);disp(gain046);disp(calibrated046);disp(counts046);disp(forwarded046);").unwrap();
    assert_eq!(
        r["text"],
        "1\t0\n-2\t0\t1\t4\n-4\t0\t2\t8\n-7\t-3\t-1\t5\n3\t2\t1\t2\n6\t4\t3\t0\n"
    );
    let files = BTreeMap::from([(
        "f".into(),
        "function y=f(varargin)\nnarginchk(0,inf); y=numel(varargin);".into(),
    )]);
    assert_eq!(
        s.project("a=f();b=f('s',1,[2 3]);disp([a b]);", &files)
            .unwrap()["text"],
        "0\t3\n"
    );
}

#[test]
fn ignored_parameters_count_and_cell_lists_expand_in_column_order() {
    let mut s = Session::default();
    let r = s.run("C={1 2;3 4}; f=@(~,x,~) x; a=f(1,7,9); b=g(C{:}); disp([a b]); function y=g(~,x,~,varargin), y=[x varargin{1} nargin]; end").unwrap();
    assert_eq!(r["text"], "7\t3\t4\t4\n");
}

#[test]
fn unsupported_options_and_invalid_argument_counts_do_not_commit() {
    let mut s = Session::default();
    s.run("x=8;").unwrap();
    for bad in [
        "clearvars -regexp x",
        "clearvars -except",
        "clearvars *",
        "close all force",
        "r=exist('x','file');",
        "y=f();function y=f(varargin),narginchk(1,inf);y=1;end",
        "y=f();function [y,z]=f(),nargoutchk(2,2);y=1;z=2;end",
        "narginchk(1,2)",
        "args=cell(1,65);y=f(args{:});function y=f(varargin),y=1;end",
    ] {
        assert!(s.run(&format!("x=0;{bad}")).is_err(), "{bad}");
        assert_eq!(s.run("disp(x)").unwrap()["text"], "8\n");
    }
    let r = s
        .run("clc=9; clearvars=[3 4]; close=8; disp([clc clearvars(2) close]);")
        .unwrap();
    assert_eq!(r["text"], "9\t4\t8\n");
}
