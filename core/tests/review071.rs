use mfv_core::Session;
use std::collections::BTreeMap;

#[test]
fn scaled_trends_and_complex_substitutions() {
    let mut s = Session::default();
    s.run("A=[1e-200+1e-200i 0;0 1e-200+1e-200i]; b=[1e-200 1e-200]; x=b/A; assert(max(abs(x-(0.5-0.5i)))<1e-14);").unwrap();
    s.run("a=detrend([1e308;1e308]); assert(isreal(a)); assert(max(abs(a))<1e294);")
        .unwrap();
    s.run("A=[1e200+1e200i 0;0 1e200+1e200i]; b=[1e200;1e200]; x=A\\b; assert(max(abs(x-(0.5-0.5i)))<1e-14);").unwrap();
    s.run("x=[1 0;0 0]\\[1+2i;1]; assert(x(1)==1+2i);").unwrap();
    s.run("x=single([1e-29;0])\\[1e-49;0];assert(abs(double(x)-1e-20)<1e-25);")
        .unwrap();
}

#[test]
fn warm_factor_replays_pivot_diagnostics() {
    let mut s = Session::default();
    s.run("A=eye(16); A(1,1)=1e-20; b=ones(16,1);").unwrap();
    for _ in 0..4 {
        assert!(s
            .run("y=A\\b;")
            .unwrap()
            .to_string()
            .contains("MATLAB:nearlySingularMatrix"));
    }
    s.run("A(1,1)=1;").unwrap();
    assert!(!s
        .run("y=A\\b;")
        .unwrap()
        .to_string()
        .contains("nearlySingular"));
}

#[test]
fn project_overrides_precede_geometry_builtins() {
    for name in ["ellipke", "polyshape"] {
        let mut s = Session::default();
        let files = BTreeMap::from([(
            name.to_owned(),
            format!("function v={name}(x)\nv=x+40;\nend"),
        )]);
        for _ in 0..4 {
            s.project(&format!("y={name}(0);"), &files).unwrap();
            s.run("assert(y==40);").unwrap();
        }
    }
}

#[test]
fn integer_triangles_and_empty_dividends() {
    let mut s = Session::default();
    s.run("a=int8([1 2;3 4]);b=tril(a);c=triu(a,1);assert(isa(b,'int8'));assert(isequal(double(b),[1 0;3 4]));assert(isequal(double(c),[0 2;0 0]));").unwrap();
    assert!(s.run("y=deconv(uint8([]),2);").is_err());
}
