use mfv_core::Session;

fn verify(code: &str) {
    Session::default().run(code).unwrap();
}

#[test]
fn vecnorm_real_and_complex_single_round_the_result() {
    verify(
        "A=single([1 2;1 3]); n=vecnorm(A);
         assert(isa(n,'single')); assert(isequal(n,single([sqrt(2) sqrt(13)])));
         z=vecnorm(single([3+4i -12i])); assert(isa(z,'single')); assert(z==13);
         assert(isreal(z)); assert(isa(vecnorm([1 2 3]),'double'));
         p=vecnorm(single(reshape(1:12,2,3,2)),1,3);
         assert(isa(p,'single')); assert(isequal(p,[8 12 16;10 14 18]));",
    );
    assert!(Session::default()
        .run("v=vecnorm(logical([1 0]));")
        .is_err());
}

#[test]
fn rotations_preserve_complex_samples_and_tensor_precision() {
    verify(
        "A=single([1+2i 2 3;4 5 6]); B=rot90(A);
         assert(isa(B,'single')); assert(isequal(B,[3 6;2 5;1+2i 4]));
         C=rot90(B,-1); assert(isa(C,'single')); assert(isequal(C,A));
         D=single(reshape(1:12,2,3,2)); E=rot90(D,-1);
         assert(isa(E,'single')); assert(isequal(size(E),[3 2 2]));
         assert(isequal(E(:,:,2),[8 7;10 9;12 11]));
         assert(islogical(rot90(logical([1 0]))));",
    );
}

#[test]
fn extrema_keep_class_only_for_the_values_output() {
    verify(
        "A=single([1 5 3;4 2 6]); [v,i]=max(A); [w,j]=min(A,[],2);
         assert(isa(v,'single')); assert(isequal(v,[4 5 6]));
         assert(isa(w,'single')); assert(isequal(w,[1;2]));
         assert(isa(i,'double')); assert(isequal(i,[2 1 2]));
         assert(isa(j,'double')); assert(isequal(j,[1;2]));
         [q,k]=max(single([1+2i -4i])); assert(isa(q,'single')); assert(q==-4i); assert(k==2);
         L=logical([0 1 1]); [b,p]=max(L); assert(islogical(b)); assert(p==2);
         assert(isa(p,'double')); assert(islogical(min(L)));",
    );
}

#[test]
fn logical_pairwise_and_moving_extrema_keep_logical_class() {
    verify(
        "x=logical([1 0 0 1]); y=logical([0 1 0 1]);
         hi=max(x,y); lo=min(x,y); assert(islogical(hi)); assert(islogical(lo));
         assert(isequal(hi,logical([1 1 0 1]))); assert(isequal(lo,logical([0 0 0 1])));
         assert(isa(max(x,2),'double')); assert(isa(min(0,x),'double'));
         h=movmax(x,2); l=movmin(x,2); assert(islogical(h)); assert(islogical(l));
         assert(isequal(h,logical([1 1 0 1]))); assert(isequal(l,logical([1 0 0 0])));
         assert(isa(movmean(x,2),'double')); assert(isa(movmax(single([1 2]),2),'single'));",
    );
}
