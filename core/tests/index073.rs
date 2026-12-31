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
