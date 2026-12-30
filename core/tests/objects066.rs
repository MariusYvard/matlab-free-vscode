use mfv_core::Session;
use std::collections::BTreeMap;

fn sensor(src: &str) -> BTreeMap<String, String> {
    BTreeMap::from([("Sensor066".into(), src.to_string())])
}

#[test]
fn validate_defaults_and_reject_unknown_constraints() {
    for prop in [
        "x (1,1) double {mustBePositive} = 0",
        "x {unknownValidator} = 1",
        "x {mustBeNonempty} = []",
        "x {mustBeFinite, mustBeInteger} = 1.1",
    ] {
        let text = format!("classdef Sensor066\nproperties\n{prop}\nend\nend");
        assert!(
            Session::default()
                .project("a=Sensor066();", &sensor(&text))
                .is_err(),
            "{prop}"
        );
    }
}
#[test]
fn transactional_properties() {
    let mut s = Session::default();
    let files = sensor(include_str!("../../examples/project066/Sensor066.m"));
    s.project("a=Sensor066(); b=a; a.Count=5; a.Values=[2 5 8];", &files)
        .unwrap();
    for code in [
        "a.Count=0;",
        "a.Count=3.1;",
        "a.Count=1i;",
        "a.Count=[1 2];",
        "a.Values=[1;2];",
        "b.Count=4; a.Values=[NaN 1];",
        "b.Values=[1 Inf];",
    ] {
        assert!(s.project(code, &files).is_err(), "{code}");
        s.project("assert(b.Count==5);assert(a.Values(3)==8);", &files)
            .unwrap();
    }
}

#[test]
fn parameterized_limits_validate_every_element_and_rollback() {
    let files = BTreeMap::from([(
        "Limits066".into(),
        include_str!("../../examples/project066/Limits066.m").into(),
    )]);
    let mut s = Session::default();
    s.project(
        include_str!("../../examples/project066/demoLimits066.m"),
        &files,
    )
    .unwrap();
    let expected = [
        false, true, false, true, false, false, false, true, false, false, true, false, true,
        false, true, false, true, true, false, false, false, false, true, false,
    ];
    let rows = include_str!("../../test/parity/limits066.txt").lines();
    assert_eq!(expected.len(), rows.clone().count());
    for (row, valid) in rows.zip(expected) {
        let (key, value) = row.split_once(' ').unwrap();
        let assignment = format!("alias.Gain=3; sensor.{key}={value};");
        let result = s.project(&assignment, &files);
        assert_eq!(result.is_ok(), valid, "{assignment}");
        if !valid {
            s.project("assert(sensor.Gain==10);", &files).unwrap();
        }
        s.project("sensor.Gain=10;", &files).unwrap();
    }
}

#[test]
fn parameterized_limits_reject_bad_declarations_without_evaluation() {
    for decl in [
        "mustBeInRange(x,-1,1)",
        "mustBeGreaterThan(y,0)",
        "mustBeLessThan(x,rand())",
        "mustBeInRange(x,0,3,'invalid')",
        "mustBeInRange(x,0,3,'exclude-lower','exclude-lower')",
        "mustBePositive(x,0)",
    ] {
        let src = format!("classdef Sensor066\nproperties\nx {{{decl}}} = 2\nend\nend");
        assert!(
            Session::default()
                .project("a=Sensor066();", &sensor(&src))
                .is_err(),
            "{decl}"
        );
    }
}
