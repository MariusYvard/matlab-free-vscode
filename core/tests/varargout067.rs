use mfv_core::{handle, Session};

fn run(source: &str) {
    Session::default()
        .run(source)
        .unwrap_or_else(|e| panic!("{source}\n{e}"));
}

#[test]
fn variable_inputs_and_outputs_follow_requested_arity() {
    run(
        "a=collect067(4); [b,~,c]=collect067(6,7,8); assert(a==5);assert(b==9);assert(c==11);
function varargout=collect067(varargin)
for k=1:nargout
    varargout{k}=varargin{k}+nargout;
end
end",
    );
}

#[test]
fn forwarded_outputs_and_expanding_cell_lists_preserve_assignment_order() {
    run(
        "[a,b,c]=wrapper067(8);assert(a==8);assert(b==9);assert(c==10);
[D{2,1:3}]=wrapper067(5);assert(isequal(size(D),[2,3]));
assert(isempty(D{1,1}));assert(D{2,2}==6);
[D{1,3:-1:1}]=D{2,:};assert(D{1,1}==7);assert(D{1,3}==5);
function varargout=wrapper067(x)
[varargout{1:nargout}]=triple067(x);
end
function [x,y,z]=triple067(x)
y=x+1;z=x+2;
end",
    );
}

#[test]
fn fixed_prefix_and_variable_tail_preserve_types_and_order() {
    run(
        "first=values067(2);[a,b]=values067(4);[c,d,e,f]=values067(5);
assert(first==2);assert(a==4);assert(b==5);assert(c==5);assert(d==6);
assert(iscell(e));assert(e{1}==7);assert(imag(f)==8);
function [x,y,varargout]=values067(x)
if nargout==1,return;end
y=x+1;
if nargout>2,varargout={{x+2},8i,'unused'};end
end",
    );
}

#[test]
fn standalone_call_distinguishes_unassigned_ans_and_implicit_output() {
    run(
        "ans=27; silent067();assert(ans==27);emit067();assert(ans==42);
emit067()+1;assert(ans==44);x=emit067();assert(x==43);
function varargout=silent067()
assert(nargout==0);
end
function varargout=emit067()
varargout{1}=42+nargout;
end",
    );
}

#[test]
fn missing_requested_outputs_and_invalid_declarations_roll_back() {
    let mut s = Session::default();
    s.run("a=71; b=72;").unwrap();
    for function in [
        "function varargout=f(),return;end",
        "function varargout=f(),varargout={8};end",
        "function varargout=f(),varargout=3;end",
        "function [a,varargout]=f(),varargout{1}=2;end",
        "function [a,varargout]=f(),a=3;end",
        "function [varargout,b]=f(),varargout={3};b=2;end",
        "function x=f(),x=8;end",
    ] {
        let code = format!("a=0;[a,b]=f();\n{function}");
        assert!(s.run(&code).is_err(), "{code}");
        s.run("assert(a==71);assert(b==72);").unwrap();
    }
}

#[test]
fn brace_growth_fills_gaps_and_moves_existing_columns_without_aliasing() {
    run("C={1,2,3;4,5,6}; saved=C; C{end+1,end+1}=7; C{5,2}=9;
assert(isequal(size(C),[5,4]));assert(C{1,2}==2);assert(C{2,3}==6);
assert(C{3,4}==7);assert(C{5,2}==9);assert(isempty(C{3,1}));
assert(isequal(size(saved),[2,3]));assert(saved{2,3}==6);
v={1;2};v{end+2}=4;assert(isequal(size(v),[4,1]));assert(isempty(v{3}));
w{3}=11;w{end+1}=12;assert(isempty(w{1}));assert(w{4}==12);
s.box{2,3}.v{2}=8;assert(s.box{2,3}.v{2}==8);");
}

#[test]
fn zero_axes_round_trip_and_expand_without_dividing_by_zero() {
    let mut s = Session::default();
    s.run("anchor=single(5);A=cell(0,5);B=cell([5,0]);C=cell(0);D=cell(1,0);")
        .unwrap();
    let bytes = handle(&mut s, 3, b"checkpoint-v2").unwrap();
    assert!(bytes.starts_with(b"MFVS0004"));
    let mut restored = Session::default();
    handle(&mut restored, 35, &bytes).unwrap();
    assert_eq!(handle(&mut restored, 3, b"checkpoint-v2").unwrap(), bytes);
    restored
        .run(
            "assert(isequal(size(A),[0,5]));assert(isequal(size(B),[5,0]));
assert(length(A)==0);assert(numel(B)==0);assert(isempty(C));
A{3}=1;B{3}=2;C{end+1,end+1}=3;D{end+1}=4;
assert(isequal(size(A),[1,3]));assert(isequal(size(B),[1,3]));
assert(C{1}==3);assert(D{1}==4);",
        )
        .unwrap();
}

#[test]
fn invalid_indices_and_oversized_growth_do_not_change_the_session() {
    let mut s = Session::default();
    s.run("C={1,2;3,4};").unwrap();
    for expr in [
        "C{0}=1",
        "C{2.5}=1",
        "C{NaN}=1",
        "C{1i}=1",
        "C{5}=1",
        "C{1,2,3}=1",
        "C{:,1}=1",
        "C{129,128}=1",
        "D{16385}=1",
        "x=C{3,3}",
        "x=cell(0,16385)",
        "x=cell(128,129)",
        "x=cell(-1,0)",
        "x=cell(0,Inf)",
        "x=cell(0,1.5)",
        "D={};D{1,:}=2",
    ] {
        let code = format!("C{{1}}=71;{expr};");
        assert!(s.run(&code).is_err(), "{code}");
        s.run("assert(C{1}==1);assert(C{4}==4);").unwrap();
    }
}

#[test]
fn maximum_output_list_and_explicit_empty_values() {
    let names = (1..=64)
        .map(|i| format!("v{i}"))
        .collect::<Vec<_>>()
        .join(",");
    run(&format!(
        "[{names}]=f();assert(isempty(v1));assert(v64==64);
function varargout=f()
varargout=cell(1,nargout);
varargout{{end}}=nargout;
end"
    ));
    let too_many = format!("[{names},z]=f();\nfunction varargout=f(),varargout=cell(1,65);end");
    assert!(Session::default().run(&too_many).is_err());
}
