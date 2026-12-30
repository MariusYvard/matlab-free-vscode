use mfv_core::Session;

fn run(source: &str) {
    Session::default()
        .run(source)
        .unwrap_or_else(|e| panic!("{source}\n{e}"));
}

#[test]
fn shared_matlab_reference_script_executes() {
    run(include_str!("../../test/parity/signal068_cases.m"));
}

#[test]
fn cascade_keeps_small_root_gain_and_column_orientation() {
    run("S=[2 -2e12 2 1 -0.5 0.0625;1 0 1 1 0 0];
         [z,p,k]=sos2zp(S,3);
         assert(k==6);assert(isequal(size(z),[4 1]));assert(isequal(size(p),[4 1]));
         assert(abs(min(abs(z))-1e-12)<1e-24);
         [b,a]=zp2tf(z,p,k);
         assert(abs(b(1)-6)<1e-12);assert(abs(b(5)-6)<1e-12);
         assert(isequal(a,[1 -0.5 0.0625 0 0]));");
}

#[test]
fn gains_multiple_outputs_and_reduced_order() {
    run("[b,a]=zp2tf([1 2;Inf 1],[0.25;0.5],[1;2]);
         assert(isequal(b,[0 1 -1;2 -6 4]));
         assert(isequal(a,[1 -0.75 0.125]));
         [n,d]=zp2tf([],[],4);assert(n==4);assert(d==1);
         [z,p,k]=sos2zp([0 2 -1 1 0 0]);assert(z==0.5);assert(k==2);
         [u,v]=sos2tf(single([2 -1 0 1 0 -0.5]));
         assert(isa(u,'single'));assert(isa(v,'single'));");
}

#[test]
fn stability_schur_recursion_checks_interior_and_leading_scale() {
    run("assert(isstable(1,[2 -1 0.5]));
         assert(isstable(1,[1 0.2i 0.125]));
         assert(isstable(1,[1e-200 -2e-201 1e-202]));
         assert(~isstable(1,[1 0 1]));
         assert(~isstable(1,[1 -2 0.5]));
         assert(~isstable([1 0 0 1 -0.25 0;1 0 0 1 -1.5 0]));
         assert(islogical(isstable(single(1),single(1))));");
}

#[test]
fn single_precision_feedback_rounds_each_sample_and_resets_channels() {
    // A unit increment after 2^24 is lost in f32. Rounding only the
    // final result of a double precision filter would give 1 instead.
    run("x=[16777216 1 -16777216;1 2 3];S=[1 0 0 1 -1 0];
         y=sosfilt(single(S),x,2);z=sosfilt(S,single(x),2);
         assert(isa(y,'single'));assert(isa(z,'single'));
         assert(y(1,3)==0);assert(y(2,3)==6);assert(isequal(y,z));
         d=sosfilt(S,x,2);assert(d(1,3)==1);");
}

#[test]
fn invalid_sections_roots_arity_and_gains_are_rejected() {
    for code in [
        "b=sos2tf([1 2 3])",
        "b=sos2tf([1 0 0 1 0 0],1i)",
        "[a,b,c]=sos2tf([1 0 0 1 0 0])",
        "b=sos2zp([1 Inf 0 1 0 0])",
        "b=zp2tf([1;2i],[1;2],1)",
        "b=zp2tf([1;2],[1 2],1)",
        "b=zp2tf([1 2;2 3],[1;2],1)",
        "b=zp2tf([],Inf,1)",
        "b=isstable(1,[0 1])",
        "b=sosfilt([1 0 0 0 0 0],[1 2])",
    ] {
        assert!(Session::default().run(code).is_err(), "{code}");
    }
}
