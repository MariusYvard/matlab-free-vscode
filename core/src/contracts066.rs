//! MATLAB R2025b references. Keep these out of production binaries and run
//! each expression in a fresh session to catch hidden state dependencies.
use super::{value::Data, Session};
use serde_json::Value;

#[test]
fn archived_matlab_numeric_contracts() {
    type Case = (String, Vec<usize>, String, Vec<Value>, Vec<Value>);
    let raw = include_bytes!("../../test/parity/contracts066.json.gz");
    let cases: Vec<Case> = serde_json::from_reader(flate2::read::GzDecoder::new(&raw[..])).unwrap();
    assert_eq!(cases.len(), 6441);
    for (expr, dims, class, re, im) in cases {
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
                        || (a.is_finite()
                            && b.is_finite()
                            && (a - b).abs() <= eps * (0.1 + b.abs())),
                    "{expr} [{i}] {a} versus {b}"
                );
            };
            check(&re[i], z.re);
            if !im.is_empty() {
                check(&im[i], z.im);
            }
        }
    }
}
