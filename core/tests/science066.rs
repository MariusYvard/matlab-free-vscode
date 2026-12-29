use mfv_core::Session;

fn run(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .trim()
        .to_owned()
}

#[test]
fn parity_script_runs_in_full() {
    Session::default()
        .run(include_str!("../../test/parity/science066_cases.m"))
        .unwrap();
}

#[test]
fn all_parities_of_magic_square_and_hadamard() {
    for n in [3, 4, 5, 6, 8, 10, 14] {
        assert_eq!(run(&format!("A=magic({n});s={n}*({n}^2+1)/2;disp(all(sum(A)==s));disp(all(sum(A,2)==s));disp(trace(A)==s);")),"1\n1\n1","{n}");
    }
    assert_eq!(
        run("H=hadamard(16);disp(isdiag(H*H'));disp(trace(H*H'));"),
        "1\n256"
    );
}

#[test]
fn complex_matrix_structure_and_type() {
    assert_eq!(run("A=toeplitz([1 2i]);disp(ishermitian(A));disp(issymmetric(A));disp(issymmetric(A,'skew'));disp(isa(repmat(single(A),2,3),'single'));"),"1\n0\n0\n1");
    assert_eq!(
        run("disp(repelem([1;2;3],[0 2 1]));disp(size(repmat([1 2],[2 1 4])));"),
        "2\n2\n3\n2\t2\t4"
    );
}

#[test]
fn polynomial_residuals_and_quotient() {
    assert_eq!(
        run("z=roots([1 0 1]);disp(max(abs(z.^2+1))<1e-12);disp(deconv(poly([1 2 3]),[1 -1]));"),
        "1\n1\t-5\t6"
    );
    assert_eq!(
        run("t=1:7;c=polyfit(t,(2+3i)*t.^2+1,2);disp(max(abs(c-[2+3i 0 1]))<1e-11);"),
        "1"
    );
}

#[test]
fn distances_roundtrip_and_rank_ties() {
    assert_eq!(run("x=[1 2;3 4;9 6;2 3];v=pdist(x);disp(all(squareform(squareform(v))==v));disp(tiedrank([3 9 3 2]));"),"1\n2.5\t4\t2.5\t1");
    assert_eq!(
        run("disp(prctile([1 NaN 3 7 11],[0 25 100]));disp(isnan(corr([1;1;1])));"),
        "1\t2\t11\n1"
    );
}

#[test]
fn window_centres_missing_samples_and_edges() {
    assert_eq!(run("disp(movprod([1 2 3 4],2));disp(movmedian([1 2 NaN 6 8],3,'omitnan','Endpoints','discard'));"),"1\t2\t6\t12\n1.5\t4\t7");
    assert_eq!(
        run("disp(medfilt1([9 1 8],3));disp(medfilt1([9 1 8],3,[],2,'truncate'));"),
        "1\t8\t1\n5\t8\t4.5"
    );
}

#[test]
fn rejects_unsupported_options_domains_and_oversized_allocations() {
    for code in [
        "magic(2)",
        "hadamard(7)",
        "repmat(1,[50000 50000])",
        "repelem([1 2],[1 2 3])",
        "pdist2([1 2],1)",
        "squareform([1 2])",
        "pdist([1;2],'minkowski',0)",
        "prctile([1 2],111)",
        "roots([NaN 1])",
        "polyfit([1 2],[1 2],2)",
        "inpolygon([1 2],1,[1 2 2],[0 0 1])",
        "movprod([1 2],0)",
        "movmedian(1,1,'no')",
    ] {
        assert!(Session::default().run(code).is_err(), "{code}");
    }
}

#[test]
fn ar_models_and_lattice_roundtrips() {
    assert_eq!(run("k=[0.35;-0.18;0.1;-0.05];a=rc2poly(k);r=rc2ac(k,2);disp(max(abs(ac2poly(r)-a))<1e-13);disp(max(abs(poly2rc(a)-k))<1e-13);disp(max(abs(ac2rc(r)-k))<1e-13);"),"1\n1\n1");
    assert_eq!(
        run("v=[1 0 0 0 0];disp(all(arburg(v,2)==[1 0 0]));disp(all(aryule(v,2)==[1 0 0]));"),
        "1\n1"
    );
}

#[test]
fn group_delay_and_step_response() {
    assert_eq!(
        run("disp(max(abs(grpdelay([0 0 1],1,32)-2))<1e-12);disp(stepz([0 0 1],1,4));"),
        "1\n0\n0\n1\n1"
    );
    assert_eq!(
        run("disp(xcov([1;2;3],0,'unbiased')==2/3);disp(xcorr([0 1 0],1));"),
        "1\n0\t1\t0"
    );
}

#[test]
fn invalid_filters_and_models() {
    for code in [
        "arburg([1 2],2)",
        "poly2rc([1 2])",
        "rc2ac([1 0],2)",
        "ac2rc([-1 0])",
        "grpdelay(1,1,-1)",
        "freqs(1,1,1)",
        "stepz(1,0,3)",
        "sosfilt([1 2 3 0 1 2],1:3)",
        "xcov([1;2],[1;2;3],'biased')",
    ] {
        assert!(Session::default().run(code).is_err(), "{code}");
    }
}

#[test]
fn filter_history_from_matlab_r2025b() {
    assert_eq!(
        run("z=filtic([1 0.25 0.125],[1 -0.75 0.125],[2 1],[3 4]);disp(isequal(z,[2.625 0.125]));"),
        "1"
    );
}

#[test]
fn quantile_probability_one_and_count() {
    assert_eq!(run("q=[0.25;0.5;0.75];disp(quantile(q,1));disp(quantile(q,2));disp(quantile(q,2,1));disp(quantile([1 2 3;4 5 6],1));"),"0.75\n0.375\t0.625\n0.375\n0.625\n4\t5\t6");
    assert_eq!(run("disp(isa(quantile(single([2 4]),1),'single'));disp(size(quantile(reshape(1:12,2,3,2),1)));disp(isnan(quantile([],1)));"),"1\n1\t3\t2\n1");
}
#[test]
fn logical_matrix_constructors() {
    assert_eq!(run("x=logical([1 0 1]);disp(islogical(blkdiag(x,x)));disp(islogical(hankel(x)));disp(islogical(compan(x)));disp(double(compan(x)));"),"1\n1\n1\n0\t1\n1\t0");
    for code in [
        "trace(ones(2,3))",
        "toeplitz(logical([1 0]))",
        "roots(logical([1 1]))",
        "xcorr(1,true)",
    ] {
        assert!(Session::default().run(code).is_err(), "{code}");
    }
}
#[test]
fn scalar_correlations_and_lags() {
    assert_eq!(run("disp(corrcoef(0.75,2));disp(isnan(corrcoef(0.75,0.75)));disp(size(xcorr(0.75,2)));disp(cov([1 2i]));"),"1\n1\n5\t1\n2.5");
}

#[test]
fn complex_and_logical_window_lanes() {
    assert_eq!(run("x=[1+2i 2+3i 3+4i];disp(max(abs(movprod(x,2)-[1+2i -4+7i -6+17i]))<1e-12);disp(max(abs(movmedian(x,2)-[1+2i 1.5+2.5i 2.5+3.5i]))<1e-12);disp(max(abs(movvar(x,2)-[0 1 1]))<1e-12);disp(max(abs(movstd(x,2)-[0 1 1]))<1e-12);"),"1\n1\n1\n1");
    assert_eq!(run("disp(movmedian(logical([0 1 1 0]),2));disp(size(movprod([],2)));disp(tiedrank([3 2;1 2;2 3]));"),"0\t0.5\t1\t0.5\n0\t0\n3\t1.5\n1\t1.5\n2\t3");
}
