use mfv_core::Session;
use std::collections::BTreeMap;

type Files = BTreeMap<String, String>;
fn files() -> Files {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/project061");
    [
        (
            "lab061.devices.Sensor061",
            "+lab061/+devices/@Sensor061/Sensor061.m",
        ),
        (
            "lab061.shared.Reading061",
            "+lab061/+shared/@Reading061/Reading061.m",
        ),
        (
            "lab061.devices.Sensor061.offset",
            "+lab061/+devices/@Sensor061/offset.m",
        ),
        (
            "lab061.shared.Reading061.measure",
            "+lab061/+shared/@Reading061/measure.m",
        ),
    ]
    .into_iter()
    .map(|(key, path)| {
        (
            key.into(),
            std::fs::read_to_string(root.join(path)).unwrap(),
        )
    })
    .collect()
}

#[test]
fn nested_packages_static_constructor_inherited_accessors_operators_and_external_calls() {
    let src = include_str!("../../examples/project061/main061.m");
    let files = files();
    let mut s = Session::default();
    let mut loaded = Files::new();
    for (request, key) in [
        (
            "lab061.devices.Sensor061.create",
            "lab061.devices.Sensor061",
        ),
        ("lab061.shared.Reading061", "lab061.shared.Reading061"),
        (
            "lab061.shared.Reading061.measure",
            "lab061.shared.Reading061.measure",
        ),
        (
            "lab061.devices.Sensor061.offset",
            "lab061.devices.Sensor061.offset",
        ),
    ] {
        let report = s.project(src, &loaded).unwrap();
        assert_eq!(report["missing"], request, "{report}");
        loaded.insert(key.into(), files[key].clone());
    }
    let report = s.project(src, &loaded).unwrap();
    assert_eq!(
        report["text"], "12\t20\t60\t10\t10\t32\n-10\t36\t80\t42\t2\n",
        "{report}"
    );
    s.run("assert(norm(flags061-[1 1 0 1])==0);").unwrap();
    assert!(!s.save().unwrap().is_empty());
}

#[test]
fn private_members_copy_semantics_and_rollback_across_project_calls() {
    let mut s = Session::default();
    let files = files();
    let src = "a=lab061.devices.Sensor061(12,7); b=a; b.Value=20; disp(a.Value);disp(b.Value);";
    assert_eq!(s.project(src, &files).unwrap()["text"], "12\n20\n");
    assert_eq!(
        s.project("disp(a.Raw);", &Files::new()).unwrap()["missing"],
        "lab061.devices.Sensor061"
    );
    for src in [
        "a.Raw=4;",
        "disp(a.Raw);",
        "a.Serial=10;",
        "a.Factor=10;",
        "disp(a.shifted(1));",
        "a.Value=99; a.Serial=1;",
        "a.Value=99; disp(lab061.devices.Sensor061.shifted(a,4));",
        "lab061.devices.Sensor061(5,[1 2]);",
        "a.missingMethod();",
        "a.unknown=4;",
    ] {
        assert!(s.project(src, &files).is_err(), "{src}");
    }
    assert_eq!(
        s.project(
            "disp(double(a));disp(a.Serial);disp(numel(properties(a)))",
            &files
        )
        .unwrap()["text"],
        "12\n7\n3\n"
    );
    assert!(!s.run("disp(a)").unwrap()["text"]
        .as_str()
        .unwrap()
        .contains("Raw"));
    let result = s
        .project("[v,r]=measure(b,2);disp(v);disp(r);", &files)
        .unwrap();
    assert_eq!(result["text"], "40\n10\n");
}

#[test]
fn earlier_examples_execute_as_value_objects() {
    let files = Files::from([
        (
            "lab059.Meter059".into(),
            include_str!("../../examples/project059/+lab059/@Meter059/Meter059.m").into(),
        ),
        (
            "lab059.Meter059.scale".into(),
            include_str!("../../examples/project059/+lab059/@Meter059/scale.m").into(),
        ),
        (
            "lab059.Meter059.rawSample".into(),
            include_str!("../../examples/project059/+lab059/@Meter059/rawSample.m").into(),
        ),
    ]);
    let mut s = Session::default();
    let r = s
        .project(include_str!("../../examples/project059/main059.m"), &files)
        .unwrap();
    assert!(r["missing"].is_null(), "{r}");
    assert!(s.project("meter.rawSample()", &files).is_err());
    let files = Files::from([
        (":".into(), "v2\n*lab060.Gauge060".into()),
        (
            "lab060.Gauge060".into(),
            include_str!("../../examples/project060/models/+lab060/@Gauge060/Gauge060.m").into(),
        ),
        (
            "sensors060.Sensor060".into(),
            include_str!("../../examples/project060/shared/+sensors060/@Sensor060/Sensor060.m")
                .into(),
        ),
        (
            "sensors060.Sensor060.scale".into(),
            include_str!("../../examples/project060/shared/+sensors060/@Sensor060/scale.m").into(),
        ),
        (
            "sensors060.Sensor060.zeroShift".into(),
            include_str!("../../examples/project060/shared/+sensors060/@Sensor060/zeroShift.m")
                .into(),
        ),
    ]);
    let r = s
        .project(include_str!("../../examples/project060/main060.m"), &files)
        .unwrap();
    assert!(r["missing"].is_null(), "{r}");
}

#[test]
fn stored_property_accessors_and_indexed_assignments_do_not_reenter_themselves() {
    let files=Files::from([("Box".into(),"classdef Box\nproperties\nData\nend\nmethods\nfunction b=set.Data(b,v)\nb.Data=v;\nend\nfunction d=get.Data(b)\nd=b.Data;\nend\nend\nend".into())]);
    let mut s = Session::default();
    let r = s
        .project(
            "a=Box();a.Data=[1 2 3];b=a;b.Data(2)=42;disp(a.Data);disp(b.Data);",
            &files,
        )
        .unwrap();
    assert_eq!(r["text"], "1\t2\t3\n1\t42\t3\n");
}

#[test]
fn direct_methods_with_no_outputs_and_deferred_dispatch() {
    let mut s = Session::default();
    let files=Files::from([("Box".into(),"classdef Box\nproperties\nX=7\nend\nmethods\nfunction show(b)\ndisp(b.X);\nend\nfunction n=double(b)\nn=b.X;\nend\nend\nend".into())]);
    let first = s
        .project("a=Box();a.show();a.show;disp(numel(methods(a)));", &files)
        .unwrap();
    assert_eq!(first["text"], "7\n7\n2\n");
    let next = s.project("disp(double(a));", &Files::new()).unwrap();
    assert_eq!(next["missing"], "Box");
    assert_eq!(
        s.project("disp(double(a));", &files).unwrap()["text"],
        "7\n"
    );
    assert!(s.project("z=a.show();", &files).is_err());
}

#[test]
fn unsupported_definitions_and_recursion_fail_explicitly() {
    let mut s = Session::default();
    for body in [
        "classdef A < handle & B\nend",
        "classdef A < A\nend",
        "classdef A < A & B\nend",
        "classdef A\nproperties (Constant)\nX\nend\nend",
        "classdef A\nproperties\nX=bad()\nend\nend",
        "classdef A\nmethods\nfunction y=get.Missing(a)\ny=1;\nend\nend\nend",
        "classdef A\nmethods (Access=private)\nfunction a=A()\nend\nend\nend",
        "classdef A\nmethods\nfunction a=A()\na=A();\nend\nend\nend",
    ] {
        assert!(
            s.project("a=A();", &Files::from([("A".into(), body.into())]))
                .is_err(),
            "{body}"
        );
    }
    let mut bad = files();
    bad.insert(
        "lab061.devices.Sensor061.offset".into(),
        "function a=offset(a)\nend".into(),
    );
    assert!(s
        .project("x=lab061.devices.Sensor061.create(5);y=x.offset(1);", &bad)
        .is_err());
}
