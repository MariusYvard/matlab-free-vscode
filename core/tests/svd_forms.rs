use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn legacy_zero_retains_nullspace_of_wide_inputs() {
    assert_eq!(
        output("A=[1 2 3;4 5 6]; [u,s,v]=svd(A,0);disp(size(s));disp(size(v));[u,s,v]=svd(A',0);disp(size(u));disp(size(s));disp(size(v))"),
        "2\t3\n3\t3\n3\t2\n2\t2\n2\t2\n"
    );
    assert_eq!(
        output("A=[3 0 0;0 2 0];disp(svd(A,'matrix'));disp(svd(A,'econ','matrix'));[u,s]=svd(A,'vector');disp(s)"),
        "3\t0\t0\n0\t2\t0\n3\t0\n0\t2\n3\n2\n"
    );
}

#[test]
fn cached_spectrum_tracks_tolerance_shape_and_mutations() {
    assert_eq!(
        output("A=eye(8); A(2,2)=4; a=svd(A); a(1)=77; disp(cond(A));disp(rank(A,1));disp(rank(A)); A(8,8)=0;disp(isinf(cond(A,2)));disp(rank(A));d=svd(A,'matrix');disp(d(1,1))"),
        "4\n1\n8\n1\n7\n4\n"
    );
    assert_eq!(
        output("A=[1.9 0; 0 6e-16];disp(rank(A));disp(rank(A,7e-16))"),
        "2\n1\n"
    );
    assert_eq!(
        output("A=[3+4i 0 0;0 -2i 0];disp(svd(A));disp(cond(A))"),
        "5\n2\n2.5\n"
    );
}

#[test]
fn invalid_options_cannot_reuse_a_cached_result() {
    let mut s = Session::default();
    s.run("A=eye(8); x=svd(A);").unwrap();
    for expr in [
        "svd(A,1)",
        "svd(A,'econ','econ')",
        "svd(A,'vector','matrix')",
        "rank(A,-1)",
        "cond(A,3)",
        "cond(A,'other')",
        "svd([NaN 0;0 1],'invalid')",
        "svd([Inf 0;0 1],'matrix','vector')",
        "svd(Inf*eye(257))",
        "svd(eye(257))",
    ] {
        assert!(s.run(expr).is_err(), "{expr}");
    }
}

#[test]
fn nonfinite_spectrum_does_not_read_or_poison_the_finite_cache() {
    let mut s = Session::default();
    s.run("A=eye(8); x=svd(A);").unwrap();
    assert_eq!(
        s.run("y=svd([NaN 0;0 1]);disp(size(y));disp(isnan(y));disp(class(y));")
            .unwrap()["text"],
        "2\t1\n1\n1\ndouble\n"
    );
    assert_eq!(
        s.run("y=svd(single([Inf 0 0;0 1 0]));disp(size(y));disp(isnan(y));disp(class(y));")
            .unwrap()["text"],
        "2\t1\n1\n1\nsingle\n"
    );
    assert_eq!(
        s.run("A(1,1)=-Inf;disp(all(isnan(svd(A,'econ','vector'))));A(1,1)=1;disp(sum(svd(A)));")
            .unwrap()["text"],
        "1\n8\n"
    );
}

#[test]
fn vector_example_reconstructs_both_factors() {
    assert_eq!(
        output(include_str!("../../examples/conditionnement.m")),
        "1\n1\n"
    );
}

#[test]
fn extended_vector_norms_are_scaled_and_do_not_affect_matrix_rules() {
    assert_eq!(
        output("v=[3+4i -12i];disp(norm(v,-Inf));disp(round(norm(v,0.5)*1000));disp(round(norm([1e250 -1e250],4)/1e250*1000));disp(norm(zeros(3,1),3))"),
        "5\n32492\n1189\n0\n"
    );
    for expr in [
        "norm([1 2],0)",
        "norm([1 2],-3)",
        "norm(eye(2),-Inf)",
        "norm(eye(2),4)",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}

#[test]
fn square_condition_numbers_and_alternating_example() {
    assert_eq!(
        output("A=[1 0;0 2];disp(cond(A,1));disp(cond(A,Inf));disp(round(cond(A,'fro')*10));disp(isinf(cond(zeros(2),1)));disp(isinf(cond([1 2; 2 4],Inf)))"),
        "2\n2\n25\n1\n1\n"
    );
    assert!(Session::default().run("cond(ones(2,3),'fro')").is_err());
    assert_eq!(
        output(include_str!("../../examples/spectres_alternes.m")),
        "1\n1\n1\n"
    );
}
