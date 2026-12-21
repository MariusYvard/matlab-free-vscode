use mfv_core::Session;
#[test]
fn sensors_preserve_source_and_cell_shape() {
    let mut s = Session::default();
    s.run(include_str!("../../test/parity/scripts051.m"))
        .unwrap();
    assert_eq!(
        s.run("disp(fields051);disp(prefix051);disp(suffix051);disp(types051)")
            .unwrap()["text"],
        "7\t3\t0\n4\t5\n2\t3\n1\t0\t3\n"
    );
    for bad in [
        "rmfield(sensor051,'unknown')",
        "setfield(sensor051,'3',7)",
        "cellstr({1})",
    ] {
        assert!(s.run(bad).is_err());
    }
    assert_eq!(s.run("disp(sensor051.offset)").unwrap()["text"], "-2\n");
}

#[test]
fn cached_solve_with_pivot_and_changing_rhs() {
    let mut s = Session::default();
    s.run("A=eye(24);A(1,1)=0;A(2,1)=2;A(1,2)=1;b=ones(24,1);")
        .unwrap();
    for k in [1, 3, 7, -4] {
        let src = format!("b(3)={k};x=A\\b;assert(norm(A*x-b)<1e-12);");
        s.run(&src).unwrap();
    }
}
