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

#[test]
fn flat_and_nearest_preserve_ties_and_endpoint_clipping_through_slx() {
    let src = include_str!("../../examples/paliers.mdl").replace("\r\n", "\n");
    let slx = save_slx(src.as_bytes()).unwrap();
    for bytes in [src.as_bytes(), slx.as_slice()] {
        let system = &diagram(bytes).unwrap()["systems"][0];
        let y = simulate(system, 5., 0.25, 0.).unwrap();
        for i in 0..=20 {
            let x = i as f64 / 4. - 1.;
            let flat = if x < 1. {
                0.
            } else if x < 3. {
                2.
            } else {
                4.
            };
            // Column: tie at 0.5 selects the second column. Rows: ties
            // at 0.75 and 2.25 select the higher index as well.
            let nearest = if x < 0.75 {
                1.
            } else if x < 2.25 {
                3.
            } else {
                5.
            };
            assert_eq!(y["traces"][0]["values"][i], json!(flat));
            assert_eq!(y["traces"][1]["values"][i], json!(nearest));
        }
    }
}

#[test]
fn nearest_uses_breakpoint_distances_and_flat_selects_the_lower_cell() {
    let mut m = model();
    let p = &mut m["blocks"][2]["params"];
    p["InterpMethod"] = json!("Nearest");
    p.as_object_mut().unwrap().remove("ExtrapMethod");
    m["blocks"][3]["params"]["InterpMethod"] = json!("Flat");
    m["blocks"][3]["params"]["ExtrapMethod"] = json!("Clip");
    let y = simulate(&m, 5., 0.5, 0.).unwrap();
    assert_eq!(
        y["traces"][0]["values"],
        json!([0., 0., 0., 2., 2., 2., 4., 4., 4., 4., 4.])
    );
    assert_eq!(
        y["traces"][1]["values"],
        json!([0., 0., 0., 0., 1., 1., 1., 1., 3., 3., 3.])
    );
    m["blocks"][1]["params"]["Value"] = json!("2");
    let y = simulate(&m, 5., 1., 0.).unwrap();
    assert_eq!(y["traces"][1]["values"], json!([2., 2., 5., 5., 11., 11.]));
    m["blocks"][2]["params"]["ExtrapMethod"] = json!("Linear");
    assert!(simulate(&m, 1., 1., 0.).unwrap_err().contains("Clip"));
}

#[test]
fn evenly_spaced_axes_support_parameters_and_reject_invalid_steps() {
    let src =
        include_str!("../../examples/paliers.mdl").replace("Spacing \"1.5\"", "Spacing \"dx\"");
    let mut m = diagram(src.as_bytes()).unwrap()["systems"][0].take();
    assert_eq!(m["parameters"], json!(["dx"]));
    for dx in [0., -1.] {
        m["bindings"] = json!({"dx":dx});
        assert!(simulate(&m, 1., 1., 0.).unwrap_err().contains("croissant"));
    }
    m["bindings"] = json!({"dx":1.});
    let p = &mut m["blocks"][3]["params"];
    p["InterpMethod"] = json!("Linear point-slope");
    p["ExtrapMethod"] = json!("Linear");
    p["BreakpointsForDimension1FirstPoint"] = json!("-1");
    let y = simulate(&m, 3., 1., 0.).unwrap();
    assert_eq!(y["traces"][1]["values"], json!([0.5, 2.5, 4.5, 6.5]));
}
