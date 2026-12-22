use mfv_core::Session;

fn verify(src: &str) {
    Session::default()
        .run(src)
        .unwrap_or_else(|e| panic!("{src}\n{e}"));
}

#[test]
fn irregular_cubic_vectors_and_edge_intervals() {
    // Independent SciPy 1.18 values, including two extrapolated points.
    let data = "x=[-2 -0.25 1 1.2 3 7]; y=[2 -1 -1 4 0 1]; q=[-3 -0.5 0 1.1 2 8];";
    for (method, expected) in [
        ("spline", "-59.68867480649074 2.5368397019552837 -4.096238465230098 1.4682242714642115 12.27399937741268 91.71979930570893"),
        ("pchip", "4.644314868804664 -0.9169096209912537 -1 1.5000000000000042 2.3319615912208502 1.953125"),
        ("makima", "4.826373626373627 -0.6194662480376765 -1.3085936226040293 1.5371174340351839 2.346826121013529 2.5290738427814032"),
    ] {
        verify(&format!("{data} z=interp1(x,y,q,'{method}'); assert(norm(z-[{expected}])<1e-10);"));
        verify(&format!("{data} z=interp1(x,y,x,'{method}'); assert(norm(z-y)==0);"));
    }
}

#[test]
fn spline_reproduces_cubics_on_shuffled_knots_and_degenerates_to_lower_orders() {
    verify("x=[7 -1 2 0 5]; y=x.^3-2*x+1; q=-2:0.25:8; z=interp1(x,y,q,'spline','extrap'); assert(norm(z-(q.^3-2*q+1))<1e-10);");
    verify(
        "q=[-2;0;0.25;4;6]; z=interp1([4 1 -1],[16 1 1],q,'spline'); assert(norm(z-q.^2)<1e-12);",
    );
    verify("q=[1 4 10]; z=interp1([2 5],[6 15],q,'spline'); assert(norm(z-3*q)<1e-12);");
}

#[test]
fn implicit_grid_complex_samples_multiple_channels_and_shapes() {
    verify("y=[1+2i 2+4i 3+6i 4+8i]; q=[1.5 3;2 4.5]; z=interp1(y,q,\"pchip\"); assert(norm(z-q*(1+2i))<1e-12);");
    verify("v=[1 3;2 6;3 9;4 12]; q=[2 2.5 3]; z=interp1(v,q,'spline'); assert(norm(z-[2 6;2.5 7.5;3 9])<1e-12);");
    verify("v=reshape(1:24,4,2,3); z=interp1(v,[1 2;3 4],'pchip'); assert(norm(size(z)-[2 2 2 3])==0); assert(norm(z(:)-[1;3;2;4;5;7;6;8;9;11;10;12;13;15;14;16;17;19;18;20;21;23;22;24])==0);");
    verify("z=interp1([2 4 6],[1.5 2]); assert(norm(z-[3 4])==0);");
}

#[test]
fn fills_neighbors_and_monotonicity() {
    verify("x=[0 2 3 4]; v=[2 7 7 10]; q=[-1 0 1 2 2.25 4 5]; a=interp1(x,v,q,'nearest',-1); assert(norm(a-[-1 2 7 7 7 10 -1])==0);");
    verify("q=[0 1 1.5 2 3]; y=[10 12]; a=interp1(y,q,'previous',-1); b=interp1(y,q,'next',-1); assert(norm(a-[-1 10 10 12 -1])==0); assert(norm(b-[-1 10 12 12 -1])==0);");
    verify("x=[0 2 3 4]; v=[2 7 7 10]; q=0:0.01:4; z=interp1(x,v,q,'pchip'); assert(min(diff(z))>=-1e-12);");
    verify("a=interp1([1 2],[5 7],[0 2 3],'linear','extrap'); assert(norm(a-[3 7 9])==0);");
    verify("b=interp1([1 2],[5 7],[0 2 3]); assert(isnan(b(1))); assert(isnan(b(3)));");
    verify("z=interp1([2 4 7 9],[0 1 4 5],'pchip',-42); assert(norm(z-[-42 2 9 -42])==0);");
}

#[test]
fn invalid_grids_options_and_expanded_results_are_rejected() {
    for src in [
        "interp1([1 2 1 4],[1 2 3 4],3,'pchip')",
        "interp1([1 2 Inf],[1 2 3],3,'spline')",
        "interp1([1 2],[1 2 3],3,'linear')",
        "interp1([1 2],[1 2],1+2i,'spline')",
        "interp1([1 2 3 4],[1 NaN 3 4],1,'pchip')",
        "interp1([1 2 3],[1 2 3],1,'pchip')",
        "interp1([1 2],[1 3],0,'missing')",
        "interp1([1 2],[1 3],0,'linear','invalid')",
        "interp1([1 2],[1 3],0,'linear',[2 3])",
        "interp1([1 2],[1 3],0,'linear',1+2i)",
        "interp1(ones(4,1001),1:1000,'spline')",
    ] {
        assert!(Session::default().run(src).is_err(), "{src}");
    }
}
