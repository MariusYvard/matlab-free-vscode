use mfv_core::Session;

#[test]
fn nested_sensor_records_preserve_source_and_column_order() {
    let mut session = Session::default();
    session
        .run(include_str!("../../test/parity/scripts052.m"))
        .unwrap();
    assert_eq!(
        session
            .run("disp(nested052);disp(series052);disp(cells052);disp(flags052)")
            .unwrap()["text"],
        "7\t13\t3\n2\t10\t4\n2\t3\t4\n1\t0\n1\t1\n"
    );
}

#[test]
fn bounded_field_paths_and_cell_parentheses() {
    let mut session = Session::default();
    session.run("s=struct();s=setfield(s,'a','tags',{'rpm','temp'});s=setfield(s,'a','tags',{2},{'Hz'});").unwrap();
    assert_eq!(
        session
            .run("x=getfield(s,'a','tags',{2});disp(iscell(x)+0);disp(x{1})")
            .unwrap()["text"],
        "1\nHz\n"
    );
    for invalid in [
        "getfield(s,'a','tags',{3})",
        "getfield(s,'a','tags',{2,1})",
        "getfield(s,'a','tags',{1.5})",
        "getfield(s,'a','tags',{true})",
        "setfield(s,'a','tags',{1},5)",
        "setfield(s,'a','tags',{0},{1})",
        "setfield(s,'a','1',42)",
        "setfield(s,'a','tags','unknown',42)",
        "getfield(s,'missing','tags')",
        "isfield(s,{'a',3})",
    ] {
        assert!(session.run(invalid).is_err(), "{invalid}");
    }
    assert!(session
        .run(&format!("setfield(s,{}5)", "'a',".repeat(17)))
        .is_err());
    assert_eq!(
        session
            .run("y=getfield(s,'a','tags');disp(y{1});disp(y{2})")
            .unwrap()["text"],
        "rpm\nHz\n"
    );
}
