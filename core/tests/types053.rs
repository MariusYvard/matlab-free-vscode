use mfv_core::Session;

#[test]
fn string_shapes_types_and_conversions() {
    let mut s = Session::default();
    s.run(include_str!("../../test/parity/scripts053.m"))
        .unwrap();
    assert_eq!(
        s.run("disp(kinds053);disp(lengths053);disp(matches053);disp(values053)")
            .unwrap()["text"],
        "1\t1\t0\t1\t1\t1\n3\t2\n3\t1\n0\t1\n0\t0\n12\t34\n56\t78\n"
    );
    s.run(r#"assert(isStringScalar(""));assert(~isempty(""));assert(isa("rpm",'string'));assert(strcmp(class('rpm'),'char'));"#).unwrap();
    s.run(r#"s=strings(2,2);s(1,2)="a""b";assert(strlength(s(3))==3);assert(ischar(char(s(3))));assert(iscellstr(cellstr(s)));"#).unwrap();
    s.run(r#"a=string([1,2])+ " Hz";assert(a(2)=="2 Hz");assert(contains(a(1),"Hz"));assert(isstring(join(a,",")));"#).unwrap();
    s.run(r#"x=split("x,y",",");assert(isstring(x));assert(size(x,1)==2);assert(x(2)=="y");"#)
        .unwrap();
}

#[test]
fn quoted_options_and_text_budget_errors() {
    let mut s = Session::default();
    s.run(r#"x="a";assert(strcmp(x,'a'),"error");assert(norm([3,4],"fro")==5);assert(sum([1 2],"all")==3);assert(exist("x","var")==1);"#).unwrap();
    s.run(r#"r=struct("field","item");assert(isstring(getfield(r,"field")));assert(isstring(strcat("a ","b")));assert(strcat("a ","b")=="a b");"#).unwrap();
    for invalid in [
        r#"strings(200,200)"#,
        r#"char(["a","b"])"#,
        r#"s=string({1})"#,
        r#"y=["a","b";"c"]"#,
        r#"x(2)="b""#,
    ] {
        assert!(s.run(invalid).is_err(), "{invalid}");
    }
    assert_eq!(s.run("disp(x)").unwrap()["text"], "a\n");
}
