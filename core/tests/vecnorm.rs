use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn sensor_example_and_row_vectors() {
    let demo = Session::default()
        .run(include_str!("../../examples/normes_capteurs.m"))
        .unwrap();
    assert_eq!(demo["text"], "5\t13\t7\t3\n3\n5\n12\n");
    assert_eq!(demo["plots"].as_array().unwrap().len(), 1);
    assert_eq!(
        output("v=[3+4i -12i];disp(vecnorm(v));disp(vecnorm(v,2,1));disp(vecnorm(v,1,2))"),
        "13\n5\t12\n17\n"
    );
}

#[test]
fn page_reduction_uses_matlab_dimension_order() {
    assert_eq!(output("a=reshape(1:24,2,3,4);b=vecnorm(a,1,3);disp(b);c=vecnorm(a,Inf,2);disp(size(c));disp(c(:,:,2));disp(vecnorm([-1 2;-3 4],3,5))"),"40\t48\t56\n44\t52\t60\n2\t1\t4\n11\n12\n1\t2\n3\t4\n");
}

#[test]
fn scaling_nonfinite_values_and_rejected_options() {
    assert_eq!(output("disp(round(vecnorm([1e250 -1e250],4)/1e250*1000));disp(isnan(vecnorm([NaN 2;Inf 4],Inf)));disp(vecnorm([0 0],0.5))"),"1189\n1\t0\n0\n");
    for expr in [
        "vecnorm(1,-Inf)",
        "vecnorm(1,0)",
        "vecnorm(1,2,0)",
        "vecnorm(1,2,1.5)",
        "[a,b]=vecnorm(1)",
        "vecnorm(1,'fro')",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}
