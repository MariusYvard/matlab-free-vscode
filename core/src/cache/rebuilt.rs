use crate::{matrix::Matrix, Session};

fn get(s: &Session, name: &str) -> Matrix {
    s.vars[name].clone().matrix().unwrap()
}

fn identical(a: &Matrix, b: &Matrix) {
    assert_eq!((a.rows, a.cols), (b.rows, b.cols));
    for (x, y) in a.data.iter().zip(&b.data) {
        assert_eq!(x.re.to_bits(), y.re.to_bits());
        assert_eq!(x.im.to_bits(), y.im.to_bits());
    }
}

fn check(s: &Session) {
    let expected = get(s, "A").binary("*", get(s, "B")).unwrap();
    identical(&get(s, "C"), &expected);
    assert!(s.cache.column_panel.is_none() || s.cache.row_panel.is_none());
}

#[test]
fn reconstructed_operands_reuse_two_generations_and_keep_bitwise_results() {
    for side in ["A", "B"] {
        let mut s = Session::default();
        let mut pointers = vec![];
        for i in 1..=9 {
            let other = if side == "A" { "B" } else { "A" };
            let update = format!(
                "A=reshape(sin(1:12288),96,128); B=reshape(cos(1:10240),128,80);
                 {side}(1,1)={i}; {side}(11,7)=-{i}; {side}(73,51)={i}/11; C=A*B;"
            );
            s.run(&update).unwrap();
            check(&s);
            let ptrs = [get(&s, side).data.as_ptr(), get(&s, "C").data.as_ptr()];
            if i >= 7 {
                assert_eq!(ptrs, pointers[i - 3]);
            }
            pointers.push(ptrs);
            if i == 9 {
                let expected = crate::matrix::RowPanel::supported();
                assert_eq!(s.cache.row_panel.is_some(), expected && side == "A");
                assert_eq!(s.cache.column_panel.is_some(), expected && side == "B");
                let saved = get(&s, side);
                s.run(&format!("keep={side}; {update}")).unwrap();
                check(&s);
                s.run(&format!("{other}(end)=8; {side}(end)=-9; C=A*B;"))
                    .unwrap();
                check(&s);
                assert!(s.cache.row_panel.is_none() && s.cache.column_panel.is_none());
                identical(&saved, &get(&s, "keep"));
            }
        }
    }
}

#[test]
fn sibling_outputs_restore_old_positions_and_recover_after_rollback() {
    let mut s = Session::default();
    s.run("X=reshape(sin(1:4096),64,64); Y=reshape(cos(1:4096),64,64);")
        .unwrap();
    let start = [get(&s, "X"), get(&s, "Y")];
    for side in ["A", "B", "A"] {
        for i in 1..=9 {
            let j = 64 - i;
            s.run(&format!(
                "A=X; B=Y; {side}({i},{j})={i}; {side}(64,64)=-{i}; C=A*B;"
            ))
            .unwrap();
            check(&s);
            let mut expected = start[usize::from(side == "B")].clone();
            expected.data[(j - 1) * 64 + i - 1] = crate::matrix::Z::from(i as f64);
            // Unary minus in the script negates both real and imaginary parts.
            expected.data[4095] = -crate::matrix::Z::from(i as f64);
            identical(&expected, &get(&s, side));
        }
        let before = get(&s, "C");
        assert!(s
            .run("A=X; B=Y; A(2)=8; B(3)=2; C=A*B; assert(false);")
            .is_err());
        identical(&before, &get(&s, "C"));
        s.run("C=A*B;").unwrap();
        check(&s);
    }
    identical(&start[0], &get(&s, "X"));
    identical(&start[1], &get(&s, "Y"));
}
