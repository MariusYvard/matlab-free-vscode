use mfv_core::Session;
fn output(text: &str) -> String {
    Session::default().run(text).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}
#[test]
fn signs_periods_and_operators() {
    assert_eq!(output("disp(mod([-11 11 -3 3],[4 -4 -2 2]));disp(rem([-11 11 -3 3],[4 -4 -2 2]));disp(mod(3,0));disp(isnan(rem(3,0)));"),"1\t-1\t-1\t1\n-3\t3\t-1\t1\n3\n1\n");
    assert_eq!(
        output("disp(sinpi([-1.5 -1 0 0.5 2]));disp(cospi([-1 0.5 1]));disp(sign([-4 0 9]));"),
        "1\t0\t0\t1\t0\n-1\t0\t-1\n-1\t0\t1\n"
    );
    assert_eq!(
        output("disp(factorial([0 1 4]));disp(plus([1;2],[1 2]));disp(fix([-1.8 1.8]));"),
        "1\t1\t24\n2\t3\n3\t4\n-1\t1\n"
    );
}
#[test]
fn scalar_expansion_and_preserved_shapes() {
    assert_eq!(output("A=reshape(1:24,2,3,4); B=mod(A,5); C=sinh(A); disp(size(B));disp(size(C)); disp(A(2,3,4)); disp(B(2,3,4));"),"2\t3\t4\n2\t3\t4\n24\n4\n");
    assert_eq!(
        output("disp(pow2([1 2 4],[-1 1 2]));disp(nthroot(-8,3));"),
        "0.5\t4\t16\n-2\n"
    );
}
#[test]
fn dense_real_policy_and_transaction_rollback() {
    let mut s = Session::default();
    s.run("A=[4 1 9];").unwrap();
    for bad in [
        "realsqrt(-1)",
        "nthroot(-1,2)",
        "factorial(2.5)",
        "acosh(0,1)",
        "realpow(-1,0.5)",
        "fix('a')",
        "mod([1 2],[1 2 3])",
        "factorial(-1)",
        "plus(2)",
        "cosh(logical(1))",
        "sind(1,2)",
    ] {
        assert!(s.run(&format!("A(1)=99; z={bad};")).is_err(), "{bad}");
        assert_eq!(s.run("disp(A);").unwrap()["text"], "4\t1\t9\n");
    }
}

#[test]
fn concatenate_strided_pages_and_reject_invalid_shapes() {
    assert_eq!(output("A=reshape(1:8,2,2,2); B=cat(2,A,A); disp(size(B));disp(B(2,4,2));disp(size(cat(4,A,A)));"),"2\t4\t2\n8\n2\t2\t2\t2\n");
    for bad in [
        "cat(1,[1 2],[1 2 3])",
        "cat(0,1,1)",
        "cat(17,1,1)",
        "cat(3,ones(1,2),ones(2,1))",
        "cat(2,ones(800,800),ones(800,800))",
    ] {
        assert!(Session::default().run(bad).is_err(), "{bad}");
    }
}
