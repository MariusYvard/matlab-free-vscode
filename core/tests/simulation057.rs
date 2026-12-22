use mfv_core::{diagram, simulate, Session};
use serde_json::{json, Value};

#[test]
fn staggered_updates_support_rectangular_direct_loops_and_positive_feedback() {
    let mut session = Session::default();
    session
        .run(include_str!("../../examples/multirate057.m"))
        .unwrap();
    // At 10 ms only the plant samples, and the controller output is held at zero.
    session.run("assert(norm(Y057(1,:))<1e-12); assert(norm(V057(1:2,:))<1e-12); assert(norm(X057(2,:)-x057')<1e-12);").unwrap();
    session
        .run("D=[0.2 0;0 0.1;0.1 -0.2]; assert(norm(Y057(2,:)-[1 -2 3]-R057(2,:)*D')<1e-12);")
        .unwrap();
    // Positive feedback, controller first. Its first output is Ch*z0.
    session
        .run("assert(norm(P057(1:2,:))<1e-12); assert(norm(W057(2,:)-[-0.125 0.125])<1e-12);")
        .unwrap();
    session
        .run("assert(norm(P057(3,:)-[1 -2 3]-(R057(3,:)+W057(2,:))*D')<1e-12);")
        .unwrap();
    // First simultaneous event in the positive loop at 50 ms.
    session.run("C=[1 0;0 1;1 -1]; assert(norm(P057(6,:)-S057(6,1:2)*C'-(R057(6,:)+W057(6,:))*D')<1e-12);").unwrap();
}

#[test]
fn singular_direct_terms_only_need_a_solve_at_coincident_ticks() {
    let mut s = Session::default();
    s.run("G=ss(zeros(2),eye(2),eye(2),eye(2),0.2); H=ss(zeros(2),eye(2),eye(2),-eye(2),0.2); t=[0;0.1;0.2;0.3]; R=ones(4,2); x=zeros(4,1);").unwrap();
    s.run("Y=mfv_multirate(G,H,R,t,x,[0 0.1]); assert(norm(Y-[1 1;1 1;3 3;3 3])<1e-12);")
        .unwrap();
    for options in [
        "[0.1 0.1]",
        "[0.1 0.2]",
        "[-0.1 0]",
        "[0.05 0]",
        "[0]",
        "[0 0.1],0",
    ] {
        assert!(
            s.run(&format!("Y=mfv_multirate(G,H,R,t,x,{options});"))
                .is_err(),
            "{options}"
        );
    }
}

fn circuit() -> Value {
    diagram(include_bytes!("../../examples/rlc057.mdl")).unwrap()["systems"][0].take()
}
fn sample(out: &Value, j: usize, k: usize) -> f64 {
    out["traces"][j]["values"][k].as_f64().unwrap()
}

#[test]
fn underdamped_series_rlc_has_expected_voltage_current_energy_work_and_dissipation() {
    let mut sys = circuit();
    sys["solver"] = json!("stiff");
    let result = simulate(&sys, 4., 0.002, 0.).unwrap();
    assert_eq!(result["traces"].as_array().unwrap().len(), 7);
    assert_eq!(result["traces"][2]["scope"], "Bilan électrique");
    assert_eq!(result["states"], 2);
    for k in 0..=2000 {
        // C=1/2 F in two parallel branches, L=1 H, total R=2 ohms.
        // Step at 35 ms lies between observations. q'' + 2 q' + 2 q = 4.
        let t = (k as f64 * 0.002 - 0.035).max(0.);
        let i = 4. * (-t).exp() * t.sin();
        let v = 4. * (1. - (-t).exp() * (t.cos() + t.sin()));
        let electric = 0.25 * v * v;
        let magnetic = 0.5 * i * i;
        let work = 2. * v;
        let loss = work - electric - magnetic;
        for (j, expected) in [v, i, electric, magnetic, loss, work, 0.]
            .into_iter()
            .enumerate()
        {
            let actual = sample(&result, j, k);
            assert!(
                (actual - expected).abs() < 3e-5,
                "t={t} trace={j} {actual} vs {expected}"
            );
        }
        if k > 0 {
            assert!(sample(&result, 4, k) >= sample(&result, 4, k - 1));
        }
    }
    sys["blocks"][6]["params"]["EnergyBalance"] = json!("off");
    let plain = simulate(&sys, 4., 0.002, 0.).unwrap();
    assert_eq!(plain["traces"].as_array().unwrap().len(), 2);
    for j in 0..2 {
        assert_eq!(plain["traces"][j], result["traces"][j]);
    }
}

#[test]
fn electrical_energy_rejects_bad_options_and_accounts_for_initial_energy() {
    let mut sys = circuit();
    sys["blocks"][0]["params"]["After"] = json!("0");
    sys["blocks"][10]["params"]["i_L"] = json!("1");
    let result = simulate(&sys, 0.2, 0.01, 0.).unwrap();
    assert_eq!(sample(&result, 3, 0), 0.5);
    assert_eq!(sample(&result, 6, 0), 0.);
    assert!(sample(&result, 4, 20) > 0.);
    assert!(sample(&result, 6, 20).abs() > 1e-5);
    sys["blocks"][6]["params"]["EnergyBalance"] = json!("yes");
    assert!(simulate(&sys, 1., 0.01, 0.)
        .unwrap_err()
        .contains("EnergyBalance"));
    sys["blocks"][6]["params"]["EnergyBalance"] = json!("on");
    sys["blocks"][3]["params"]["SourceType"] = json!("Diode");
    assert!(simulate(&sys, 1., 0.01, 0.).is_err());
}
