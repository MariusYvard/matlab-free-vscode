use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn unsorted_axes_keep_unreduced_dimensions() {
    assert_eq!(
        output("A=reshape(1:24,2,3,4); B=A; disp(sum(A,[3 1])); disp(size(mean(A,[1;2]))); disp(reshape(mean(A,[1;2]),1,4)); disp(sum(B,'all'));"),
        "84\t100\t116\n1\t1\t4\n3.5\t9.5\t15.5\t21.5\n300\n"
    );
    assert_eq!(
        output("A=reshape(1:12,1,1,3,4); disp(size(sum(A))); disp(reshape(sum(A),1,4)); disp(prod([1 2; 3 4],[1 2 6])); disp(sum([1 2],6));"),
        "1\t1\t1\t4\n6\t15\t24\t33\n24\n1\t2\n"
    );
}

#[test]
fn logical_and_numeric_output_types() {
    assert_eq!(
        output("A=reshape([0 NaN 0 0 1 0 0 NaN],2,2,2); disp(any(A,[2 3]));disp(any(A,'all'));disp(all(A,'all'));"),
        "1\n0\n1\n0\n"
    );
    assert_eq!(
        output("A=reshape((1:12)>4,2,2,3); disp(islogical(any(A,2)));disp(islogical(all(A,1)));disp(islogical(sum(A,6)));disp(islogical(prod(A,3)));disp(sum(A,'ALL'));"),
        "1\n1\n0\n0\n8\n"
    );
    assert_eq!(
        output("disp(any([0 NaN],'all'));disp(any([NaN 1i]));disp(all([0 NaN]));disp(any([]));disp(all([]));"),
        "0\n1\n0\n0\n1\n"
    );
}

#[test]
fn missing_samples_are_omitted_before_arithmetic() {
    assert_eq!(
        output("A=[NaN 2 3; NaN NaN 5];disp(sum(A,'omitnan'));disp(prod(A,1,'omitmissing'));disp(isnan(mean(A,'omitnan')));disp(mean(A,'all','omitnan')==10/3);disp(isnan(sum(A,1,'includemissing')));"),
        "0\t2\t8\n1\t2\t15\n1\t0\t0\n1\n1\t1\t0\n"
    );
    assert_eq!(
        output("disp(isnan(sum([Inf -Inf 2],'omitnan')));disp(sum([],'all'));disp(prod([]));disp(isnan(mean([])));"),
        "1\n0\n1\n1\n"
    );
}

#[test]
fn invalid_axes_and_options_are_rejected() {
    for expr in [
        "sum(1,[1 1])",
        "mean(1,[4 4])",
        "all(1,[1 2;3 4])",
        "sum(1,[1 2.5])",
        "sum(1,0)",
        "any(1,-1)",
        "mean(1,NaN)",
        "sum(1,1i)",
        "prod(1,'omitnan',1)",
        "sum(1,'all','all')",
        "any(1,'omitmissing')",
        "sum(1,'unknown')",
        "mean(1,'omitmissing','includenan')",
        "prod(1,1:17)",
        "mean({1,2})",
        "sum(sparse(eye(2)),[1 2])",
        "[a,b]=mean(1)",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}

#[test]
fn parity_and_example_execute() {
    Session::default()
        .run(include_str!("../../test/parity/reductions.m"))
        .unwrap();
    let demo = Session::default()
        .run(include_str!("../../examples/reductions.m"))
        .unwrap();
    assert_eq!(demo["text"], "19\t21\t23\n21\t21\n0\t0\t1\n");
    assert_eq!(demo["plots"].as_array().unwrap().len(), 1);
}
