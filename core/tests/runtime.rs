use mfv_core::{frames, Session};

fn output(src: &str) -> String {
    Session::default().run(src).unwrap()["text"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn indexing() {
    assert_eq!(
        output("A=[1 2 3;4 5 6]; disp(A(2,end-1));disp(A(:,2));disp(A(2:2:end))"),
        "5\n2\n5\n4\t5\t6\n"
    );
    assert_eq!(
        output("A=reshape(1:6,2,3);disp(A(:)')"),
        "1\t2\t3\t4\t5\t6\n"
    );
}
#[test]
fn math() {
    assert_eq!(
        output("disp(-2^2);disp(1+2*3);disp(2.^[1 2 3]);disp([1;2]+[3 4])"),
        "-4\n7\n2\t4\t8\n4\t5\n5\t6\n"
    );
    assert_eq!(
        output("A=[0 2;1 1];disp(A\\[6;5]);disp(A^2)"),
        "2\n3\n2\t2\n1\t3\n"
    );
    assert_eq!(
        output("disp(norm2([3 4; 5 12]));disp(distance_points([0 0;3 4]))"),
        "5\n13\n0\t5\n5\t0\n"
    );
}
#[test]
fn loops() {
    assert_eq!(
        output("s=0;\nfor i=1:4\n for j=2:-1:1, s=s+i*j;end\nend\ndisp(s)"),
        "30\n"
    );
}
#[test]
fn session_rollback() {
    let mut s = Session::default();
    s.run("A=[1 -2;3 4];").unwrap();
    for code in [
        "A=1; bad()",
        "A(0)",
        "A(3,1)",
        "A(end+1)",
        "ones(1000000)",
        "A=1;error",
        "A(1i)",
        "for i=1:10\n",
        "1:0:2",
        "A(1.5)",
        "A=2; % ok\nsystem('echo')",
    ] {
        assert!(s.run(code).is_err(), "{code}");
        assert_eq!(s.run("disp(A(1,2))").unwrap()["text"], "-2\n");
    }
}
#[test]
fn mat_roundtrip() {
    let mut s = Session::default();
    s.run("A=[1 2; -1 4]; b=3;").unwrap();
    let data = s.save().unwrap();
    let mut t = Session::default();
    assert_eq!(
        t.open(&data, false).unwrap()["entries"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(t.run("disp(b)").is_err());
    t.open(&data, true).unwrap();
    assert_eq!(t.run("disp(A*b)").unwrap()["text"], "3\t6\n-3\t12\n");
    for i in 0..data.len() {
        let _ = t.open(&data[..i], false);
    }
    assert!(t
        .open(b"MATLAB 7.3 MAT-file", true)
        .unwrap_err()
        .contains("HDF5"));
}
#[test]
fn stream() {
    let r = frames("début__MFV__{\"type\":\"figure\"}__MFV__fin__MF");
    assert_eq!(r["text"], "débutfin");
    assert_eq!(r["tail"], "__MF");
    assert_eq!(r["messages"][0]["type"], "figure")
}
#[test]
fn demo() {
    let r = Session::default()
        .run(include_str!("../../examples/signal.m"))
        .unwrap();
    assert_eq!(r["plots"][0]["x"].as_array().unwrap().len(), 201);
}

#[test]
fn branches_and_updates() {
    assert_eq!(
        output("v=zeros(1,5);for k=1:5, if k>2, v(k)=k^2; else, v(k)=-k; end; end; disp(v)"),
        "-1\t-2\t9\t16\t25\n"
    );
    assert_eq!(output("x=1;while x<8,x=x*2;end;disp(x)"), "8\n");
    assert_eq!(
        output("A=eye(3); A(:,end)=1:3; A(1:2,2)=5; disp(A)"),
        "1\t5\t1\n0\t5\t2\n0\t0\t3\n"
    );
    assert!(Session::default().run("while true,end").is_err());
}

#[test]
fn sampled_signal_functions() {
    assert_eq!(
        output("disp(conv([1 2 3],[1 -1]));disp(conv([1 2 3],[1 2],'valid'));disp(xcorr([1 2]))"),
        "1\t1\t1\t-3\n4\t7\n2\t5\t2\n"
    );
    assert_eq!(
        output("disp(diff([2 4 9]));disp(cumsum([1 2;3 4]));disp(cumprod([1 2 3]))"),
        "2\t5\n1\t2\n4\t6\n1\t2\t6\n"
    );
    assert_eq!(output("disp(cumtrapz([0 1 3],[0 2 4]));disp(trapz([0 1 3],[0 2 4]));disp(interp1([0 2 4],[0 6 8],[1 3]))"),"0\t1\t7\n7\n3\t7\n");
    assert_eq!(output("disp(polyval([1 -2 1],[1 3]));disp(rms([-3 3]));disp(sum(rectwin(5)));disp(sum(hann(4,'periodic')))"),"0\t4\n3\n5\n2\n");
    assert!(Session::default().run("y=interp1([1 1],[0 1],1)").is_err());
}
