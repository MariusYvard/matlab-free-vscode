use mfv_core::{diagram, simulate, Session};
use serde_json::{json, Value};

#[test]
fn three_clocks_pause_without_catching_up_and_count_off_grid_ticks() {
    let mut s = Session::default();
    s.run(include_str!("../../examples/clocks059.m")).unwrap();
    s.run("assert(norm(N059(1:5,:)-[0 0 0;1 0 1;0 1 1;0 0 0;0 1 1])<1e-12);")
        .unwrap();
    s.run("assert(norm(N059(8,:)-[1 0 1])<1e-12); assert(norm(N059(29,:)-[3 1 1])<1e-12);")
        .unwrap();
    s.run("assert(norm(N059(32:42,:))<1e-12); assert(norm(Y059(42,:)-Y059(31,:))<1e-12);")
        .unwrap();
    s.run("assert(norm(X059(32,:)-X059(42,:))<1e-12); assert(norm(V059(32,:)-V059(42,:))<1e-12);")
        .unwrap();
}

#[test]
fn reference_is_held_until_first_acquisition_and_paused_ticks_are_not_replayed() {
    let mut s = Session::default();
    s.run("G=ss(zeros(2),zeros(2),eye(2),eye(2),0.1); H=ss(zeros(2),zeros(2),eye(2),zeros(2),0.1); t=[0;0.1;0.2;0.3;0.4;0.5]; R=[1 2;3 4;5 6;7 8;9 10;11 12]; x=zeros(4,1);").unwrap();
    s.run("Y=mfv_multirate(G,H,R,t,x,[0 0],-1,[],[0.2 0.1]); assert(norm(Y-[0 0;3 4;3 4;7 8;7 8;11 12])<1e-12);").unwrap();
    s.run("Y=mfv_multirate(G,H,R,t,x,[0 0],-1,[0.25 0 0 -2;0.32 0 0 2],[0.2 0.1]); assert(norm(Y-[0 0;3 4;3 4;3 4;3 4;11 12])<1e-12);").unwrap();
    for invalid in [
        "[0 0 0 2],[0.2 0.1]",
        "[0 -2 0;0.2 -2 0]",
        "[0 0 -2;0.2 0 1]",
        "[0 0 0 1]",
        "[],[0.2 0.2]",
        "[],[0.12 0]",
        "[],[0.1]",
    ] {
        assert!(s
            .run(&format!("Y=mfv_multirate(G,H,R,t,x,[0 0],-1,{invalid});"))
            .is_err());
    }
}

fn network(pulse: bool) -> Value {
    let bytes = if pulse {
        include_bytes!("../../examples/pulse059.mdl").as_slice()
    } else {
        include_bytes!("../../examples/cut059.mdl").as_slice()
    };
    diagram(bytes).unwrap()["systems"][0].take()
}

#[test]
fn two_body_joule_balance_matches_analytical_modes_and_excludes_internal_exchange() {
    for pulse in [false, true] {
        let mut sys = network(pulse);
        for solver in ["fixed", "adaptive"] {
            sys["solver"] = json!(solver);
            let result = simulate(&sys, 1., 0.002, 0.).unwrap();
            let traces = result["traces"].as_array().unwrap();
            assert_eq!(traces.len(), 11);
            let mut average = 0.;
            let mut half_gap = 2.;
            let mut energy = 0.;
            for k in 0..=1000 {
                let on = if pulse {
                    k >= 35 && (k - 35) % 200 < 100
                } else {
                    k < 355
                };
                let power = if on { 20. } else { 0. };
                if k % 2 == 0 {
                    let stored = 2. * average;
                    let expected = [
                        300. + average + half_gap,
                        300. + average - half_gap,
                        power,
                        stored,
                        0.,
                        0.,
                        energy,
                        energy - stored,
                        stored,
                        0.,
                        2. * half_gap,
                    ];
                    for (j, value) in expected.into_iter().enumerate() {
                        let observed = traces[j]["values"][k / 2].as_f64().unwrap();
                        assert!(
                            (value - observed).abs() < 0.00005,
                            "{solver} pulse={pulse} ms={k} j={j} {observed} vs {value}"
                        );
                    }
                }
                // Independent analytic 1 ms recurrence. The two eigenvalues
                // of the thermal network are -1 and -3 per second.
                average = power / 2. + (average - power / 2.) * (-0.001_f64).exp();
                half_gap = power / 6. + (half_gap - power / 6.) * (-0.003_f64).exp();
                energy += power * 0.001;
            }
        }
    }
}

#[test]
fn switched_supply_handles_terminal_edges_short_pulses_and_invalid_connections() {
    let mut sys = network(false);
    for duration in [0.355, 0.42] {
        let result = simulate(&sys, duration, 0.05, 0.).unwrap();
        let last = result["time"].as_array().unwrap().len() - 1;
        assert_eq!(result["traces"][2]["values"][last], json!(0.));
        assert!((result["traces"][6]["values"][last].as_f64().unwrap() - 7.1).abs() < 1e-10);
    }
    let short = simulate(&network(true), 1., 0.5, 0.).unwrap();
    assert!((short["traces"][6]["values"][2].as_f64().unwrap() - 10.).abs() < 1e-10);
    sys["blocks"][14]["params"]["Unit"] = json!("V");
    assert!(simulate(&sys, 1., 0.01, 0.).is_err());
    let mut bad = network(true);
    bad["links"][0]["to"] = json!("6#in:1");
    assert!(simulate(&bad, 1., 0.01, 0.).is_err());
}

#[test]
fn opt_in_step_counts_distinguish_stationary_skips_from_regular_output_intervals() {
    let mut sys =
        diagram(include_bytes!("../../examples/feedback.mdl")).unwrap()["systems"][0].take();
    let plain = simulate(&sys, 1., 0.01, 1.).unwrap();
    assert!(plain.get("stepCounts").is_none());
    sys["stepCounts"] = json!(true);
    let measured = simulate(&sys, 1., 0.01, 1.).unwrap();
    assert_eq!(measured["traces"], plain["traces"]);
    assert_eq!(measured["stepCounts"], json!({"idle":49,"active":51}));
    assert_eq!(
        simulate(&sys, 0.5, 0.01, 1.).unwrap()["stepCounts"],
        json!({"idle":49,"active":1})
    );
    sys["solver"] = json!("adaptive");
    assert_eq!(
        simulate(&sys, 0.501, 0.01, 1.).unwrap()["stepCounts"],
        json!({"idle":0,"active":51})
    );
}
