use mfv_core::{handle, Session};
use std::collections::BTreeMap;

fn files() -> BTreeMap<String, String> {
    [
        (
            "lab062.Counter062",
            include_str!("../../examples/project062/+lab062/@Counter062/Counter062.m"),
        ),
        (
            "lab062.Sample062",
            include_str!("../../examples/project062/+lab062/@Sample062/Sample062.m"),
        ),
        (
            "lab063.Channel063",
            include_str!("../../examples/project063/+lab063/@Channel063/Channel063.m"),
        ),
        (
            "lab063.Measure063",
            include_str!("../../examples/project063/+lab063/@Measure063/Measure063.m"),
        ),
        (
            "lab063.Channel063.batch",
            include_str!("../../examples/project063/+lab063/@Channel063/batch.m"),
        ),
    ]
    .into_iter()
    .map(|(name, body)| (name.into(), body.into()))
    .collect()
}
fn run(s: &mut Session, code: &str) -> String {
    let report = s
        .project(code, &files())
        .unwrap_or_else(|e| panic!("{code} — {e}"));
    report["text"]
        .as_str()
        .unwrap_or_else(|| panic!("{code} — {report}"))
        .into()
}
fn save(s: &mut Session) -> Vec<u8> {
    handle(s, 3, b"checkpoint-v2").unwrap()
}
fn resume(s: &mut Session) -> Session {
    let frame = save(s);
    assert!(frame.starts_with(b"MFVS0003"));
    let mut res = Session::default();
    handle(&mut res, 35, &frame).unwrap();
    assert_eq!(frame, save(&mut res));
    res
}

#[test]
fn shared_handles_tombstones_cycles_and_value_copies() {
    let mut s = Session::default();
    run(&mut s,"a=lab062.Counter062(3);b=lab062.Counter062(7);a.Peer=b;b.Peer=a;alias=a;old=lab062.Counter062(2);oldAlias=old;v=[b old a];delete(old);sample=lab062.Sample062(4);q=[sample sample];rec.Ref=b;box={a rec};clear b rec");
    assert!(s.save().is_err());
    let mut dst = resume(&mut s);
    assert_eq!(run(&mut dst,"alias.add(6);q(2).Value=11;x=box{2};disp([a.Amount v(3).Amount x.Ref.Peer.Amount sample.Value q.Value]);"),"9\t9\t9\t4\t4\t11\n");
    assert_eq!(run(&mut dst,"n=lab062.Counter062(2);disp([isvalid(v) isvalid(oldAlias) isvalid(n) old==oldAlias n~=old]);"),"1\t0\t1\t0\t1\t1\t1\n");
    assert_eq!(run(&mut s, "disp([a.Amount q.Value]);"), "3\t4\t4\n");
    let mut again = resume(&mut dst);
    assert_eq!(
        run(&mut again, "delete(a);disp([isvalid(alias) isvalid(v)]);"),
        "0\t1\t0\t0\n"
    );
    assert!(again.project("alias.add(2);", &files()).is_err());
}

#[test]
fn failed_selections_and_missing_sources_leave_frame_unchanged() {
    let mut s = Session::default();
    run(
        &mut s,
        "h=lab063.Channel063(3,2);v=[h lab063.Channel063(4,3)];alias=v;",
    );
    let mut dst = resume(&mut s);
    let frame = save(&mut dst);
    assert_eq!(handle(&mut dst, 35, &frame).unwrap_err(), "MFV_NOT_EMPTY");
    for code in [
        "v.batch(7,-3);",
        "delete(h);assert(false);",
        "h.shift(3);h.Offset=2;",
        "new=lab063.Channel063(8,3);v(1).Raw=5;",
    ] {
        assert!(dst.project(code, &files()).is_err(), "{code}");
        assert_eq!(frame, save(&mut dst));
    }
    let mut partial = files();
    partial.remove("lab063.Channel063.batch");
    assert_eq!(
        dst.project("h.shift(3);v.batch(7,8);", &partial).unwrap()["missing"],
        "lab063.Channel063.batch"
    );
    assert_eq!(frame, save(&mut dst));
    assert_eq!(
        run(&mut dst, "alias.batch(7,8);disp([h.reading() v.Value]);"),
        "14\t7\t8\n"
    );
}

#[test]
fn unsupported_functions_and_budgets_decline_the_whole_snapshot() {
    let mut s = Session::default();
    run(&mut s, "h=lab062.Counter062(3);f=@()h.Amount;");
    assert_eq!(save(&mut s), [0]);
    run(&mut s, "clear f; x=zeros(1,65536);");
    assert_eq!(save(&mut s), [0]);
    run(&mut s, "clear x; delete(h);");
    let mut dst = resume(&mut s);
    assert_eq!(
        run(
            &mut dst,
            "other=lab062.Counter062();disp([isvalid(h) other~=h]);"
        ),
        "0\t1\n"
    );
}

#[test]
fn mixed_text_logical_complex_and_pages_survive_without_a_mat_export() {
    let mut s = Session::default();
    run(
        &mut s,
        r#"a=lab062.Counter062(5);unit='Ω';t=reshape(1:8,[2 2 2]);z=[1+2i 3];labels=["a" string(missing) ""];mask=[true false];"#,
    );
    let mut dst = resume(&mut s);
    assert_eq!(
        run(
            &mut dst,
            "disp(unit);disp([t(2,2,2) imag(z(1)) ismissing(labels) mask a.Amount]);"
        ),
        "Ω\n8\t2\t0\t1\t0\t1\t0\t5\n"
    );
}

#[test]
fn abstract_contract_dispatches_concrete_methods_after_restore() {
    let mut f = files();
    f.insert("Meter".into(),"classdef (Abstract) Meter < handle\nproperties (Abstract, SetAccess=protected)\nGain\nend\nmethods (Abstract, Access=protected)\ny=convert(obj,x)\nend\nmethods\nfunction z=read(obj,x)\nz=obj.convert(x)*obj.Gain;\nend\nend\nend".into());
    for (name, gain, operation) in [("Forward", 2, "x+1"), ("Reverse", 3, "-x")] {
        f.insert(name.into(),format!("classdef {name} < Meter\nproperties (SetAccess=protected)\nGain={gain}\nend\nmethods (Access=protected)\nfunction value=convert(~,x)\nvalue={operation};\nend\nend\nend"));
    }
    let mut s = Session::default();
    let result = s
        .project(
            "a=Forward();b=Reverse();pair={a,b};disp([a.read(4) b.read(4)]);",
            &f,
        )
        .unwrap();
    assert_eq!(result["text"], "10\t-12\n", "{result}");
    let mut dst = resume(&mut s);
    assert_eq!(
        dst.project("alias=pair{1};disp(alias.read(5));", &f)
            .unwrap()["text"],
        "12\n"
    );
    for code in ["m=Meter();", "a.Gain=123;", "disp(b.convert(4));"] {
        assert!(dst.project(code, &f).is_err(), "{code}");
    }
    for body in [
        "classdef Bad < Meter\nend",
        "classdef Bad < Meter\nproperties\nGain=3\nend\nend",
        "classdef Bad < Meter\nproperties (SetAccess=protected)\nGain=3\nend\nend",
        "classdef Bad\nmethods (Abstract)\nfunction y=foo(~)\ny=1;\nend\nend\nend",
        "classdef Bad\nproperties (Abstract)\nProp=2\nend\nend",
        "classdef (Abstract) Bad\nend",
    ] {
        f.insert("Bad".into(), body.into());
        assert!(dst.project("x=Bad();", &f).is_err(), "{body}");
    }
}
