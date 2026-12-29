use mfv_core::Session;

#[test]
fn spectral_precision_and_order() {
    let mut s = Session::default();
    s.run("A=single([3 1;1 3]); [V,D]=eig(A);assert(isa(D,'single'));assert(isa(V,'single'));assert(D(1,1)<D(2,2));assert(norm(A*V-V*D)<1e-5);").unwrap();
    s.run("A=single(eye(8));B=double(A);assert(isa(svd(A),'single'));assert(isa(svd(B),'double'));assert(isa(norm(A),'single'));assert(isa(det(A),'single'));assert(isa(pinv(A),'single'));").unwrap();
}

#[test]
fn angles_broadcast_types() {
    Session::default().run("x=single([1 2]);y=[3;4];z=hypot(x,y);assert(isa(z,'single'));assert(z(2,1)==single(sqrt(17))); [theta,r]=cart2pol(x,x);assert(isa(theta,'single'));assert(isa(r,'single'));assert(isa(atan2d(x,y),'single'));").unwrap();
}

#[test]
fn median_lanes_and_scalar_padding() {
    Session::default().run("A=reshape(1:12,2,3,2);B=median(A,2);assert(B(1)==3);assert(B(4)==10);assert(median(A,'all')==6.5);assert(median([3 NaN 8],'omitnan')==5.5);assert(islogical(diag([true false])));assert(isrow(fft(2,4)));assert(iscolumn(fft(2,4,1)));").unwrap();
}
