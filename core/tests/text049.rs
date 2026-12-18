use mfv_core::Session;
#[test]
fn matlab_character_vectors_and_cells() {
    let mut s = Session::default();
    s.run(include_str!("../../test/parity/scripts049.m"))
        .unwrap();
    let out=s.run("disp(concat049);disp(cells049);disp(fields049);disp(runs049);disp(raw049);disp(ws049);disp(delims049)").unwrap();
    assert_eq!(
        out["text"],
        "1\n6\t3\n1\t2\t1\n3\t1\n1\t0\t1\t0\n3\t3\t5\n1\t2\t5\n"
    );
    let out=s.run("disp(strcmp(strcat({'a ';'b'},'!'),'a !'));[p,d]=strsplit('β/🚀//', '/');disp(strlength(p));disp(strcmp(d,'//'))").unwrap();
    assert_eq!(out["text"], "1\n0\n1\t2\t0\n0\t1\n");
}
#[test]
fn errors_preserve_the_callers_workspace() {
    let mut s = Session::default();
    s.run("n=42;").unwrap();
    for expr in [
        "strsplit('abc','')",
        "strsplit('abc','b','DelimiterType','RegularExpression')",
        "strcat({'a';'b'},{'c','d'})",
        "strcat('x',7)",
        "strsplit('x',{1,2})",
    ] {
        assert!(s.run(&format!("n=1; bad={expr};")).is_err(), "{expr}");
        assert_eq!(s.run("disp(n)").unwrap()["text"], "42\n");
    }
}
