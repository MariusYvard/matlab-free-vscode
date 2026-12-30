use mfv_core::Session;

fn check(code: &str) {
    Session::default()
        .run(code)
        .unwrap_or_else(|e| panic!("{code}\n{e:?}"));
}

#[test]
fn empty_set_results_keep_orientation_width_and_precision() {
    check(
        "a=single([1 2]); b=single([1;2]);
        assert(isequal(size(setdiff(a,a)),[1 0]));
        assert(isequal(size(setdiff(b,b)),[0 1]));
        assert(isa(intersect(a,3),'single'));
        assert(isequal(size(intersect(b,3)),[0 1]));
        assert(isequal(size(union([],[])),[0 1]));
        assert(isequal(size(setxor(a,a,'rows')),[0 2]));
        assert(islogical(setxor(logical(a),logical(a))));
        assert(isa(union(single([]),2),'single'));
        assert(isequal(setdiff([3;2;3],single([]),'stable'),[3;2]));
        assert(isa(setdiff([3;2;3],single([])),'double'));",
    );
}

#[test]
fn typed_empty_equality_and_membership_are_shape_sensitive() {
    check(
        "a=zeros(0,4,'single'); b=logical([]);
        assert(isequaln(a,zeros(0,4)));
        assert(~isequaln(a,b));
        assert(isequaln(single([]),b));
        [u,i]=ismember(a,[1 2]);
        assert(isequal(size(u),[0 4]));
        assert(islogical(u)); assert(isa(i,'double'));
        assert(isequal(size(i),[0 4]));
        assert(isequal(size(diag(single(eye(2)),2)),[0 1]));",
    );
}

#[test]
fn cosine_transform_one_point_returns_first_plane_in_linear_order() {
    check(
        "x=reshape(1:24,3,2,4);
        assert(isequal(dct(x,1),1:3:24));
        assert(isequal(idct(x,1),1:3:24));
        assert(isequal(size(dct(x,2)),[2 2 4]));
        assert(isequal(size(fft(x,1)),[1 2 4]));",
    );
}

#[test]
fn extrema_return_lane_indices_and_preserve_tensor_class() {
    check(
        "x=single(reshape(1:12,2,3,2));
        [v,i]=max(x);
        assert(isa(v,'single')); assert(isa(i,'double'));
        assert(isequal(size(v),[1 3 2]));
        assert(isequal(v(:),transpose(2:2:12)));
        assert(all(i(:)==2));
        [v,i]=min(x,[],2);
        assert(isequal(size(v),[2 1 2]));
        assert(isequal(v(:),[1;2;7;8]));
        assert(all(i(:)==1));
        [v,i]=max(x,[],3);
        assert(isequal(v,[7 9 11;8 10 12])); assert(all(i(:)==2));
        assert(islogical(min(logical(x))));",
    );
}

#[test]
fn missing_and_find_use_page_order() {
    check(
        "x=reshape([0 NaN 3 0 0 0 0 4],2,2,2);
        t=ismissing(x); assert(islogical(t)); assert(isequal(size(t),size(x)));
        assert(anymissing(x)); assert(isequal(find(t),2));
        assert(isequal(find(x),[2;3;8]));
        [i,j,v]=find(x,2,'last');
        assert(isequal(i,[1;2])); assert(isequal(j,[2;4])); assert(isequal(v,[3;4]));",
    );
}

#[test]
fn constant_polynomials_and_complex_coefficients() {
    check(
        "x=single(3);
        assert(isequal(size(roots(x)),[0 1])); assert(isa(roots(x),'single'));
        assert(isequal(size(compan(x)),[0 0])); assert(isa(compan(x),'single'));
        z=roots([1,(2+1i),(3-2i)]);
        assert(max(abs(z.^2+(2+1i).*z+(3-2i)))<1e-12);
        z=roots([1,1e12,1i]); assert(abs(prod(z)-1i)<1e-10);
        z=roots([1 0 0 1i]); assert(max(abs(z.^3+1i))<1e-10);
        z=roots([0,1,-2i]); assert(abs(z-2i)<1e-12);",
    );
}

#[test]
fn zero_volume_tensors_retain_all_axes_across_serialization() {
    use mfv_core::handle;
    let mut s = Session::default();
    s.run(
        "x=reshape(single(1:24),2,3,4);
        a=diff(x,3,2); b=diff(x,7,3); c=diff(x,1,5);
        d=movmax(logical(x),5,3,'Endpoints','discard');",
    )
    .unwrap();
    let check_shapes = "assert(isequal(size(a),[2 0 4]));assert(isa(a,'single'));
        assert(isequal(size(b),[2 3 0])); assert(isequal(size(c),[2 3 4 1 0]));
        assert(isequal(size(d),[2 3 0])); assert(islogical(d));";
    s.run(check_shapes).unwrap();
    let mat = s.save().unwrap();
    let mut loaded = Session::default();
    loaded.open(&mat, true).unwrap();
    loaded.run(check_shapes).unwrap();
    let checkpoint = handle(&mut loaded, 3, b"checkpoint-v2").unwrap();
    let mut restored = Session::default();
    handle(&mut restored, 35, &checkpoint).unwrap();
    restored.run(check_shapes).unwrap();
    assert!(s.run("diff(x,1,17)").is_err());
}
