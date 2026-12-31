use mfv_core::Session;

fn check(source: &str) {
    Session::default().run(source).unwrap();
}

#[test]
fn dense_qr_supports_economy_and_full_outputs() {
    check("a=[2 5;3 4;7 -2];[q,r]=qr(a,0);assert(isequal(size(q),[3 2]));assert(isequal(size(r),[2 2]));assert(norm(q*r-a,'fro')<1e-12);assert(norm(q'*q-eye(2),'fro')<1e-12);");
    check("a=[2 5;3 4;7 -2];[q,r]=qr(a);assert(isequal(size(q),[3 3]));assert(isequal(size(r),[3 2]));assert(norm(q*r-a,'fro')<1e-12);assert(norm(q'*q-eye(3),'fro')<1e-12);assert(isequal(qr(a),r));");
    check("a=single([1 2 3;4 5 6]);[q,r]=qr(a,'econ');assert(isa(q,'single'));assert(isa(r,'single'));assert(norm(q*r-a,'fro')<1e-5);");
    check("a=[2+3i 5;1 2i;1-2i 6];[q,r]=qr(a,0);assert(norm(q*r-a,'fro')<1e-12);assert(norm(q'*q-eye(2),'fro')<1e-12);");
    check(
        "a=zeros(4,0);[q,r]=qr(a,0);assert(isequal(size(q),[4 0]));assert(isequal(size(r),[0 0]));",
    );
    for expr in [
        "qr(eye(2),1)",
        "qr(eye(2),'invalid')",
        "qr([NaN 1])",
        "qr(eye(257))",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}

#[test]
fn qr_of_a_wide_singular_direction_keeps_both_columns() {
    check("a=[1 2;2 4;3 6];[u,s,v]=svd(a,'econ');[q,r]=qr(flipud(v(:,2))',0);assert(isequal(size(q),[1 1]));assert(isequal(size(r),[1 2]));assert(abs(-r(2)/r(1)-2)<1e-12);");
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
    check("a=[1 2;3 6;5 10];assert(abs(cond(a)/7.447127886640936e15-1)<1e-12);assert(cond(a)==cond(a'));assert(rank(a)==1);");
    check("a=[3 0;0 4;0 0];assert(isequal(svd(a),[4;3]));assert(cond(a)==4/3);assert(isinf(cond([1 0;0 0;0 0])));");
    check("a=[1 2;3 -5;7 9;4 7];s=svd(a);assert(abs(sum(s.^2)-sum(a(:).^2))<1e-10);assert(max(abs(s-svd(a')))<1e-12);");
}

#[test]
fn short_bidiagonal_spectrum_separates_roundoff_from_numerical_rank() {
    check("a=single([1 -1;2 -2;4 -4;8 -8]);s=svd(a);assert(isa(s,'single'));assert(rank(a)==1);assert(abs(s(2)/7.72564476e-7-1)<1e-6);");
    check("a=[3 6 9;1 2 3;4 8 12];s=svd(a);assert(s(3)>0);assert(rank(a)==1);assert(abs(cond(a)/2.1359818574276616e32-1)<1e-11);");
    check("a=single([3 6 9;1 2 3;4 8 12]);s=svd(a);assert(rank(a)==1);assert(abs(s(2)/1.14518957e-6-1)<1e-6);assert(s(3)==0);assert(isinf(cond(a)));");
    check("a=[1 4 2;2 -5 1;3 4 6;4 1 -3];s=svd(a);assert(max(abs(s-svd(a')))<1e-12);assert(abs(sum(s.^2)-sum(a(:).^2))<1e-10);");
    check("a=[3 0 0;0 2 0;0 0 0];assert(isequal(svd(a),[3;2;0]));assert(isinf(cond(a)));assert(rank(a)==2);");
}

#[test]
fn scalar_reflectors_keep_the_rounded_input_and_the_rank_threshold() {
    check("a=single([1 1;1 1+1e-9]);assert(rank(a)==1);assert(isinf(cond(a)));assert(max(max(abs(pinv(a)-0.25)))<1e-6);");
    check("a=single([1 1;1 1+1e-5]);b=pinv(a);assert(rank(a)==2);assert(abs(cond(a)/402147.1875-1)<1e-6);assert(abs(b(1,1)/100537.2890625-1)<1e-6);");
    check("a=[1 1;1 1+1e-13];b=pinv(a);assert(rank(a)==2);assert(abs(cond(a)/4.005692875802572e13-1)<1e-11);assert(abs(b(1,1)/1.001423218950693e13-1)<1e-11);");
}

#[test]
fn single_deflation_and_repeated_roots_preserve_the_polynomial() {
    check("a=single([1 -3 1 4 -2 1 4 -8]);r=roots(a);assert(isa(r,'single'));assert(real(r(1))>0);assert(real(r(3))<0);assert(max(abs(poly(r)-a))<1e-5);");
    check("p=[1 -4 6 -4 1];r=roots(p);assert(max(abs(polyval(p,r)))<1e-12);assert(max(abs(poly(r)-p))<1e-11);");
}

#[test]
fn single_clusters_follow_real_schur_rotations_and_binary_scaling() {
    check("p=single([1 -4 6 -4 1]);r=roots(p);assert(isa(r,'single'));assert(abs(real(r(1))-1.01114380)<3e-6);assert(abs(imag(r(1))-0.01107035)<3e-7);assert(abs(imag(r(3))-0.01116194)<3e-7);assert(r(2)==conj(r(1)));assert(r(4)==conj(r(3)));assert(isequal(roots(p'),r));");
    check("r=roots(single([1 -4 6 -4 1]));s=roots(single([1 -8 24 -32 16]));assert(max(abs(s-2*r))<3e-6);");
    check("p=single([1 0 -2 0 1]);r=roots(p);assert(max(abs(polyval(p,r)))<2e-6);assert(r(1)<-1);assert(r(3)<1);assert(r(4)>1);");
}

#[test]
fn real_integer_correlation_rounds_after_cancellation() {
    check("x=[2147483647 1 2147483647];y=[2147483647 1 -2147483647];r=xcorr(x,y);assert(r(3)==1);assert(xcorr(x,y,0)==1);assert(isequal(xcorr(x,2),fliplr(xcorr(x,2))));");
    check("x=[1.25 -2 0.75];y=[2.5 0 0.5];assert(abs(xcorr(x,y,0)-3.5)<1e-13);");
}
