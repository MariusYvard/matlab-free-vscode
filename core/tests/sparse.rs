use mfv_core::Session;
#[test]
fn canonical_triplets_and_products() {
    let mut s = Session::default();
    s.run(include_str!("../../test/parity/arrays.m")).unwrap();
    let mut show = |expr: &str| {
        s.run(&format!("disp({expr})")).unwrap()["text"]
            .as_str()
            .unwrap()
            .trim()
            .to_owned()
    };
    assert_eq!(show("sparseGram(2,2)"), "14");
    assert_eq!(show("sparseI(2)"), "3");
    assert_eq!(show("sparseJ(2)"), "2");
    assert_eq!(show("imag(sparseV(2))"), "2");
    assert_eq!(show("real(sparseSlice(1,1))"), "3");
    assert_eq!(show("real(sparseRight(3,2))"), "6");
    assert_eq!(show("imag(sparseLeft(3,2))"), "12");
    assert_eq!(show("nnz(speye(5,3)-speye(5,3))"), "0");
    assert_eq!(show("nnz(sparse([1 1],1,logical([1 1])))"), "1");
    assert_eq!(show("nnz(sparse(3,4))"), "0");
}
#[test]
fn large_sparse_round_trip_stays_small() {
    let mut s = Session::default();
    s.run("S=speye(25000); C=sparse([1+2i 0;0 2]); T=sparse(3,4);")
        .unwrap();
    let bytes = s.save().unwrap();
    assert!(bytes.len() < 450_000);
    let mut t = Session::default();
    t.open(&bytes, true).unwrap();
    assert_eq!(t.run("disp(nnz(S*S))").unwrap()["text"], "25000\n");
    assert_eq!(t.run("disp(imag(full(C(1,1))))").unwrap()["text"], "2\n");
    assert_eq!(t.run("disp(nnz(T))").unwrap()["text"], "0\n");
    for bad in [
        "full(S)",
        "S(:)",
        "sparse(0,1,1)",
        "sparse(1,4,1,2,2)",
        "sparse(2.5,1,1)",
        "sparse([1 2],[1 2 3],1)",
    ] {
        assert!(t.run(bad).is_err(), "{bad}")
    }
}

#[test]
fn pivoting_large_diagonal_and_transactional_errors() {
    let mut s = Session::default();
    s.run(r"Q=sparse([0 1;2 3]); x=Q\[1 2;5 10]; y=[4 8]/Q;")
        .unwrap();
    assert_eq!(s.run("disp(x(1,2))").unwrap()["text"], "2\n");
    assert_eq!(s.run("disp(y(1))").unwrap()["text"], "2\n");
    s.run(r"v=speye(25000)\ones(25000,1);").unwrap();
    for code in [
        r"x=sparse([1 2;2 4])\[1;1];",
        r"x=sparse(2,3)\[1;2];",
        r"x=speye(2)\ones(3,1);",
    ] {
        assert!(s.run(code).is_err(), "{code}");
    }
    assert_eq!(s.run("disp(x(1,2))").unwrap()["text"], "2\n");
    assert_eq!(s.run("disp(v(end))").unwrap()["text"], "1\n");
}
#[test]
fn conjugate_gradient_diagnostics_and_diagonal_preconditioning() {
    let mut s = Session::default();
    s.run("A=sparse([4 0;0 2]); b=[4;2]; [x,f,r,k,h]=pcg(A,b,1e-8,5,A);")
        .unwrap();
    assert_eq!(s.run("disp(k)").unwrap()["text"], "1\n");
    assert_eq!(s.run("disp(f)").unwrap()["text"], "0\n");
    assert_eq!(s.run("disp(length(h))").unwrap()["text"], "2\n");
    for (code, want) in [
        ("[x,f]=pcg(A,b,1e-12,1);", "1\n"),
        ("[x,f]=pcg(-A,b);", "4\n"),
        ("[x,f]=pcg(A,[0;0]);", "0\n"),
        ("[x,f]=pcg([4 1i;-1i 3],b);", "0\n"),
    ] {
        s.run(code).unwrap();
        assert_eq!(s.run("disp(f)").unwrap()["text"], want);
    }
    for bad in [
        "pcg(A,b,-1)",
        "pcg(A,b,[],2,[4 1;1 4])",
        "pcg(A,b,[],2,sparse([1 0;0 0]))",
    ] {
        assert!(s.run(bad).is_err())
    }
}
#[test]
fn butterworth_first_order_and_invalid_specs() {
    let mut s = Session::default();
    s.run("[b,a]=butter(1,0.5,'high');").unwrap();
    assert_eq!(s.run("disp(round(b(2),6))").unwrap()["text"], "-0.5\n");
    for bad in [
        "butter(0,0.2)",
        "butter(1,1)",
        "butter(2,[0.1 0.3])",
        "butter(3,0.25,'s')",
        "butter(13,0.5)",
    ] {
        assert!(s.run(bad).is_err(), "{bad}");
    }
}
