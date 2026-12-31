use mfv_core::Session;

fn check(source: &str) {
    Session::default().run(source).unwrap();
}

#[test]
fn companion_qr_respects_deflation_without_sorting_by_modulus() {
    check("p=[-3 -2 -1 0 1];r=roots(p);assert(abs(r(1)+0.8369540095849415)<1e-12);assert(imag(r(2))>0);assert(imag(r(3))<0);assert(max(abs(polyval(p,r)))<1e-12);");
    check("p=[0 3 3 5 5 9];r=roots(p);assert(real(r(1))>0);assert(real(r(3))<0);assert(max(abs(polyval(p,r)))<1e-11);");
    check("p=single([9;5;5;3;3;0]);r=roots(p);assert(isa(r,'single'));assert(r(1)==0);assert(real(r(2))>0);assert(real(r(4))<0);");
}

#[test]
fn companion_qr_preserves_scaling_and_conjugates() {
    for coefficients in [
        "[1 -6 11 -6]",
        "[3 7 -1 4 6]",
        "[1 3 5 7 11 13]",
        "[1 -1 4 -5 3 1 7]",
        "[1 4 -3 0 5 2 1 7 8 2]",
    ] {
        check(&format!("p={coefficients};r=roots(p);assert(numel(r)==length(p)-1);assert(max(abs(polyval(p,r)))<1e-7);assert(max(abs(roots(1024*p)-r))<1e-11);"));
    }
}

#[test]
fn rectangular_spectrum_retains_small_singular_values() {
    check("a=[1 2;2 4;4 8];s=svd(a);assert(s(2)>0);assert(abs(cond(a)/2.307408182562973e16-1)<1e-12);assert(rank(a)==1);assert(cond(a)==cond(a'));");
    check("a=[3 0;0 4;0 0];assert(isequal(svd(a),[4;3]));assert(cond(a)==4/3);assert(isinf(cond([1 0;0 0;0 0])));");
    check("a=[1 2;3 -5;7 9;4 7];s=svd(a);assert(abs(sum(s.^2)-sum(a(:).^2))<1e-10);assert(max(abs(s-svd(a')))<1e-12);");
}

#[test]
fn real_integer_correlation_rounds_after_cancellation() {
    check("x=[2147483647 1 2147483647];y=[2147483647 1 -2147483647];r=xcorr(x,y);assert(r(3)==1);assert(xcorr(x,y,0)==1);assert(isequal(xcorr(x,2),fliplr(xcorr(x,2))));");
    check("x=[1.25 -2 0.75];y=[2.5 0 0.5];assert(abs(xcorr(x,y,0)-3.5)<1e-13);");
}
