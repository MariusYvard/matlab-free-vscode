use mfv_core::Session;
use std::collections::BTreeMap;

fn files() -> BTreeMap<String, String> {
    [
        (
            "Meter070",
            include_str!("../../examples/project070/Meter070.m"),
        ),
        (
            "Scaled070",
            include_str!("../../examples/project070/Scaled070.m"),
        ),
    ]
    .into_iter()
    .map(|(key, value)| (key.into(), value.into()))
    .collect()
}

#[test]
fn metadata_tracks_lineage_without_granting_access() {
    let mut session = Session::default();
    let files = files();
    let code = include_str!("../../examples/project070/reflect070.m");
    let report = session.project(code, &files).unwrap();
    assert!(report.get("missing").is_none(), "{report}");
    session
        .run("assert(norm(checks070-[1 1 1 0 0 0 1 1 1 1])==0);")
        .unwrap();
    for invalid in [
        "x=meter070.Sample;",
        "y=meter070.Factor;",
        "z=raw(meter070);",
    ] {
        assert!(session.project(invalid, &files).is_err());
    }
    session
        .project("assert(read(meter070)==15);", &files)
        .unwrap();
}

#[test]
fn array_predicate_retains_shape_and_logical_type() {
    let mut session = Session::default();
    session.project("a=repmat(Scaled070(),2,3); b=isprop(a,'Sample'); assert(islogical(b)); assert(size(b,1)==2); assert(size(b,2)==3); assert(sum(sum(b))==6);", &files()).unwrap();
}
