use mfv_core::{diagram, simulate, Session};
use serde_json::json;

#[test]
fn discrete_feedback_has_the_expected_delay_and_direct_term() {
    let mut session = Session::default();
    session
        .run(include_str!("../../examples/feedback055.m"))
        .unwrap();
    // x[k+1] = (A - I/4)x[k] + r[k] - z[k], z[k+1] = x[k].
    session
        .run("E=[0 0;1 2;3.25 4;4.8125 4]; assert(norm(Y055-E)<1e-12);")
        .unwrap();
    session
        .run("Z=[0 0;0 0;1 2;3.25 4]; assert(norm(X055-[E Z])<1e-12);")
        .unwrap();
    session.run("assert(norm(Tout055-t055)<1e-12);").unwrap();
    session.run("J=ss([0.5 0;0 0.25],eye(2),eye(2),0.5*eye(2),Ts055); [y,t,x]=lsim(J,r055,t055,[1;-1]);").unwrap();
    session.run("assert(norm(x-[1 -1;1.5 1.75;3.75 4.4375;6.875 7.109375])<1e-12); assert(norm(y-x-0.5*r055)<1e-12);").unwrap();
    assert!(session.run("y=lsim(J,r055,[0;0.125;0.26;0.375]);").is_err());
}

#[test]
fn two_unequal_capacities_conserve_energy_even_with_an_initial_temperature_gradient() {
    let mut sys =
        diagram(include_bytes!("../../examples/joule_boitier.mdl")).unwrap()["systems"][0].take();
    for (i, mass, temp) in [(2, "2", "307"), (10, "3", "292")] {
        sys["blocks"][i]["params"]["mass"] = json!(mass);
        sys["blocks"][i]["params"]["T"] = json!(temp);
    }
    // Independent check, not the solver's own accumulated energy traces.
    // 10 V across 5 ohms, two 1 K/W paths to 300 K. The internal heat
    // exchange at the contact cancels from the total stored energy.
    for mode in ["fixed", "adaptive"] {
        sys["solver"] = json!(mode);
        let h = 0.00025;
        let result = simulate(&sys, 0.25, h, 0.).unwrap();
        let sample = |j: usize, k: usize| result["traces"][j]["values"][k].as_f64().unwrap();
        let mut energy = 0.;
        let mut prev_power = 0.;
        for k in 0..=1000 {
            let a = sample(0, k);
            let b = sample(1, k);
            let net = 20. - (a - 300.) - (b - 300.);
            if k > 0 {
                energy += 0.5 * h * (prev_power + net);
            }
            prev_power = net;
            let stored = 2. * (a - 307.) + 3. * (b - 292.);
            assert!(
                (stored - energy).abs() < 3e-6,
                "{mode} sample {k} stored={stored}, integrated={energy}"
            );
        }
    }
}
