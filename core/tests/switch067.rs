use mfv_core::Session;
use std::collections::BTreeMap;

#[test]
fn evaluates_selector_once_stops_at_first_match_and_skips_unresolved_names() {
    let code = r#"
        switch observe067(4)
            case observe067(2)
                unused067();
            case {3, observe067(4)}
                disp(41)
            case 4
                disp(42)
            case unresolved067()
                disp(43)
            otherwise
                disp(44)
        end
        function y = observe067(x)
            disp(x)
            y=x;
        end
    "#;
    let result = Session::default().project(code, &BTreeMap::new()).unwrap();
    assert_eq!(result["text"], "4\n2\n4\n41\n", "{result}");
}

#[test]
fn char_string_and_cell_labels_are_case_sensitive_and_do_not_fall_through() {
    let code = r#"
        labels={'été', "Ω"; 'case', 'end'};
        switch "été"
            case 'Été', disp(1)
            case labels, disp(2)
            case "été", disp(3)
        end
        switch 'Ω', case "Ω", disp(4), otherwise, disp(5), end
        switch 'end', case labels, disp(6), end
        switch "x", case {}, disp(7), otherwise, disp(8), end
        switch "y", case 'z', disp(9), end
        switch 'empty', case 'empty', case 'other', disp(10), otherwise, disp(11), end
    "#;
    assert_eq!(
        Session::default().run(code).unwrap()["text"],
        "2\n4\n6\n8\n"
    );
}

#[test]
fn numeric_scalar_equality_includes_logicals_complex_sparse_and_nonfinite() {
    let code = r#"
        switch true, case {0, 1}, disp(1), end
        switch 2+3i, case 2-3i, disp(2), case 2+3i, disp(3), end
        switch NaN, case NaN, disp(4), otherwise, disp(5), end
        switch -Inf, case {-Inf, Inf}, disp(6), end
        switch sparse(0), case single(0), disp(7), end
        switch 3, case sparse(3), disp(8), end
    "#;
    assert_eq!(
        Session::default().run(code).unwrap()["text"],
        "1\n3\n5\n6\n7\n8\n"
    );
}

#[test]
fn nested_switch_uses_index_end_and_propagates_loop_and_function_control() {
    let code = r#"
        disp(route067(1))
        disp(route067(0))
        function y=route067(flag)
            y=0;
            seq=[1 2 3 4 5];
            for k=seq
                if flag
                    switch k
                        case seq(1), continue
                        case seq(end-1), break
                        otherwise
                            switch k
                                case 2, y=20;
                                otherwise, y=y+k;
                            end
                    end
                else
                    switch k
                        case 1
                            y=-1;
                            return
                    end
                end
            end
            y=y+100;
        end
    "#;
    assert_eq!(Session::default().run(code).unwrap()["text"], "123\n-1\n");
}

#[test]
fn scalar_objects_dispatch_eq_with_the_case_as_left_operand() {
    let class = r#"
        classdef Label067
            properties
                Value = 0
            end
            methods
                function yes=eq(a,b)
                    disp(a.Value)
                    yes=a.Value==b.Value;
                end
            end
        end
    "#;
    let files = BTreeMap::from([("Label067".into(), class.into())]);
    let code = r#"
        a=Label067(); b=Label067(); c=Label067();
        a.Value=3; b.Value=7; c.Value=7;
        switch c
            case a, disp(1)
            case b, disp(2)
            otherwise, disp(3)
        end
    "#;
    let result = Session::default().project(code, &files).unwrap();
    assert_eq!(result["text"], "3\n7\n2\n", "{result}");
}

#[test]
fn malformed_labels_and_executed_errors_rollback_the_session() {
    let mut session = Session::default();
    session.run("x=9;").unwrap();
    for code in [
        "case 3, x=1;",
        "otherwise, x=1;",
        "switch 2, x=1; case 2, x=2; end",
        "switch 2, case 2, x=1;",
        "switch 2, case 2, x=1; otherwise, otherwise, end",
        "switch 2, case 2, x=1; otherwise, case 1, end",
        "switch 2, case , x=1; end",
        "switch [1 2], case 1, x=1; end",
        "switch {1}, case 1, x=1; end",
        "switch 2, case [1 2], x=1; end",
        "switch 2, case {[1 2]}, x=1; end",
        "switch 2, case 2, break, end",
        "switch 2, case 2, x=1; assert(false); end",
    ] {
        assert!(session.run(code).is_err(), "{code}");
        assert_eq!(session.run("disp(x)").unwrap()["text"], "9\n");
    }
}
