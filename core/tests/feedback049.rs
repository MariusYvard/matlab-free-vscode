use mfv_core::{diagram, simulate};

#[test]
fn feedback_preserves_off_grid_and_aligned_steps() {
    for onset in [0.0, 0.125, 0.503, 0.75] {
        let source = include_str!("../../examples/feedback.mdl")
            .replace("Time \"0.5\"", &format!("Time \"{onset}\""));
        let sys = diagram(source.as_bytes()).unwrap()["systems"][0].take();
        let data = simulate(&sys, 1.025, 0.0125, 1.).unwrap();
        for (i, time) in data["time"].as_array().unwrap().iter().enumerate() {
            let t = time.as_f64().unwrap();
            let expected = 1. - (-2. * (t - onset).max(0.)).exp();
            for signal in [0, 1] {
                let v = data["traces"][signal]["values"][i].as_f64().unwrap();
                assert!((v - expected).abs() < 3e-9, "{t} {v} {expected}");
            }
        }
    }
}
