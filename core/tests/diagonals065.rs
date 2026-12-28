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

#[test]
fn numeric_equality_preserves_shape_and_nan_semantics() {
    let mut s = Session::default();
    s.run("sp=sparse([1 8],[1 2],[3+4i -2],8,3); mask=sparse(logical([0 1;1 0])); mix={42 sp mask single(1.25)};").unwrap();
    s.run("assert(issparse(sp)); assert(issparse(mask)); assert(isequal(full(sp),full(mix{2}))); assert(isa(mix{4},'single'));").unwrap();
    s.run("assert(isequal(sp,full(sp),mix{2})); assert(isequal(single(1),true,1)); assert(~isequal([1 2],[1;2]));").unwrap();
    s.run("x=[1 NaN]; assert(~isequal(x,x)); assert(isequal([],[])); assert(~isequal(sp,conj(full(sp))));").unwrap();
    s.run("x=reshape(1:8,[2 2 2]); assert(isequal(x,x)); assert(~isequal(x,reshape(1:8,[2 4])));")
        .unwrap();
    s.run("T=speye(10000); assert(isequal(T,T));").unwrap();
}
