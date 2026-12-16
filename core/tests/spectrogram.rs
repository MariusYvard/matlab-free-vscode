use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn time_frequency_grid_and_one_sided_power() {
    assert_eq!(
        output("[s,f,t,p]=spectrogram([1 0 0 0 2 0 0 0 3],ones(4,1),0,4,4);disp(s);disp(f);disp(t);disp(p)"),
        "1\t2\n1\t2\n1\t2\n0\n1\n2\n0.5\t1.5\n0.0625\t0.25\n0.125\t0.5\n0.0625\t0.25\n"
    );
    assert_eq!(output("[s,f,t,p]=spectrogram([1 0 0],ones(3,1),0,5,5);disp(size(s));disp(f);disp(t);disp(round(15*p))"),"3\t1\n0\n1\n2\n0.3\n1\n2\n2\n");
}

#[test]
fn complex_and_centered_spectra_retain_positive_nyquist() {
    assert_eq!(
        output("x=[1 1i -1 -1i];[s,f]=spectrogram(x,ones(4,1),0,4,4);disp(abs(s));[z,g]=spectrogram(x,ones(4,1),0,4,4,'centered');disp(abs(z));disp(g)"),
        "0\n4\n0\n0\n0\n0\n4\n0\n-1\n0\n1\n2\n"
    );
}

#[test]
fn windows_and_welch_integral_agree() {
    assert_eq!(output("disp(tukeywin(5));disp(tukeywin(3,-1));disp(round(1000*gausswin(3)));disp(round(1e5*blackmanharris(4,'periodic')))"),"0\n1\n1\n1\n0\n1\n1\n1\n44\n1000\n44\n6\n21747\n100000\n21747\n");
    assert_eq!(output("x=sin(0.1*(1:152));w=tukeywin(64);[s,f,t,p]=spectrogram(x,w,32,128,8);y=pwelch(x,w,32,128,8);disp(norm(mean(p,2)-y)<1e-10)"),"1\n");
}

#[test]
fn reject_bad_ranges_and_excessive_work() {
    for expr in [
        "spectrogram([1i 2],2,0,2,2,'onesided')",
        "spectrogram(1:10,4,4,8,2)",
        "spectrogram(1:10,4,0,2,2)",
        "spectrogram(1:10,zeros(1,4),0,4,2)",
        "spectrogram(1:128,3,2,65536,2)",
        "gausswin(8,0)",
        "tukeywin(8,NaN)",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}

#[test]
fn example_renders_signal_and_spectrum() {
    let response = Session::default()
        .run(include_str!("../../examples/temps_frequence.m"))
        .unwrap();
    assert_eq!(response["plots"].as_array().unwrap().len(), 2);
}
