use mfv_core::Session;
fn output(text: &str) -> String {
    Session::default().run(text).unwrap()["text"]
        .as_str()
        .unwrap()
        .trim()
        .to_owned()
}
#[test]
fn special_shapes_and_domains() {
    assert_eq!(
        output("disp(pascal(3));disp(pascal(3,1));"),
        "1\t1\t1\n1\t2\t3\n1\t3\t6\n1\t0\t0\n1\t-1\t0\n1\t-2\t1"
    );
    assert_eq!(
        output(
            "v=reshape(1:8,2,2,2); x=beta(v,1);disp(size(x));disp(max(abs(x(:)-1./v(:)))<1e-12);"
        ),
        "2\t2\t2\n1"
    );
    for bad in [
        "ellipke(1.1)",
        "besselj(0.5,1,2)",
        "besselj(1e8,1)",
        "beta(-1,4)",
        "gammaln(-1)",
        "pascal(3,2)",
    ] {
        assert!(Session::default().run(bad).is_err(), "{bad}")
    }
}
#[test]
fn stable_tails_and_elliptic_integrals() {
    assert_eq!(output("disp(abs(erfcx(100)-0.005641613782989433)<1e-15);disp(abs(betaln(1,1e16)+log(1e16))<1e-12);disp(pow2(0.5,1024)==pow2(1023));[k,e]=ellipke([0 0.5 1]);disp(abs(k(2)-1.854074677301372)<1e-14);disp(abs(e(2)-1.350643881047676)<1e-14);disp(e(3));"),"1\n1\n1\n1\n1\n1")
}
#[test]
fn polygon_class_geometry_and_boundary() {
    assert_eq!(output("p=polyshape([0 3 3 0],[0 0 2 2]);disp(class(p));disp(size(p.Vertices));disp(area(p));disp(perimeter(p));[x,y]=centroid(p);disp([x y]);disp(numsides(p));"),"polyshape\n4\t2\n6\n10\n1.5\t1\n4");
    assert_eq!(output("p=polyshape([0 0;3 0;3 1;1 1;1 3;0 3]);[i,b]=isinterior(p,[0 2 2],[1 2 0.5]);disp(i);disp(b);disp(area(translate(p,1e8,-1e8)));"),"1\t0\t1\n1\t0\t0\n5");
}
#[test]
fn reject_invalid_rings_and_preserve_session() {
    let mut s = Session::default();
    s.run("p=polyshape([0 1 0],[0 0 1]);").unwrap();
    for bad in [
        "p=polyshape([0 1],[0 1]);",
        "p=polyshape([0 1 0 1],[0 1 1 0]);",
        "p=polyshape([0 1 2],[0 0 0]);",
        "p=polyshape([0 1 NaN],[0 0 1]);",
    ] {
        assert!(s.run(bad).is_err())
    }
    assert_eq!(s.run("disp(area(p));").unwrap()["text"], "0.5\n");
}
