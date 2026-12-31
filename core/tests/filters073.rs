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
        "buffer(single(1:5),3,2,[1 2])",
        "buffer(1:5,3,2,single([1 2]))",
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

#[test]
fn decibel_rounding_and_dynamic_range() {
    let mut s = Session::default();
    for line in [
        "x=single([0.5 2 4]);p=db(x,'power');assert(isa(p,'single'));",
        "assert(isequal(p,single([-3.01031494140625 3.01031494140625 6.020599365234375])));",
        "assert(isequal(db(x,'power',50),p));assert(db(single(2.8))==single(8.94317626953125));",
        "assert(db(single(1+2^-23),'power')==0);assert(db(1+2^-23,'power')>0);",
        "assert(db(single(1),50)==single(-16.98968505859375));",
        "v=single([1e-30 1e30]);assert(all(isfinite(db(v,'power'))));",
        "a=db(v);assert(all(isinf(a)));assert(a(1)<0);assert(a(2)>0);",
        "a=db(single([0 1e-45 Inf NaN]),'power');assert(isinf(a(1)));assert(a(1)<0);",
        "assert(isfinite(a(2)));assert(isinf(a(3)));assert(a(3)>0);assert(isnan(a(4)));",
    ] {
        s.run(line).unwrap_or_else(|e| panic!("{line} {e}"));
    }
}

#[test]
fn spectral_lags_preserve_orientation_and_normalization() {
    let mut s = Session::default();
    s.run("v=xcorr(ones(1,4096));assert(isequal(size(v),[1 8191]));assert(max(abs(v-[1:4096 4095:-1:1]))<1e-8);").unwrap();
    s.run("y=xcorr(ones(4250,1),4251,'unbiased');assert(isequal(size(y),[8503 1]));assert(y(1)==0);assert(y(end)==0);assert(max(abs(y(3:end-2)-1))<1e-8);").unwrap();
    s.run("x=sin((1:4800)/128);r=xcorr(x,4799,'coeff');assert(abs(r(4800)-1)<1e-12);assert(abs(r(4900)-sum(x(101:end).*x(1:end-100))/sum(x.*x))<1e-11);").unwrap();
}
