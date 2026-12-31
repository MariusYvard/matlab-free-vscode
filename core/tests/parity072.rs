use mfv_core::Session;

fn output(text: &str) -> String {
    Session::default().run(text).unwrap()["text"]
        .as_str()
        .unwrap()
        .trim()
        .into()
}

#[test]
fn ranks_are_columnwise_on_pages_and_vectorwise_for_real_rows() {
    assert_eq!(
        output("v=[4 1 4]; disp(tiedrank(v)); a=reshape(1:6,1,3,2); t=tiedrank(a); disp(size(t)); disp(sum(t(:)));"),
        "2.5\t1\t2.5\n1\t3\t2\n6"
    );
    assert_eq!(
        output("t=tiedrank(int16(reshape(1:6,1,3,2)));disp(class(t));disp(sum(t(:)));"),
        "int16\n6"
    );
}

#[test]
fn a_zero_leading_coefficient_preserves_companion_order() {
    assert_eq!(
        output("a=compan(single([0 3 0 -2]));disp(class(a));disp(size(a));disp(a(1,1)<0);disp(isnan(a(1,2)));disp(a(1,3)>0);disp(a(3,2));"),
        "single\n3\t3\n1\n1\n1\n1"
    );
    assert_eq!(output("disp(isinf(compan([0;1])));"), "1");
}

#[test]
fn zero_sample_axes_and_empty_channels_have_distinct_shapes() {
    assert_eq!(
        output("a=zeros(0,4,3);disp(size(range(a)));disp(size(peak2peak(a)));disp(size(find(a)));"),
        "0\t4\t3\n0\t4\t3\n0\t1"
    );
    assert!(Session::default().run("r=hilbert(zeros(0,4,3));").is_err());
    assert_eq!(
        output("a=zeros(0,0,3,'single');disp(size(find(a)));disp(class(det(a)));disp(det(a));disp(size(hilbert(a)));"),
        "0\t0\nsingle\n1\n0\t0\t3"
    );
    assert_eq!(
        output("a=zeros(1,2,0,3,'single');disp(class(poly(a)));disp(poly(a));"),
        "single\n1"
    );
}

#[test]
fn clipping_applies_to_each_trapezoid() {
    assert_eq!(
        output("x=int8([100 100 100]);disp(trapz(x));disp(class(trapz(x)));disp(cumtrapz(x));disp(class(cumtrapz(x)));"),
        "127\ndouble\n0\t64\t64\nint8"
    );
    assert_eq!(
        output("disp(cumtrapz(int8([-100;-100;100])));"),
        "0\n-64\n-64"
    );
}

#[test]
fn typed_statistics_and_polynomials_preserve_their_classes() {
    assert_eq!(
        output("x=int16([1 2 4 9]);disp(iqr(x));disp(class(iqr(x)));disp(harmmean(x));disp(class(harmmean(x)));"),
        "5\nint16\n2\ndouble"
    );
    assert_eq!(
        output("x=uint8([1 2 3]);disp(compan(x));disp(class(compan(x)));disp(poly(x));"),
        "0\t0\n1\t0\nuint8\n1\t0\t0\t0"
    );
    assert!(Session::default().run("r=poly(int8([]));").is_err());
}

#[test]
fn empty_axes_propagate_shapes_and_logical_results() {
    assert_eq!(
        output("a=zeros([2 0 3],'single');disp(size(a));disp(size(sin(a)));disp(class(sin(a)));disp(class(isinf(a)));"),
        "2\t0\t3\n2\t0\t3\nsingle\nlogical"
    );
    assert_eq!(
        output("a=zeros(0,2,3);disp(size(sum(a)));disp(size(prod(a)));disp(size(cumsum(a)));"),
        "1\t2\t3\n1\t2\t3\n0\t2\t3"
    );
}

#[test]
fn nonfinite_inputs_follow_real_domain_and_complex_branch_rules() {
    for expr in ["not(NaN)", "geomean([NaN -1 2])", "gammaln(-1.5)"] {
        assert!(
            Session::default().run(&format!("r={expr};")).is_err(),
            "{expr}"
        );
    }
    assert_eq!(
        output("disp(isreal(sin(Inf)));disp(isnan(sin(Inf)));disp(isinf(gamma(-2)));disp(imag(log1p(-3))>0);disp(imag(log2(-2))>0);"),
        "1\n1\n1\n1\n1"
    );
    assert_eq!(
        output("disp(peak2peak([NaN 2 -7]));disp(isnan(rssq([NaN 2 -7])));"),
        "9\n1"
    );
}

#[test]
fn hilbert_propagates_nan_only_to_affected_channels() {
    assert_eq!(
        output("a=hilbert([NaN 1;Inf 2;-Inf 3;0 4]);disp(all(isnan(real(a))));disp(all(isnan(imag(a))));"),
        "1\t0\n1\t0"
    );
}

#[test]
fn large_angles_and_scaled_vectors() {
    assert_eq!(
        output("disp(abs(sin(1e12)+0.6112387023768895)<1e-12);disp(abs(cos(1e12)-0.7914463018528902)<1e-12);"),
        "1\n1"
    );
    assert_eq!(
        output("a=[1e-14 1e-10 1e-6];b=pinv(a);disp(size(b));disp(abs(a*b-1)<1e-13);"),
        "3\t1\n1"
    );
}
