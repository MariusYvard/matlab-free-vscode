use mfv_core::Session;

#[test]
fn accepts_all_reference_calls() {
    Session::default()
        .run(include_str!("../../test/parity/signal069_cases.m"))
        .unwrap();
}

#[test]
fn trapezoids_select_the_dimension_and_keep_input_arrays() {
    Session::default()
        .run(
            "a=[1 2 -1;0 3 4]; b=a;
         assert(isequal(trapz(a,2),[2;5]));
         assert(isequal(cumtrapz(a,1),[0 0 0;0.5 2.5 1.5]));
         assert(isequal(trapz([0 1 3],a,2),[2.5;8.5]));
         assert(isequal(a,b)); assert(trapz([])==0);
         assert(isempty(cumtrapz([])));
         assert(isequal(diff(a,2,2),[-4;-2]));
         assert(isnan(wblpdf(1,-2)));
         assert(isnan(normpdf(1i,0,-1)));",
        )
        .unwrap();
}

#[test]
fn reject_ambiguous_grid_shapes_and_invalid_dimensions() {
    for code in [
        "trapz([1 2],[1 2 3])",
        "cumtrapz([1 2;3 4],[1 2;3 4],1)",
        "trapz([0 1 2],[1 2 3],1)",
        "cumtrapz([1 2],0)",
        "trapz([1 2],1.5)",
        "rms(reshape(1:12,2,3,2),-1)",
        "diff(reshape(1:12,2,3,2),-1,2)",
        "normpdf(1,1,1i)",
        "wblpdf([1 2],[1;2])",
    ] {
        assert!(Session::default().run(code).is_err(), "{code}");
    }
}

#[test]
fn empty_tensor_differences_never_collapse_to_double_zero_by_zero() {
    for (source, kind) in [
        ("x", "double"),
        ("single(x)", "single"),
        ("logical(x)", "double"),
        ("x+0.5i", "double"),
        ("single(x+0.5i)", "single"),
    ] {
        Session::default()
            .run(&format!(
                "x=reshape(1:12,2,3,2); y=diff({source},2);
            assert(isequal(size(y),[0 3 2]));assert(isa(y,'{kind}'));assert(isreal(y));"
            ))
            .unwrap();
    }
}

#[test]
fn predicates_preserve_page_layout() {
    let code = "y=reshape([0 1 1 2 0 4 5 Inf],2,2,2); a=logical(y);
    assert(islogical(a));assert(isequal(size(a),[2 2 2]));assert(nnz(a(:))==6);
    b=isinf(y);assert(b(2,2,2));assert(isequal(size(b),[2 2 2]));
    c=isfinite(y);assert(nnz(c(:))==7);";
    Session::default().run(code).unwrap();
    assert!(Session::default().run(&code.replace("Inf", "NaN")).is_err());
}
