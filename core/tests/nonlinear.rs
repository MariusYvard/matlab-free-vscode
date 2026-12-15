use mfv_core::Session;
#[test]
fn square_system_and_stagnation() {
    let mut s = Session::default();
    s.run(include_str!("../../examples/non_lineaire.m"))
        .unwrap();
    assert_eq!(s.run("disp(etat)").unwrap()["text"], "1\n");
    assert_eq!(
        s.run("disp(max(abs(x-[2;1]))<1e-8)").unwrap()["text"],
        "1\n"
    );
    s.run("[y,f,flag,out]=fsolve(@(u) u.^2-[4 9],[2 3]);")
        .unwrap();
    assert_eq!(s.run("disp(out.funcCount)").unwrap()["text"], "1\n");
    assert_eq!(s.run("disp(size(y,2))").unwrap()["text"], "2\n");
    assert_eq!(
        s.run("[z,v,code]=fsolve(@(t) t^2+1,0);disp(code)").unwrap()["text"],
        "-2\n"
    );
    for bad in [
        "fsolve(@(x) x(1),[1;2])",
        "fsolve(@(x) x,ones(33,1))",
        "fsolve(@(x) x,1i)",
        "butter(7,[0.2 0.4])",
        "butter(2,[0.3 0.3])",
        "butter(2,[0.1 0.8],'high')",
    ] {
        assert!(s.run(bad).is_err(), "{bad}");
    }
}

#[test]
fn repeated_spectra_are_value_sensitive() {
    let mut s = Session::default();
    s.run("A=eye(16); d=svd(A); d(1)=99; e=svd(A); A(1,1)=3; g=svd(A); h=svd(reshape(A,8,32));")
        .unwrap();
    for (q, v) in [("e(1)", "1\n"), ("g(1)", "3\n"), ("numel(h)", "8\n")] {
        assert_eq!(s.run(&format!("disp({q})")).unwrap()["text"], v);
    }
}

#[test]
fn least_squares_bounds_and_overdetermined_systems() {
    let mut s = Session::default();
    s.run(include_str!("../../examples/ajustement.m")).unwrap();
    assert_eq!(
        s.run("disp(max(abs(p-[3;0.7]))<1e-7)").unwrap()["text"],
        "1\n"
    );
    s.run("[x,c,r,flag,info]=lsqnonlin(@(u) [u(1)-3;u(2)+1;u(2)+3],[1 1],[0 -4],[2 2]);")
        .unwrap();
    for (q, v) in [
        ("flag", "1\n"),
        ("abs(c-3)<1e-7", "1\n"),
        ("x(1)", "2\n"),
        ("abs(x(2)+2)<1e-7", "1\n"),
        ("numel(r)", "3\n"),
    ] {
        assert_eq!(s.run(&format!("disp({q})")).unwrap()["text"], v, "{q}");
    }
    for bad in [
        "lsqnonlin(@(x) x,0,1,-1)",
        "lsqnonlin(@(x) x,[1;2],0,1)",
        "lsqnonlin(@(x) x,1,2)",
    ] {
        assert!(s.run(bad).is_err());
    }
}
