use mfv_core::Session;

#[test]
fn reshape_and_radix_reversal() {
    let mut s = Session::default();
    for line in [
 "x=reshape(1:16,8,2);[y,i]=bitrevorder(x);assert(isequal(y,x(i,:)));assert(isequal(bitrevorder(y),x));",
 "assert(isequal(digitrevorder(1:9,3),[1 4 7 2 5 8 3 6 9]));",
 "assert(isequal(buffer(1:8,4,2),[0 1 3 5;0 2 4 6;1 3 5 7;2 4 6 8]));",
 "assert(isequal(buffer(1:7,4,2,'nodelay'),[1 3 5;2 4 6;3 5 7;4 6 0]));",
 "assert(isequal(buffer(1:10,3,-2,1),[2 7;3 8;4 9]));",
 "assert(isa(buffer(single(1:16),4),'single'));",
 ] {s.run(line).unwrap_or_else(|e|panic!("{line} {e}"));}
    for bad in [
        "bitrevorder(1:3)",
        "digitrevorder(1:8,1)",
        "buffer(1:5,3,3)",
        "buffer(1:5,3,1,[1 2])",
        "buffer(1:5,3,-1,2)",
    ] {
        assert!(s.run(bad).is_err(), "{bad}");
    }
}

#[test]
fn decibels_and_filter_specs() {
    let mut s = Session::default();
    for line in [
 "assert(isequal(db([1 10 -100]),[0 20 40]));assert(db(100,'power')==20);assert(abs(db(10,100))<1e-12);",
 "[n,w]=buttord(0.08,0.3,3,60);assert(n==5);assert(abs(w-0.0810)<0.00005);",
 "[k,w]=buttord(0.3,0.08,3,60);assert(k==5);assert(w>0.08);assert(w<0.3);",
 "[b,a,n,m]=eqtflength([0 0 2],[4 0 3 -1]);assert(isequal(b,[0 0 2 0]));assert(isequal(a,[4 0 3 -1]));assert(n==2);assert(m==3);"
 ]{s.run(line).unwrap_or_else(|e|panic!("{line} {e}"));}
    for bad in [
        "db(2,0)",
        "db(-1,'power')",
        "buttord(0.1,0.1,2,40)",
        "buttord(0.2,0.3,20,10)",
        "eqtflength(ones(2),1)",
    ] {
        assert!(s.run(bad).is_err(), "{bad}");
    }
}
