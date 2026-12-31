use mfv_core::{diagram, save_slx, simulate};
use serde_json::{json, Value};

const RATES: &str = include_str!("../../examples/rates071.mdl");
const HEAT: &[u8] = include_bytes!("../../examples/joule071.mdl");

fn read(bytes: &[u8]) -> Value {
    diagram(bytes).unwrap()["systems"][0].take()
}

fn at(out: &Value, trace: usize, k: usize) -> f64 {
    out["traces"][trace]["values"][k].as_f64().unwrap()
}

#[test]
fn enabled_feedback_uses_absolute_hits_not_ticks_since_enable() {
    for stride in [2, 3, 4, 5, 7] {
        let mdl = RATES.replace("\r\n", "\n").replace(
            "SampleTime \"0.5\"",
            &format!("SampleTime \"{}\"", stride as f64 / 8.),
        );
        for mut m in [
            read(mdl.as_bytes()),
            read(&save_slx(mdl.as_bytes()).unwrap()),
        ] {
            let blocks = m["expanded"]["blocks"].as_array_mut().unwrap();
            let first_output = blocks.iter().position(|b| b["type"] == "Outport").unwrap();
            blocks[..first_output].reverse();
            let out = simulate(&m, 8., 0.125, 0.).unwrap();
            let (mut fast, mut slow) = (1., -6.);
            for k in 0..=64 {
                let active = k < 10 || (22..41).contains(&k) || k >= 50;
                if active {
                    fast += 1.;
                    if k % stride == 0 {
                        slow += 3.;
                    }
                }
                assert_eq!(at(&out, 0, k), fast);
                assert_eq!(at(&out, 1, k), slow);
                assert_eq!(at(&out, 2, k), if active { 1. } else { 0. });
            }
        }
    }
}

#[test]
fn refuse_ambiguous_restart_or_trigger_clock_and_fractional_stride() {
    for mdl in [
        RATES.replace(
            "StatesWhenEnabling \"held\"",
            "StatesWhenEnabling \"reset\"",
        ),
        RATES
            .replace("EnablePort", "TriggerPort")
            .replace("StatesWhenEnabling \"held\"", "TriggerType \"rising\"")
            .replace("DstPort \"enable\"", "DstPort \"trigger\""),
        RATES.replace("SampleTime \"0.5\"", "SampleTime \"0.45\""),
    ] {
        assert!(simulate(&read(mdl.as_bytes()), 8., 0.125, 0.).is_err());
    }
}

#[test]
fn sine_and_switch_preserve_node_balance_and_supply_power() {
    let mut m = read(HEAT);
    m["blocks"][22]["params"]["EnergyBalance"] = json!("on");
    let out = simulate(&m, 0.05, 0.00005, 0.).unwrap();
    for k in 0..=1000 {
        let v = |p| at(&out, p, k);
        let u = 2. + (80. * k as f64 * 0.00005).sin();
        let b = if k <= 620 { 6. } else { 3. };
        assert!((v(1) + v(12) * 1e-3 - v(13)).abs() < 1e-11);
        assert!((v(8) + v(15) * 1e-3 - u).abs() < 1e-11);
        assert!((v(14) - v(8) - b).abs() < 1e-11);
        assert!((v(24) - u * v(13)).abs() < 1e-10);
        assert!((v(16) - v(24) - v(25)).abs() < 1e-10);
        assert!(v(23).abs() < 3.2e-6);
    }
}

#[test]
fn ramp_kink_between_samples_and_switched_source_have_distinct_clocks() {
    let mut m = read(HEAT);
    m["blocks"][0]["type"] = json!("Ramp");
    m["blocks"][0]["params"] = json!({"start":"0.012525","slope":"65","InitialOutput":"2"});
    m["solver"] = json!("adaptive");
    let out = simulate(&m, 0.05, 0.0005, 0.).unwrap();
    for k in 0..=100 {
        let t = 0.0005 * k as f64;
        let v = |p| at(&out, p, k);
        let u = 2. + 65. * (t - 0.012525).max(0.);
        assert!((v(8) + v(15) * 1e-3 - u).abs() < 1e-11);
        assert!((v(14) - v(8) - if k <= 62 { 6. } else { 3. }).abs() < 1e-11);
    }
}

#[test]
fn never_reinterpret_sampled_or_externally_timed_sine_as_continuous() {
    for (key, value) in [
        ("SineType", "Sample based"),
        ("TimeSource", "Use external signal"),
        ("SampleTime", "0.001"),
    ] {
        let mut m = read(HEAT);
        m["blocks"][0]["params"][key] = json!(value);
        assert!(simulate(&m, 0.05, 0.0005, 0.).is_err());
    }
}
