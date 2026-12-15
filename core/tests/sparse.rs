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
