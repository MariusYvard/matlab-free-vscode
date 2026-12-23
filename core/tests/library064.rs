use mfv_core::Session;
fn run(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .trim()
        .to_owned()
}
#[test]
fn tails_and_shapes() {
    assert_eq!(run("disp(abs(betainc(0.99,1,10,'upper')/1e-20-1)<1e-12);disp(abs(gammainc(1000,1,'scaledupper')-0.001)<1e-15);disp(size(psi([])));disp(size(besselj(1,reshape(1:8,2,2,2))));"),"1\n1\n0\t0\n2\t2\t2");
}
#[test]
fn islands_and_edges() {
    assert_eq!(run("P=polyshape([0 6 6 0 NaN 1 5 5 1 NaN 2 4 4 2],[0 0 6 6 NaN 1 1 5 5 NaN 2 2 4 4]);disp([P.NumRegions P.NumHoles area(P)]);disp(isinterior(P,[0 1.5 3],[1 2 3]));"),"2\t1\t24\n1\n0\n1");
}
#[test]
fn invalid_arguments_preserve_bindings() {
    let mut session = Session::default();
    session.run("x=42;").unwrap();
    for bad in [
        "betainc(-1,1,1)",
        "betainc(1,2,-1)",
        "gammainc(1,-2)",
        "gammainc(1,1,'wrong')",
        "psi(0.5,1)",
        "psi(17,1)",
        "psi(-2)",
        "besseli([1 2],[1;2])",
        "besselj(1,2,3)",
        "betainc([],1,[1 2])",
        "polyshape([0 2 0 NaN 1 3 1],[0 0 2 NaN 0 0 2])",
    ] {
        assert!(session.run(&format!("x={bad};")).is_err(), "{bad}");
        assert_eq!(
            session.run("disp(x)").unwrap()["text"]
                .as_str()
                .unwrap()
                .trim(),
            "42"
        );
    }
}
