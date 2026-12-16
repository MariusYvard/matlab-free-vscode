use mfv_core::{diagram, save_slx, simulate, Session};
use serde_json::{json, Value};

fn model() -> Value {
    diagram(include_bytes!("../../examples/etalonnage.mdl")).unwrap()["systems"][0].take()
}

fn check(m: &Value) {
    let data = simulate(m, 5., 0.125, 0.).unwrap();
    assert_eq!(data["traces"].as_array().unwrap().len(), 2);
    for i in 0..=40 {
        let x = i as f64 / 8. - 1.;
        let clipped = x.clamp(0., 3.);
        let a = if clipped <= 1. {
            2. * clipped
        } else {
            clipped + 1.
        };
        assert_eq!(data["traces"][0]["values"][i], json!(a));
        assert_eq!(data["traces"][1]["values"][i], json!(1.5 * x + 0.5));
    }
}

#[test]
fn piecewise_and_bilinear_interpolation_before_and_after_export() {
    let mut m = model();
    check(&m);
    for j in [2, 3] {
        m["blocks"][j]["params"]["InterpMethod"] = json!("Linear Lagrange");
    }
    check(&m);
    let src = include_str!("../../examples/etalonnage.mdl").replace("\r\n", "\n");
    let slx = save_slx(src.as_bytes()).unwrap();
    check(&diagram(&slx).unwrap()["systems"][0]);
}

#[test]
fn table_axes_and_cells_from_the_workspace() {
    let src = include_str!("../../examples/etalonnage.mdl")
        .replace("[0 1 3]", "points")
        .replace("[0 2; 1 5; 3 11]", "map");
    let mut m = diagram(src.as_bytes()).unwrap()["systems"][0].take();
    assert_eq!(m["parameters"], json!(["Matrix:map", "Matrix:points"]));
    let mut session = Session::default();
    session.run("points=[0;1;3];map=[0 2;1 5;3 11];").unwrap();
    m["bindings"] = session
        .model_bindings(&["Matrix:points".into(), "Matrix:map".into()])
        .unwrap();
    check(&m);
}

#[test]
fn nonuniform_axes_and_rejected_options() {
    let mut m = model();
    m["blocks"][1]["params"]["Value"] = json!("9");
    m["blocks"][3]["params"]["ExtrapMethod"] = json!("Clip");
    m["blocks"][3]["params"]["BreakpointsForDimension2"] = json!("[0:2:2]");
    let output = simulate(&m, 5., 1., 0.).unwrap();
    assert_eq!(
        output["traces"][1]["values"],
        json!([2., 2., 5., 8., 11., 11.])
    );
    for (key, value) in [
        ("BreakpointsForDimension1", "[0 0 3]"),
        ("BreakpointsForDimension1", "[3 2 0]"),
        ("BreakpointsForDimension2", "[0:0:1]"),
        ("BreakpointsForDimension2", "[0:1000000000]"),
        ("Table", "[0 2; 1; 3 11]"),
        ("NumberOfTableDimensions", "3"),
        ("TableSource", "Input port"),
        ("InterpMethod", "Akima spline"),
        ("ExtrapMethod", "Cubic spline"),
    ] {
        let mut bad = m.clone();
        bad["blocks"][3]["params"][key] = json!(value);
        assert!(simulate(&bad, 5., 1., 0.).is_err(), "{key} = {value}");
    }
}
