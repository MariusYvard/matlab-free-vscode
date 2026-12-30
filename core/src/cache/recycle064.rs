use super::*;
use crate::{matrix::Z, Session};

fn matrix(s: &Session, name: &str) -> Matrix {
    s.vars[name].clone().matrix().unwrap()
}

fn bytes_retired(c: &Cache) -> usize {
    c.retired_inputs
        .iter()
        .chain(std::iter::once(&c.retired_product))
        .flatten()
        .map(|b| b.capacity() * size_of::<Z>())
        .sum()
}

fn check_product(s: &Session) {
    let a = matrix(s, "A");
    let b = matrix(s, "B");
    let fresh = a.binary("*", b).unwrap();
    // same() compares both IEEE components. A fresh product has no trace.
    assert!(same(&fresh, &matrix(s, "C")));
}

#[test]
fn row_panels_do_not_survive_rhs_changes_or_combined_edits() {
    let mut s = Session::default();
    s.run("A=reshape(sin(1:2048),64,32); B=reshape(cos(1:1024),32,32); C=A*B;")
        .unwrap();
    for edit in ["B(2)=7;", "B(end)=3; A(3)=-2;"] {
        for i in 1..=4 {
            s.run(&format!("A(1)={i}; C=A*B;")).unwrap();
            check_product(&s);
        }
        assert_eq!(
            s.cache.row_panel.is_some(),
            crate::matrix::RowPanel::supported()
        );
        s.run(&format!("{edit} C=A*B;")).unwrap();
        assert!(s.cache.row_panel.is_none());
        check_product(&s);
    }
    s.run("A(end)=5; C=A*B;").unwrap();
    check_product(&s);
}

#[test]
fn single_cell_edits_reuse_two_generations_and_keep_products_exact() {
    for (m, k, n) in [(32, 32, 32), (128, 128, 128), (384, 64, 32)] {
        let mut s = Session::default();
        s.run(&format!(
            "A=reshape(sin(1:{}),{m},{k}); B=reshape(cos(1:{}),{k},{n}); C=A*B;",
            m * k,
            k * n
        ))
        .unwrap();
        let pointers = |s: &Session| ["A", "B", "C"].map(|name| matrix(s, name).data.as_ptr());
        let mut generations = vec![pointers(&s)];
        for pass in 1..=7 {
            let a = matrix(&s, "A");
            let b = matrix(&s, "B");
            s.run(&format!(
                "A(1)={pass}; A(end)=-{pass}; B(1)=-{pass}; B(end)={pass}; C=A*B;"
            ))
            .unwrap();
            check_product(&s);
            let x = matrix(&s, "A");
            let y = matrix(&s, "B");
            assert_eq!(x.data.edits_since(&a.data).unwrap().len(), 2);
            assert_eq!(y.data.edits_since(&b.data).unwrap().len(), 2);
            for (panel, source) in [
                (s.cache.packed_left.as_ref().unwrap(), &x),
                (s.cache.packed_right.as_ref().unwrap(), &y),
            ] {
                assert_eq!(panel.shape(), (source.rows, source.cols));
                for (value, z) in panel.as_slice().iter().zip(&source.data) {
                    assert_eq!(value.to_bits(), z.re.to_bits());
                }
            }
            let current = pointers(&s);
            for (p, q) in current.iter().zip(generations.last().unwrap()) {
                assert_ne!(p, q);
            }
            if pass >= 2 {
                assert_eq!(current, generations[pass - 2]);
            }
            generations.push(current);
            assert!(bytes_retired(&s.cache) <= 1024 * 1024);
        }
    }
}

#[test]
fn rollback_after_product_refresh_keeps_aliases_and_drops_stale_hints() {
    let mut s = Session::default();
    s.run("A=reshape(1:1024,32,32); B=eye(32); C=A*B; savedA=A; savedB=B; savedC=C;")
        .unwrap();
    let before = ["A", "B", "C"].map(|id| matrix(&s, id));
    for cmd in [
        "A(1)=2; B(1)=3; C=A*B;",
        "A(1)=5; B(2)=7; C=A*B;",
        "A(1)=8; B(3)=4; C=A*B;",
    ] {
        s.run(cmd).unwrap();
        check_product(&s);
        for (old, id) in before.iter().zip(["savedA", "savedB", "savedC"]) {
            let saved = matrix(&s, id);
            assert_eq!(old.data.as_ptr(), saved.data.as_ptr());
            assert!(same(old, &saved));
        }
    }
    let previous = ["A", "B", "C"].map(|id| matrix(&s, id));
    assert!(s.run("A(1)=13; B(1)=99; C=A*B; B(0)=1;").is_err());
    for (old, id) in previous.iter().zip(["A", "B", "C"]) {
        assert_eq!(old.data.as_ptr(), matrix(&s, id).data.as_ptr());
    }
    s.run("C=A*B;").unwrap();
    check_product(&s);
    s.run("A(3)=7i; B(2)=11; C=A*B;").unwrap();
    check_product(&s);
    assert!(matrix(&s, "C").complex());
    assert_eq!(bytes_retired(&s.cache), 0);
}

#[test]
fn complex_fft_restarts_after_rollback_rebinding_and_dropped_output() {
    for n in [997, 1025, 4096] {
        let mut s = Session::default();
        s.run(&format!(
            "t=0:{}; x=sin(t/31)+1i*cos(t/17); y=fft(x); kept=y;",
            n - 1
        ))
        .unwrap();
        let kept = matrix(&s, "kept");
        let check = |s: &Session| {
            let fresh = crate::fourier::transform("fft", vec![s.vars["x"].clone()])
                .unwrap()
                .matrix()
                .unwrap();
            assert!(same(&fresh, &matrix(s, "y")));
            assert!(same(&kept, &matrix(s, "kept")));
        };
        for k in [1, 2, n, 17, 1] {
            s.run(&format!("x({k})={k}+2i; y=fft(x);")).unwrap();
            check(&s);
        }
        let stable = matrix(&s, "y");
        assert!(s.run("x(1)=900; y=fft(x); assert(false);").is_err());
        assert!(same(&stable, &matrix(&s, "y")));
        for code in [
            "x(end)=7; y=fft(x);",
            "clear y; x(1)=5; y=fft(x);",
            "x=cos(t/9)-2i*sin(t/7); y=fft(x);",
            "x([1 8 8])=[-1 2 3]; y=fft(x);",
            "x(3)=6; y=fft(x);",
        ] {
            s.run(code).unwrap();
            check(&s);
        }
    }
}

#[test]
fn odd_fft_inputs_recycle_without_changing_published_or_aliased_values() {
    for n in [997, 1025] {
        let mut s = Session::default();
        s.run(&format!("x=sin(1:{n}); answer=fft(x);")).unwrap();
        let mut ptrs = vec![matrix(&s, "x").data.as_ptr()];
        for pass in 1..=6 {
            s.run(&format!("x(1)={pass}; answer=fft(x);")).unwrap();
            let x = matrix(&s, "x");
            let expected = crate::fourier::transform("fft", vec![Data::Num(x.clone())])
                .unwrap()
                .matrix()
                .unwrap();
            assert!(same(&expected, &matrix(&s, "answer")));
            if pass >= 2 {
                assert_eq!(x.data.as_ptr(), ptrs[pass - 2]);
            }
            ptrs.push(x.data.as_ptr());
        }
        let x = matrix(&s, "x");
        let out = matrix(&s, "answer");
        assert!(s.run("x(1)=55; answer=fft(x); x(0)=1;").is_err());
        assert_eq!(x.data.as_ptr(), matrix(&s, "x").data.as_ptr());
        assert_eq!(out.data.as_ptr(), matrix(&s, "answer").data.as_ptr());
        s.run("keep=x; x(end)=3i; answer=fft(x);").unwrap();
        s.run("x(end)=4i; answer=fft(x);").unwrap();
        assert_eq!(matrix(&s, "keep").data.as_slice(), x.data.as_slice());
        assert!(!x.complex());
        assert_eq!(matrix(&s, "x").data[n - 1], Z::new(0., 4.));
    }
}

#[test]
fn rotating_rows_and_unrelated_generations_never_share_stale_values() {
    for m in [128, 384, 512] {
        let mut s = Session::default();
        s.run(&format!(
            "A=reshape(sin(1:{}),{m},64); B=reshape(cos(1:2048),64,32); C=A*B;",
            m * 64
        ))
        .unwrap();
        for n in 1..=16 {
            let at = 1 + (n * 61) % m;
            let edit = match n {
                5 => "A(1:65)=A(1:65);",
                7 => "B(11)=-0.0;",
                9 => "A=reshape(cos(1:numel(A)),size(A,1),64);",
                11 => "prior=C;",
                _ => "",
            };
            s.run(&format!(
                "{edit} A({at},64)={n}; A(1)=-{n}; A(end)={n}; C=A*B;"
            ))
            .unwrap();
            check_product(&s);
            if n == 12 {
                let published = matrix(&s, "C");
                assert!(s.run("A(2)=7; C=A*B; assert(false);").is_err());
                assert!(same(&matrix(&s, "C"), &published));
            }
        }
    }
}

#[test]
fn large_dense_generations_recycle_through_last_u16_offset() {
    for n in [192, 256] {
        let mut s = Session::default();
        s.run(&format!(
            "A=reshape(sin(1:{}),{n},{n}); B=reshape(cos(1:{}),{n},{n}); C=A*B;",
            n * n,
            n * n
        ))
        .unwrap();
        let pointers = |s: &Session| ["A", "B", "C"].map(|id| matrix(s, id).data.as_ptr());
        let mut generations = vec![pointers(&s)];
        for i in 1..=4 {
            s.run(&format!("A(end)={i}; C=A*B;")).unwrap();
            let current = pointers(&s);
            if i >= 2 {
                assert_eq!(current, generations[i - 2]);
            }
            generations.push(current);
        }
        check_product(&s);
        for i in 1..=3 {
            s.run(&format!("A(1)={i}; B(end)=-{i}; C=A*B;")).unwrap();
        }
        assert_eq!(bytes_retired(&s.cache), 3 * n * n * size_of::<Z>());
        check_product(&s);
        s.run("saved=C;").unwrap();
        assert!(s.run("A(end)=0; C=A*B; assert(false);").is_err());
        s.run("A(2)=7; C=A*B; A(2)=8; C=A*B;").unwrap();
        check_product(&s);
        assert!(!same(&matrix(&s, "C"), &matrix(&s, "saved")));
    }
}
