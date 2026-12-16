use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn filtering_keeps_the_anchor_of_an_even_kernel() {
    assert_eq!(
        output("x=[1 2 3]; h=[1 2]; disp(filter2(h,x)); disp(filter2(h,x,'full')); disp(filter2(h,x,'valid')); disp(h)"),
        "5\t8\t3\n2\t5\t8\t3\n5\t8\n1\t2\n"
    );
    assert_eq!(output("disp(isempty(filter2([2 1],1,'valid')))"), "1\n");
    assert_eq!(
        output("x=[1 2 3]; h=[1 2]; disp(imfilter(x,h,'conv','same')); disp(imfilter(x,h,'corr','full','circular')); disp(imfilter(x,h,'replicate'))"),
        "4\t7\t6\n5\t5\t8\t5\n5\t8\t9\n"
    );
}

#[test]
fn autocorrelation_conjugates_second_operand_only() {
    assert_eq!(
        output("a=[1 2i]; b=xcorr2(a); disp(real(b)); disp(imag(b)); disp(imag(filter2(a,1,'full'))); disp(imag(xcorr2(1,a))); disp(imag(a))"),
        "0\t5\t0\n-2\t0\t2\n2\t0\n-2\t0\n0\t2\n"
    );
}

#[test]
fn rotations_are_pagewise_and_preserve_aliases() {
    assert_eq!(
        output("a=reshape(1:12,2,3,2); b=rot90(a); disp(size(b)); disp(b(:,:,1)); disp(b(:,:,2)); c=rot90(a,-2); disp(c(:,:,2)); disp(a(:,:,2))"),
        "3\t2\t2\n5\t6\n3\t4\n1\t2\n11\t12\n9\t10\n7\t8\n12\t10\t8\n11\t9\t7\n7\t9\t11\n8\t10\t12\n"
    );
    assert_eq!(
        output("disp(rot90([1 2; 3 4],-1)); disp(islogical(rot90(true(2,3),5)))"),
        "3\t1\n4\t2\n1\n"
    );
}

#[test]
fn malformed_inputs_and_oversized_results_are_rejected() {
    for code in [
        "filter2(1,2,3)",
        "filter2(1,2,'other')",
        "xcorr2(1,2,3)",
        "xcorr2(ones(100,100))",
        "rot90(1,1.5)",
        "rot90(1,Inf)",
        "imfilter(ones(1,2000),ones(2000,1),'full')",
    ] {
        assert!(Session::default().run(code).is_err(), "{code}");
    }
}

#[test]
fn locate_template_and_draw_all_four_panels() {
    let response = Session::default()
        .run(include_str!("../../examples/correlation_image.m"))
        .unwrap();
    assert_eq!(response["text"], "5\t8\n");
    assert_eq!(response["plots"].as_array().unwrap().len(), 4);
}
