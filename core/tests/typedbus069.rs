use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

fn nested() -> Value {
    json!({"blocks":[
        {"id":"a","type":"Constant","params":{"Value":"9","OutDataTypeStr":"double"}},
        {"id":"b","type":"Constant","params":{"Value":"3","OutDataTypeStr":"double"}},
        {"id":"i","type":"BusCreator","params":{"Inputs":"2","InputSignalNames":"speed,load"}},
        {"id":"o","type":"BusCreator","params":{"Inputs":"2","InputSignalNames":"shaft,bias","OutDataTypeStr":"Inherit: auto"}},
        {"id":"p","type":"BusSelector","params":{"OutputAsBus":"on","OutputSignals":"bias,shaft"}},
        {"id":"s","type":"BusSelector","params":{"OutputSignals":"shaft.load,bias"}},
        {"id":"y","type":"Scope","params":{"NumInputPorts":"2"}}
    ],"links":[
        {"from":"a","to":"i#in:1"},{"from":"b","to":"i#in:2"},
        {"from":"i","to":"o#in:1"},{"from":"a","to":"o#in:2"},
        {"from":"o","to":"p"},{"from":"p","to":"s"},
        {"from":"s#out:1","to":"y#in:1"},{"from":"s#out:2","to":"y#in:2"}
    ]})
}

fn check(m: &Value) {
    let response = simulate(m, 1., 0.5, 0.).unwrap();
    assert_eq!(response["traces"][0]["values"], json!([3., 3., 3.]));
    assert_eq!(response["traces"][1]["values"], json!([9., 9., 9.]));
}

#[test]
fn nested_projection_keeps_paths_and_unwraps_a_single_subbus() {
    let mut m = nested();
    check(&m);
    m["blocks"][4]["params"]["OutputSignals"] = json!("shaft");
    m["blocks"][5]["params"]["OutputSignals"] = json!("load,speed");
    m["blocks"].as_array_mut().unwrap().reverse();
    m["links"].as_array_mut().unwrap().reverse();
    check(&m);
}

#[test]
fn single_selected_leaf_is_not_wrapped_in_a_bus() {
    let mut m = nested();
    m["blocks"][4]["params"]["OutputSignals"] = json!("shaft.load");
    m["blocks"].as_array_mut().unwrap().remove(5);
    let links = m["links"].as_array_mut().unwrap();
    links.truncate(5);
    links.push(json!({"from":"p","to":"y#in:1"}));
    links.push(json!({"from":"a","to":"y#in:2"}));
    check(&m);
}

#[test]
fn virtual_buses_reject_unresolved_types_and_unselected_narrow_leaves() {
    for (i, key, value) in [
        (0, "OutDataTypeStr", "single"),
        (0, "OutDataTypeStr", "uint16"),
        (0, "OutDataTypeStr", "fixdt(1,16)"),
        (0, "OutDataTypeStr", "Enum: Mode"),
        (2, "OutDataTypeStr", "Bus: Shaft"),
        (2, "OutDataTypeStr", "double"),
        (2, "BusObject", "Shaft"),
        (2, "UseBusObject", "on"),
        (2, "InheritFromInputs", "off"),
        (2, "NonVirtualBus", "on"),
        (4, "OutputAsBus", "unknown"),
        (4, "OutputSignals", "shaft,shaft"),
        (4, "OutputSignals", "shaft,absent"),
    ] {
        let mut m = nested();
        if i == 0 {
            // Only b reaches the scope, but a is still part of the bus type.
            m["blocks"][4]["params"]["OutputSignals"] = json!("shaft");
            m["blocks"][5]["params"]["OutputSignals"] = json!("load");
            m["blocks"][6]["params"]["NumInputPorts"] = json!("1");
            m["links"].as_array_mut().unwrap().pop();
            assert!(simulate(&m, 1., 0.5, 0.).is_ok());
        }
        m["blocks"][i]["params"][key] = json!(value);
        assert!(simulate(&m, 1., 0.5, 0.).is_err(), "{key}={value}");
    }
}

#[test]
fn mdl_explicit_type_survives_import_and_mux_ancestry_is_checked() {
    let mut m = diagram(include_bytes!("../../examples/bus069.mdl")).unwrap()["systems"][0].take();
    assert_eq!(m["blocks"][0]["params"]["OutDataTypeStr"], "double");
    assert_eq!(m["blocks"][12]["params"]["OutputAsBus"], "on");
    let response = simulate(&m, 1., 0.125, 0.).unwrap();
    assert_eq!(response["traces"][0]["values"][0], -1.375);
    m["blocks"][1]["params"]["OutDataTypeStr"] = json!("single");
    assert!(simulate(&m, 1., 0.125, 0.).unwrap_err().contains("single"));
}
