use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

const MODEL: &str = include_str!("../../examples/sim072.mdl");
const PLATE: &str = include_str!("../../examples/joule072.mdl");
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
fn forward_inheritance_and_feedback_do_not_depend_on_storage_order() {
    for mut sys in [
        read(MODEL.as_bytes()),
        read(&save_slx(MODEL.replace("\r\n", "\n").as_bytes()).unwrap()),
    ] {
        sys["blocks"].as_array_mut().unwrap().reverse();
        for stride in [2, 3, 4, 5, 7] {
            let period = stride as f64 / 8.;
            block(&mut sys, "Sample")["params"]["SampleTime"] = json!(period.to_string());
            let data = simulate(&sys, 4., 0.125, 0.).unwrap();
            let start = (8_usize.div_ceil(stride) + 1) * stride;
            for k in 0..=32 {
                assert_eq!(value(&data, "Delayed", k), if k >= start { 6. } else { 0. });
                assert_eq!(
                    value(&data, "Event", k),
                    if (start..start + stride).contains(&k) {
                        1.
                    } else {
                        0.
                    }
                );
                let u = k as f64 / 4. - 4.;
                let y = (u - u.clamp(-1., 1.)) / 3.;
                let actual = value(&data, "Corrected", k);
                assert!((actual - y).abs() < 1e-12);
                if u.abs() <= 1. {
                    assert_eq!(actual, 0.);
                }
                assert!((value(&data, "Residual", k) + 2. * actual - u).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn inherited_delay_queue_and_explicit_detector_clock() {
    let mut sys = read(MODEL.as_bytes());
    block(&mut sys, "Buffer")["type"] = json!("Delay");
    block(&mut sys, "Buffer")["params"]["DelayLength"] = json!("2");
    block(&mut sys, "Detect")["params"]["SampleTime"] = json!("0.25");
    let data = simulate(&sys, 4., 0.125, 0.).unwrap();
    for k in 0..=32 {
        assert_eq!(value(&data, "Delayed", k), if k >= 16 { 6. } else { 0. });
        assert_eq!(
            value(&data, "Event", k),
            if (16..18).contains(&k) { 1. } else { 0. }
        );
    }
}

#[test]
fn reject_positive_feedback_with_multiple_roots() {
    let mut sys = read(MODEL.as_bytes());
    block(&mut sys, "Feedback")["params"]["Gain"] = json!("-2");
    assert!(simulate(&sys, 4., 0.125, 0.)
        .unwrap_err()
        .contains("non monotone"));
}

#[test]
fn a_common_plate_sums_capacities_and_powers_without_merging_currents() {
    let mut sys = read(PLATE.as_bytes());
    block(&mut sys, "Référence")["params"]["EnergyBalance"] = json!("on");
    for reversed in [false, true] {
        if reversed {
            sys["blocks"].as_array_mut().unwrap().reverse();
        }
        let out = simulate(&sys, 0.05, 0.00005, 0.).unwrap();
        assert_eq!(out["states"], 1);
        for k in 0..=1000 {
            let t = value(&out, "Temperature", k);
            let current = value(&out, "Current", k);
            let traces = &out["traces"];
            let q = |j: usize| traces[j]["values"][k].as_f64().unwrap();
            assert!((3. * current * (1. + 5e-5 * (t - 298.15)) - 8.).abs() < 1e-12);
            assert!((q(3) - 8. * current).abs() < 1e-11);
            assert!((q(9) - 0.04 * (t - 300.)).abs() < 1e-11);
            assert!(q(10).abs() < 1e-6);
            assert!((q(11) - q(12) - q(13)).abs() < 1e-11);
            assert!((q(12).max(q(13)) - 2. * q(12).min(q(13))).abs() < 1e-11);
        }
    }
}

#[test]
fn inconsistent_initial_temperatures_are_not_averaged() {
    let mut sys = read(PLATE.as_bytes());
    block(&mut sys, "Plate")["params"]["T"] = json!("299");
    assert!(simulate(&sys, 0.05, 0.00005, 0.)
        .unwrap_err()
        .contains("initiales incompatibles"));
}

#[test]
fn periodic_realization_and_feedback_use_the_inferred_period() {
    let mut sys = read(MODEL.as_bytes());
    block(&mut sys, "Buffer")["type"] = json!("DiscreteIntegrator");
    let out = simulate(&sys, 4., 0.125, 0.).unwrap();
    for k in 0..=32 {
        assert_eq!(
            value(&out, "Delayed", k),
            3. * (k / 4).saturating_sub(2) as f64
        );
    }
    block(&mut sys, "Buffer")["type"] = json!("UnitDelay");
    let source = block(&mut sys, "Scale")["id"].clone();
    let buffer = block(&mut sys, "Buffer")["id"].clone();
    let name = |id: &Value| id.as_str().unwrap().to_string();
    let from = format!("{}#out:1", name(&source));
    let to = format!("{}#in:1", name(&buffer));
    let links = sys["links"].as_array_mut().unwrap();
    links.iter_mut().find(|l| l["to"] == to).unwrap()["to"] = json!("mix#in:1");
    assert!(links
        .iter()
        .any(|l| l["from"] == from && l["to"] == "mix#in:1"));
    links.push(json!({"from":"pulse#out:1","to":"mix#in:2"}));
    links.push(json!({"from":"mix#out:1","to":to}));
    let blocks = sys["blocks"].as_array_mut().unwrap();
    blocks.push(json!({"id":"pulse","name":"Second","type":"Step","params":{"SampleTime":"0.75","Time":"0.75","After":"2"}}));
    blocks.push(json!({"id":"mix","name":"Merge","type":"Sum","params":{"Inputs":"++"}}));
    let out = simulate(&sys, 4., 0.125, 0.).unwrap();
    for k in 0..=32 {
        assert_eq!(
            value(&out, "Delayed", k),
            if k < 8 {
                0.
            } else if k < 10 {
                2.
            } else {
                8.
            }
        );
    }
}
