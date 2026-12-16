use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn calibrate_then_reuse_the_parameters() {
    let demo = Session::default()
        .run(include_str!("../../examples/normalisation.m"))
        .unwrap();
    assert_eq!(demo["text"], "2\t20\n1\t10\n1\t2\n2\t0\n-1\t-1\n");
    assert_eq!(demo["plots"].as_array().unwrap().len(), 1);
}

#[test]
fn normalization_along_rows_pages_and_complex_vectors() {
    assert_eq!(
        output(
            "a=[1 2 3;5 7 9];[b,c,s]=normalize(a,2);disp(round(b));disp(c);disp(round(s));disp(a)"
        ),
        "-1\t0\t1\n-1\t0\t1\n2\n7\n1\n2\n1\t2\t3\n5\t7\t9\n"
    );
    assert_eq!(output("a=reshape(1:24,2,3,4);[b,c,s]=normalize(a,3,'norm',1);disp(size(s));disp(s);disp(round(b(:,:,1).*s))"),
        "2\t3\n40\t48\t56\n44\t52\t60\n1\t3\t5\n2\t4\t6\n");
    assert_eq!(
        output(
            "x=normalize([3+4i -12i],'norm');disp(round(13*abs(real(x))));disp(round(13*imag(x)))"
        ),
        "3\t0\n4\t-12\n"
    );
}

#[test]
fn missing_values_and_constant_lanes() {
    assert_eq!(output("x=normalize([1 NaN 5],'center');disp(isnan(x));disp(x(1));disp(x(3));disp(normalize([5 5 5],'range'));disp(normalize([1;2;3],'zscore','std'))"),
        "0\t1\t0\n-2\n2\n0\t0\t0\n-1\n0\n1\n");
}

#[test]
fn reject_unsupported_methods_and_mismatched_calibration() {
    for expr in [
        "normalize(1,0)",
        "normalize(1,'norm',-1)",
        "normalize(1,'norm',NaN)",
        "normalize([1 2],'center',[1 2],'scale',1)",
        "normalize([1 2],'center',1,'scale',0)",
        "normalize([1 2i],'range')",
        "normalize(1,'medianiqr')",
        "[a,b,c,d]=normalize([1 2])",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}
