use mfv_core::Session;

#[test]
fn vectors_and_complex_values_do_not_mutate_the_workspace() {
    let mut session = Session::default();
    let result = session.run(
        "q=[2;1;0]; s=[0;0;1]; disp(cross(q,s)+5*s); disp(q); disp(cross(q,q)); disp(cross([1i 0 0],[0 1i 0]));"
    ).unwrap();
    assert_eq!(result["text"], "1\n-2\n5\n2\n1\n0\n0\n0\n0\n0\t0\t-1\n");
}

#[test]
fn rows_columns_and_higher_dimensions() {
    let mut session = Session::default();
    let result = session.run(
        "A=eye(3); B=[0 0 1;1 0 0;0 1 0]; disp(cross(A,B)); disp(cross(A,B,2)); X=reshape(1:12,2,2,3); Y=ones(2,2,3); Z=cross(X,Y); disp(size(Z)); disp(reshape(Z,4,3));"
    ).unwrap();
    assert_eq!(
        result["text"],
        concat!(
            "0\t1\t0\n0\t0\t1\n1\t0\t0\n",
            "0\t-1\t0\n0\t0\t-1\n-1\t0\t0\n",
            "2\t2\t3\n-4\t8\t-4\n-4\t8\t-4\n-4\t8\t-4\n-4\t8\t-4\n"
        )
    );
}

#[test]
fn rejects_invalid_dimensions_and_types() {
    for code in [
        "cross(1:3,1:2)",
        "cross(1:2,1:2)",
        "cross(1:3,1:3,0)",
        "cross(1:3,1:3,1)",
        "cross(1:3,1:3,3)",
        "cross(1:3,1:3,1.5)",
        "cross(true(1,3),1:3)",
        "cross('abc',1:3)",
    ] {
        assert!(Session::default().run(code).is_err(), "{code}");
    }
}
