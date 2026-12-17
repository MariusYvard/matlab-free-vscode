use mfv_core::Session;

fn output(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn cardinal_angles_are_exact_and_units_round_trip() {
    assert_eq!(
        output(
            "x=[0 90 180 270 360 -90];disp(sind(x)+0);disp(cosd(x)+0);disp(round(rad2deg(deg2rad(x))))"
        ),
        "0\t1\t0\t-1\t0\t-1\n1\t0\t-1\t0\t1\t0\n0\t90\t180\t270\t360\t-90\n"
    );
    assert_eq!(output("disp(sind(180)==0);disp(cosd(-270)==0);disp(sind(360000000090)==1);disp(isinf(tand(90)))"), "1\n1\n1\n1\n");
    assert_eq!(output("disp(round(atand(tand([30 -45]))));disp(round(asind([0 0.5 1])));disp(round(acosd([0 0.5 1])))"),
        "30\t-45\n0\t30\t90\n90\t60\t0\n");
}

#[test]
fn angle_quadrants_and_scaled_complex_magnitudes() {
    assert_eq!(
        output("disp(atan2d([-1;0;1],[-1 0 1]));disp(atan2(0,-0))"),
        "-135\t-90\t-45\n180\t0\t0\n135\t90\t45\n0\n"
    );
    assert_eq!(output("disp(hypot(3+4i,12));disp(abs(hypot(3e200,4e200)/1e200-5)<1e-12);disp(abs(hypot(3e-200,4e-200)*1e200-5)<1e-12);disp(isnan(hypot(Inf,NaN)))"), "13\n1\n1\n1\n");
    assert_eq!(output("z=rad2deg(deg2rad([1+2i 3-4i]));disp(round(real(z)));disp(round(imag(z)));disp(imag(asin(2))<0);disp(imag(acos(2))>0)"),
        "1\t3\n2\t-4\n1\n1\n");
}

#[test]
fn spherical_reconstruction_and_multidimensional_expansion() {
    assert_eq!(output("a=[0 pi/2];b=[0;pi/2];r=reshape([1 2],1,1,2);[x,y,z]=sph2cart(a,b,r);disp(size(x));disp(round(x(:,:,2)));disp(round(y(:,:,2)));disp(round(z(:,:,2)));[az,el,d]=cart2sph(x,y,z);disp(round(d(:,:,1)))"),
        "2\t2\t2\n2\t0\n0\t0\n0\t2\n0\t0\n0\t0\n2\t2\n1\t1\n1\t1\n");
    assert_eq!(output("[t,r,h]=cart2pol([3 0],[4 -2],[1 2]);disp(r);[x,y,z]=pol2cart(t,r,h);disp(round(x));disp(round(y));disp(z)"),
        "5\t2\n3\t0\n4\t-2\n1\t2\n");
}

#[test]
fn coordinate_demo_and_reference_inputs_are_executable() {
    let demo = Session::default()
        .run(include_str!("../../examples/coordonnees.m"))
        .unwrap();
    assert_eq!(demo["text"], "5\t5\n-80\t80\n");
    assert_eq!(demo["plots"].as_array().unwrap().len(), 1);
    Session::default()
        .run(include_str!("../../test/parity/coordinates.m"))
        .unwrap();
}

#[test]
fn invalid_shapes_types_and_outputs_are_rejected() {
    for expr in [
        "atan2(1i,1)",
        "atan2([1 2],[1 2 3])",
        "hypot(ones(1001,1),ones(1,1000))",
        "cart2sph(1,2)",
        "cart2pol(3,4,2i)",
        "[a,b,c]=pol2cart(1,2)",
        "[a,b]=atan2d(0,1)",
        "sind(30,60)",
        "rad2deg('test')",
    ] {
        assert!(Session::default().run(expr).is_err(), "{expr}");
    }
}
