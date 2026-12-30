use mfv_core::Session;

fn check(code: &str) {
    Session::default()
        .run(code)
        .unwrap_or_else(|e| panic!("{code} : {e:?}"));
}

#[test]
fn complex_statistics_retain_phase_and_normalize_by_magnitude() {
    check("v=[2 3i -2i]; assert(abs(range(v)-5i)<1e-12); assert(abs(peak2peak(v)-5i)<1e-12);");
    check("v=[1+1i 3+3i]; z=zscore(v); assert(abs(z(1)+0.5+0.5i)<1e-12); assert(abs(z(2)-0.5-0.5i)<1e-12); assert(abs(harmmean(v)-1.5-1.5i)<1e-12);");
    check("v=[1+1i 2+1i 3+1i NaN]; assert(abs(skewness(v))<1e-12);assert(abs(kurtosis(v)-1.5)<1e-12);");
}

#[test]
fn logical_observations_and_strided_page_statistics() {
    check("v=logical([0 0 1 1]); assert(range(v)==1); assert(iqr(v)==1);assert(harmmean(v)==0);assert(abs(kurtosis(v)-1)<1e-12);assert(isa(zscore(v),'double'));");
    check("v=reshape(single(1:24),2,3,4)+0.25i; r=range(v,2); assert(isequal(size(r),[2 1 4]));assert(r(2,1,3)==4);assert(isa(r,'single')); z=zscore(v,0,2); assert(abs(z(2,3,4)-1)<1e-5);");
    check("v=reshape(1:24,2,3,4); r=corrcoef(v,2*v); assert(abs(r(1,2)-1)<1e-12);");
}

#[test]
fn scale_and_discrete_families_on_complex_observations() {
    check("x=0.75+0.5i;assert(poisspdf(x,2)==0);assert(abs(poisscdf(x,2)-exp(-2))<1e-12);assert(abs(poisscdf(x,2,'upper')+poisscdf(x,2)-1)<1e-12);");
    check("x=0.75+0.5i;assert(abs(expinv(x,2)+2*log(1-x))<1e-12);assert(abs(chi2pdf(x,2)-0.5*exp(-x/2))<1e-12);assert(abs(tpdf(x,1)-1/(pi*(1+x*x)))<1e-12);");
    check("x=2+0.5i; assert(isnan(expinv(x,1))); assert(isnan(chi2inv(x,2))); assert(isnan(tinv(x,2)));");
}

#[test]
fn combination_rows_follow_source_positions_and_respect_storage_budget() {
    check("assert(nchoosek(20,4)==4845);assert(nchoosek(17,0)==1);assert(isequal(nchoosek([5 2 5],2),[5 2;5 5;2 5]));");
    check("a=nchoosek(single([2;4;6;8]),3);assert(isa(a,'single'));assert(isequal(size(a),[4 3]));assert(a(3,2)==6);assert(isequal(size(nchoosek([1 2],3)),[0 3]));");
    for expr in [
        "nchoosek(1:80,40)",
        "nchoosek(1:10,-1)",
        "nchoosek(1:10,1.5)",
        "nchoosek([1 2;3 4],2)",
    ] {
        assert!(
            Session::default().run(&format!("v={expr};")).is_err(),
            "{expr}"
        );
    }
}

#[test]
fn polygon_area_reduces_the_selected_dimension() {
    check("x=reshape([0 2 0 0 3 0],1,3,2);y=reshape([0 0 1 0 0 2],1,3,2);a=polyarea(x,y,2); assert(isequal(size(a),[1 1 2]));assert(a(1)==1);assert(a(2)==3);");
    check("assert(abs(polyarea([1i 1+1i 1i],[0 0 2])-1)<1e-12);");
}
