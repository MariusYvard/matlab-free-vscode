use mfv_core::Session;

fn verify(code: &str) {
    Session::default().run(code).unwrap();
}

#[test]
fn equal_nan_is_shape_sensitive_and_compares_every_argument() {
    verify(
        "A=[1+2i NaN Inf -Inf]; assert(~isequal(A,A)); assert(isequaln(A,A,single(A)));
         assert(~isequaln(A,A,[1+2i NaN Inf Inf])); assert(~isequaln(A,conj(A)));
         assert(isequaln(logical([1 0]),single([1 0]),[1 0]));
         assert(~isequaln([1 2],[1;2])); assert(~isequaln([1 1],1));
         T=reshape(1:8,2,2,2); assert(~isequaln(T,reshape(1:8,2,4)));
         assert(isequaln([],[])); assert(~isequaln([],0));",
    );
}

#[test]
fn membership_uses_first_column_major_index_and_keeps_orientation() {
    verify(
        "B=[4 7 9;7 4 1]; [tf,loc]=ismember([7;1;3;4],B);
         assert(islogical(tf)); assert(isa(loc,'double'));
         assert(isequal(tf,[1;1;0;1])); assert(isequal(loc,[2;6;0;1]));
         assert(isequal(ismember(single([1 0 2]),logical([0 1])),[1 1 0]));
         [t,k]=ismember(logical([1 0 1]),single([0 0 1]));
         assert(islogical(t)); assert(isequal(k,[3 1 3]));",
    );
}

#[test]
fn membership_excludes_nan_and_keeps_complex_components() {
    verify(
        "[t,k]=ismember([NaN 0 Inf -Inf 2+3i 2-3i],[NaN -0 -Inf Inf 2-3i]);
         assert(isequal(t,[0 1 1 1 0 1])); assert(isequal(k,[0 2 4 3 0 5]));
         [u,v]=ismember([1 2],[]); assert(isequal(u,v,[0 0])); assert(islogical(u));
         assert(isempty(ismember([],[])));",
    );
}

#[test]
fn membership_preserves_nd_shape_and_sparse_implicit_zero() {
    verify(
        "A=reshape(1:8,2,2,2); [t,k]=ismember(A,[8 2]);
         assert(isequal(t,reshape([0 1 0 0 0 0 0 1],2,2,2)));
         assert(isequal(k,reshape([0 2 0 0 0 0 0 1],2,2,2)));
         S=sparse([5 0;3 5]); assert(isequaln(S,full(S),S));
         [u,v]=ismember([0 5 3],S); assert(isequal(v,[3 1 2]));
         assert(isequal(ismember(S,3),[0 0;1 0]));",
    );
}

#[test]
fn malformed_calls_do_not_silently_change_semantics() {
    for code in [
        "x=isequaln(1);",
        "x=ismember(1);",
        "[a,b,c]=ismember(1,1);",
        "[a,b]=isequaln(1,1);",
        "x=ismember(1,1,'rows');",
    ] {
        assert!(Session::default().run(code).is_err(), "{code}");
    }
}
