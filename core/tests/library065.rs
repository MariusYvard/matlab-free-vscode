use mfv_core::Session;
fn run(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .trim()
        .to_owned()
}

#[test]
fn pascal_signed_cube_identity() {
    for n in 1..=12 {
        assert_eq!(
            run(&format!("p=pascal({n},2);disp(norm(p*p*p-eye({n}))==0);")),
            "1"
        );
    }
}
#[test]
fn single_rounding_shape_alias_and_complex() {
    assert_eq!(run("a=single([1 2]); b=a; a(2)=16777217; disp(class(a));disp(a(2)==16777216);disp(b(2)==2);disp(class(single(1+2i)));disp(class(double(a)));disp(class(a+1));disp(class(a>0));disp(class(psi(single(1))));"),"single\n1\n1\nsingle\ndouble\nsingle\nlogical\nsingle");
}
#[test]
fn stable_small_probabilities() {
    assert_eq!(run("p=1e-20; q=gammaincinv(p,5,'upper'); disp(abs(gammainc(q,5,'upper')/p-1)<1e-12);disp(abs(erfc(erfcinv(1e-40))/1e-40-1)<1e-12);disp(abs(normcdf(norminv(p))/p-1)<1e-12);disp(abs(betainc(betaincinv(p,3,7),3,7)/p-1)<1e-12);"),"1\n1\n1\n1");
}
#[test]
fn cylindrical_identities() {
    assert_eq!(run("x=[0.1 1 4]; d=besselk(2,x)-besselk(0,x)-2*besselk(1,x)./x;disp(max(abs(d))<1e-11);disp(max(abs(besselh(2,x)-besselj(2,x)-1i*bessely(2,x)))<1e-12);"),"1\n1");
}
#[test]
fn limits_and_rollback() {
    let mut s = Session::default();
    s.run("a=single(5);").unwrap();
    for expr in [
        "pascal(3,3)",
        "pascal(3,1,'uint8')",
        "normcdf(1,2,3,4)",
        "besselh(1,0,1)",
        "besselk(1,-2)",
        "betaincinv(2,1,1)",
        "gammaincinv(1,-1)",
        "psi(-0.2)",
        "normcdf([1 2],[1;2],3)",
        "gammainc(-500,2)",
    ] {
        assert!(s.run(&format!("a(1)=6; x={expr};")).is_err(), "{expr}");
        assert_eq!(
            s.run("disp(a);disp(class(a));").unwrap()["text"],
            "5\nsingle\n"
        );
    }
}

#[test]
fn single_constructors_and_cell_extraction() {
    assert_eq!(run("mix={1 2 3 single(1.25)};assert(isa(mix{4},'single'));disp(class(ones(2,3,'single')));disp(class(zeros(2,3,4,'single')));disp(class(eye(2,'single')));disp(class(sum(single([1 2]))));"),"single\nsingle\nsingle\nsingle");
}
#[test]
fn branch_cut_and_student_centre() {
    assert_eq!(run("disp(abs(besselj(-1.5,-2)-1i*besselj(-1.5,2))<1e-12);disp(abs(tinv(tcdf(1e-9,7),7)-1e-9)<1e-14);"),"1\n1");
}

#[test]
fn negative_gamma_keeps_zero_imaginary_plane() {
    for mode in ["lower", "upper", "scaledlower", "scaledupper"] {
        let code = format!("x=gammainc([-1 -0.5],3,'{mode}');disp(isreal(x));disp(max(abs(imag(x)))==0);disp(isreal(gammainc(1,3,'{mode}')));");
        assert_eq!(run(&code), "0\n1\n1");
    }
    assert_eq!(run("disp(isreal(gammainc(single(-1),3)));"), "0");
}

#[test]
fn pascal_empty_row_has_distinct_shape() {
    assert_eq!(run("p=pascal(0,2);disp(size(p));disp(isempty(p));disp(numel(p));disp(class(p));disp(size(pascal(0)));"),"1\t0\n1\n0\ndouble\n0\t0");
}
