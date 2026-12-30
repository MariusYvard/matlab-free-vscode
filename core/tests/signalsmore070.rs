use mfv_core::Session;

fn check(script: &str) {
    Session::default()
        .run(script)
        .unwrap_or_else(|e| panic!("{script}: {e}"));
}

#[test]
fn moving_windows_follow_column_major_axes_and_keep_data_types() {
    check(
        "x=reshape(single(1:24),2,3,4); y=movsum(x,2,3);
           assert(isa(y,'single'));assert(isequal(size(y),[2 3 4]));
           assert(y(2,3,1)==6);assert(y(1,2,4)==36);
           z=movmean(x,[1 0],2,'Endpoints','discard');
           assert(isequal(size(z),[2 2 4]));assert(z(1,1,1)==2);assert(z(2,2,4)==23);
           b=logical(x);assert(islogical(movmin(b,2)));assert(islogical(movmax(b,2)));
           assert(isa(movsum(b,2),'double'));assert(isa(movmean(b,2),'double'));",
    );
}

#[test]
fn complex_extrema_use_magnitude_then_phase_and_expire_missing_values() {
    check(
        "x=[1i 1 -1i -2 NaN 3i];
           a=movmin(x,2);b=movmax(x,2);
           assert(a(2)==1);assert(a(3)==-1i);assert(a(4)==-1i);
           assert(b(2)==1i);assert(b(3)==1);assert(b(4)==-2);
           assert(a(5)==-2);assert(b(6)==3i);
           c=movmax(x,2,'includenan');assert(isnan(c(5)));assert(isnan(c(6)));
           d=movmin(single([3i 2 -1i]),[0 1]);assert(isa(d,'single'));assert(d(2)==-1i);",
    );
}

#[test]
fn irregular_sample_points_advance_the_same_bounds_across_channels() {
    check(
        "x=[1 2 4 8];t=[0 1 3 4];
           s=movsum(x,2,'SamplePoints',t);assert(isequal(s,[1 3 4 12]));
           p=movmean(x,[1 1],'SamplePoints',t);assert(isequal(p,[1.5 1.5 6 6]));
           q=movmax([x;2*x],[0 1],2,'SamplePoints',t);assert(isequal(q,[2 2 8 8;4 4 16 16]));
           r=movmin(x,[1 0],'SamplePoints',t);assert(isequal(r,[1 1 4 4]));",
    );
}

#[test]
fn endpoint_padding_does_not_pollute_the_next_rolling_sum() {
    check(
        "x=[1 2 3];
           assert(isequal(movsum(x,3,'Endpoints',10),[13 6 15]));
           assert(isequal(movmean(x,3,'omitnan','Endpoints','fill'),[1.5 2 2.5]));
           z=movsum(x,3,'Endpoints','fill');assert(isnan(z(1)));assert(z(2)==6);assert(isnan(z(3)));
           assert(isequal(movmin(x,3,'Endpoints',-1),[-1 1 -1]));
           assert(isequal(movmax(x,3,'Endpoints',10),[10 3 10]));",
    );
}

#[test]
fn detrend_projects_complex_channels_onto_a_shared_polynomial_basis() {
    check(
        "t=[0 1 3 7 11]; y=t.^2+3*t+2+1i*t; saved=y;
           z=detrend(y,2,'SamplePoints',t);assert(max(abs(z))<1e-10);assert(isequal(y,saved));
           x=[1 4 4 7]; r=detrend(x);
           assert(abs(sum(r))<1e-10);assert(abs(sum(r.*[1 2 3 4]))<1e-10);
           c=detrend(single(reshape(1:24,4,3,2)),'linear');assert(isa(c,'single'));
           assert(isequal(size(c),[4 3 2]));assert(max(abs(c(:)))<1e-5);",
    );
}

#[test]
fn detrend_omits_nans_and_accepts_continuous_or_discontinuous_breaks() {
    check(
        "x=[1 3 NaN 7 9];y=detrend(x,'omitnan');
           assert(isnan(y(3)));assert(abs(y(1))+abs(y(5))<1e-10);
           z=detrend(x);assert(all(isnan(z)));
           y=detrend([1 2 3 6 9],1,3);assert(max(abs(y))<1e-10);
           y=detrend([1 1 7 7 7],0,3,'Continuous',false);assert(max(abs(y))<1e-10);
           y=detrend([1 4 7],\"constant\");assert(max(abs(y-[-3 0 3]))<1e-10);",
    );
}

#[test]
fn hilbert_uses_real_input_per_page_and_keeps_aliases() {
    check(
        "x=[1 2 3 4]+0.5i; b=x; y=hilbert(x);
           assert(isequal(x,b));assert(max(abs(imag(y)-[1 -1 -1 1]))<1e-10);
           a=hilbert(reshape(single(1:24),4,3,2));assert(isequal(size(a),[4 3 2]));
           assert(isa(a,'single'));assert(abs(a(1,2,2)-(17+1i))<1e-5);
           h=hilbert(logical([1 1 1]));assert(isa(h,'double'));assert(isequal(h,[1 1 1]));",
    );
}

#[test]
fn unwrap_respects_constant_imaginary_offsets() {
    check(
        "x=[0 5 6]+2i; u=unwrap(x);assert(abs(u(2)-(5-2*pi+2i))<1e-10);
           assert(isequal(imag(u),[2 2 2]));",
    );
}

#[test]
fn zero_volume_two_dimensional_outputs_keep_their_axis_and_precision() {
    check("a=diff(single([1 2 3;4 5 6]),2);assert(isequal(size(a),[0 3]));assert(isa(a,'single'));
           b=movmean(single([1 2]),4,'Endpoints','discard');assert(isequal(size(b),[1 0]));assert(isa(b,'single'));");
}

#[test]
fn unsupported_axes_grids_and_nonfinite_orders_fail_before_execution() {
    for expr in [
        "movmean([1 2 3],2,'SamplePoints',[0 0 1])",
        "movmax([1 2 3],2,'SamplePoints',[0 1])",
        "movmin([1 2 3],2,5)",
        "detrend([1 2 3],Inf)",
        "detrend([1 2 3],1,7)",
        "detrend([1 2 3],'SamplePoints',[0 1 1])",
        "detrend(logical([1 0 1]))",
        "unwrap([1+2i 2+3i])",
    ] {
        assert!(
            Session::default().run(&format!("v={expr};")).is_err(),
            "{expr}"
        );
    }
}
