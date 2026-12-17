use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn triangles_include_offset_diagonals_and_preserve_aliases() {
    assert_eq!(
        output("A=[1 2 3;4 5 6];L=tril(A,-1);U=triu(A,1);disp(L);disp(U);disp(A);disp(istril(L));disp(istriu(U));disp(istriu(A))"),
        "0\t0\t0\n4\t0\t0\n0\t2\t3\n0\t0\t6\n1\t2\t3\n4\t5\t6\n1\n1\n0\n"
    );
    assert_eq!(
        output("A=[1 2;3 4];disp(tril(A,1));disp(triu(A,-1));disp(tril(A,-9));disp(triu(A,9))"),
        "1\t2\n3\t4\n1\t2\n3\t4\n0\t0\n0\t0\n0\t0\n0\t0\n"
    );
}

#[test]
fn triangular_solve_and_conjugate_transpose_use_all_right_hand_sides() {
    assert_eq!(
        output("A=[1+2i 0;3 4];B=[1 2;3 4];X=linsolve(A,B,struct('LT',true));Y=linsolve(A,B,struct('LT',true,'TRANSA',true));disp(norm(A*X-B,'fro')<1e-10);disp(norm(A'*Y-B,'fro')<1e-10)"),
        "1\n1\n"
    );
    assert_eq!(
        output("disp(linsolve(2,[4 8]));disp(round(linsolve([0 1;2 3],[1;7])))"),
        "2\t4\n2\n1\n"
    );
}

#[test]
fn least_norm_solution_is_orthogonal_to_null_space() {
    assert_eq!(
        output("A=[1 0 1;0 1 1;1 1 2];b=[1;2;4];x=lsqminnorm(A,b);disp(norm(A'*(A*x-b))<1e-10);disp(abs([1 1 -1]*x)<1e-10);disp(lsqminnorm(zeros(2,3),[1;2]))"),
        "1\n1\n0\n0\n0\n"
    );
    assert_eq!(
        output("x=lsqminnorm([1 0;0 1e-9],[3;2],1e-6);disp(abs(round(x)))"),
        "3\n0\n"
    );
}

#[test]
fn reject_inconsistent_hints_singular_squares_and_invalid_shapes() {
    for expr in [
        "triu(eye(2),0.5)",
        "istril(eye(2),1)",
        "linsolve([1 1;1 1],[1;2])",
        "linsolve([1 2;0 3],[1;2],struct('LT',true))",
        "linsolve(eye(2),[1;2],struct('UT',true,'LT',true))",
        "linsolve(eye(2),[1;2],struct('POSDEF',true))",
        "linsolve(eye(2),[1 2])",
        "linsolve([1 2],[1])",
        "linsolve([1 1;2 2;3 3],[1;2;3])",
        "[x,r]=linsolve(eye(2),[1;2])",
        "lsqminnorm(eye(2),[1;2],-1)",
        "lsqminnorm(eye(2),[1;2],Inf)",
        "lsqminnorm([1 NaN],1)",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}

#[test]
fn dense_solve_demo_and_reference_inputs_execute() {
    let demo = Session::default()
        .run(include_str!("../../examples/resolution.m"))
        .unwrap();
    assert_eq!(demo["text"], "2\n21\n21\n0\n3\n3\n");
    assert_eq!(demo["plots"].as_array().unwrap().len(), 1);
    Session::default()
        .run(include_str!("../../test/parity/systems.m"))
        .unwrap();
}
