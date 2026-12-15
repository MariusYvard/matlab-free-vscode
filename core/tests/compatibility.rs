use mfv_core::Session;
fn output(src: &str) -> String {
    Session::default().run(src).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn imaginary_units_transpose_and_solve() {
    assert_eq!(
        output("i=7; z=3+4i; disp([i real(z) imag(z) abs(z) imag(sqrt(-1))]);"),
        "7\t3\t4\t5\t1\n"
    );
    assert_eq!(
        output("z=[1+2j 3-4i];disp(imag(z'));disp(imag(z.'));disp(z*z')"),
        "-2\n4\n2\n-4\n30\n"
    );
    assert_eq!(
        output("A=[1i 0;0 2]; b=[-2;4i]; disp(imag(A\\b))"),
        "2\n2\n"
    );
}

#[test]
fn fft_lengths_dimensions_shifts() {
    assert_eq!(
        output("disp(fft([1 0 0 0]));disp(fft([1;1],4));"),
        "1\t1\t1\t1\n2\n1-1i\n0\n1+1i\n"
    );
    assert_eq!(
        output("disp(fftshift(1:5));disp(ifftshift(1:5))"),
        "4\t5\t1\t2\t3\n3\t4\t5\t1\t2\n"
    );
    assert_eq!(
        output("A=[1 2; 3 4];disp(fft(A,[],2));disp(fft2(A))"),
        "3\t-1\n7\t-1\n10\t-2\n-4\t0\n"
    );
}

#[test]
fn nested_access_and_value_semantics() {
    let out=output("s=struct('label','l''été','z',2i); C={s,[1 2];'test',3}; B=C; B{1}.z=3; disp(C{1}.label);disp(imag(C{1,1}.z));disp(B{1,1}.z);disp(C{1,2}(end));disp(iscell(C(1)));");
    assert_eq!(out, "l'été\n2\n3\n2\n1\n");
    assert_eq!(output("s.experiment.data=cell(2,1);s.experiment.data{1}=4;s.experiment.data{end}=5;disp(cell2mat(s.experiment.data))"),"4\n5\n");
}

#[test]
fn function_scopes_recursion_and_outputs() {
    let code="secret=66; [a,b]=pair(5); disp([secret a b]);\nfunction [a,b]=pair(k)\nsecret=10; a=f(k);b=secret+nargin+nargout;end\nfunction y=f(k)\nif k<=1,y=1;return;end;y=k*f(k-1);end";
    assert_eq!(output(code), "66\t120\t13\n");
    assert_eq!(
        output("printIt(2);function printIt(a),disp(a+1);end"),
        "3\n"
    );
}

#[test]
fn errors_are_atomic() {
    let mut s = Session::default();
    s.run("s.x=3;").unwrap();
    for code in [
        "s.x=7;disp(s.missing)",
        "C={1};C{2}=9;",
        "z=fft([1 2],[],17);",
        "z=fft(1,1e9);",
        "x=complex(1i,1)",
        "v=1; y=f();function a=f(),a=v;end",
        "s.x=0;z=f(1);function y=f(a), y=f(a+1);end",
        "z=f();function y=f(),t=3;end",
    ] {
        assert!(s.run(code).is_err(), "{code}");
        assert_eq!(s.run("disp(s.x)").unwrap()["text"], "3\n");
    }
}

#[test]
fn spectrum_survives_mat() {
    let mut s = Session::default();
    let r = s.run(include_str!("../../examples/spectrum.m")).unwrap();
    assert!(r["text"].as_str().unwrap().contains("peak =\n5\n"));
    let mut restored = Session::default();
    restored.open(&s.save().unwrap(), true).unwrap();
    assert_eq!(
        restored
            .run("disp(history{2,2}.frequency);disp(history{1,1});")
            .unwrap()["text"],
        "5\nentrée\n"
    );
    let err = restored
        .run("disp(norm(ifft(history{2,2}.spectrum)-x))")
        .unwrap();
    assert!(err["text"].as_str().unwrap().trim().parse::<f64>().unwrap() < 1e-10);
}

#[test]
fn sibling_resolution_is_transactional() {
    let mut s = Session::default();
    s.run("counter=1;").unwrap();
    let code = "counter=counter+1; z=twice(counter);disp(z)";
    assert_eq!(
        s.project(code, &Default::default()).unwrap()["missing"],
        "twice"
    );
    let file = "function z=twice(a)\nif a<0,z=0;elseif a>0,z=a*2;else,z=1;end\nend";
    let files = [("twice".into(), file.into())].into_iter().collect();
    assert_eq!(s.project(code, &files).unwrap()["text"], "4\n");
    assert_eq!(s.run("disp(counter)").unwrap()["text"], "2\n");
}

#[test]
fn shared_buffers_preserve_aliases_and_rollback() {
    let mut session = Session::default();
    session.run("a=1:4096;b=a;c={a};a(1)=7;").unwrap();
    assert!(session.run("b(1)=99;a(2)=88; bad=fft(a,-1);").is_err());
    let report = session.run("d=c{1};disp([a(1) a(2) b(1) d(1)])").unwrap();
    assert_eq!(report["text"], "7\t2\t1\t1\n");
}
