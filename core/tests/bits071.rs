use mfv_core::Session;
#[test]
fn telemetry_and_signed_words() {
    let mut s = Session::default();
    s.run(include_str!("../../examples/telemetry071.m"))
        .unwrap();
    s.run("a=bitshift(int8([-128 -1 127]),-2);assert(isa(a,'int8'));assert(isequal(double(a),[-32 -1 31]));assert(double(bitset(int32(0),32))==-2147483648);assert(double(bitcmp(uint32(0)))==4294967295);assert(bitcmp(0,'int8')==-1);assert(bitshift(1,64)==0);assert(bitshift(8,-64)==0);assert(bitget(8,4)==1);").unwrap();
    let mut t = Session::default();
    t.open(&s.save().unwrap(), true).unwrap();
    t.run("assert(isa(ack,'uint8'));assert(isequal(double(ack),[1 2 7 127]));")
        .unwrap();
}
#[test]
fn axes_positions_masks_and_errors() {
    let mut s = Session::default();
    s.run("x=bitxor(uint16([0;3]),uint16([0 1 2]));assert(isequal(double(x),[0 1 2;3 2 1]));y=bitget(uint8(129),8:-1:1);assert(isequal(double(y),[1 0 0 0 0 0 0 1]));z=bitand(uint32(reshape(1:12,2,3,2)),3);assert(isequal(size(z),[2 3 2]));assert(isempty(bitxor(uint8([]),0)));").unwrap();
    s.run("assert(islogical(bitand(true,false)));assert(double(bitxor(uint8(2),uint8(3),'uint8'))==1);").unwrap();
    for expr in [
        "bitxor(uint8(2),[1 2])",
        "bitcmp(int8(2),'uint8')",
        "bitget(1,0)",
        "bitset(int8(2),9)",
        "bitcmp(1.2)",
        "bitand(-1,2)",
        "bitxor(1,NaN)",
        "bitand(int16(1),uint8(2))",
        "bitshift(1,1.5)",
        "bitget([1 2],[1 2 3])",
        "bitset(0,1,2)",
        "bitand(1i,1)",
    ] {
        assert!(s.run(&format!("v={expr};")).is_err(), "{expr}");
    }
}

#[test]
fn integer_reductions_and_rearrangements() {
    let mut s = Session::default();
    s.run("A=int8([3 1 2]); B=sort(A); assert(isa(B,'int8'));assert(isequal(double(B),[1 2 3]));assert(isa(sum(A),'double'));assert(sum(A)==6);[D,I]=sort(A);assert(isa(D,'int8'));assert(isa(I,'double'));assert(isequal(I,[2 3 1]));[H,J]=max(A);assert(isa(H,'int8'));assert(isa(J,'double'));assert(double(H)==3);assert(isequal(double(flip(A)),[2 1 3]));assert(isa(diff(A),'int8'));assert(isequal(double(diff(A)),[-2 1]));").unwrap();
}

#[test]
fn integer_scans_saturate_before_the_next_operation() {
    let mut s = Session::default();
    s.run("A=int8([120 30 -10]);B=cumsum(A);assert(isa(B,'int8'));assert(isequal(double(B),[120 127 117]));C=cumprod(int8([-128 -2 -1]));assert(isequal(double(C),[-128 127 -127]));assert(isequal(double(cumsum(A,2,'reverse')),[127 20 -10]));").unwrap();
    s.run("B=uint8([1 2 3]);assert(isequal(double(B./2),[1 1 2]));assert(isequal(double(power(B,2)),[1 4 9]));assert(isequal(double(mod(B,2)),[1 0 1]));assert(isequaln(B,B));assert(isequal(double(bitxor(B,2)),[3 0 1]));").unwrap();
    for name in ["std", "var", "isdiag", "issymmetric", "ishermitian"] {
        assert!(s.run(&format!("v={name}(B);")).is_err());
    }
}
