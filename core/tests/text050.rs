use mfv_core::Session;
#[test]
fn labels_and_conversions() {
    let mut s = Session::default();
    s.run(include_str!("../../test/parity/scripts050.m"))
        .unwrap();
    let out = s
        .run("disp(split050);disp(join050);disp(values050);disp(label050);disp(cell050)")
        .unwrap();
    assert_eq!(out["text"], "1\n0\n4\n0\n1\n1.25\t-3\t200\n1\n7\n");
}
#[test]
fn bounded_format_and_bad_conversions() {
    let mut s = Session::default();
    for bad in [
        "sprintf('%.17f',1)",
        "sprintf('%d',1.25)",
        "sprintf('%s',1)",
        "split('a','')",
        "strjoin({1,2})",
    ] {
        assert!(s.run(bad).is_err(), "{bad}");
    }
    assert_eq!(
        s.run("disp(isnan(str2double('abc')))").unwrap()["text"],
        "1\n"
    );
}
