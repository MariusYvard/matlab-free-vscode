use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

const MODEL: &str = include_str!("../../examples/sim073.mdl");
fn read(bytes: &[u8]) -> Value {
    diagram(bytes).unwrap()["systems"][0].take()
}
fn value(data: &Value, name: &str, k: usize) -> f64 {
    data["traces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["scope"] == name)
        .unwrap()["values"][k]
        .as_f64()
        .unwrap()
}
fn block<'a>(sys: &'a mut Value, name: &str) -> &'a mut Value {
    sys["blocks"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|b| b["name"] == name)
        .unwrap()
}

#[test]
fn phase_and_hidden_events_survive_roundtrip_and_storage_order() {
    for mut sys in [
        read(MODEL.as_bytes()),
        read(&save_slx(MODEL.replace("\r\n", "\n").as_bytes()).unwrap()),
    ] {
        sys["blocks"].as_array_mut().unwrap().reverse();
        for mode in ["fixed", "adaptive", "stiff"] {
            sys["solver"] = json!(mode);
            for offset in 1..=3 {
                block(&mut sys, "Sample")["params"]["SampleTime"] =
                    json!(format!("[0.5 {}]", offset as f64 / 8.));
                let data = simulate(&sys, 2., 0.125, 0.).unwrap();
                for k in 0..=16 {
                    let last = (k as i32 - offset).div_euclid(4) * 4 + offset;
                    assert_eq!(value(&data, "Sampled", k), last.max(0) as f64 / 8.);
                    assert_eq!(value(&data, "Delayed", k), (last - 4).max(0) as f64 / 4.);
                    assert!((value(&data, "Integral", k) - k as f64 / 16.).abs() < 1e-11);
                }
                let events = data["relayEvents"].as_array().unwrap();
                assert_eq!(events.len(), 32);
                for (i, e) in events.iter().enumerate() {
                    assert_eq!(e["block"], "Latch");
                    assert_eq!(e["active"], i % 2 == 0);
                    assert!(
                        (e["time"].as_f64().unwrap() - (i as f64 / 16. + 1. / 96.)).abs() < 1e-12
                    );
                }
            }
        }
    }
}

#[test]
fn invalid_offsets_do_not_fall_back_to_base_rate() {
    let mut sys = read(MODEL.as_bytes());
    for invalid in [
        "[0.5 0.0625]",
        "[0.5 -0.125]",
        "[0.5 0.5]",
        "[-1 0.125]",
        "[0.5 0.125 1]",
    ] {
        block(&mut sys, "Sample")["params"]["SampleTime"] = json!(invalid);
        assert!(simulate(&sys, 2., 0.125, 0.)
            .unwrap_err()
            .contains("SampleTime"));
    }
}

const MECHANICAL: &str = include_str!("../../examples/mechanical073.mdl");

#[test]
fn switched_damper_keeps_compatible_masses_and_conserves_momentum() {
    let mut sys = read(MECHANICAL.as_bytes());
    sys["solver"] = json!("stiff");
    for edge in [0.25, 0.375, 0.5245] {
        block(&mut sys, "Coupling")["params"]["Time"] = json!(edge.to_string());
        let data = simulate(&sys, 1., 0.001, 0.).unwrap();
        assert_eq!(data["states"], 3);
        assert_eq!(data["traces"].as_array().unwrap().len(), 7);
        let mut previous = 0.;
        for k in 0..=1000 {
            let a = value(&data, "SpeedA", k);
            let b = value(&data, "SpeedB", k);
            assert!((2. * a + b - 2.).abs() < 1e-10);
            let t = k as f64 / 1000.;
            if t <= edge {
                assert!((a - b - (3. * t).cos()).abs() < 2e-6);
            }
            let loss = data["traces"][4]["values"][k].as_f64().unwrap();
            let residual = data["traces"][6]["values"][k].as_f64().unwrap();
            assert!(
                loss >= previous - 1e-13 && residual.abs() < 1e-5,
                "{loss} {residual}"
            );
            previous = loss;
        }
        assert!(previous > 0.05);
    }
}
#[test]
fn reject_conflicting_mechanical_targets_and_bad_units() {
    for (name, key, bad, reason) in [
        ("Cargo", "v", "-1", "Vitesses initiales"),
        ("Command", "Unit", "N", "N*s/m"),
        ("Damper", "B_min", "-1", "B_min"),
        ("Damper", "B_min_unit", "kg", "N*s/m"),
        ("Coupling", "SampleTime", "0.1", "amortissement"),
    ] {
        let mut sys = read(MECHANICAL.as_bytes());
        block(&mut sys, name)["params"][key] = json!(bad);
        let error = simulate(&sys, 1., 0.01, 0.).unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
}
