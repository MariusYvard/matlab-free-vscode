use mfv_core::{handle, Session};
#[test]
fn integer_conversions_round_saturate_and_do_not_mutate_aliases() {
    let mut s = Session::default();
    s.run("A=[-Inf -128.5 -1.5 -0.5 0.5 1.5 127.5 Inf NaN]; B=int8(A); assert(isinteger(B)); assert(isa(B,'int8'));assert(isequal(double(B),[-128 -128 -2 -1 1 2 127 127 0])); assert(A(4)==-0.5); assert(isa(B(3),'int8')); assert(isequal(double(uint8(B)),[0 0 0 0 1 2 127 127 0]));").unwrap();
    s.run("assert(double(intmax('uint32'))==4294967295); assert(double(intmin('int32'))==-2147483648);assert(double(int8(126)+3)==127); assert(double(uint8(2)-5)==0);").unwrap();
    assert!(s.run("v=int8(3)+uint16(4);").is_err());
}
#[test]
fn integer_planes_and_axes_survive_mat_and_snapshot() {
    let mut s = Session::default();
    s.run("A=uint32([0 4294967295]);B=int32(-2147483648);C=int16(reshape(1:12,2,3,2)+0.5i); D=uint8(logical([]));E=int8(single([-5.5 128]));F=uint16(65535);").unwrap();
    let data = s.save().unwrap();
    let mut t = Session::default();
    t.open(&data, true).unwrap();
    assert_eq!(t.save().unwrap(), data);
    let bytes = handle(&mut t, 3, b"checkpoint-v2").unwrap();
    let mut restored = Session::default();
    handle(&mut restored, 35, &bytes).unwrap();
    assert_eq!(restored.save().unwrap(), data);
    restored.run("assert(isa(C,'int16'));assert(isequal(size(C),[2 3 2]));assert(double(C(2,3,2))==12+1i);assert(double(A(2))==4294967295);assert(isempty(D));").unwrap();
}

#[test]
fn instrument_example() {
    Session::default()
        .run(include_str!("../../examples/arrays070.m"))
        .unwrap();
}
