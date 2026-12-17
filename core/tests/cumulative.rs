use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn axes_and_reverse_preserve_shape_and_inputs() {
    assert_eq!(
        output("A=[4 2 6; 2 5 3]; B=A; disp(cummax(A)); disp(cummin(A,2,'reverse')); disp(B); disp(cummax(A,4))"),
        "4\t2\t6\n4\t5\t6\n2\t2\t6\n2\t3\t3\n4\t2\t6\n2\t5\t3\n4\t2\t6\n2\t5\t3\n"
    );
    assert_eq!(
        output("disp(cummin([3 6 1 4]));disp(cumprod(1:4,'reverse'));disp(cumsum(1:4,1))"),
        "3\t3\t1\t1\n24\t24\t12\t4\n1\t2\t3\t4\n"
    );
}

#[test]
fn independent_slabs_and_singleton_prefixes() {
    assert_eq!(
        output("A=reshape(1:12,2,2,3); B=cumsum(A,2); disp(B(:,:,2)); C=cumprod(A,3,'reverse'); disp(C(:,:,2));"),
        "5\t12\n6\t14\n45\t77\n60\t96\n"
    );
    assert_eq!(
        output("A=reshape(1:6,1,1,3,2); B=cumsum(A); disp(size(B));disp(reshape(B,3,2))"),
        "1\t1\t3\t2\n1\t4\n3\t9\n6\t15\n"
    );
}

#[test]
fn missing_values_and_neutral_elements() {
    assert_eq!(
        output("A=[NaN 2 NaN 3]; disp(cumsum(A,'omitnan'));disp(cumprod(A,'forward','omitmissing'));disp(isnan(cummax(A)));disp(isnan(cummin(A,'includemissing')))"),
        "0\t2\t2\t5\n1\t2\t2\t6\n1\t0\t0\t0\n1\t1\t1\t1\n"
    );
    assert_eq!(
        output("disp(isnan(cumsum([1 NaN 2])));disp(isnan(cummax([1 NaN 2],'reverse','includenan')));disp(cumprod(NaN,3,'omitnan'))"),
        "0\t1\t1\n1\t1\t0\n1\n"
    );
}

#[test]
fn complex_extremes_use_modulus_then_phase() {
    assert_eq!(
        output("A=[1 -1i 1i -2]; disp(imag(cummax(A))); disp(imag(cummin(A))); disp(real(cummax(A)));disp(imag(cumprod(A)))"),
        "0\t0\t1\t0\n0\t-1\t-1\t-1\n1\t1\t0\t-2\n0\t-1\t0\t0\n"
    );
    assert_eq!(
        output("B=(1:4)>2;disp(islogical(cummin(B)));disp(islogical(cummax(B)));disp(islogical(cumsum(B)));disp(islogical(cumprod(B)))"),
        "1\n1\n0\n0\n"
    );
}

#[test]
fn unsupported_arguments_are_rejected() {
    for expr in [
        "cummin(1,-1)",
        "cummax(1,0)",
        "cumsum(1,2.1)",
        "cumprod(1,1i)",
        "cummax(1,'reverse','reverse')",
        "cummin(1,'omitnan','forward')",
        "cummax(1,'unused')",
        "cumprod(1,1,2)",
        "cummin({1,2})",
        "cummax(sparse(eye(2)))",
        "[a,b]=cummax(1)",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}

#[test]
fn parity_and_example_execute() {
    Session::default()
        .run(include_str!("../../test/parity/cumulative.m"))
        .unwrap();
    let demo = Session::default()
        .run(include_str!("../../examples/cumuls.m"))
        .unwrap();
    assert_eq!(demo["text"], "27\n27\n5\n");
    assert_eq!(demo["plots"].as_array().unwrap().len(), 2);
}
