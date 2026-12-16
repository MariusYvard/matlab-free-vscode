//! At most one dense operation and one transform per session, in addition
//! to the bounded SVD cache and two trigonometric vectors. Never cache source
//! or bindings.
use crate::{
    linalg::SpectrumCache,
    matrix::Matrix,
    value::{self, Data},
    Result,
};

#[derive(Default)]
pub(crate) struct Cache {
    pub singular: SpectrumCache,
    dense: Option<(String, Matrix, Matrix, Data)>,
    fft: Option<(bool, Matrix, Data)>,
    trig: [Trig; 2],
}

#[derive(Default)]
struct Trig {
    hint: Option<[u64; 3]>,
    entry: Option<(Matrix, Data)>,
}

pub(crate) fn same(a: &Matrix, b: &Matrix) -> bool {
    (a.rows, a.cols, a.logical) == (b.rows, b.cols, b.logical)
        && (std::ptr::eq(a.data.as_slice(), b.data.as_slice())
            || a.data
                .iter()
                .zip(&b.data)
                .all(|(x, y)| x.re.to_bits() == y.re.to_bits() && x.im.to_bits() == y.im.to_bits()))
}

impl Cache {
    pub fn trig(&mut self, name: &str, args: Vec<Data>) -> Result<Data> {
        if let [Data::Num(x)] = args.as_slice() {
            let n = x.data.len();
            if (256..=65536).contains(&n) && x.rows.min(x.cols) == 1 {
                let slot = &mut self.trig[usize::from(name == "cos")];
                // This hint controls admission only. Avoid a COW copy for
                // changing grids. Every hit requires exact equality.
                let hint = [1, n / 2, n - 1].map(|i| x.data[i].re.to_bits());
                if slot.hint.replace(hint) == Some(hint) {
                    if let Some((old, result)) = &slot.entry {
                        if same(x, old) {
                            return Ok(result.clone());
                        }
                    }
                    let input = x.clone();
                    let result = value::call(name, args)?;
                    slot.entry = Some((input, result.clone()));
                    return Ok(result);
                }
            }
        }
        value::call(name, args)
    }

    pub fn binary(&mut self, a: Data, op: &str, b: Data) -> Result<Data> {
        if matches!(op, "*" | "^" | "\\") {
            if let (Data::Num(x), Data::Num(y)) = (&a, &b) {
                let width = if op == "^" { x.cols } else { y.cols };
                if x.rows.min(x.cols) >= 16
                    && (op != "*" || y.cols >= 8)
                    && x.data.len() + y.data.len() + x.rows.max(x.cols) * width <= 3 * 65536
                {
                    if let Some((kind, left, right, result)) = &self.dense {
                        if kind == op && same(x, left) && same(y, right) {
                            return Ok(result.clone());
                        }
                    }
                    let pair = (x.clone(), y.clone());
                    let result = a.binary(op, b)?;
                    self.dense = Some((op.to_owned(), pair.0, pair.1, result.clone()));
                    return Ok(result);
                }
            }
        }
        a.binary(op, b)
    }

    pub fn transform(&mut self, name: &str, args: Vec<Data>) -> Result<Data> {
        if let [Data::Num(x)] = args.as_slice() {
            // Temporary operands can be transformed in place. Keep that path.
            if (256..=65536).contains(&x.data.len()) && x.data.shared() {
                let inverse = name == "ifft";
                if let Some((old_inverse, old, result)) = &self.fft {
                    if inverse == *old_inverse && same(old, x) {
                        return Ok(result.clone());
                    }
                }
                let input = x.clone();
                let result = value::call(name, args)?;
                self.fft = Some((inverse, input, result.clone()));
                return Ok(result);
            }
        }
        value::call(name, args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_zero_and_shape_are_part_of_the_key() {
        let m = Matrix::new(1, 2, |_, _| 0.0).unwrap();
        let mut n = m.clone();
        assert!(same(&m, &n));
        n.data[1].im = -0.;
        assert!(!same(&m, &n));
        n.data[1].im = 0.;
        n.rows = 2;
        n.cols = 1;
        assert!(!same(&m, &n));
    }
}
