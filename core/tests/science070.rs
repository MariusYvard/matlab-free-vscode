use mfv_core::Session;
fn run(text: &str) -> String {
    Session::default().run(text).unwrap()["text"]
        .as_str()
        .unwrap()
        .trim()
        .into()
}
#[test]
fn implicit_expansion_checks_each_axis_and_retains_complex_single() {
    assert_eq!(run("A=reshape(single(1:12),2,3,2);B=A+0.5i;disp(size(B));disp(class(B));disp(imag(B(2,3,2)));disp(A(2,3,2));"),"2\t3\t2\nsingle\n0.5\n12");
    assert_eq!(
        run("A=reshape(1:6,2,1,3);B=A+[10 20];disp(size(B));disp(B(2,2,3));"),
        "2\t2\t3\n26"
    );
    assert!(Session::default()
        .run("A=reshape(1:12,2,2,3)+reshape(1:12,2,3,2);")
        .is_err());
}
#[test]
fn principal_branches_and_reciprocal_identities() {
    assert_eq!(run("disp(abs(acosh(0)-i*pi/2)<1e-12);disp(abs(cosh(2i)-cos(2))<1e-12);disp(abs(acsc(2)-pi/6)<1e-12);disp(abs(asec(0.5)-i*acosh(2))<1e-12);"),"1\n1\n1\n1");
    assert_eq!(run("z=0.25-0.8i;disp(abs(tanh(atanh(z))-z)<1e-12);disp(abs(expm1(z)+1-exp(z))<1e-12);disp(abs(cosd(asecd(z))*z-1)<1e-12);"),"1\n1\n1");
}
#[test]
fn ordering_is_by_magnitude_and_phase_but_relations_use_real_parts() {
    assert_eq!(
        run("[s,p]=sort([1i 2 -1i 1]);disp(p);disp(lt(2+7i,3));disp(max(2+7i,3)==2+7i);"),
        "3\t4\t1\t2\n1\n1"
    );
    assert_eq!(
        run("disp(unique([4 2 4 3 2]));disp(nonzeros([0 1;2 3]));"),
        "2\t3\t4\n2\n1\n3"
    );
}
#[test]
fn diagonal_offsets_and_class_preservation() {
    assert_eq!(
        run(
            "A=diag(single([3 9]),-1);disp(class(A));disp(diag(A,-1));disp(diag([1 2 3;4 5 6],1));"
        ),
        "single\n3\n9\n2\n6"
    );
    for expr in [
        "diag(1,1.5)",
        "diag(1,Inf)",
        "diag(1,1e9)",
        "dot([1 2],3)",
        "std([1 2],2)",
        "dct(logical([1 0]))",
    ] {
        assert!(
            Session::default().run(&format!("v={expr};")).is_err(),
            "{expr}"
        );
    }
}
#[test]
fn conjugate_dot_and_strided_population_variance() {
    assert_eq!(run("A=reshape(1:12,2,3,2);V=var(A,1,3);disp(size(V));disp(abs(V(2,3)-9)<1e-12);disp(dot([1i 2],[1i;2]));disp(abs(std([1i -1i],1)-1)<1e-12);"),"2\t3\n1\n5\n1");
    assert_eq!(run("disp(eps(1)==eps);disp(eps(single(1))==single(2^-23));disp(isfloat(single(3)));disp(isinteger(3));"),"1\n1\n1\n0");
}
