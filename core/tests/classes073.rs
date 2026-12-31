use mfv_core::Session;
use std::collections::BTreeMap;

fn files() -> BTreeMap<String, String> {
    [
        (
            "devices073.acquire073",
            include_str!("../../examples/project073/+devices073/acquire073.m"),
        ),
        (
            "units073.Calibration073",
            include_str!("../../examples/project073/+units073/Calibration073.m"),
        ),
        (
            "logging073.Recorder073",
            include_str!("../../examples/project073/+logging073/Recorder073.m"),
        ),
        (
            "devices073.acquisition.Sensor073",
            include_str!("../../examples/project073/+devices073/+acquisition/Sensor073.m"),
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
    let script = include_str!("../../examples/project073/main073.m");
    let r = s.project(script, &files).unwrap();
    assert_eq!(r["text"], "3\t8\t15\t3\t15\t31\n", "{r}");
    for src in [
        "sensor073.Total=9;",
        "bad=sensor073.Calibration;",
        "y=alias073.record(20); assert(false);",
    ] {
        assert!(s.project(src, &files).is_err(), "{src}");
    }
    let report = s
        .project(
            "y=alias073.record(4);disp([sensor073.Total sensor073.Count]);",
            &files,
        )
        .unwrap();
    assert_eq!(report["text"], "24\t4\n", "{report}");
}

#[test]
fn missing_parent_class_is_recoverable() {
    let mut files = files();
    files.remove("logging073.Recorder073");
    let mut s = Session::default();
    let r = s
        .project(include_str!("../../examples/project073/main073.m"), &files)
        .unwrap();
    assert_eq!(r["missing"], "logging073.Recorder073", "{r}");
    assert!(s.run("disp(cal073.Gain)").is_err());
}

#[test]
fn evolving_parent_updates_live_aliases_and_rolls_back_bad_edits() {
    let mut files = files();
    let mut s = Session::default();
    s.project(include_str!("../../examples/project073/main073.m"), &files)
        .unwrap();
    let key = "logging073.Recorder073";
    let initial = files[key].clone();
    files.insert(
        key.into(),
        initial.replace(
            "    methods",
            "    properties\n        Scale (1,1) double {mustBePositive} = 2\n    end\n    methods",
        ),
    );
    let out = s
        .project(
            "disp(alias073.Scale);sensor073.Scale=5;disp(alias073.Scale);",
            &files,
        )
        .unwrap();
    assert_eq!(out["text"], "2\n5\n", "{out}");
    files.insert(key.into(), files[key].replace("= 2", "= 9"));
    let out = s.project("disp(alias073.Scale);", &files).unwrap();
    assert_eq!(out["text"], "5\n");
    files.insert(
        key.into(),
        initial.replace("Total = 0", "Total (1,1) double {mustBeNegative} = -1"),
    );
    assert!(s.project("disp(sensor073.Total);", &files).is_err());
    files.insert(key.into(), initial);
    let out = s.project("disp(sensor073.Total);", &files).unwrap();
    assert_eq!(out["text"], "15\n");
    assert!(s.project("disp(alias073.Scale);", &files).is_err());
}
