use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};
const MODEL: &[u8] = include_bytes!("../../examples/loop070.mdl");
fn read(data: &[u8]) -> Value {
    diagram(data).unwrap()["systems"][0].take()
}

#[test]
fn coupled_limiters_match_independent_residuals() {
    let editor = std::str::from_utf8(MODEL).unwrap().replace("\r\n", "\n");
    for mut sys in [read(MODEL), read(&save_slx(editor.as_bytes()).unwrap())] {
        for u in [-8., -2., -1.75, -1.25, 0., 0.4, 1.25, 4., 7., 100.] {
            for b in sys["blocks"].as_array_mut().unwrap() {
                if b["name"] == "Reference" {
                    b["params"]["Before"] = json!(u.to_string());
                }
            }
            let out = simulate(&sys, 2., 0.125, 0.).unwrap();
            assert_eq!(out["traces"].as_array().unwrap().len(), 2);
            for curve in out["traces"].as_array().unwrap() {
                let scale = if curve["scope"] == "Y1" { 1. } else { 2. };
                for (n, x) in curve["values"].as_array().unwrap().iter().enumerate() {
                    let r = if n < 8 { u } else { 4. };
                    let y = x.as_f64().unwrap() * scale;
                    assert!((y - 2. * (r - y.clamp(-1., 3.) - y.clamp(-0.5, 1.25))).abs() < 1e-12);
                }
            }
            sys["blocks"].as_array_mut().unwrap().reverse();
        }
    }
}

#[test]
fn reject_positive_feedback_with_multiple_equilibria() {
    let mut m = read(MODEL);
    m["blocks"][2]["params"]["Gain"] = json!("-2");
    assert!(simulate(&m, 2., 0.125, 0.)
        .unwrap_err()
        .contains("non monotone"));
}
