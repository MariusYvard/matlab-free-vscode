use mfv_core::Session;
fn run(text: &str) -> String {
    Session::default().run(text).unwrap()["text"]
        .as_str()
        .unwrap()
        .trim()
        .into()
}
#[test]
fn empty_arrays_carry_axes_and_class() {
    assert_eq!(run("A=single([]);B=logical([]);disp(class(A));disp(class(B));disp(class(sin(A)));disp(islogical(A<3));disp(size(zeros(0,7,'single')));"),"single\nlogical\nsingle\n1\n0\t7");
    assert_eq!(run("A=zeros(0,3);disp(size(transpose(A)));disp(sum(A,1));disp(prod(A,1));disp(size(A+ones(1,3)));"),"3\t0\n0\t0\t0\n1\t1\t1\n0\t3");
    assert!(Session::default().run("A=zeros(0,3)+ones(2,3);").is_err());
}
#[test]
fn empty_contractions_fill_output_and_preserve_aliases() {
    assert_eq!(run("A=zeros(2,0,'single'); B=A*zeros(0,3); disp(size(B));disp(class(B));disp(sum(B(:)));disp(size(A));"),"2\t3\nsingle\n0\n2\t0");
    assert_eq!(
        run("disp(mod(logical([0 1]),2));disp(rem(logical([0 1]),2));"),
        "0\t1\n0\t1"
    );
}
#[test]
fn mat_and_session_snapshots_preserve_empty_axes_and_types() {
    use mfv_core::handle;
    let mut s = Session::default();
    s.run("A=zeros(7,0,'single'); B=logical([]); C=zeros(0,5);D=complex(single([]),2);")
        .unwrap();
    let mat = s.save().unwrap();
    let mut copy = Session::default();
    copy.open(&mat, true).unwrap();
    let snapshot = handle(&mut copy, 3, b"checkpoint-v2").unwrap();
    assert!(snapshot.starts_with(b"MFVS0004"));
    let mut restored = Session::default();
    handle(&mut restored, 35, &snapshot).unwrap();
    assert_eq!(restored.save().unwrap(), mat);
    restored.run("assert(isequal(size(A),[7 0]));assert(islogical(B));assert(isequal(size(C),[0 5]));assert(isa(A,'single'));").unwrap();
}
