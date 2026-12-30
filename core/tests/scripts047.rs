use mfv_core::Session;

fn display(script: &str) -> String {
    Session::default().run(script).unwrap()["text"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn sorting_is_stable_across_axes_and_preserves_input() {
    assert_eq!(
        display("a=[4 1 4 -1]; [b,i]=sort(a,'descend'); disp(b);disp(i);disp(a)"),
        "4\t4\t1\t-1\n1\t3\t2\t4\n4\t1\t4\t-1\n"
    );
    assert_eq!(
        display("a=[4 1;2 3]; [b,i]=sort(a);disp(b);disp(i)"),
        "2\t1\n4\t3\n2\t1\n1\t2\n"
    );
    assert_eq!(
        display(
            "a=reshape(8:-1:1,2,2,2);[b,i]=sort(a,3);disp(reshape(b,1,8));disp(reshape(i,1,8))"
        ),
        "4\t3\t2\t1\t8\t7\t6\t5\n2\t2\t2\t2\t1\t1\t1\t1\n"
    );
    assert_eq!(
        display(
            "[b,i]=sort([1 0]>0,3);disp([islogical(b) islogical(i) i]);disp(isempty(sort([])))"
        ),
        "1\t0\t1\t1\n1\n"
    );
}

#[test]
fn missing_placement_and_row_ties_keep_source_indices() {
    assert_eq!(display("a=[NaN 2 Inf NaN];[b,i]=sort(a,'descend');disp(i);[b,i]=sort(a,'descend','MissingPlacement','last');disp(i)"),
        "1\t4\t3\t2\n3\t2\t1\t4\n");
    assert_eq!(
        display("a=[1 4;1 2;0 2];[b,i]=sortrows(a,1);disp(i);[b,i]=sortrows(a);disp(i)"),
        "3\n1\n2\n3\n2\n1\n"
    );
}

#[test]
fn literal_matching_counts_utf16_and_handles_overlaps() {
    assert_eq!(display("disp(strfind('🚀ababab','abab'));disp(strlength('🚀a'));disp(strrep('aaaab','aaa','z'));disp(replace('aaaab','aaa','z'))"),
        "3\t5\n3\nzzb\nzab\n");
    assert_eq!(display("disp(isempty(strfind('hello','z')));disp(strrep('hi','','x'));disp(strcmpi('ABC',{'z','abc'}))"),
        "1\nhi\n0\t1\n");
    assert_eq!(display("x={'file.mat','a.m';'A.mat','mat'};disp(endsWith(x,'.mat'));disp(startsWith(x,'a','IgnoreCase',true));disp(strcmp(x,'mat'))"),
        "1\t0\n1\t0\n0\t1\n1\t0\n0\t0\n0\t1\n");
}

#[test]
fn unsupported_options_and_invalid_keys_do_not_commit_changes() {
    let mut s = Session::default();
    s.run("a=1;").unwrap();
    for expr in [
        "sort(1,0)",
        "sort(1,1.5)",
        "sortrows(1+i)",
        "sort(1,'back')",
        "sort(1,'MissingPlacement','high')",
        "sortrows([1 2],[1 -1])",
        "sortrows(1,2)",
        "sortrows(1,-1,'ascend')",
        "strtrim({1})",
        "contains('a','a','Bad',true)",
        "replace('a','','b')",
        "sort()",
    ] {
        assert!(s.run(&format!("a=3;z={expr};")).is_err(), "{expr}");
        assert_eq!(s.run("disp(a)").unwrap()["text"], "1\n");
    }
}

#[test]
fn shared_matlab_reference_and_example() {
    assert_eq!(
        display(include_str!("../../examples/scripts047.m")),
        "1\t9\t4\n1\t4\t2\n2\t8\t1\n2\t8\t3\n4\n2\n1\n3\n2\n"
    );
    let mut s = Session::default();
    s.run(include_str!("../../test/parity/scripts047.m"))
        .unwrap();
    assert_eq!(s.run("disp(sorted047);disp(order047);disp(rows047);disp(rowOrder047);disp(matches047);disp(lengths047);disp(positions047)").unwrap()["text"],
        "4\t2\t2\t-1\n3\t3\t1\t0\n2\t1\t3\t4\n2\t3\t4\t1\n1\t9\t4\n1\t4\t2\n2\t8\t1\n2\t8\t3\n4\n2\n1\n3\n1\t0\t1\t1\t1\t1\t1\n3\t4\t1\n1\t3\n");
}
