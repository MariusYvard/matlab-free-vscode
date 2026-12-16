use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

fn ramp(kind: &str, params: Value) -> Value {
    json!({"blocks":[
        {"id":"a","name":"rampe","type":"Ramp","params":{"InitialOutput":"-1.5","slope":"1"}},
        {"id":"b","name":"calcul","type":kind,"params":params},
        {"id":"c","name":"mesure","type":"Scope","params":{}}
    ],"links":[{"from":"a","to":"b"},{"from":"b","to":"c"}]})
}

#[test]
fn rounding_modes_preserve_sign_and_handle_half_integers() {
    for (op, expected) in [
        ("floor", [-2., -1., -1., 0., 0., 1., 1.]),
        ("ceil", [-1., -1., 0., 0., 1., 1., 2.]),
        ("fix", [-1., -1., 0., 0., 0., 1., 1.]),
        ("round", [-2., -1., -1., 0., 1., 1., 2.]),
    ] {
        let m = ramp("Rounding", json!({"Operator":op}));
        let y = simulate(&m, 3., 0.5, 0.).unwrap();
        assert_eq!(y["traces"][0]["values"], json!(expected), "{op}");
    }
    let m = ramp("Rounding", json!({"Operator":"unknown"}));
    assert!(simulate(&m, 3., 0.5, 0.).is_err());
}

#[test]
fn quantization_uses_bound_interval_and_rejects_bad_steps() {
    let mut m = ramp(
        "Reference",
        json!({"SourceBlock":"simulink/Discontinuities/Quantizer","QuantizationInterval":"q"}),
    );
    for bad in [0., -1.] {
        m["bindings"] = json!({"q":bad});
        assert!(simulate(&m, 3., 0.5, 0.)
            .unwrap_err()
            .contains("quantification"));
    }
    m["bindings"] = json!({"q":2.});
    let y = simulate(&m, 3., 0.5, 0.).unwrap();
    assert_eq!(
        y["traces"][0]["values"],
        json!([-2., -2., 0., 0., 0., 2., 2.])
    );
}

#[test]
fn quantized_ramp_matches_analytic_samples_after_slx_round_trip() {
    let src = include_str!("../../examples/quantification.mdl").replace("\r\n", "\n");
    let archive = save_slx(src.as_bytes()).unwrap();
    for input in [src.as_bytes(), archive.as_slice()] {
        let system = &diagram(input).unwrap()["systems"][0];
        let output = simulate(system, 3., 0.125, 0.).unwrap();
        assert_eq!(output["traces"].as_array().unwrap().len(), 3);
        for i in 0..=24 {
            let x = i as f64 / 8. - 1.5;
            let k = (i as i32 - 12).abs();
            let q = x.signum() * ((k + 1) / 2) as f64 / 4.;
            for (j, value) in [x, q, x.trunc()].into_iter().enumerate() {
                assert_eq!(output["traces"][j]["values"][i], json!(value));
            }
        }
    }
}
