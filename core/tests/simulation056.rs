use mfv_core::{diagram, simulate, Session};
use serde_json::json;

#[test]
fn two_and_three_ticks_hold_each_channel_and_resolve_simultaneous_updates() {
    let mut session = Session::default();
    session
        .run(include_str!("../../examples/multirate056.m"))
        .unwrap();
    // Independent scalar recurrence, j = opposite channel. At common ticks
    // y_i = (x_i + (r_i - z_j/4)/2)/1.25, v_i = y_i/2 + z_j/4.
    // Other ticks use the held opposing output. z_next = y, x_next = x/2+r-v.
    session.run("E=[0.8 -0.2;0.8 -0.2;0.9 0.9;0.9 0.9;3.95 -1.175;3.95 -1.175;7.05 -3.75;7.05 -3.75;8.5875 -5.8125;8.5875 -5.8125;12.053125 -9.596875;12.053125 -9.596875;15.18875 -12.81125]; assert(norm(Y056-E)<1e-11);").unwrap();
    session.run("E=[1.4 0.4;1.4 0.4;1.4 0.4;0.4 0.65;0.4 0.65;0.4 0.65;3.75 -1.65;3.75 -1.65;3.75 -1.65;3.35625 -1.14375;3.35625 -1.14375;3.35625 -1.14375;6.14125 -4.25875]; assert(norm(V056-E)<1e-11);").unwrap();
    session.run("E=[1 -1 2 4;0.1 1.1 0.8 -0.2;0.1 1.1 0.8 -0.2;1.65 0.15 0.8 -0.2;1.65 0.15 0.9 0.9;5.425 -2.575 0.9 0.9;5.425 -2.575 0.9 0.9;5.9625 -3.6375 7.05 -3.75;5.9625 -3.6375 7.05 -3.75;8.23125 -6.16875 7.05 -3.75;8.23125 -6.16875 8.5875 -5.8125;11.759375 -9.940625 8.5875 -5.8125;11.759375 -9.940625 8.5875 -5.8125]; assert(norm(X056-E)<1e-11);").unwrap();
    session.run("assert(norm(t056-T056)<1e-12);").unwrap();
}

#[test]
fn common_rate_matches_lsim_and_invalid_clocks_or_initial_states_are_rejected() {
    let mut session = Session::default();
    session
        .run(include_str!("../../examples/multirate056.m"))
        .unwrap();
    session.run("H=ss(zeros(2),eye(2),0.25*eye(2),0.5*eye(2),0.2); t=2*t056; [y,tout,x]=lsim(feedback(G056,H),R056,t,x056); [a,b,c]=mfv_multirate(G056,H,R056,t,x056);").unwrap();
    session
        .run("assert(norm(y-a)<1e-11); assert(norm(c-x)<1e-11); assert(norm(b-tout)<1e-12);")
        .unwrap();
    session
        .run("S=ss(zeros(2),eye(2),eye(2),-2*eye(2),0.2); C=ss(zeros(2),eye(2),eye(2),eye(2));")
        .unwrap();
    for invalid in [
        "u=mfv_multirate(G056,S,R056,t056);",
        "u=mfv_multirate(G056,C,R056,t056);",
        "u=mfv_multirate(G056,H056,R056,t);",
        "u=mfv_multirate(G056,H056,R056,t056,[1;2]);",
        "u=mfv_multirate(G056,H056,ones(3,2),[0;0.1;0.21]);",
        "u=mfv_multirate(G056,H056,ones(3,1),[0;0.1;0.2]);",
        "u=feedback(G056,H056);",
    ] {
        assert!(session.run(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn reversed_parallel_capacitors_respect_voltage_constraint_event_and_energy() {
    let mut sys =
        diagram(include_bytes!("../../examples/parallel056.mdl")).unwrap()["systems"][0].take();
    // C=1/2 F, G=1/2 S, R=2 ohms. Thus V' = source - 2*V.
    let exact = |t: f64| {
        if t <= 0.375 {
            2. - (-2. * t).exp()
        } else {
            (2. - (-0.75_f64).exp()) * (-2. * (t - 0.375)).exp()
        }
    };
    let mut coarse = 0.;
    for (mode, count) in [("fixed", 40), ("fixed", 80), ("adaptive", 20)] {
        sys["solver"] = json!(mode);
        let dt = 1. / count as f64;
        let result = simulate(&sys, 1., dt, 0.).unwrap();
        let data = result["traces"][0]["values"].as_array().unwrap();
        assert_eq!(data.len(), count + 1);
        let mut previous = 1.;
        let mut max_error: f64 = 0.;
        let mut energy = 0.;
        for (i, sample) in data.iter().enumerate() {
            let v = sample.as_f64().unwrap();
            let t = i as f64 * dt;
            max_error = max_error.max((v - exact(t)).abs());
            if i == 0 {
                assert!((v - 1.).abs() < 1e-12);
            } else if mode == "fixed" {
                // Both fixed grids contain the event. Integrate with its left limit.
                let source = if i <= count * 3 / 8 { 4. } else { 0. };
                let current = (source - v) / 2.;
                let losses = 2. * current * current + 0.5 * v * v;
                let numerical_loss = 0.25 * (v - previous).powi(2);
                energy += (source * current - losses) * dt - numerical_loss;
                assert!((0.25 * (v * v - 1.) - energy).abs() < 1e-11);
            }
            previous = v;
        }
        match count {
            40 => {
                assert!(max_error < 0.03);
                coarse = max_error;
            }
            80 => assert!(max_error < 0.55 * coarse),
            _ => assert!(max_error < 0.003),
        }
    }
    // A terminal reversal requires the opposite initial voltage.
    let blocks = sys["blocks"].as_array_mut().unwrap();
    let reversed = blocks
        .iter_mut()
        .find(|b| b["name"] == "Condensateur B")
        .unwrap();
    reversed["params"]["vc"] = json!("1");
    assert!(simulate(&sys, 1., 0.05, 0.)
        .unwrap_err()
        .contains("incompatibles"));
}
