use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn gradient_endpoints_nonuniform_and_complex() {
    assert_eq!(
        output("x=[10;6;4;1;0];disp(gradient(x.^2,x));disp(x)"),
        "16\n14\n7\n4\n1\n10\n6\n4\n1\n0\n"
    );
    assert_eq!(
        output("z=gradient([1+2i 3+4i 9-2i],0.5);disp(real(z));disp(imag(z))"),
        "4\t8\t12\n4\t-4\t-12\n"
    );
    assert_eq!(
        output("disp(gradient([7 10]));disp(gradient(5))"),
        "3\t3\n0\n"
    );
}

#[test]
fn gradient_uses_cartesian_order_then_higher_axes() {
    assert_eq!(
        output(
            "a=[0 1 9;4 5 13];[x,y]=gradient(a,[0 1 3],[0 2]);disp(x);disp(y);disp(gradient(a,1))"
        ),
        "1\t3\t4\n1\t3\t4\n2\t2\t2\n2\t2\t2\n1\t4.5\t8\n1\t4.5\t8\n"
    );
    assert_eq!(
        output("v=reshape(1:24,2,3,4);[x,y,z]=gradient(v,2,0.25,3);disp(size(z));disp(x(:,:,2));disp(y(:,:,4));disp(z(:,:,1))"),
        "2\t3\t4\n1\t1\t1\n1\t1\t1\n4\t4\t4\n4\t4\t4\n2\t2\t2\n2\t2\t2\n"
    );
}

#[test]
fn polynomial_product_quotient_and_complex_antiderivative() {
    assert_eq!(
        output("a=[1 -3 2];b=[1 0 1];disp(polyder(a,b));[n,d]=polyder(a,b);disp(n);disp(d)"),
        "4\t-9\t6\t-3\n3\t-2\t-3\n1\t0\t2\t0\t1\n"
    );
    assert_eq!(
        output("c=polyint([2+4i 5],3i);disp(real(c));disp(imag(c));disp(imag(polyder(c)));disp(polyder(5));disp(polyint(7))"),
        "1\t5\t0\n2\t0\t3\n4\t0\n0\n7\t0\n"
    );
    assert_eq!(
        output("[n,d]=polyder(5,[1 2]);disp(n);disp(d);[n,d]=polyder(3,2);disp(n);disp(d)"),
        "-5\n1\t4\t4\n0\n4\n"
    );
}

#[test]
fn derivative_demo_and_parity_inputs_execute_in_a_clean_session() {
    let demo = Session::default()
        .run(include_str!("../../examples/derivees.m"))
        .unwrap();
    assert_eq!(demo["text"], "3\t-4\t1\n2\n");
    assert_eq!(demo["plots"].as_array().unwrap().len(), 1);
    Session::default()
        .run(include_str!("../../test/parity/derivatives.m"))
        .unwrap();
}

#[test]
fn reject_bad_grids_and_inconsistent_coefficients() {
    for expr in [
        "gradient()",
        "gradient([1 2 3],0)",
        "gradient([1 2 3],[1 2])",
        "gradient([1 2 3],[1 2 2])",
        "gradient([1 2 3],[1 0 2])",
        "gradient([1 2 3],1i)",
        "gradient([1 2;3 4],1,[1 2 3])",
        "gradient(reshape(1:8,2,2,2),1,2)",
        "[a,b,c]=gradient([1 2;3 4])",
        "polyder([1 2;3 4])",
        "[a,b]=polyder([1 2])",
        "[a,b]=polyder([1 2],[0 0])",
        "polyint([1 2],[2 3])",
        "[a,b]=polyint([1 2])",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}
