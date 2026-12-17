use mfv_core::{diagram, simulate};
use serde_json::{json, Value};

const OSC: &[u8] = include_bytes!("../../examples/relais_hysteresis.mdl");
const CHAIN: &[u8] = include_bytes!("../../examples/chaine_thermique.mdl");

fn model(bytes: &[u8]) -> Value {
    diagram(bytes).unwrap()["systems"][0].take()
}
fn sample(out: &Value, trace: usize, i: usize) -> f64 {
    out["traces"][trace]["values"][i].as_f64().unwrap()
}

#[test]
fn feedback_relay_crosses_both_thresholds_inside_a_single_step() {
    let mut m = model(OSC);
    assert_eq!(m["blocks"][1]["params"]["ZeroCross"], "on");
    for mode in ["fixed", "adaptive", "stiff"] {
        m["solver"] = json!(mode);
        for h in [2., 0.2, 0.001] {
            let out = simulate(&m, 2., h, 0.).unwrap();
            assert_eq!(
                out["time"].as_array().unwrap().len(),
                (2. / h).round() as usize + 1
            );
            for (i, t) in out["time"].as_array().unwrap().iter().enumerate() {
                let phase = t.as_f64().unwrap() % 0.747;
                let err = (sample(&out, 0, i) - phase.min(0.747 - phase)).abs();
                assert!(err < 1e-10, "{mode} {t} {err}");
            }
            if mode == "adaptive" && h == 2. {
                // Five switches, six intervals. Probe substeps are excluded.
                assert_eq!(out["substeps"], 12);
            }
        }
    }
    m["blocks"][1]["type"] = json!("Reference");
    m["blocks"][1]["params"]["SourceBlock"] = json!("simulink/Discontinuities/Relay");
    assert!((sample(&simulate(&m, 2., 2., 0.).unwrap(), 0, 1) - 0.241).abs() < 1e-10);
}

fn driven(kind: &str, params: Value) -> Value {
    json!({"blocks":[
        {"id":"a","type":kind,"params":params},
        {"id":"b","type":"Relay","params":{"OnSwitchValue":"0.5","OffSwitchValue":"-0.5"}},
        {"id":"c","type":"Integrator","params":{}},
        {"id":"d","type":"Scope","params":{}}
    ],"links":[{"from":"a","to":"b"},{"from":"b","to":"c"},{"from":"c","to":"d"}]})
}
#[test]
fn sine_extrema_and_source_edges_separate_relay_switches() {
    // At 0.5 the ramp reaches the threshold exactly, then jumps into
    // the dead band. Keep the left switch even without a sample there.
    let mut m = driven("FromWorkspace", json!({"VariableName":"u"}));
    m["bindings"] = json!({"Signal:u":"0:0 0.5:0.5 0.5:0 1:0"});
    assert!((sample(&simulate(&m, 1., 1., 0.).unwrap(), 0, 1) - 0.5).abs() < 1e-10);
    for mode in ["fixed", "adaptive", "stiff"] {
        for w in [std::f64::consts::TAU, -std::f64::consts::TAU] {
            let mut m = driven("SineWave", json!({"Frequency":w.to_string()}));
            m["solver"] = json!(mode);
            let out = simulate(&m, 2., 2., 0.).unwrap();
            let expected = if w > 0. { 1. } else { 0.5 + 5. / 12. };
            assert!((sample(&out, 0, 1) - expected).abs() < 1e-10);
        }
        let mut m = driven(
            "PulseGenerator",
            json!({"Period":"1","PulseWidth":"10","PhaseDelay":"0.125"}),
        );
        m["solver"] = json!(mode);
        // After the first pulse the source returns to zero, in the dead band.
        assert!((sample(&simulate(&m, 1., 1., 0.).unwrap(), 0, 1) - 0.875).abs() < 1e-10);
        m["blocks"][1]["params"]["OffSwitchValue"] = json!("0.25");
        assert!((sample(&simulate(&m, 1., 1., 0.).unwrap(), 0, 1) - 0.1).abs() < 1e-10);
    }
}
#[test]
fn disabled_localization_and_switch_budget() {
    let eps = model(
        std::str::from_utf8(OSC)
            .unwrap()
            .replace("0.3735", "eps")
            .as_bytes(),
    );
    assert!(!eps["parameters"]
        .as_array()
        .unwrap()
        .contains(&json!("eps")));
    let mut m = driven("Clock", json!({}));
    m["blocks"][1]["params"]["OnSwitchValue"] = json!("0.3");
    assert!((sample(&simulate(&m, 1., 1., 0.).unwrap(), 0, 1) - 0.7).abs() < 1e-10);
    m["blocks"][1]["params"]["ZeroCross"] = json!("off");
    assert!((sample(&simulate(&m, 1., 1., 0.).unwrap(), 0, 1) - 5. / 6.).abs() < 1e-10);
    m["blocks"][1]["params"]["ZeroCross"] = json!("x");
    assert!(simulate(&m, 1., 1., 0.).unwrap_err().contains("ZeroCross"));
    let mut m = model(OSC);
    m["blocks"][1]["params"]["OnSwitchValue"] = json!("0");
    assert!(simulate(&m, 1., 1., 0.).unwrap_err().contains("hystérésis"));
}
#[test]
fn shared_thermal_states_conserve_energy_and_allow_graphical_ports() {
    let mut m = model(CHAIN);
    m["solver"] = json!("stiff");
    let out = simulate(&m, 2., 0.001, 0.).unwrap();
    assert_eq!(out["states"], 3);
    for i in 0..=2000 {
        let [a, b, c] = [0, 1, 2].map(|j| sample(&out, j, i));
        let offset = 20. * (-0.0005 * i as f64).exp();
        assert!(
            (a - 300. - offset).abs() < 1e-7
                && (b - 300.).abs() < 1e-7
                && (c - 300. + offset).abs() < 1e-7
        );
        assert!((2. * (a + b + c) - 1800.).abs() < 1e-7);
    }
    // Move one side of the junction to the other graphical port.
    m["links"][2]["from"] = json!("2#rconn:1");
    assert_eq!(simulate(&m, 2., 0.001, 0.).unwrap(), out);
    // Excite the central mode as well. A half-capacity node would
    // preserve symmetry above but give the wrong relaxation rate here.
    m["blocks"][0]["params"]["T"] = json!("290");
    m["blocks"][3]["params"]["T"] = json!("290");
    m["blocks"][1]["params"]["T"] = json!("320");
    m["blocks"][2]["params"]["T"] = json!("320");
    let center = sample(&simulate(&m, 1., 0.001, 0.).unwrap(), 1, 1000);
    assert!((center - 300. - 20. * (-1.5f64).exp()).abs() < 1e-6);
    m["blocks"][2]["params"]["T"] = json!("301");
    assert!(simulate(&m, 2., 0.001, 0.)
        .unwrap_err()
        .contains("Températures initiales incompatibles"));
}

#[test]
fn commanded_heat_flow_integrates_pulses_ramps_and_sines() {
    let mut m = model(include_bytes!("../../examples/refroidissement_compact.mdl"));
    m["solver"] = json!("stiff");
    m["blocks"][0]["params"] = json!({"SourceType":"Controlled Heat Flow Rate Source"});
    m["links"][1]["from"] = json!("1#rconn:2");
    m["blocks"].as_array_mut().unwrap().extend([
        json!({"id":"8","type":"Reference","params":{"SourceType":"Simulink-PS Converter","Unit":"W"}}),
        json!({"id":"9","type":"PulseGenerator","params":{"Period":"1","PhaseDelay":"0.123","PulseWidth":"25","Amplitude":"8"}}),
    ]);
    m["links"].as_array_mut().unwrap().extend([
        json!({"from":"9#out:1","to":"8#in:1"}),
        json!({"from":"8#rconn:1","to":"1#rconn:1","physical":true}),
    ]);
    assert!((sample(&simulate(&m, 1., 1., 0.).unwrap(), 0, 1) - 309.).abs() < 1e-9);
    m["blocks"][8] = json!({"id":"9","type":"Ramp","params":{"start":"0.5","slope":"8"}});
    assert!((sample(&simulate(&m, 1., 1., 0.).unwrap(), 0, 1) - 309.5).abs() < 1e-9);
    m["blocks"][8] = json!({"id":"9","type":"SineWave","params":{"Frequency":"1","Amplitude":"2"}});
    assert!(
        (sample(&simulate(&m, 1., 0.001, 0.).unwrap(), 0, 1000) - 309. - 1f64.cos()).abs() < 1e-7
    );
}
