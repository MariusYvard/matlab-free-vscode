use mfv_core::Session;

#[test]
fn vector_growth_preserves_orientation_aliases_and_original_end() {
    let mut s = Session::default();
    s.run("v=zeros(2,1);alias=v;for k=1:4;v(k+1)=k;end;assert(isequal(v,[0;1;2;3;4]));assert(isequal(alias,zeros(2,1)));").unwrap();
    s.run("z(2)=7;z(end+2)=z(end);z([4 6 6])=[5 1 4];assert(isequal(z,[0 7 0 5 0 4]));")
        .unwrap();
    s.run("a=single([1 2]);a(4)=3;assert(isa(a,'single'));assert(isequal(double(a),[1 2 0 3]));")
        .unwrap();
}

#[test]
fn matrix_growth_moves_columns_before_writing_and_rejects_bad_shapes() {
    let mut s = Session::default();
    s.run("m=[1 2;3 4];a=m;m(3,2:3)=[7 9];assert(isequal(m,[1 2 0;3 4 0;0 7 9]));assert(isequal(a,[1 2;3 4]));").unwrap();
    s.run("p(2,2)=8;assert(isequal(p,[0 0;0 8]));").unwrap();
    for invalid in [
        "m(4,4)=ones(2);",
        "m(1001,1000)=0;",
        "m(0)=1;",
        "m(2.5)=1;",
        "v=m(10);",
        "v=m(end+1,1);",
    ] {
        assert!(s.run(invalid).is_err(), "{invalid}");
        s.run("assert(isequal(m,[1 2 0;3 4 0;0 7 9]));").unwrap();
    }
}

#[test]
fn char_comparisons_and_formatted_assertions() {
    let mut s = Session::default();
    s.run("p=struct('mode','A','gain',4);if p.mode=='A';u=[-p.gain,p.gain];end;assert(isequal(u,[-4 4]));").unwrap();
    s.run(
        "assert(isequal('abc'~='aac',[false true false]));assert(isequal('AZ'>'B',[false true]));",
    )
    .unwrap();
    s.run("assert(2>1,'value %d',3);u=[1:0,2:3];assert(isequal(u,[2 3]));")
        .unwrap();
    let err = s
        .run("assert(1>2,'demo:range','value %d (%s)',3,'out');")
        .unwrap_err();
    assert!(
        err.contains("demo:range") && err.contains("value 3 (out)"),
        "{err}"
    );
    assert!(s.run("q='abc'=='xy';").is_err());
}

#[test]
fn repeated_growth_keeps_old_columns_and_snapshots() {
    let mut s = Session::default();
    s.run("v=1;for k=2:4096;v(end+1)=k;end;assert(isequal(v,1:4096));")
        .unwrap();
    s.run("A=reshape(1:20,4,5);saved=A;A(6,7)=100;assert(isequal(A(1:4,1:5),saved));assert(nnz(A)==21);assert(A(6,7)==100);").unwrap();
}

#[test]
fn subscript_roundtrip_scalar_expansion_and_folded_axes() {
    let mut s = Session::default();
    s.run("sz=[2 3 4];v=reshape(1:24,4,6);[a,b,c]=ind2sub(sz,v);assert(isequal(v,sub2ind(sz,a,b,c)));assert(isequal(size(c),[4 6]));").unwrap();
    s.run("assert(isequal(sub2ind([2 3],2,[1 2 3]),[2 4 6]));[i,j]=ind2sub(sz,24);assert(i==2 && j==12);assert(ind2sub(sz,24)==24);[i,j,k,p]=ind2sub(sz,13);assert(i==1 && j==1 && k==3 && p==1);").unwrap();
    s.run("assert(isempty(sub2ind([3 2],[],1)));").unwrap();
    for invalid in [
        "sub2ind([2 3],0,1)",
        "sub2ind([2 3],[1 2],[1;2])",
        "sub2ind([2 3],1,4)",
        "ind2sub([2 3],0)",
        "ind2sub(3,1)",
        "ind2sub([3.5 2],1)",
    ] {
        assert!(s.run(invalid).is_err(), "{invalid}");
    }
}
#[test]
fn accumarray_and_broadcast_functions() {
    let mut s = Session::default();
    s.run("q=accumarray([1;2;1;4],[2;3;5;7]);assert(isequal(q,[7;3;0;7]));assert(isequal(accumarray([1;2;1],1),[2;1]));").unwrap();
    s.run(
        "q=accumarray([2 2;1 1;2 2],[3;2;5],[2 3],@mean,-1);assert(isequal(q,[2 -1 -1;-1 4 -1]));",
    )
    .unwrap();
    s.run("q=bsxfun(@plus,[1;2],[3 4]);assert(isequal(q,[4 5;5 6]));assert(isequal(bsxfun(@times,[2;3],1:3),[2 4 6;3 6 9]));").unwrap();
    for invalid in [
        "accumarray([2;1],[5 3])",
        "accumarray([2;1],1,[1 1])",
        "accumarray([1 1000000;2 1],1)",
        "bsxfun(@plus,1:2,1:3)",
    ] {
        assert!(s.run(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn uniform_stream_matches_reference_twister_and_invalid_inputs_roll_back() {
    let mut s = Session::default();
    s.run("rng default;assert(abs(rand-0.8147236863931789)<1e-15);assert(abs(rand()-0.9057919370756192)<1e-15);").unwrap();
    s.run("rng(1,'twister');u=rand(2,2);assert(abs(u(1)-0.417022004702574)<1e-15);assert(abs(u(3)-0.00011437481734488664)<1e-15);").unwrap();
    s.run("rng(0);assert(isequal(randi([1 10],1,5),[9 10 2 10 7]));rng(1);")
        .unwrap();
    for invalid in [
        "rng(-1);",
        "rng('shuffle');",
        "rng(1.5);",
        "randi([4 3]);",
        "x=rand(4);assert(false);",
    ] {
        assert!(s.run(invalid).is_err(), "{invalid}");
    }
    s.run("assert(abs(rand()-0.417022004702574)<1e-15);")
        .unwrap();
}
