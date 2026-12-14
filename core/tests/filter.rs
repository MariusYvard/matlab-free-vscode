use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn logical_order_shape_and_assignment() {
    assert_eq!(output("A=[1 -2 0;3 4 -5];m=A>0 & A<4;disp(A(m));A(~m)=9;disp(A); disp(A([false true],:));disp(A(:,[true false true]));"),"1\n3\n1\t9\t9\n3\t9\t9\n3\t9\t9\n1\t9\n3\t9\n");
    assert_eq!(output("x=1:4;disp(x([true true]));disp(x([1 1]));disp(x(x>2));disp(isempty(x(false)));disp(isempty(x(:,false)))"),"1\t2\n1\t1\n3\t4\n1\n1\n");
    assert!(Session::default().run("x=1:3; x(true(1,4))=2;").is_err());
}

#[test]
fn logical_reductions_and_short_circuit() {
    assert_eq!(output("a=[0 2; 3 4]; disp(any(a));disp(all(a,2));disp(all(a,'all'));disp(nnz(a));disp(~(a>1) | a==4)"),"1\t1\n0\n1\n0\n3\n1\t0\n0\t1\n");
    assert_eq!(output("x=0; if x~=0 && missing(x,3) || true, disp(1);end;disp(true || missing(23));disp(false && missing(42))"),"1\n1\n0\n");
    assert_eq!(
        output("m=false(2,2);m(1)=5;disp(islogical(m'));disp(isnumeric(m));disp(double(m));"),
        "1\n0\n1\t0\n0\t0\n"
    );
}

#[test]
fn find_subscripts_values_and_direction() {
    assert_eq!(output("A=[1 2;0 4];[i,j,v]=find(A);disp([i j v]);disp(find(A,2,'last'));disp(isempty(find(0)));[~,p]=max([4 8]);disp(p)"),"1\t1\t1\n1\t2\t2\n2\t2\t4\n3\n4\n1\n2\n");
}

#[test]
fn mask_mat_roundtrip() {
    let mut s = Session::default();
    s.run("a=1:4; m=a>=3; info.mask=m; c={m};").unwrap();
    let mut t = Session::default();
    t.open(&s.save().unwrap(), true).unwrap();
    assert_eq!(
        t.run("disp(a(m));disp(a(info.mask));disp(a(c{1}));")
            .unwrap()["text"],
        "3\t4\n3\t4\n3\t4\n"
    );
}

#[test]
fn captures_persist_and_export_is_explicit() {
    let mut s = Session::default();
    s.run("a=7; f=@(x,y) x.^2 + a*y; a=1;").unwrap();
    assert_eq!(
        s.run("disp(feval(f,3,2));disp(f([1 2],1));").unwrap()["text"],
        "23\n8\t11\n"
    );
    assert!(s.save().is_err());
    assert!(s.run("a=55; f(4)").is_err());
    assert_eq!(s.run("clear f; disp(a)").unwrap()["text"], "1\n");
    assert!(s.save().is_ok());
}

#[test]
fn apply_handles_and_local_functions() {
    assert_eq!(output("f=@square; disp(f(3));disp(arrayfun(@(x) square(x)+1,1:3));disp(cellfun(@isempty,{[],1,[]}));\nfunction y=square(x)\ny=x*x;\nend"),"9\n2\t5\t10\n1\t0\t1\n");
    assert!(Session::default().run("arrayfun(@(x) [x x],1:3)").is_err());
}

#[test]
fn filter_example() {
    assert_eq!(
        output(include_str!("../../examples/filter.m")),
        "positions =\n2\t5\npower =\n100\nlengths =\n6\t2\n"
    );
}

#[test]
fn branch_control_in_nested_loops() {
    assert_eq!(output("s=0; for k=1:6, if k==2, continue; end; i=0; while true, i=i+1; if i==3, break; end; s=s+k; end; if k==4, break; end; end; disp(s)"),"16\n");
    assert!(Session::default()
        .run("for i=1:2, bad(); end; function bad()\nbreak\nend")
        .is_err());
    assert_eq!(
        output("disp(isinf([-Inf Inf NaN]));disp(isnan([-Inf Inf NaN]))"),
        "1\t1\t0\n0\t0\t1\n"
    );
}
