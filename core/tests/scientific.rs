use mfv_core::Session;
fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}
fn near(code: &str, expected: &[f64]) {
    let txt = output(code);
    let numbers: Vec<f64> = txt.split_whitespace().map(|s| s.parse().unwrap()).collect();
    assert_eq!(numbers.len(), expected.len());
    for (x, y) in numbers.iter().zip(expected) {
        assert!((x - y).abs() < 1e-7, "{x} vs {y} in {code}")
    }
}

#[test]
fn decompositions() {
    near("A=[1 2;3 4;5 6];[U,S,V]=svd(A);disp(norm(U*S*V'-A,'fro'));disp(rank(A));disp(norm(pinv(A)*A-eye(2),'fro'));disp(det([0 2;1 4]));",&[0.,2.,0.,-2.]);
    near(
        "A=[1 2i 3;3 4 5]; [U,S,V]=svd(A,'econ');disp(norm(A-U*S*V','fro'));disp(size(V));",
        &[0., 3., 2.],
    );
    near(
        "B=[0 -1;1 0]; [W,D]=eig(B);disp(norm(B*W-W*D,'fro'));disp(abs(eig(B)));",
        &[0., 1., 1.],
    );
    near(
        "A=[1 2;2 4];disp(rank(A));disp(norm(A*pinv(A)*A-A,'fro'));",
        &[1., 0.],
    );
}

#[test]
fn solvers() {
    near("disp(integral(@sin,0,pi));disp(fzero(@(x) x^2-2,[0 2])); [t,y]=ode45(@(t,y) -y,[0 1],1); disp(y(end))",&[2.,2f64.sqrt(),(-1f64).exp()]);
    near(
        "[t,y]=ode45(@(t,y) [y(2);-y(1)],[0 pi/2 pi],[1;0]);disp(y)",
        &[1., 0., 0., -1., -1., 0.],
    );
    assert!(Session::default().run("fzero(@(x) x.^2+1,[-1 1])").is_err());
    assert!(Session::default().run("[t,y]=ode45(@sin,[0 0],1)").is_err());
}

#[test]
fn arrays_and_mat() {
    let mut s = Session::default();
    s.run("A=reshape(1:24,2,3,4);A(1,:,2)=[7 11 13]; S=struct('id',{1,2},'name',{'a','b'}); S(2).id=4; S(3).name='c'; P(1).a=42; P(2).a=24;").unwrap();
    let mut t = Session::default();
    t.open(&s.save().unwrap(), true).unwrap();
    assert_eq!(
        t.run(
            "disp(size(A));disp(A(1,:,2));disp(A(end));disp(S(2).id);disp(S(3).name);disp(P(2).a);"
        )
        .unwrap()["text"],
        "2\t3\t4\n7\t11\t13\n24\n4\nc\n24\n"
    );
    near("A=cat(3,eye(2),ones(2));[m,n,p]=size(A);disp([m n p]);disp(squeeze(A(1,2,:)));disp(ndims(zeros([2 3 2 4])))",&[2.,2.,2.,0.,1.,4.])
}

#[test]
fn numeric_tables() {
    let mut s = Session::default();
    s.import_table("A", b"1,5;2\n3;-4,75", false).unwrap();
    let bytes = s.export_table("A", true).unwrap();
    s.import_table("B", &bytes, true).unwrap();
    assert_eq!(s.run("disp(norm(A-B,'fro'))").unwrap()["text"], "0\n");
    assert!(s.import_table("A", b"2,3", false).is_err());
    assert!(s.import_table("C", b"1,2\n3", false).is_err());
}

#[test]
fn panels() {
    let mut s = Session::default();
    let r=s.run("x=-1:1;[X,Y]=meshgrid(x);Z=X.^2+Y.^2;subplot(1,2,1);scatter(x,x);subplot(1,2,2);mesh(Z);surf(X,Y,Z)").unwrap();
    assert_eq!(r["plots"].as_array().unwrap().len(), 2);
    assert_eq!(r["plots"][0]["kind"], "scatter");
    assert_eq!(r["plots"][1]["kind"], "surf");
    assert_eq!(r["plots"][1]["z"][4], 0.);
    assert!(s.run("subplot(2,2,5)").is_err());
}
