use mfv_core::Session;
use std::collections::BTreeMap;

fn files() -> BTreeMap<String, String> {
    [
        (
            "acquire072",
            include_str!("../../examples/project072/acquire072.m"),
        ),
        (
            "Calibration072",
            include_str!("../../examples/project072/Calibration072.m"),
        ),
        (
            "Recorder072",
            include_str!("../../examples/project072/Recorder072.m"),
        ),
        (
            "Sensor072",
            include_str!("../../examples/project072/Sensor072.m"),
        ),
    ]
    .into_iter()
    .map(|(n, s)| (n.to_owned(), s.to_owned()))
    .collect()
}

#[test]
fn separate_class_files_preserve_value_and_handle_semantics() {
    let files = files();
    let mut s = Session::default();
    let script = include_str!("../../examples/project072/main072.m");
    let r = s.project(script, &files).unwrap();
    assert_eq!(r["text"], "3\t8\t15\t3\t15\t31\n", "{r}");
    for src in [
        "sensor072.Total=9;",
        "bad=sensor072.Calibration;",
        "y=alias072.record(20); assert(false);",
    ] {
        assert!(s.project(src, &files).is_err(), "{src}");
    }
    let report = s
        .project(
            "y=alias072.record(4);disp([sensor072.Total sensor072.Count]);",
            &files,
        )
        .unwrap();
    assert_eq!(report["text"], "24\t4\n", "{report}");
}

#[test]
fn missing_parent_class_is_recoverable() {
    let mut files = files();
    files.remove("Recorder072");
    let mut s = Session::default();
    let r = s
        .project(include_str!("../../examples/project072/main072.m"), &files)
        .unwrap();
    assert_eq!(r["missing"], "Recorder072", "{r}");
    assert!(s.run("disp(cal072.Gain)").is_err());
}
