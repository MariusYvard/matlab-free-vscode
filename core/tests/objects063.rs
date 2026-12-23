use mfv_core::Session;
use std::collections::BTreeMap;

type Files = BTreeMap<String, String>;
fn files() -> Files {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/project063");
    [
        ("lab063.Channel063", "+lab063/@Channel063/Channel063.m"),
        ("lab063.Measure063", "+lab063/@Measure063/Measure063.m"),
        (
            "lab063.Calibration063",
            "+lab063/@Calibration063/Calibration063.m",
        ),
        ("lab063.Channel063.batch", "+lab063/@Channel063/batch.m"),
        ("pack063", "pack063.m"),
    ]
    .into_iter()
    .map(|(name, path)| {
        (
            name.into(),
            std::fs::read_to_string(dir.join(path)).unwrap(),
        )
    })
    .collect()
}
fn run(s: &mut Session, src: &str, f: &Files) -> String {
    let report = s.project(src, f).unwrap_or_else(|e| panic!("{src} — {e}"));
    report["text"]
        .as_str()
        .unwrap_or_else(|| panic!("{src} — {report}"))
        .into()
}

#[test]
fn parent_and_external_setters_project() {
    let mut s = Session::default();
    let script = include_str!("../../examples/project063/main063.m");
    assert_eq!(
        run(&mut s, script, &files()),
        "16\t29\t15\t55\n99\t3\t7\t5\t11\t88\n22\t21\t18\t25\n"
    );
    s.run("assert(norm(swapped063-[11 5 5 11])==0);assert(norm(changed063-[11 5 7 3])==0);assert(norm(growth063-[8 0 0 9 0 4 1])==0);assert(norm(flags063-[1 1 1 1])==0);").unwrap();
    assert!(s.save().is_ok());
}

#[test]
fn failed_batch_and_incomplete_dependencies_are_atomic() {
    let mut s = Session::default();
    let f = files();
    run(
        &mut s,
        "a=lab063.Channel063(3,2);b=lab063.Channel063(7,3);v=[a b];",
        &f,
    );
    let mut partial = f.clone();
    partial.remove("lab063.Channel063.batch");
    assert_eq!(
        s.project("a.shift(2);v.batch(8,9);", &partial).unwrap()["missing"],
        "lab063.Channel063.batch"
    );
    for bad in [
        "v.batch(11,-1);",
        "[v.Value]=deal(11,-1);",
        "[v.Value]=deal(1,2,3);",
        "a.shift(9);b.Raw=0;",
        "a.shift(1);b.Offset=7;",
        "a.shift(2);b.Gain=2;",
        "a.shift(3);delete(b);assert(false);",
        "a.shift(1);z=lab063.Channel063(-5,2);",
        "[v(1:2).Value]=v(1).Value;",
        "reading@lab063.Measure063(a);",
    ] {
        assert!(s.project(bad, &f).is_err(), "{bad}");
        assert_eq!(run(&mut s, "disp([v.Value]);", &f), "3\t7\n");
    }
    assert_eq!(
        run(&mut s, "v.batch(8,9);disp([a.Value b.Value]);", &f),
        "8\t9\n"
    );
}

#[test]
fn class_access_lists_hide_members_and_grant_subclasses() {
    let mut f = files();
    f.insert("Gate".into(),"classdef Gate < handle\nproperties (SetAccess={?Writer,?Admin})\nX=0\nend\nmethods (Access=?Writer)\nfunction increment(o)\no.X=o.X+1;\nend\nend\nend".into());
    f.insert("Writer".into(), "classdef Writer\nend".into());
    f.insert("Admin".into(),"classdef Admin < Writer\nmethods\nfunction apply(~,g)\ng.X=4;g.increment();\nend\nend\nend".into());
    f.insert("Assistant".into(),"classdef Assistant < Writer\nmethods\nfunction apply(~,g)\ng.X=6;g.increment();\nend\nend\nend".into());
    let mut s = Session::default();
    assert_eq!(run(&mut s,"g=Gate();admin=Admin();admin.apply(g);disp(g.X);helper=Assistant();helper.apply(g);disp(g.X);",&f),"5\n7\n");
    for src in ["g.X=3;", "g.increment();"] {
        assert!(s.project(src, &f).is_err());
    }
    let props = run(&mut s, "h=lab063.Channel063();disp(properties(h));", &f);
    assert!(
        !props.contains("Version") && !props.contains("Raw") && props.contains("Gain"),
        "{props}"
    );
    assert_eq!(run(&mut s, "disp(h.Version);", &f), "63\n");
}

#[test]
fn growth_reorders_columns_and_default_handles_are_distinct() {
    let mut s = Session::default();
    let f = files();
    run(&mut s,"t=[lab063.Channel063(2,1) lab063.Channel063(7,1)];t(3,2)=lab063.Channel063(3,1);t(2,2).Value=5;",&f);
    assert_eq!(
        run(&mut s, "disp([t.Value]);disp(size(t));", &f),
        "2\t0\t0\t7\t5\t3\n3\t2\n"
    );
    assert_eq!(
        run(
            &mut s,
            "[t([6 2 3]).Value]=deal(4,9,10);disp([t.Value]);",
            &f
        ),
        "2\t9\t10\t7\t5\t4\n"
    );
    for bad in [
        "t(2000,2000)=t(1);",
        "t(4,1).Value=99;",
        "t(7)=t(1);",
        "t(4,3)=t(1);assert(false);",
    ] {
        assert!(s.project(bad, &f).is_err(), "{bad}");
    }
    assert_eq!(run(&mut s, "disp([t.Value]);", &f), "2\t9\t10\t7\t5\t4\n");
}

#[test]
fn cells_varargin_and_properties_expand_without_flattening_vectors() {
    let mut f = files();
    f.insert(
        "Packet".into(),
        "classdef Packet\nproperties\nPayload=[]\nend\nend".into(),
    );
    let mut s = Session::default();
    run(
        &mut s,
        "p(3)=Packet();[p.Payload]=deal([1 2],[4 5],7);c={p.Payload};[x,y]=c{2:-1:1};",
        &f,
    );
    assert_eq!(
        run(
            &mut s,
            "disp(x);disp(y);disp(pack063(p([3 1]).Payload,c{2}));",
            &f
        ),
        "4\t5\n1\t2\n7\t1\t2\t4\t5\n"
    );
    assert_eq!(
        run(
            &mut s,
            "[c{1:2}]=deal(8,9);[p(1:2).Payload]=c{2:-1:1};disp([p.Payload]);",
            &f
        ),
        "9\t8\t7\n"
    );
    for bad in [
        "p(66)=Packet();w=pack063(p.Payload);",
        "z=pack063(p.Payload+1);",
        "[p.Payload]=deal(2,4);",
        "[u,v]=c{1};",
    ] {
        assert!(s.project(bad, &f).is_err(), "{bad}")
    }
}

#[test]
fn parent_invocation_and_sealed_checks() {
    let mut f = files();
    for (definition,expected) in [
        ("classdef Bad < lab063.Calibration063\nend","Sealed"),
        ("classdef Bad < lab063.Measure063\nmethods\nfunction shift(obj,n)\nend\nend\nend","Sealed"),
        ("classdef Bad < lab063.Measure063\nmethods (Access=private)\nfunction n=reading(obj)\nn=1;\nend\nend\nend","incompatible"),
        ("classdef Bad < lab063.Measure063\nmethods\nfunction obj=Bad()\nobj.Gain=1;obj@lab063.Measure063(1);\nend\nend\nend","tardif"),
        ("classdef Bad < lab063.Measure063\nmethods\nfunction obj=Bad()\nif true\nobj@lab063.Measure063(1);\nend\nend\nend\nend","conditionnel"),
        ("classdef Bad < lab063.Measure063\nmethods\nfunction obj=Bad()\nobj@Other(1);\nend\nend\nend","direct"),
    ]{
        f.insert("Bad".into(),definition.into());
        let err=Session::default().project("bad=Bad();",&f).unwrap_err();
        assert!(err.contains(expected),"{err}");
    }
}

#[test]
fn indirect_iteration_and_shapes_preserve_handles() {
    let mut s = Session::default();
    let f = files();
    run(&mut s,"a=lab063.Channel063(3,2);b=lab063.Channel063(7,3);v=[a b];t=repmat(v,[2 1]);w=reshape(t,[],2);",&f);
    assert_eq!(
        run(
            &mut s,
            "for column=w\ncolumn(2).shift(1);\nend\ndisp([v.Value]);disp([w.Value]);",
            &f
        ),
        "4\t8\n4\t4\t8\t8\n"
    );
    assert_eq!(
        run(&mut s, "u=arrayfun(@(item)item.reading(),v);disp(u);", &f),
        "8\t24\n"
    );
    assert!(s.project("w=reshape(t,[],3);", &f).is_err());
}
