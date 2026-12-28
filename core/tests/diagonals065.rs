use mfv_core::Session;
#[test]
fn sparse_band_construction_replacement_and_extraction() {
    let mut s = Session::default();
    s.run(include_str!("../../test/parity/diagonals065_cases.m"))
        .unwrap();
    s.run("assert(r1(1,3)==11);assert(r2(1,3)==9);assert(r3(1,1)==1);assert(r4(3)==2);assert(r5(4,4)==0);assert(r6(3,3)==2);assert(r7(3,3)==7+1i);").unwrap();
    s.run("T=spdiags(1,[-1 0 1],10000,10000); assert(nnz(T)==29998);")
        .unwrap();
    for code in [
        "T=spdiags(1,[0 0],3,3);",
        "T=spdiags(1,0.2,3,3);",
        "T=spdiags([2;3],1,3,3);",
    ] {
        assert!(s.run(code).is_err());
    }
    s.run("assert(nnz(T)==29998);").unwrap();
}
