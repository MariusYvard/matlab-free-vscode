use super::*;

pub(super) fn transpose(v: &V, conjugate: bool) -> Result<V> {
    let mut dims = v.dims();
    let m = numeric(v)?;
    let (r, c) = (dims[0], dims[1]);
    let out = M::new(c, m.data.len() / c, |i, j| {
        let z = m.data[(j / r) * r * c + j % r + i * r];
        if conjugate {
            z.conj()
        } else {
            z
        }
    })?
    .typed(m.logical);
    dims.swap(0, 1);
    V::shaped(dims, out)
}

fn operand(v: &V, option: Option<&V>) -> Result<V> {
    match option.map(V::text).transpose()?.unwrap_or("none") {
        "none" => Ok(v.clone()),
        "transpose" => transpose(v, false),
        "ctranspose" => transpose(v, true),
        _ => Err("Transposition de page inconnue".into()),
    }
}

// Decode only the trailing coordinates. A singleton dimension always
// contributes zero to the input offset, even when other axes expand.
fn page(m: &M, dims: &[usize], out: &[usize], mut index: usize) -> M {
    let len = dims[0] * dims[1];
    if m.data.len() == len {
        return m.clone();
    }
    let mut base = 0;
    let mut stride = len;
    for (&d, &n) in dims[2..].iter().zip(&out[2..]) {
        if d != 1 {
            base += index % n * stride;
        }
        index /= n;
        stride *= d;
    }
    M {
        rows: dims[0],
        cols: dims[1],
        data: m.data[base..base + len].to_vec().into(),
        single: m.single,
        logical: m.logical,
    }
}

pub(super) fn multiply(args: &[V]) -> Result<V> {
    let (x, y) = if args.len() == 2 {
        (args[0].clone(), args[1].clone())
    } else {
        (
            operand(&args[0], Some(&args[1]))?,
            operand(&args[2], Some(&args[3]))?,
        )
    };
    let (a, b) = (numeric(&x)?, numeric(&y)?);
    let (mut da, mut db) = (x.dims(), y.dims());
    let rank = da.len().max(db.len());
    da.resize(rank, 1);
    db.resize(rank, 1);
    let (r, k, c) = if da[0] == 1 && da[1] == 1 {
        (db[0], 1, db[1])
    } else if db[0] == 1 && db[1] == 1 {
        (da[0], 1, da[1])
    } else if da[1] == db[0] {
        (da[0], da[1], db[1])
    } else {
        return Err("Dimensions matricielles incompatibles".into());
    };
    let mut dims = vec![r, c];
    for (&s, &t) in da[2..].iter().zip(&db[2..]) {
        if s != t && s != 1 && t != 1 {
            return Err("Dimensions de pages incompatibles".into());
        }
        dims.push(s.max(t));
    }
    let len = volume(&dims)?;
    check_work(len, k)?;
    if rank == 2 {
        return Ok(V::Num(a.clone().binary("*", b.clone())?));
    }
    let mut values = Vec::with_capacity(len);
    for j in 0..len / (r * c) {
        let block = page(a, &da, &dims, j).binary("*", page(b, &db, &dims, j))?;
        values.extend_from_slice(&block.data);
    }
    V::shaped(
        dims,
        M {
            rows: r,
            cols: len / r,
            single: false,
            logical: false,
            data: values.into(),
        },
    )
}
