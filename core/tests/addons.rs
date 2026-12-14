use mfv_core::{diagram, simulate, toolbox};
use serde_json::json;
use std::io::{Cursor, Write};

fn archive(items: &[(&str, &str)]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in items {
        z.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(data.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}
#[test]
fn toolbox_keeps_only_public_unambiguous_sources() {
    let fun = "% help\nfunction y=f(x)\ny=x;\nend";
    let p = toolbox::read(&archive(&[
        ("fsroot/lib/f.m", fun),
        ("fsroot/lib/private/x.m", fun),
        ("fsroot/lib/+pkg/z.m", fun),
        ("fsroot/startup.m", fun),
        ("fsroot/lib/bad.m", "disp(1)"),
        ("a/g.m", fun),
        ("b/g.m", fun),
        ("lib/thing.mexw64", "123"),
        ("fsroot/models/test.slx", "ZIP"),
    ]))
    .unwrap();
    assert_eq!(p["files"], json!({"f":fun}));
    assert_eq!(p["duplicates"], json!(["g"]));
    assert_eq!(p["models"]["fsroot/models/test.slx"], "5a4950");
    assert!(toolbox::read(&archive(&[("../lib/f.m", fun)])).is_err());
    assert!(toolbox::read(b"not zip").is_err());
}
#[test]
fn joule_heating_and_thermal_feedback() {
    let m = diagram(include_bytes!("../../examples/joule.mdl")).unwrap();
    let mut sys = m["systems"][0].clone();
    for mode in ["fixed", "adaptive"] {
        sys["solver"] = json!(mode);
        let y = simulate(&sys, 4., 0.02, 1.).unwrap();
        let last = y["traces"][0]["values"][200].as_f64().unwrap();
        assert!((last - (330. - 40. * (-1f64).exp())).abs() < 0.0001);
    }
    sys["blocks"][9]["params"]["alpha"] = json!("0.01");
    let y = simulate(&sys, 4., 0.02, 1.).unwrap();
    assert!(y["traces"][0]["values"][200].as_f64().unwrap() < 314.);
    sys["links"][3]["to"] = json!("4#lconn:1");
    assert!(simulate(&sys, 4., 0.02, 1.).is_err());
}
#[test]
fn nested_bus_paths_reorder_and_reject_cycles() {
    let mut sys = json!({"blocks":[
        {"id":"a","name":"a","type":"Constant","params":{"Value":"9"}},
        {"id":"b","name":"b","type":"Constant","params":{"Value":"3"}},
        {"id":"z","name":"z","type":"BusCreator","params":{"Inputs":"2","InputSignalNames":"vitesse,couple"}},
        {"id":"d","name":"d","type":"BusCreator","params":{"Inputs":"2","InputSignalNames":"moteur,frein"}},
        {"id":"e","name":"e","type":"BusSelector","params":{"OutputSignals":"moteur.couple,frein"}},
        {"id":"f","name":"f","type":"Scope","params":{"NumInputPorts":"2"}}
    ],"links":[{"from":"a","to":"z#in:1"},{"from":"b","to":"z#in:2"},
        {"from":"z","to":"d#in:1"},{"from":"a","to":"d#in:2"},
        {"from":"d","to":"e"},{"from":"e#out:1","to":"f#in:1"},{"from":"e#out:2","to":"f#in:2"}]});
    let y = simulate(&sys, 1., 0.5, 1.).unwrap();
    assert_eq!(y["traces"][0]["values"], json!([3., 3., 3.]));
    assert_eq!(y["traces"][1]["values"], json!([9., 9., 9.]));
    sys["blocks"][4]["params"]["OutputSignals"] = json!("couple,frein");
    assert!(simulate(&sys, 1., 0.5, 1.).is_err());
    sys["links"][0]["from"] = json!("d");
    assert!(simulate(&sys, 1., 0.5, 1.)
        .unwrap_err()
        .contains("cyclique"));
}
