//! Structured matrices and column-major replication.
use super::{Data as V, Matrix as M, Result, Z};
use crate::matrix::{count, MAX};
pub(super) fn dense(v: &V) -> Result<&M> {
    match v {
        V::Num(m) => Ok(m),
        _ => Err("Matrice dense attendue".into()),
    }
}
pub(super) fn vector(v: &V) -> Result<&M> {
    let x = dense(v)?;
    if x.rows.min(x.cols) != 1 {
        return Err("Vecteur attendu".into());
    }
    Ok(x)
}
fn choose(n: usize, k: usize) -> f64 {
    (1..=k.min(n - k)).fold(1., |y, i| y * (n + 1 - i) as f64 / i as f64)
}
fn magic(n: usize, i: usize, j: usize) -> usize {
    if n % 2 == 1 {
        return n * ((i + j + 1 + n / 2) % n) + (i + 2 * j + 1) % n + 1;
    }
    if n.is_multiple_of(4) {
        let t = i * n + j + 1;
        return if i % 4 == j % 4 || i % 4 + j % 4 == 3 {
            n * n + 1 - t
        } else {
            t
        };
    }
    let h = n / 2;
    let k = h / 2;
    let (r, c) = (i % h, j % h);
    let swap = if j < h {
        if r == k {
            (1..=k).contains(&c)
        } else {
            c < k
        }
    } else {
        c > h - k
    };
    let band = match ((i >= h) ^ swap, j >= h) {
        (false, false) => 0,
        (false, true) => 2,
        (true, false) => 3,
        (true, true) => 1,
    };
    magic(h, r, c) + band * h * h
}
fn square(name: &str, args: &[V]) -> Result<V> {
    let n = count(args[0].clone().number()?)?;
    let single = match args.get(1).map(V::text).transpose()?.unwrap_or("double") {
        "single" => true,
        "double" => false,
        _ => return Err("Type single ou double attendu".into()),
    };
    if (name == "hadamard" && !n.is_power_of_two())
        || (name == "invhilb" && n > 40)
        || (name == "magic" && n == 2)
    {
        return Err("Ordre non pris en charge pour cette matrice".into());
    }
    let m = M::new(n, n, |i, j| match name {
        "hadamard" => {
            if (i & j).count_ones().is_multiple_of(2) {
                1.
            } else {
                -1.
            }
        }
        "wilkinson" => {
            if i == j {
                (i as f64 - 0.5 * (n - 1) as f64).abs()
            } else {
                f64::from(i.abs_diff(j) == 1)
            }
        }
        "invhilb" => {
            let sign = if (i + j).is_multiple_of(2) { 1. } else { -1. };
            sign * (i + j + 1) as f64
                * choose(n + i, n - 1 - j)
                * choose(n + j, n - 1 - i)
                * choose(i + j, i).powi(2)
        }
        _ => magic(n, i, j) as f64,
    })?;
    Ok(V::Num(m.precision(single)))
}
fn repeated(name: &str, args: &[V]) -> Result<V> {
    let m = match &args[0] {
        V::Num(m) | V::Tensor(_, m) => m,
        _ => return Err("Tableau dense attendu".into()),
    };
    let mut dims = args[0].dims();
    let mut factors = Vec::new();
    if name == "repmat" {
        for v in &args[1..] {
            let a = vector(v)?;
            if a.data.len() > 16 || a.data.len() > 1 && args.len() != 2 {
                return Err("Dimensions scalaires attendues".into());
            }
            for x in a.real_data()? {
                factors.push(vec![count(x)?])
            }
        }
        if factors.len() == 1 {
            factors.push(factors[0].clone())
        }
    } else {
        if args.len() == 2 && dims.len() == 2 && m.rows == 1 {
            factors.push(vec![1])
        }
        for v in &args[1..] {
            let sizes = vector(v)?
                .real_data()?
                .into_iter()
                .map(|x| if x == 0. { Ok(0) } else { count(x) })
                .collect::<Result<Vec<_>>>()?;
            factors.push(sizes)
        }
        if args.len() == 2 && (dims.len() != 2 || m.rows.min(m.cols) != 1) {
            return Err("Un nombre de répétitions par dimension attendu".into());
        }
    }
    if factors.len() > 16 {
        return Err("Seize axes au plus".into());
    }
    dims.resize(dims.len().max(factors.len()), 1);
    let mut indices = Vec::new();
    let mut out = Vec::new();
    let mut total = 1;
    for (axis, &d) in dims.iter().enumerate() {
        let f = factors.get(axis).map_or(&[1][..], Vec::as_slice);
        if f.len() != 1 && f.len() != d {
            return Err("Nombre de répétitions incompatible".into());
        }
        let size = if f.len() == 1 {
            d.checked_mul(f[0]).ok_or("Trop de répétitions")?
        } else {
            f.iter()
                .copied()
                .try_fold(0usize, usize::checked_add)
                .ok_or("Trop de répétitions")?
        };
        if size == 0 || size > MAX / total {
            return Err("Répétition vide ou trop grande".into());
        }
        total *= size;
        out.push(size);
        let mut map = Vec::with_capacity(size);
        if name == "repmat" {
            map.extend((0..size).map(|k| k % d))
        } else {
            for i in 0..d {
                map.extend(std::iter::repeat_n(i, f[i % f.len()]))
            }
        }
        indices.push(map);
    }
    let data = M::new(total, 1, |mut k, _| {
        let (mut src, mut stride) = (0, 1);
        for (map, &d) in indices.iter().zip(&dims) {
            src += map[k % map.len()] * stride;
            k /= map.len();
            stride *= d
        }
        m.data[src]
    })?
    .typed(m.logical);
    V::shaped(out, data)
}
pub(super) fn evaluate(name: &str, args: &[V]) -> Result<V> {
    if matches!(name, "hadamard" | "magic" | "wilkinson" | "invhilb") {
        return square(name, args);
    }
    if matches!(name, "repelem" | "repmat") {
        return repeated(name, args);
    }
    match (name, &args[0]) {
        ("isdiag" | "issymmetric" | "ishermitian", V::Empty | V::Tensor(..)) if args.len() == 1 => {
            return Ok(V::boolean(matches!(args[0], V::Empty)))
        }
        ("trace", V::Empty) => return Ok(V::scalar(0.)),
        ("hankel" | "vander", V::Empty) if args.len() == 1 => return Ok(V::Empty),
        _ => (),
    }
    let a = match (name, &args[0]) {
        ("vander" | "hankel" | "toeplitz", V::Tensor(_, m)) => m,
        _ => dense(&args[0])?,
    };
    if name == "toeplitz" && a.logical {
        return Err("Données numériques attendues".into());
    }
    if name == "trace" && a.rows != a.cols {
        return Err("Matrice carrée attendue".into());
    }
    let n = a.data.len();
    let out = match name {
        "kron" => {
            let b = dense(&args[1])?;
            if n > MAX / b.data.len() {
                return Err("Produit de Kronecker trop grand".into());
            }
            M::new(a.rows * b.rows, a.cols * b.cols, |i, j| {
                a.get(i / b.rows, j / b.cols) * b.get(i % b.rows, j % b.cols)
            })?
        }
        "blkdiag" => {
            let blocks = args.iter().map(dense).collect::<Result<Vec<_>>>()?;
            let r = blocks.iter().map(|m| m.rows).sum();
            let c = blocks.iter().map(|m| m.cols).sum();
            let mut out = M::new(r, c, |_, _| 0.)?;
            let (mut row, mut col) = (0, 0);
            let dst = out.data.as_mut_slice();
            for m in blocks {
                for source in m.data.chunks_exact(m.rows) {
                    let start = col * r + row;
                    dst[start..start + m.rows].copy_from_slice(source);
                    col += 1;
                }
                row += m.rows;
            }
            out
        }
        "isdiag" => {
            return Ok(V::boolean(
                a.data
                    .iter()
                    .enumerate()
                    .all(|(k, z)| k % a.rows == k / a.rows || *z == Z::default()),
            ))
        }
        "trace" => {
            return Ok(V::scalar(
                (0..a.rows.min(a.cols)).map(|k| a.get(k, k)).sum::<Z>(),
            ))
        }
        "issymmetric" | "ishermitian" => {
            let skew = match args.get(1).map(V::text).transpose()?.unwrap_or("nonskew") {
                "skew" => true,
                "nonskew" => false,
                _ => return Err("Option de symétrie inconnue".into()),
            };
            return Ok(V::boolean(
                a.rows == a.cols
                    && a.data.iter().enumerate().all(|(k, z)| {
                        let y = a.get(k / a.rows, k % a.rows);
                        let y = if name == "ishermitian" { y.conj() } else { y };
                        *z == if skew { -y } else { y }
                    }),
            ));
        }
        _ => {
            if name == "compan" {
                vector(&args[0])?;
            }
            let x = &a.data;
            match name {
                "vander" => M::new(n, n, |i, j| {
                    if j == n - 1 {
                        Z::from(1.)
                    } else if x[i].im == 0. {
                        Z::from(x[i].re.powi((n - 1 - j) as i32))
                    } else {
                        x[i].powu((n - 1 - j) as u32)
                    }
                })?,
                "compan" => {
                    if n == 1 && x[0] != Z::default() {
                        return V::vacant(
                            0,
                            0,
                            if a.logical {
                                "logical"
                            } else if a.single {
                                "single"
                            } else {
                                "double"
                            },
                        );
                    }
                    if n < 2 {
                        return Err("Polynôme non constant attendu".into());
                    }
                    // A zero leading coefficient still determines the order.
                    // Real IEEE division yields signed infinities or NaN.
                    M::new(n - 1, n - 1, |i, j| {
                        if i == 0 {
                            if a.logical {
                                x[j + 1]
                            } else if x[j + 1].im == 0. && x[0].im == 0. {
                                Z::from(-x[j + 1].re / x[0].re)
                            } else {
                                -x[j + 1] / x[0]
                            }
                        } else {
                            Z::from(f64::from(i == j + 1))
                        }
                    })?
                }
                _ => {
                    let y = args.get(1).map(vector).transpose()?;
                    let width = y.map_or(n, |b| b.data.len());
                    M::new(n, width, |i, j| {
                        if name == "hankel" {
                            if i + j < n {
                                x[i + j]
                            } else {
                                y.map_or(Z::default(), |b| b.data[i + j - n + 1])
                            }
                        } else if i >= j {
                            if i == j || y.is_some() {
                                x[i - j]
                            } else {
                                x[i - j].conj()
                            }
                        } else {
                            y.map_or_else(|| x[j - i], |b| b.data[j - i])
                        }
                    })?
                }
            }
        }
    };
    let logical = matches!(name, "blkdiag" | "hankel" | "compan")
        && args
            .iter()
            .all(|x| matches!(x,V::Num(m)|V::Tensor(_,m) if m.logical));
    Ok(V::Num(out.typed(logical)))
}
