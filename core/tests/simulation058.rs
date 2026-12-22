use mfv_core::{diagram, simulate, Session};
use serde_json::json;

#[test]
fn irregular_ticks_use_the_last_reference_and_do_not_shift_periodic_clocks() {
    let mut s = Session::default();
    s.run(include_str!("../../examples/events058.m")).unwrap();
    // At 5 ms, r=[0,1] and both feedback channels are held at zero.
    // The controller ticks at 7 ms and the 10 ms plant tick is suppressed.
    s.run("assert(norm(Y058(2,:)-[1 -1.9 2.8])<1e-12); assert(norm(Y058(2,:)-Y058(3,:))<1e-12); assert(norm(X058(2,1:2)-[0.25 0.35])<1e-12);").unwrap();
    s.run("G=ss(zeros(2),eye(2),eye(2),eye(2),0.2); H=ss(zeros(2),eye(2),eye(2),-eye(2),0.2); t=[0;0.1;0.2;0.3]; R=ones(4,2); x=zeros(4,1);").unwrap();
    s.run("Y=mfv_multirate(G,H,R,t,x,[0 0.1],-1,[0.2 -1 0]); assert(norm(Y-ones(4,2))<1e-12);")
        .unwrap();
    for invalid in [
        "[0.05 1 1]",
        "[0.05 -1 0]",
        "[0 1 0;0 1 0]",
        "[0.31 1 0]",
        "[0 1 0.5]",
        "[0 0 0]",
        "[0 0]",
        "[0.2 1 1;0.1 1 0]",
    ] {
        assert!(s
            .run(&format!("Y=mfv_multirate(G,H,R,t,x,[0 0.1],-1,{invalid});"))
            .is_err());
    }
}

#[test]
fn switched_rc_and_rl_converge_to_analytical_energy_at_finer_resolution() {
    for (bytes, initial) in [
        (include_bytes!("../../examples/rc058.mdl").as_slice(), 1.),
        (include_bytes!("../../examples/rl058.mdl").as_slice(), -1.),
    ] {
        let mut sys = diagram(bytes).unwrap()["systems"][0].take();
        sys["solver"] = json!("stiff");
        let mut errors = vec![];
        for h in [0.01, 0.002] {
            let out = simulate(&sys, 1., h, 0.).unwrap();
            let mut max_error: f64 = 0.;
            for (k, t) in out["time"].as_array().unwrap().iter().enumerate() {
                let t = t.as_f64().unwrap();
                // Both networks obey x' = U - 2x, with x=Vc or x=I.
                let a = t.min(0.035);
                let b = t - a;
                let mid = 2. + (initial - 2.) * (-2. * a).exp();
                let x = -1. + (mid + 1.) * (-2. * b).exp();
                let integral = |x0: f64, u: f64, d: f64| {
                    u * d / 2. + (x0 - u / 2.) * (1. - (-2. * d).exp()) / 2.
                };
                let work = |x0, u, d| {
                    if initial > 0. {
                        u * (u * d - integral(x0, u, d)) / 2.
                    } else {
                        u * integral(x0, u, d)
                    }
                };
                let received = work(initial, 4., a) + work(mid, -2., b);
                let stored_change = (if initial > 0. { 0.25 } else { 0.5 }) * (x * x - 1.);
                for (j, expected) in [(4, received - stored_change), (5, received), (6, 0.)] {
                    let actual = out["traces"][j]["values"][k].as_f64().unwrap();
                    max_error = max_error.max((actual - expected).abs());
                }
            }
            errors.push(max_error);
        }
        assert!(
            errors[1] < errors[0] * 0.1 && errors[1] < 0.0001,
            "{errors:?}"
        );
    }
}

#[test]
fn equilibrium_sweeps_still_observe_the_final_edge_and_fractional_intervals() {
    let mut sys =
        diagram(include_bytes!("../../examples/feedback.mdl")).unwrap()["systems"][0].take();
    for end in [0.499, 0.5, 0.501, 1.005] {
        let out = simulate(&sys, end, 0.01, 1.).unwrap();
        let k = out["time"].as_array().unwrap().len() - 1;
        assert_eq!(
            out["traces"][2]["values"][k],
            json!(if end >= 0.5 { 1. } else { 0. })
        );
        let expected = 1. - (-2. * (end - 0.5).max(0.)).exp();
        assert!((out["traces"][0]["values"][k].as_f64().unwrap() - expected).abs() < 2e-9);
    }
    sys["blocks"][0]["type"] = json!("Ramp");
    sys["blocks"][0]["params"] = json!({"slope":"1","start":"0","InitialOutput":"0"});
    let out = simulate(&sys, 1., 0.01, 1.).unwrap();
    assert!(
        (out["traces"][0]["values"][100].as_f64().unwrap() - 0.5 * (1. + (-2_f64).exp())).abs()
            < 2e-9
    );
}
