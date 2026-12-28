use mfv_core::Session;
fn run(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .trim()
        .to_owned()
}

#[test]
fn discrete_mass_and_extreme_survival() {
    assert_eq!(run("disp(abs(sum(binopdf(0:50,50,0.3))-1)<1e-12);disp(abs(sum(nbinpdf(0:150,3,0.4))-1)<1e-12);disp(poisscdf(30,3,'upper')>0);disp(poisscdf(30,3)==1);disp(abs(geocdf(10,0.2,'upper')-0.8^11)<1e-14);"),"1\n1\n1\n1\n1");
}
#[test]
fn quantile_minimality() {
    for (name, params) in [
        ("bino", "60,0.3"),
        ("nbin", "2.5,0.3"),
        ("poiss", "12.5"),
        ("geo", "0.1"),
        ("unid", "11"),
    ] {
        assert_eq!(run(&format!("p=[0.00001 0.21 0.65 0.99999];k={name}inv(p,{params});disp(all({name}cdf(k,{params})>=p));disp(all({name}cdf(k-1,{params})<p));")),"1\n1","{name}");
    }
}
#[test]
fn continuous_tails_and_support() {
    for (name, params) in [
        ("wbl", "1.5,3"),
        ("rayl", "0.8"),
        ("ev", "-2,3"),
        ("unif", "-2,3"),
        ("f", "2.5,4"),
    ] {
        assert_eq!(run(&format!("p=[0.00001 0.21 0.65 0.99999];x={name}inv(p,{params});disp(max(abs({name}cdf(x,{params})-p))<1e-12);disp(max(abs({name}cdf(x,{params},'upper')+p-1))<1e-12);")),"1\n1","{name}");
    }
    assert_eq!(run("disp(isnan(wblpdf(1,2,-1)));disp(isnan(binopdf(1,2,2)));disp(isnan(poissinv(2,1)));disp(geopdf(1.5,0.5));disp(size(unidpdf([],3)));"),"1\n1\n1\n0\n0\t0");
}
#[test]
fn tensor_and_missing_samples() {
    assert_eq!(run("disp(size(rssq(reshape(1:24,2,3,4),2)));disp(size(zscore(reshape(1:24,2,3,4),1,3)));disp(mad([1 NaN 2 3],1));disp(zscore([2 2 2]));disp(class(range(single([2 3 4]))));disp(abs(rssq([1e250 1e250])/1e250-sqrt(2))<1e-13);"),"2\t1\t4\n2\t3\t4\n1\n0\t0\t0\nsingle\n1");
}
#[test]
fn waveform_and_filter_invariants() {
    assert_eq!(run("x=(1:12).^2;disp(max(abs(sgolayfilt(x,2,7)-x))<1e-11);disp(max(abs(cconv([1 2 3],[1 0 0],3)-[1 2 3]))<1e-12);disp(max(abs(diric([0 2*pi 4*pi],4)-[1 -1 1]))<1e-12);w=chebwin(32,90);disp(max(abs(w-w(end:-1:1)))<1e-13);disp(enbw(ones(1,16),160)==10);"),"1\n1\n1\n1\n1");
}
#[test]
fn invalid_options_rejected_atomically() {
    let mut s = Session::default();
    s.run("v=42;").unwrap();
    for bad in [
        "chebwin(-1)",
        "cconv([1 2],[1 2],0)",
        "enbw([1 2],0)",
        "diric(1,1.5)",
        "gauspuls(1,100,1,1)",
        "sgolayfilt(1:10,2,4)",
        "sgolayfilt(1:10,2,3,[1 0 1])",
        "skewness(1:5,3)",
        "moment(1:10,66)",
        "binocdf(2,3,0.2,'unused')",
        "nbinpdf(1,2)",
    ] {
        assert!(s.run(&format!("v=0;z={bad};")).is_err(), "{bad}");
        assert_eq!(s.run("disp(v);").unwrap()["text"], "42\n");
    }
}
