use mfv_core::Session;

#[test]
fn string_missing_is_distinct_from_empty_or_literal() {
    let mut s = Session::default();
    s.run(include_str!("../../test/parity/scripts054.m"))
        .unwrap();
    assert_eq!(
        s.run("disp(mask054);disp(same054);disp(transformed054);disp(numeric054)")
            .unwrap()["text"],
        "0\t0\n1\t0\n1\t1\n0\t1\n4\t1\n3\t10\n0\t1\t0\t2\t-1\t4\n"
    );
    s.run(r#"x=["",missing,"<missing>"];assert(ismissing(x(2)));assert(~ismissing(x(3)));assert(x(2)~=x(2));assert(anymissing(x));"#).unwrap();
    s.run(r#"y=lower(x)+"!";assert(ismissing(y(2)));assert(y(1)=="!");assert(ismissing(strlength(y(2))));assert(~isempty(x(2)));"#).unwrap();
    s.run(r#"y(1)=x(2);assert(ismissing(y(1)));y(1)="ok";assert(~ismissing(y(1)));assert(ismissing(x(2)));"#).unwrap();
}

#[test]
fn missing_conversions_and_checked_replacement() {
    let mut s = Session::default();
    s.run(r#"x=string(missing);assert(isstring(x));assert(ismissing(x));assert(ismissing(string(NaN)));assert(ismissing(3)==false);"#).unwrap();
    s.run(r#"a=[1 2];a(2)=missing;b=fillmissing(a,"constant",3);assert(ismissing(a(2)));assert(b(2)==3);assert(~anymissing(b));"#).unwrap();
    for invalid in [
        r#"fillmissing(x,'linear',"q")"#,
        r#"fillmissing(x,'constant',["a" "b"])"#,
        r#"ismissing(x,1)"#,
        r#"fillmissing(a,'constant',"bad")"#,
    ] {
        assert!(s.run(invalid).is_err(), "{invalid}");
    }
    assert!(s.run("assert(ismissing(x))").is_ok());
}
