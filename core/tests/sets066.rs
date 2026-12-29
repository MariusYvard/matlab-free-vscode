use mfv_core::Session;
fn run(code: &str) -> String {
    Session::default().run(code).unwrap()["text"]
        .as_str()
        .unwrap()
        .trim()
        .to_owned()
}

#[test]
fn sets_deduplicate_both_sides_and_preserve_first_occurrence() {
    let input = "a=[5 2 3 2 1 1];b=[4 1 5 4 7];";
    for (name, sorted, stable) in [
        ("union", "1\t2\t3\t4\t5\t7", "5\t2\t3\t1\t4\t7"),
        ("intersect", "1\t5", "5\t1"),
        ("setdiff", "2\t3", "2\t3"),
        ("setxor", "2\t3\t4\t7", "2\t3\t4\t7"),
    ] {
        assert_eq!(run(&format!("{input}disp({name}(a,b));")), sorted);
        assert_eq!(run(&format!("{input}disp({name}(a,b,'stable'));")), stable);
    }
    assert_eq!(run("disp(setxor([4 1 2],[5 3 2],'stable'));"), "4\t1\t5\t3");
}

#[test]
fn sets_orientation_and_linearization() {
    assert_eq!(run("disp(size(union([1 2],[3;2])));disp(size(setdiff([1 2 3],[2;4])));disp(size(intersect([1 2],[3 4])));disp(size(union([],[1 2])));"),"3\t1\n1\t2\n1\t0\n2\t1");
    assert_eq!(
        run("disp(union([1 3;2 4],[4;5],'stable'));disp(setdiff(reshape(1:8,2,2,2),1:6));"),
        "1\n2\n3\n4\n5\n7\n8"
    );
}

#[test]
fn sets_rows_are_lexicographic_or_stable() {
    assert_eq!(run("a=[4 2;1 5;1 4;4 2];b=[1 4;3 7];disp(union(a,b,'rows','sorted'));disp(intersect(a,b,'rows'));disp(setdiff(a,b,'stable','rows'));"),"1\t4\n1\t5\n3\t7\n4\t2\n1\t4\n4\t2\n1\t5");
}

#[test]
fn sets_nan_infinity_signed_zero_and_classes() {
    assert_eq!(run("disp(isa(setdiff([1 2],single(2)),'double'));"), "1");
    assert_eq!(run("a=[NaN 2 Inf -Inf NaN -0];b=[NaN Inf 0];u=union(a,b);disp(numel(u));disp(sum(isnan(u)));disp(sum(isnan(setxor(a,b))));disp(sum(isnan(setdiff(a,b))));disp(numel(intersect(a,b)));"),"7\n3\n3\n2\n2");
    assert_eq!(run("disp(islogical(setdiff(logical([1 0]),0)));disp(islogical(intersect(logical([1 0]),logical([1 1]))));disp(isa(union(single([1 2]),3),'single'));"),"1\n1\n1");
}

#[test]
fn complex_magnitude_phase_and_invalid_options() {
    assert_eq!(
        run("z=union([1i -2],[1 -1i 1i]);disp(all(z==[-1i 1 1i -2]));"),
        "1"
    );
    for code in [
        "union(1,2,'legacy')",
        "intersect([1 2],1,'rows')",
        "setdiff(1,2,'stable','sorted')",
        "setxor(1,2,'rows','rows')",
        "union('abc',2)",
    ] {
        assert!(Session::default().run(code).is_err(), "{code}");
    }
}
