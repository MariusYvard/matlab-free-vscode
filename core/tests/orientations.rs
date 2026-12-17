use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn reverse_axes_preserve_aliases_and_singletons() {
    assert_eq!(
        output("A=reshape(1:6,2,3); B=fliplr(A); disp(B); disp(flipud(A)); disp(A); disp(flip(1:3)); disp(flip(A,9))"),
        "5\t3\t1\n6\t4\t2\n2\t4\t6\n1\t3\t5\n1\t3\t5\n2\t4\t6\n3\t2\t1\n1\t3\t5\n2\t4\t6\n"
    );
    assert_eq!(
        output(
            "A=reshape(1:6,1,1,3,2); B=flip(A); disp(reshape(B,3,2)); disp(islogical(flip(reshape((1:6)>2,1,1,3,2))))"
        ),
        "3\t6\n2\t5\n1\t4\n1\n"
    );
}

#[test]
fn circular_shifts_wrap_per_axis() {
    assert_eq!(
        output("A=reshape(1:6,2,3); disp(circshift(A,[-3 7]));disp(circshift(1:4,-5));disp(circshift(A,8,7))"),
        "6\t2\t4\n5\t1\t3\n2\t3\t4\t1\n1\t3\t5\n2\t4\t6\n"
    );
    assert_eq!(
        output("A=reshape(1:12,2,2,3); B=circshift(A,-1,3); disp(B(:,:,3)); disp(A(:,:,3))"),
        "1\t3\n2\t4\n9\t11\n10\t12\n"
    );
}

#[test]
fn permutation_round_trip_no_conjugation_or_axis_loss() {
    assert_eq!(
        output("A=reshape(1:12,2,3,2); B=permute(A,[3 1 2]);disp(size(B));disp(B(:,:,2));C=ipermute(B,[3 1 2]);disp(C(:,:,2))"),
        "2\t2\t3\n3\t4\n9\t10\n7\t9\t11\n8\t10\t12\n"
    );
    assert_eq!(
        output("z=[1+2i 2+3i];disp(imag(permute(z,[2 1]))); A=permute(z,[1 3 2]);disp(size(A));disp(size(ipermute(A,[1 3 2])))"),
        "2\n3\n1\t1\t2\n1\t2\n"
    );
}

#[test]
fn cells_and_records_remain_addressable_after_reordering() {
    assert_eq!(
        output("c={1,2,3;4,5,6}; d=rot90(c); e=fliplr(c); f=circshift(c,1,2);disp(d{1,1});disp(d{3,2});disp(e{2,1});disp(f{1,1});disp(c{1,1})"),
        "3\n4\n6\n3\n1\n"
    );
    assert_eq!(
        output("s=struct('n',{1,2,3}); t=rot90(s,-1); u=flip(s);disp(t(1).n);disp(u(1).n);disp(s(1).n)"),
        "1\n3\n1\n"
    );
}

#[test]
fn invalid_axes_and_signatures_are_rejected() {
    for expr in [
        "flip(1,0)",
        "flip(1,1i)",
        "flipud(1,2)",
        "circshift(1,NaN)",
        "circshift(1,[1 2],1)",
        "circshift(1,1,1.5)",
        "permute(eye(2),[1 1])",
        "permute(1,[3 1])",
        "ipermute(1,[1 2.5])",
        "permute(ones(2,2,2),[1 2])",
        "permute(1,1:17)",
        "[a,b]=fliplr(1)",
        "rot90({1,2},1.5)",
        "permute({1,2},[1 3 2])",
        "flip(sparse(eye(2)))",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}

#[test]
fn parity_and_example_execute() {
    Session::default()
        .run(include_str!("../../test/parity/orientations.m"))
        .unwrap();
    let demo = Session::default()
        .run(include_str!("../../examples/orientation.m"))
        .unwrap();
    assert_eq!(demo["text"], "0\n3\t8\t2\n");
    assert_eq!(demo["plots"].as_array().unwrap().len(), 2);
}
