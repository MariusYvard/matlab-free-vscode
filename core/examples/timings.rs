//! Release-only latency harness. Fixed workloads are owned by this repository.
use mfv_core::{diagram, simulate, Session};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if cfg!(debug_assertions) {
        return Err("Use cargo build --release".into());
    }
    let mut args = std::env::args_os().skip(1);
    let output = PathBuf::from(args.next().ok_or("Output directory required")?);
    let model = PathBuf::from(args.next().ok_or("SLX path required")?);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../test/perf");
    let mut record = json!({});
    for case in [
        "matrix",
        "large",
        "power",
        "fourier",
        "filtering",
        "singular",
        "response",
        "simulation",
        "drift",
        "sweep",
        "solve",
        "vector",
        "changing",
        "primefft",
        "varysvd",
        "rankpair",
    ] {
        let mut session = Session::default();
        let mut sys = Value::Null;
        let mut script = String::new();
        if case == "simulation" {
            sys = diagram(&fs::read(&model)?)?["systems"][0].take();
        } else {
            script = fs::read_to_string(root.join(format!("{case}.m")))?;
        }
        let mut times = Vec::new();
        let mut result = Value::Null;
        for i in 0..36 {
            let source = if matches!(
                case,
                "drift" | "sweep" | "solve" | "changing" | "primefft" | "varysvd" | "rankpair"
            ) {
                format!("pass={};\n{script}", i + 1)
            } else {
                script.clone()
            };
            let start = Instant::now();
            let current = if case == "simulation" {
                simulate(&sys, 2., 0.01, 1.)?
            } else {
                session.run(&source)?
            };
            let elapsed = start.elapsed().as_secs_f64() * 1000.;
            if i >= 5 {
                times.push(elapsed)
            }
            result = std::hint::black_box(current)
        }
        record[case] = json!(times);
        if case == "simulation" {
            fs::write(
                output.join("rust-simulation.json"),
                serde_json::to_vec(&result["traces"][0]["values"])?,
            )?;
        } else {
            fs::write(output.join(format!("rust-{case}.mat")), session.save()?)?;
        }
    }
    fs::write(output.join("rust.json"), serde_json::to_vec(&record)?)?;
    Ok(())
}
