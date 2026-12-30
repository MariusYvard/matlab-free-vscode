use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn model() -> Value {
    diagram(include_bytes!("../../examples/thermal069.mdl")).unwrap()["systems"][0].take()
}

fn block<'a>(system: &'a mut Value, id: &str) -> &'a mut Value {
    system["blocks"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|b| b["id"] == id)
        .unwrap()
}

fn sample(out: &Value, scope: &str, i: usize) -> f64 {
    out["traces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["scope"] == scope || t["source"] == scope)
        .unwrap_or_else(|| panic!("missing {scope}"))["values"][i]
        .as_f64()
        .unwrap()
}

#[test]
fn shared_command_moves_heat_without_counting_internal_transfers_as_input() {
    let mut system = model();
    block(&mut system, "115")["params"]["EnergyBalance"] = json!("on");
    system["blocks"].as_array_mut().unwrap().reverse();
    system["links"].as_array_mut().unwrap().reverse();
    let out = simulate(&system, 0.05, 0.00005, 0.).unwrap();
    assert_eq!(out["states"], 10);
    for i in 0..=1000 {
        let t = i as f64 * 0.00005;
        let heat = if i <= 550 { 3. } else { -1.7 };
        let work = 3.25 * t.min(0.027525) - 1.45 * (t - 0.027525).max(0.);
        let read = |name| sample(&out, name, i);
        assert!((read("DriveW") - heat).abs() < 1e-12);
        assert!((read("TransferMW") - 1000. * heat).abs() < 1e-9);
        assert!((read("BiasW") - 0.25).abs() < 1e-12);
        assert!((read("Puissance thermique imposée (W)") - heat - 0.25).abs() < 1e-12);
        assert!((read("Énergie thermique imposée (J)") - work).abs() < 1e-12);
        assert!(read("Résidu énergétique (J)").abs() < 3.2e-6);
        let plate = read("PlateK");
        let v = (read("JunctionF") + 459.67) / 1.8;
        let w = read("ShieldK");
        let watts = read("IncidentW") + heat - (w - v) / 1.25 - 2e-9 * (w.powi(4) - plate.powi(4));
        assert!(watts.abs() < 1e-9, "{i}: {watts} W");
    }
    // Independent MINPACK / DOP853 checkpoints on both sides of the event.
    for (i, w) in [
        (0, 302.841297),
        (550, 316.905836),
        (551, 312.743426),
        (1000, 326.402244),
    ] {
        assert!((sample(&out, "ShieldK", i) - w).abs() < 1e-4);
    }
}

#[test]
fn affine_contacts_include_the_forced_offset_and_negative_flow() {
    let mut sys = model();
    for id in ["160", "162"] {
        block(&mut sys, id)["params"] = json!({"SourceType":"Thermal Resistance","resistance":"1"});
    }
    // The thermal contacts are linear, while the two integrated heaters
    // retain their physical, positive temperature coefficients.
    let out = simulate(&sys, 0.04, 0.0005, 0.).unwrap();
    for i in 0..=80 {
        let read = |name| sample(&out, name, i);
        let u = read("JunctionC") + 273.15;
        let v = (read("JunctionF") + 459.67) / 1.8;
        let w = (u + read("PlateK") + 0.8 * v + read("DriveW")) / 2.8;
        assert!((read("ShieldK") - w).abs() < 1e-10);
    }
}

#[test]
fn physical_port_metadata_and_reversed_flow_sensor_preserve_orientation() {
    let mut sys = model();
    // Emulate an SLX with physical signal on the left, above port A.
    block(&mut sys, "172")["params"]["InternalSimscapePortConfiguration"] =
        json!(r#"{"Left":[{"id":"S","type":"input"},{"id":"A"}],"Right":[{"id":"B"}]}"#);
    for wire in sys["links"].as_array_mut().unwrap() {
        for field in ["from", "to"] {
            let target = match wire[field].as_str().unwrap() {
                "172#rconn:1" => "172#lconn:1",
                "172#lconn:1" => "172#lconn:2",
                "172#rconn:2" => "172#rconn:1",
                "173#rconn:2" => "173#lconn:1",
                "173#lconn:1" => "173#rconn:2",
                _ => continue,
            };
            wire[field] = json!(target);
        }
    }
    sys["solver"] = json!("adaptive");
    let out = simulate(&sys, 0.03, 0.0005, 0.).unwrap();
    assert_eq!(sample(&out, "DriveW", 0), -3.);
    assert!((sample(&out, "DriveW", 60) - 1.7).abs() < 1e-12);
    assert!(sample(&out, "ShieldK", 0) > 302.);
}

#[test]
fn fixed_source_direction_follows_simscape_port_ids_not_drawing_order() {
    let mut system = model();
    let expected = simulate(&system, 0.002, 0.00005, 0.).unwrap();
    // The exported Foundation block puts B at Left(1) and A at Right(1).
    block(&mut system, "180")["params"]["InternalSimscapePortConfiguration"] = json!(
        r#"{"Bottom":[],"Left":[{"id":"B","label":"B","type":"foundation.thermal.thermal"}],"Right":[{"id":"A","label":"A","type":"foundation.thermal.thermal"}],"Top":[]}"#
    );
    for wire in system["links"].as_array_mut().unwrap() {
        for field in ["from", "to"] {
            wire[field] = match wire[field].as_str().unwrap() {
                "180#lconn:1" => json!("180#rconn:1"),
                "180#rconn:1" => json!("180#lconn:1"),
                _ => continue,
            };
        }
    }
    let actual = simulate(&system, 0.002, 0.00005, 0.).unwrap();
    assert_eq!(sample(&actual, "BiasW", 0), 0.25);
    assert_eq!(actual["traces"], expected["traces"]);
    block(&mut system, "180")["params"]["InternalSimscapePortConfiguration"] =
        json!(r#"{"Left":[{"id":"B"}],"Right":[{"id":"B"}]}"#);
    assert!(simulate(&system, 0.002, 0.00005, 0.).is_err());
}

#[test]
fn negative_absolute_temperature_bad_units_and_disconnected_driver_fail() {
    for (id, key, value) in [
        ("170", "Before", "-1e9"),
        ("171", "Unit", "A"),
        ("180", "heat_flow_unit", "K"),
    ] {
        let mut sys = model();
        block(&mut sys, id)["params"][key] = json!(value);
        assert!(simulate(&sys, 0.001, 0.0001, 0.).is_err(), "{id} {value}");
    }
    let mut sys = model();
    sys["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["to"] != "171#in:1");
    assert!(simulate(&sys, 0.001, 0.0001, 0.).is_err());
}
