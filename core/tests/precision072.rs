use mfv_core::Session;
#[test]
fn single_rank_uses_single_spacing_but_does_not_change_explicit_tolerances() {
    Session::default().run("A=single([1 0;0 1e-7;0 0]);assert(rank(A)==1); assert(rank(double(A))==2);assert(rank(A,1e-9)==2);B=pinv(A);assert(B(2,2)==0);C=pinv(A,1e-9);assert(C(2,2)>1e6);x=single([1e-14 1e-10 1e-6]);v=pinv(x);assert(v(1)==0);assert(abs(v(2)-100)<0.001);").unwrap();
}
#[test]
fn trailing_zero_roots_are_deflated_exactly_before_the_eigensolve() {
    Session::default().run("r=roots([0 2 -6 0 0]);assert(isequal(r,[0;0;3]));r=roots([3 0 0]);assert(isequal(r,[0;0]));r=roots([1 1i 0]);assert(r(1)==0);assert(r(2)==-1i);").unwrap();
}
#[test]
fn opposing_infinities_contaminate_only_their_own_analytic_signal() {
    Session::default().run("a=hilbert([1 1;Inf 2;-Inf 3]);assert(all(isnan(real(a(:,1)))));assert(all(isnan(imag(a(:,1)))));assert(all(isfinite(a(:,2))));").unwrap();
}
