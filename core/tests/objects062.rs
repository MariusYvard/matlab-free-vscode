use mfv_core::Session;
use std::collections::BTreeMap;

fn files() -> BTreeMap<String, String> {
    [
        (
            "lab062.Sample062",
            include_str!("../../examples/project062/+lab062/@Sample062/Sample062.m"),
        ),
        (
            "lab062.Counter062",
            include_str!("../../examples/project062/+lab062/@Counter062/Counter062.m"),
        ),
    ]
    .into_iter()
    .map(|(key, source)| (key.into(), source.into()))
    .collect()
}

fn run(session: &mut Session, src: &str) -> String {
    let report = session
        .project(src, &files())
        .unwrap_or_else(|e| panic!("{src}: {e}"));
    report["text"]
        .as_str()
        .unwrap_or_else(|| panic!("{src}: {report}"))
        .into()
}

#[test]
fn example_and_numeric_export() {
    let mut s = Session::default();
    let script = include_str!("../../examples/project062/main062.m");
    assert_eq!(
        run(&mut s, script),
        "3\t7\t5\t11\n3\t13\t5\t3\n15\t15\t15\t22\t15\n"
    );
    s.run("assert(norm(summary062-[3 7 26 24 3 1 19])==0);assert(norm(identity062-[1 1 1 1])==0);assert(norm(valid062-[0 0 1 0])==0);").unwrap();
    assert!(!s.save().unwrap().is_empty());
}

#[test]
fn rollback_errors_and_lazy_resolution_preserve_aliases() {
    let mut s = Session::default();
    run(&mut s, "h=lab062.Counter062(8); alias=h;");
    assert!(s.save().is_err());
    for src in [
        "h.add(4);alias.Amount=-1;",
        "delete(h);assert(false);",
        "h.add(5);h.Raw=2;",
        "h.add(1);delete('file');",
    ] {
        assert!(s.project(src, &files()).is_err(), "{src}");
        assert_eq!(run(&mut s, "disp([h.Amount alias.Amount]);"), "8\t8\n");
    }
    let script = "alias.add(3);z=missing062(2);disp(h.Amount);";
    assert_eq!(
        s.project(script, &files()).unwrap()["missing"],
        "missing062"
    );
    let mut full = files();
    full.insert(
        "missing062".into(),
        "function y=missing062(x)\ny=x;\nend".into(),
    );
    assert_eq!(s.project(script, &full).unwrap()["text"], "11\n");
    assert_eq!(run(&mut s, "disp(alias.Amount);"), "11\n");
}

#[test]
fn invalidation_cycles_and_new_identity() {
    let mut s = Session::default();
    run(
        &mut s,
        "a=lab062.Counter062(1);b=lab062.Counter062(2);a.Peer=b;b.Peer=a;pair=[a b];clear a b",
    );
    run(&mut s, "h=pair(1);h.Peer.Amount=7;h.delete();");
    for src in [
        "disp(h.Amount);",
        "h.add(5);",
        "h.Amount=1;",
        "disp(pair(1).Amount);",
    ] {
        assert!(s.project(src, &files()).is_err(), "{src}");
    }
    assert_eq!(
        run(
            &mut s,
            "new=lab062.Counter062(1);disp([isvalid(pair) isvalid(new)]);disp(pair(2).Amount);"
        ),
        "0\t1\t1\n7\n"
    );
    run(
        &mut s,
        "delete(pair); assert(~isvalid(pair(2))); assert(isvalid(new));",
    );
}

#[test]
fn nested_aliases_survive_root_clear() {
    let mut s = Session::default();
    run(&mut s, "h=lab062.Counter062(3); c={h}; clear h");
    run(&mut s, "q=c{1}; q.add(4); t.Ref=q; clear c q");
    run(&mut s, "alias=t.Ref; f=@()alias.Amount; clear t alias");
    assert_eq!(run(&mut s, "disp(f());"), "7\n");
}

#[test]
fn mutating_indexed_objects_and_chains_does_not_replace_ans() {
    let mut s = Session::default();
    run(
        &mut s,
        "a=lab062.Counter062(2);b=lab062.Counter062(7);a.Peer=b;pair=[a b];ans=31;",
    );
    run(&mut s, "pair(1).add(2);pair(1).Peer.add(2);add(a,1);");
    assert_eq!(run(&mut s, "disp([pair.Amount ans]);"), "5\t9\t31\n");
    assert!(s.project("v=pair(1).add(1);", &files()).is_err());
    run(
        &mut s,
        "pair(2).delete(); assert(~isvalid(b)); assert(isvalid(a));",
    );
}

#[test]
fn inherited_reference_and_copied_value_container_keep_independent_semantics() {
    let mut s = Session::default();
    let mut src = files();
    src.insert("Derived".into(), "classdef Derived < Base\nend".into());
    src.insert(
        "Base".into(),
        "classdef Base < handle\nproperties\nX=1\nend\nend".into(),
    );
    src.insert(
        "Holder".into(),
        "classdef Holder\nproperties\nRef=[]\nTag=0\nend\nend".into(),
    );
    let result=s.project("a=Holder();a.Ref=Derived();b=a;b.Ref.X=3;b.Tag=4;disp([a.Ref.X b.Ref.X a.Tag b.Tag]);assert(isa(b.Ref,'Base'));assert(isa(a.Ref,'handle'));",&src).unwrap();
    assert_eq!(result["text"], "3\t3\t0\t4\n", "{result}");
}

#[test]
fn object_indexing_copy_and_bounds() {
    let mut s = Session::default();
    run(&mut s,"a=lab062.Sample062(7); arr=repmat(a,2,2);arr(1).Value=2; vec=reshape(arr,1,4); vec(end+1)=a;vec(3:4)=vec(1);");
    assert_eq!(
        run(&mut s, "disp([arr.Value]);disp([vec.Value]);disp(a.Value);"),
        "2\t7\t7\t7\n2\t7\t2\t2\t7\n7\n"
    );
    for src in [
        "arr(1)=lab062.Counter062();",
        "arr(1:2).Value=7;",
        "arr(5)=a;",
        "vec(16385)=a;",
        "arr(1)=[];",
        "q=[a 1];",
        "q=reshape(a,2,3);",
        "delete(a);",
        "q=repmat(a,99999,99999);",
    ] {
        assert!(s.project(src, &files()).is_err(), "{src}");
    }
    assert_eq!(run(&mut s, "disp([arr.Value]);"), "2\t7\t7\t7\n");
}
