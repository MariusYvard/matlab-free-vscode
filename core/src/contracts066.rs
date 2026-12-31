//! MATLAB R2025b references. Keep these out of production binaries and run
//! each expression in a fresh session to catch hidden state dependencies.
use super::{value::Data, Session};
use serde_json::Value;

type Case = (String, Vec<usize>, String, Vec<Value>, Vec<Value>);

#[test]
fn archived_matlab_numeric_contracts() {
    let raw = include_bytes!("../../test/parity/contracts066.json.gz");
    let cases: Vec<Case> = serde_json::from_reader(flate2::read::GzDecoder::new(&raw[..])).unwrap();
    assert_eq!(cases.len(), 6441);
    for case in cases {
        check(case);
    }
}

fn check((expr, dims, class, re, im): Case) {
    let mut session = Session::default();
    session
        .run(&format!("result066={expr};"))
        .unwrap_or_else(|e| panic!("{expr}: {e}"));
    let actual = session
        .vars
        .get("result066")
        .unwrap_or_else(|| panic!("{expr}"));
    assert_eq!(actual.dims(), dims, "{expr}");
    let ty = if im.is_empty() {
        class.clone()
    } else {
        format!("complex {class}")
    };
    assert_eq!(actual.kind(), ty, "{expr}");
    let values = match actual {
        Data::Num(m) | Data::Tensor(_, m) => m.data.as_slice(),
        Data::Empty | Data::EmptyRow | Data::Vacant(..) => &[],
        _ => panic!("{expr}"),
    };
    assert_eq!(values.len(), re.len(), "{expr}");
    let eps = match class.as_str() {
        "single" => 3e-6,
        "logical" => 0.,
        _ => 2e-11,
    };
    for (i, z) in values.iter().enumerate() {
        let check = |v: &Value, a: f64| {
            let b = v
                .as_f64()
                .unwrap_or_else(|| v.as_str().unwrap().parse().unwrap());
            assert!(
                a == b
                    || (a.is_nan() && b.is_nan())
                    || (a.is_finite() && b.is_finite() && (a - b).abs() <= eps * (0.1 + b.abs())),
                "{expr} [{i}] {a} versus {b}"
            );
        };
        check(&re[i], z.re);
        if !im.is_empty() {
            check(&im[i], z.im);
        }
    }
}

// Independent MATLAB R2025b run 52809439042, indexed by the one-based
// position in sweep066. Keep tolerances identical to the frozen corpus.
macro_rules! contract {
    ($name:ident, $id:literal) => {
        #[test]
        fn $name() {
            let mut cases: std::collections::BTreeMap<String, Case> =
                serde_json::from_str(include_str!("../../test/parity/contracts071.json")).unwrap();
            check(cases.remove($id).unwrap());
        }
    };
}

contract!(r4753_detrend, "4753");
contract!(r4812_mldivide, "4812");
contract!(r5172_detrend, "5172");
contract!(r6429_detrend, "6429");
contract!(r6848_detrend, "6848");
contract!(r7326_mldivide, "7326");
contract!(r8286_raylcdf, "8286");
contract!(r9838_mrdivide, "9838");
contract!(r9840_mldivide, "9840");
contract!(r12714_detrend, "12714");
contract!(r13133_detrend, "13133");
contract!(r13192_mldivide, "13192");
contract!(r13552_detrend, "13552");
contract!(r13733_raylcdf, "13733");
// Regressions found during the first R2025b run of this release (52932389371).
contract!(r11876_detrend, "11876");
contract!(r12295_detrend, "12295");
