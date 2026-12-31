//! Fixed-width operations. Keep words unsigned until final sign extension.
//! Double inputs use the MATLAB default unsigned word, without labelling
//! an inexact f64 buffer as an int64 or uint64 array.
use super::{Data as V, IntegerKind as Kind, Matrix, Result};

fn integer(v: &V) -> Option<Kind> {
    if let V::Integer(k, _) = v {
        Some(*k)
    } else {
        None
    }
}
fn signed(x: u64, width: u32) -> i64 {
    ((x << (64 - width)) as i64) >> (64 - width)
}

pub(super) fn call(name: &str, mut args: Vec<V>) -> Result<V> {
    let pair = matches!(name, "bitand" | "bitor" | "bitxor");
    let count = if name == "bitcmp" { 1 } else { 2 };
    let assumed = if args.len() > count && matches!(args.last(), Some(V::Text(_))) {
        Some(
            Kind::from_name(args.pop().unwrap().text()?)
                .ok_or("Classe 8, 16 ou 32 bits attendue")?,
        )
    } else {
        None
    };
    if args.len() != count && !(name == "bitset" && args.len() == 3) {
        return Err("Nombre d’arguments binaires incorrect".into());
    }
    let kind = integer(&args[0]).or_else(|| if pair { integer(&args[1]) } else { None });
    let logical = pair && args.iter().all(|v| v.kind() == "logical");
    if kind.is_some() && assumed.is_some() && assumed != kind {
        return Err("Classe implicite incompatible".into());
    }
    let word = kind.or(assumed);
    let width = word.map_or(64, |k| 8 * k.width() as u32);
    let sign = matches!(word, Some(Kind::I8 | Kind::I16 | Kind::I32));
    let mask = u64::MAX >> (64 - width);
    let mut dims = vec![1, 1];
    let mut values = Vec::new();
    for (i, arg) in args.into_iter().enumerate() {
        let data = i == 0 || pair;
        if data && integer(&arg).is_some_and(|k| Some(k) != kind) {
            return Err("Classes entières incompatibles".into());
        }
        if pair && kind.is_some() && integer(&arg).is_none() && arg.shape() != (1, 1) {
            return Err("Seul un double scalaire peut accompagner un tableau entier".into());
        }
        let d = arg.dims();
        dims.resize(dims.len().max(d.len()), 1);
        for (a, &b) in dims.iter_mut().zip(&d) {
            if *a == 1 {
                *a = b
            } else if b != 1 && b != *a {
                return Err("Dimensions incompatibles".into());
            }
        }
        let mut words = vec![];
        match super::integer::unwrap(arg) {
            V::Num(m) | V::Tensor(_, m)
                if !m.complex() && (!data || logical || (!m.single && !m.logical)) =>
            {
                words.reserve(m.data.len());
                for z in m.data.iter() {
                    let x = z.re;
                    let limit = 2f64.powi((width - u32::from(sign)) as i32);
                    let valid = if data {
                        x >= if sign { -limit } else { 0. } && x < limit
                    } else if name == "bitshift" {
                        x.abs() <= i32::MAX as f64
                    } else if i == 1 {
                        x >= 1. && x <= width as f64
                    } else {
                        x == 0. || x == 1.
                    };
                    if !valid || x.fract() != 0. {
                        return Err("Entier ou position de bit hors plage".into());
                    }
                    let bits = if x < 0. { x as i64 as u64 } else { x as u64 };
                    words.push(if data { bits & mask } else { bits });
                }
            }
            v if v.is_vacant() && (v.kind() == "double" || logical) => {}
            _ => return Err("Tableau réel entier ou double attendu".into()),
        }
        values.push((d, words));
    }
    if !pair && values.iter().any(|(d, x)| x.len() != 1 && d != &dims) {
        return Err("Tableaux de même taille ou scalaires attendus".into());
    }
    let out = if dims.contains(&0) {
        V::vacant_nd(dims, if logical { "logical" } else { "double" })?
    } else {
        let n = crate::arrays::volume(&dims)?;
        let m = Matrix::new(n, 1, |j, _| {
            let read = |i: usize| {
                let (d, x) = &values[i];
                if x.len() == 1 {
                    return x[0];
                }
                if x.len() == n {
                    return x[j];
                }
                let (mut rem, mut idx, mut stride) = (j, 0, 1);
                for (&a, &b) in dims.iter().zip(d) {
                    if b != 1 {
                        idx += stride * (rem % a)
                    }
                    stride *= b;
                    rem /= a;
                }
                x[idx]
            };
            let a = read(0);
            let b = if count == 1 { 0 } else { read(1) };
            let y = match name {
                "bitand" => a & b,
                "bitor" => a | b,
                "bitxor" => a ^ b,
                "bitcmp" => !a,
                "bitget" => (a >> (b - 1)) & 1,
                "bitset" => {
                    if values.len() == 3 && read(2) == 0 {
                        a & !(1 << (b - 1))
                    } else {
                        a | (1 << (b - 1))
                    }
                }
                "bitshift" => {
                    let shift = b as i64;
                    if shift >= 0 {
                        a.checked_shl(shift as u32).unwrap_or(0)
                    } else if sign {
                        (signed(a, width) >> (-shift).min(63)) as u64
                    } else {
                        a.checked_shr((-shift) as u32).unwrap_or(0)
                    }
                }
                _ => unreachable!(),
            } & mask;
            if sign {
                signed(y, width) as f64
            } else {
                y as f64
            }
        })?;
        V::shaped(dims, m.typed(logical))?
    };
    if let Some(k) = kind {
        k.wrap(out)
    } else {
        Ok(out)
    }
}
