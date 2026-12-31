use mfv_core::Session;

fn check(code: &str) {
    Session::default()
        .run(code)
        .unwrap_or_else(|e| panic!("{code} : {e:?}"));
}

#[test]
fn pivoted_rectangular_solves_return_basic_solutions() {
    check("A=[1 2 3;4 5 6]; X=mldivide(A,A); assert(norm(X-[1 0.5 0;0 0 0;0 0.5 1],'fro')<1e-12); assert(norm(mrdivide(A,A)-eye(2),'fro')<1e-12);");
    check(
        r"A=[1 0;0 1;1 1]; b=[1;1;3]; x=A\b; assert(norm(x-[4;4]/3)<1e-12); assert(norm(b'/A'-x')<1e-12);",
    );
    check(r"A=ones(2,3); X=A\[1;3]; assert(norm(X-[2;0;0])<1e-12);");
    check("A=[1+1i 3+1i]; x=mldivide(A,2); assert(norm(x-[0;0.6-0.2i])<1e-12);");
    check("A=single([1 2;3 4;5 6]); X=mldivide(A,A); assert(isa(X,'single')); assert(norm(X-eye(2),'fro')<1e-5);");
    check("A=reshape(single(1:8),2,2,2); z=mldivide(A,2); assert(isa(z,'single')); assert(z(2,2,2)==0.25);");
}

#[test]
fn single_rectangular_solves_keep_residuals_small_for_multiple_rhs() {
    // The basic solution selects columns 3 and 1. Its final column is
    // mathematically [0;0;1], even if a single-precision QR leaves a
    // small residual at the first component. Check both X and A*X.
    for source in ["[1 2 3;4 5 6]", "[1 2 3;4 5 6]+0.5i"] {
        check(&format!(
            "A=single({source});X=mldivide(A,A);assert(isa(X,'single'));assert(norm(X-[1 0.5 0;0 0 0;0 0.5 1],'fro')<2e-6);assert(norm(A*X-A,'fro')<2e-6);"
        ));
    }
    check("v=single([1;2;3]+0.5i); x=mldivide(v,v); y=mrdivide(v',v'); assert(isa(x,'single')); assert(isa(y,'single')); assert(abs(x-1)<1e-6); assert(abs(y-1)<1e-6);");
}

#[test]
fn reciprocal_condition_and_selected_cholesky_triangle() {
    check("A=[0.75 0.25;0.25 0.5];assert(abs(rcond(A)-0.3125)<1e-12); assert(rcond(ones(2))==0);assert(isa(rcond(single(A)),'single'));");
    check("A=[4 1i;-1i 2]; R=chol(A); assert(norm(R'*R-A,'fro')<1e-12); L=chol(A,'lower'); assert(norm(L*L'-A,'fro')<1e-12);");
    check("R=chol([4 2;99 2]);assert(norm(R-[2 1;0 1],'fro')<1e-12);L=chol([4 99;2 2],'lower');assert(norm(L-[2 0;1 1],'fro')<1e-12);");
}

#[test]
fn matrix_functions_support_jordan_blocks_and_complex_schur_forms() {
    check("A=[1 2;0 1]; N=A-eye(2); assert(norm(expm(N)-A,'fro')<1e-12); assert(norm(logm(A)-N,'fro')<1e-12); assert(norm(sqrtm(A)-[1 1;0 1],'fro')<1e-12);");
    check("A=[0.75 0.25;0.25 0.5]+0.5i; R=sqrtm(A);assert(norm(R*R-A,'fro')<1e-10); assert(norm(expm(logm(A))-A,'fro')<1e-10);");
    check("A=[0 -1;1 0]; assert(norm(expm(pi*A)+eye(2),'fro')<1e-11); assert(abs(logm(-1)-1i*pi)<1e-12); assert(abs(sqrtm(-4)-2i)<1e-12);");
    check(
        "A=single([3 1;1 2]); R=sqrtm(A); assert(isa(R,'single')); assert(norm(R*R-A,'fro')<1e-5);",
    );
}

#[test]
fn invalid_or_numerically_unreliable_inputs_are_rejected() {
    for expr in [
        "chol([1 2;2 1])",
        "chol(1i)",
        "chol(eye(2),'bogus')",
        "expm([1 2 3])",
        "sqrtm([0 1;0 0])",
        "logm([1 0;0 0])",
        // Ordinary square division now emits a warning and returns IEEE
        // values (see parity071). Negative matrix powers remain strict.
        "[1 1;1 1]^(-1)",
        "mldivide(zeros(2,3),[1;1])",
        "mrdivide([1 2 3],[1 2])",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}
