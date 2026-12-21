use mfv_core::Session;
use std::collections::BTreeMap;

#[test]
fn wildcard_imports_use_the_host_inventory_and_require_disambiguation() {
    let mut s = Session::default();
    let src = "import lab.signal.*\nimport other.*;\ndisp(gain(6));";
    assert_eq!(
        s.project(src, &BTreeMap::new()).unwrap()["missing"],
        "*lab.signal,other"
    );
    let mut files = BTreeMap::from([(":".into(), "v2\n*lab.signal.gain".into())]);
    assert_eq!(
        s.project(src, &files).unwrap()["missing"],
        "lab.signal.gain"
    );
    files.insert(
        "lab.signal.gain".into(),
        "function y=gain(x)\ny=7*x;\nend".into(),
    );
    assert_eq!(s.project(src, &files).unwrap()["text"], "42\n");
    files.insert(":".into(), "v2\n*lab.signal.gain\n*other.gain".into());
    assert!(s
        .project(src, &files)
        .unwrap_err()
        .contains("Import ambigu"));
    let explicit = format!("import lab.signal.gain\n{src}");
    assert_eq!(s.project(&explicit, &files).unwrap()["text"], "42\n");
    let variable = "import lab.signal.*\nimport other.*\ngain=[2 5];disp(gain(2));";
    assert_eq!(s.project(variable, &files).unwrap()["text"], "5\n");
}

#[test]
fn wildcard_imports_refuse_invalid_scopes_and_unrelated_inventories() {
    let mut s = Session::default();
    for bad in [
        "import a.*\nimport a.*",
        "import a.b.c.d.e.*",
        "import a.*.f",
    ] {
        assert!(s.project(bad, &BTreeMap::new()).is_err());
    }
    let forged = BTreeMap::from([(":".into(), "v2\n*unrelated.gain".into())]);
    assert!(s.project("import lab.*\ngain(1);", &forged).is_err());
}
