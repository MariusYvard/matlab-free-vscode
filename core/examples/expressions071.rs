//! Dispatcher and response serialization on a persistent Rust session. Keep all samples, including the first 500 warm-up calls. The meter counts allocation requests and includes an empty clock control.
mod meter;
use mfv_core::{Responses, Session};
use std::hint::black_box;

fn main() {
    println!("scenario,n,elapsed_ns,allocations,requested_bytes");
    for (name, expr) in [
        ("clock", ""),
        ("scalar", "abs(0.75)"),
        ("literal", "[0.75 0.25;0.25 0.5]"),
        ("simple", "sin([0.75 0.25;0.25 0.5])"),
        ("complex", "sum(single([1 2 3;4 5 6]+0.5i),2)"),
        ("dynamic", "sum(x)"),
        ("update", "x+1"),
        ("tensor", "abs(single(reshape(1:12,2,3,2)+0.5i))"),
        ("unique", "sin(0.25)"),
    ] {
        let mut session = Session::default();
        let mut wire = Responses::default();
        let mut samples = Vec::with_capacity(5500);
        let commands = ["a", "b"].map(|lhs| format!("{lhs}={expr};"));
        session.run("x=[1 2 3;4 5 6];").unwrap();
        for n in 0..5500 {
            let cmd = match name {
                "unique" => format!("a=sin({n});"),
                "update" => String::from("x=x+1;"),
                _ => commands[n % 2].clone(),
            };
            let stat = meter::timed(|| {
                if name != "clock" {
                    assert!(wire.process(&mut session, 0, black_box(cmd.as_bytes())) > 0);
                    black_box(wire.bytes());
                }
            });
            samples.push(stat);
        }
        if name == "update" {
            session.run("assert(x(1)==5501);").unwrap();
        }
        for (n, (ns, alloc, bytes)) in samples.iter().enumerate() {
            println!("{name},{n},{ns},{alloc},{bytes}");
        }
    }
}
