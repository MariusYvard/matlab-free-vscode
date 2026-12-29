use super::{Data as V, Matrix, Result};
use std::f64::consts::FRAC_PI_2;

// Arithmetic-geometric mean with the weighted differences for E(m).
fn elliptic(m: f64, tol: f64) -> Result<(f64, f64)> {
    if !(0.0..=1.0).contains(&m) {
        return Err("ellipke attend 0 ≤ M ≤ 1".into());
    }
    if m == 1.0 {
        return Ok((f64::INFINITY, 1.0));
    }
    let (mut a, mut b, mut sum, mut weight) = (1.0, (1.0 - m).sqrt(), m * 0.5, 1.0);
    for _ in 0..32 {
        let c = (a - b) * 0.5;
        (a, b) = ((a + b) * 0.5, (a * b).sqrt());
        let delta = weight * c * c;
        sum += delta;
        if delta <= tol.min(f64::EPSILON) {
            break;
        }
        weight *= 2.0;
    }
    let k = FRAC_PI_2 / a;
    Ok((k, k * (1.0 - sum)))
}
pub(crate) fn geometry(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if name != "ellipke" {
        return polygon(name, &args, nout);
    }
    if !(1..=2).contains(&args.len()) || !(1..=2).contains(&nout) {
        return Err("ellipke(M,tol) attend une ou deux sorties".into());
    }
    let tol = if args.len() == 2 {
        args.pop().unwrap().number()?
    } else {
        f64::EPSILON
    };
    if !tol.is_finite() || tol <= 0.0 {
        return Err("Tolérance positive finie attendue".into());
    }
    let input = args.remove(0);
    let shape = input.dims();
    let mut k = match input {
        V::Num(m) | V::Tensor(_, m) if !m.logical && !m.complex() => m,
        _ => return Err("Tableau réel attendu".into()),
    };
    let mut e = if nout == 2 {
        Some(Matrix::new(k.rows, k.cols, |_, _| 0.0)?)
    } else {
        None
    };
    for (i, z) in k.data.iter_mut().enumerate() {
        let (first, second) = elliptic(z.re, tol)?;
        *z = first.into();
        if let Some(ref mut out) = e {
            out.data[i] = second.into()
        }
    }
    let mut outputs = vec![V::shaped(shape.clone(), k)?];
    if let Some(e) = e {
        outputs.push(V::shaped(shape, e)?)
    }
    Ok(outputs)
}

// One or more non-touching boundaries, separated by paired NaNs.
// Translate the origin to the first point to avoid cancellation on offset meshes.
type Point = (f64, f64);
fn sub(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}
fn cross(a: Point, b: Point) -> f64 {
    a.0 * b.1 - a.1 * b.0
}
fn side(a: Point, b: Point, p: Point) -> f64 {
    cross(sub(b, a), sub(p, a))
}
fn contains(a: Point, b: Point, p: Point) -> bool {
    p.0 >= a.0.min(b.0) && p.0 <= a.0.max(b.0) && p.1 >= a.1.min(b.1) && p.1 <= a.1.max(b.1)
}
fn intersects(a: Point, b: Point, c: Point, d: Point) -> bool {
    let (r, s, t, u) = (side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b));
    (r == 0.0 && contains(a, b, c))
        || (s == 0.0 && contains(a, b, d))
        || (t == 0.0 && contains(c, d, a))
        || (u == 0.0 && contains(c, d, b))
        || ((r > 0.0 && s < 0.0 || r < 0.0 && s > 0.0)
            && (t > 0.0 && u < 0.0 || t < 0.0 && u > 0.0))
}
fn coords(args: &[V], separators: bool) -> Result<(Vec<Point>, usize)> {
    let (points, rows): (Vec<Point>, _) = match args {
        [V::Num(m)] if m.cols == 2 && !m.complex() => (
            (0..m.rows)
                .map(|i| (m.get(i, 0).re, m.get(i, 1).re))
                .collect(),
            m.rows,
        ),
        [V::Num(x), V::Num(y)]
            if !x.complex()
                && !y.complex()
                && (x.rows == 1 || x.cols == 1)
                && x.rows == y.rows
                && x.cols == y.cols =>
        {
            (
                x.data
                    .iter()
                    .zip(y.data.iter())
                    .map(|(a, b)| (a.re, b.re))
                    .collect(),
                x.rows,
            )
        }
        _ => return Err("Deux vecteurs réels de même forme ou une matrice N × 2 attendus".into()),
    };
    if rows == 0 || points.is_empty() {
        return Err("Coordonnées non vides attendues".into());
    }
    if points.iter().any(|(x, y)| {
        !(separators && x.is_nan() && y.is_nan())
            && (!x.is_finite() || !y.is_finite() || x.abs() > 1e90 || y.abs() > 1e90)
    }) {
        return Err("Coordonnées finies de module ≤ 1e90 attendues".into());
    }
    Ok((points, rows))
}
struct Ring {
    p: Vec<Point>,
    area: f64,
    length: f64,
    center: Point,
}
impl Ring {
    fn new(mut p: Vec<Point>) -> Result<Self> {
        if p.len() > 1 && p.first() == p.last() {
            p.pop();
        }
        let n = p.len();
        if !(3..=1024).contains(&n) {
            return Err("Contour de 3 à 1024 sommets attendu".into());
        }
        let origin = p[0];
        let (mut total, mut length, mut cx, mut cy) = (0.0, 0.0, 0.0, 0.0);
        for i in 0..n {
            let a = p[i];
            let b = p[(i + 1) % n];
            if side(a, b, p[(i + 2) % n]) == 0.0 {
                return Err("Sommets confondus ou colinéaires".into());
            }
            for j in i + 2..n {
                if (j + 1) % n != i && intersects(a, b, p[j], p[(j + 1) % n]) {
                    return Err("Contour auto-intersecté non pris en charge".into());
                }
            }
            let u = sub(a, origin);
            let v = sub(b, origin);
            let w = cross(u, v);
            total += w;
            cx += w * (u.0 + v.0);
            cy += w * (u.1 + v.1);
            length += (b.0 - a.0).hypot(b.1 - a.1);
        }
        let center = (origin.0 + cx / (3.0 * total), origin.1 + cy / (3.0 * total));
        if total == 0.0 || !center.0.is_finite() || !center.1.is_finite() {
            return Err("Contour dégénéré".into());
        }
        if total > 0.0 {
            p[1..].reverse()
        }
        Ok(Self {
            p,
            area: total.abs() * 0.5,
            length,
            center,
        })
    }
    fn locate(&self, p: Point) -> (bool, bool) {
        let mut inside = false;
        for (i, &a) in self.p.iter().enumerate() {
            let b = self.p[(i + 1) % self.p.len()];
            let d = side(a, b, p);
            if d == 0.0 && contains(a, b, p) {
                return (true, true);
            }
            if (a.1 > p.1) != (b.1 > p.1) && (d > 0.0) == (b.1 > a.1) {
                inside = !inside
            }
        }
        (inside, false)
    }
}
struct Shape {
    rings: Vec<Ring>,
    holes: usize,
    area: f64,
    length: f64,
    center: Point,
}
impl Shape {
    fn new(args: &[V]) -> Result<Self> {
        let (points, _) = coords(args, true)?;
        if points.len() > 2048 {
            return Err("Trop de sommets".into());
        }
        let mut rings = points
            .split(|p| p.0.is_nan())
            .map(|pts| Ring::new(pts.to_vec()))
            .collect::<Result<Vec<_>>>()?;
        let origin = rings[0].center;
        let (mut holes, mut area, mut length, mut cx, mut cy) = (0, 0.0, 0.0, 0.0, 0.0);
        for i in 0..rings.len() {
            let r = &rings[i];
            let mut hole = false;
            for (j, other) in rings.iter().enumerate() {
                if j == i {
                    continue;
                }
                if j < i {
                    for (k, &a) in r.p.iter().enumerate() {
                        let b = r.p[(k + 1) % r.p.len()];
                        if other
                            .p
                            .iter()
                            .enumerate()
                            .any(|(l, &c)| intersects(a, b, c, other.p[(l + 1) % other.p.len()]))
                        {
                            return Err("Contours en contact ou en intersection".into());
                        }
                    }
                }
                hole ^= other.locate(r.p[0]).0;
            }
            let w = if hole { -r.area } else { r.area };
            area += w;
            length += r.length;
            cx += w * (r.center.0 - origin.0);
            cy += w * (r.center.1 - origin.1);
            if hole {
                rings[i].p[1..].reverse();
                holes += 1;
            }
        }
        if area <= 0.0 {
            return Err("Aire non représentable".into());
        }
        Ok(Self {
            rings,
            area,
            length,
            holes,
            center: (origin.0 + cx / area, origin.1 + cy / area),
        })
    }
    fn points(&self, closed: bool) -> Vec<Point> {
        let mut v = vec![];
        for r in &self.rings {
            if !v.is_empty() {
                v.push((f64::NAN, f64::NAN))
            }
            v.extend_from_slice(&r.p);
            if closed {
                v.push(r.p[0])
            }
        }
        v
    }
    fn vertices(&self) -> Result<V> {
        let v = self.points(false);
        Ok(V::Num(Matrix::new(v.len(), 2, |i, j| {
            if j == 0 {
                v[i].0
            } else {
                v[i].1
            }
        })?))
    }
    fn object(&self) -> Result<V> {
        let fields = [
            ("Vertices".into(), self.vertices()?),
            (
                "NumRegions".into(),
                V::scalar((self.rings.len() - self.holes) as f64),
            ),
            ("NumHoles".into(), V::scalar(self.holes as f64)),
        ];
        Ok(V::Object("polyshape".into(), fields.into(), false))
    }
    fn locate(&self, p: Point) -> (bool, bool) {
        let mut inside = false;
        for r in &self.rings {
            let (hit, edge) = r.locate(p);
            if edge {
                return (true, true);
            }
            inside ^= hit;
        }
        (inside, false)
    }
}
fn polygon(name: &str, args: &[V], nout: usize) -> Result<Vec<V>> {
    let bad = || format!("Signature de {name} non prise en charge");
    if !(1..=2).contains(&nout) {
        return Err(bad());
    }
    if name == "polyshape" && nout == 1 {
        return Ok(vec![Shape::new(args)?.object()?]);
    }
    let [V::Object(class, fields, false), tail @ ..] = args else {
        return Err(bad());
    };
    if class != "polyshape" {
        return Err(bad());
    }
    let mut ring = Shape::new(std::slice::from_ref(
        fields.get("Vertices").ok_or_else(bad)?,
    ))?;
    let n: usize = ring.rings.iter().map(|r| r.p.len()).sum();
    let result = match (name, tail, nout) {
        ("area", [], 1) => V::scalar(ring.area),
        ("perimeter", [], 1) => V::scalar(ring.length),
        ("numsides", [], 1) => V::scalar(n as f64),
        ("numboundaries", [], 1) => V::scalar(ring.rings.len() as f64),
        ("centroid", [], _) => {
            return Ok([ring.center.0, ring.center.1]
                .into_iter()
                .take(nout)
                .map(V::scalar)
                .collect())
        }
        ("boundary" | "boundingbox", [], _) => {
            let points = ring.points(true);
            let n = points.len();
            return (0..nout)
                .map(|j| {
                    let val = |i: usize| if j == 0 { points[i].0 } else { points[i].1 };
                    if name == "boundary" {
                        return Matrix::new(n, 1, |i, _| val(i)).map(V::Num);
                    }
                    let lo = (0..n).map(val).fold(f64::INFINITY, f64::min);
                    let hi = (0..n).map(val).fold(f64::NEG_INFINITY, f64::max);
                    Matrix::new(1, 2, |_, k| [lo, hi][k]).map(V::Num)
                })
                .collect();
        }
        ("isinterior", _, _) => {
            let (q, _) = coords(tail, false)?;
            let rows = q.len();
            if q.len() > 16_777_216 / n {
                return Err("Trop de points pour ce contour".into());
            }
            let hits: Vec<_> = q.into_iter().map(|p| ring.locate(p)).collect();
            return (0..nout)
                .map(|j| {
                    Matrix::new(rows, hits.len() / rows, |r, c| {
                        let h = hits[c * rows + r];
                        f64::from(if j == 0 { h.0 } else { h.1 })
                    })
                    .map(|m| V::Num(m.typed(true)))
                })
                .collect();
        }
        ("translate" | "rotate", _, 1) => {
            let pair = |v: &V| -> Result<Point> {
                let V::Num(m) = v else { return Err(bad()) };
                if m.data.len() != 2 || m.complex() {
                    return Err(bad());
                }
                Ok((m.data[0].re, m.data[1].re))
            };
            let (angle, shift, center) = match (name, tail) {
                ("translate", [v]) => (0.0, pair(v)?, (0.0, 0.0)),
                ("translate", [x, y]) => {
                    (0.0, (x.clone().number()?, y.clone().number()?), (0.0, 0.0))
                }
                ("rotate", [a]) => (a.clone().number()?, (0.0, 0.0), (0.0, 0.0)),
                ("rotate", [a, v]) => (a.clone().number()?, (0.0, 0.0), pair(v)?),
                _ => return Err(bad()),
            };
            let (sin, cos) = angle.to_radians().sin_cos();
            for p in ring.rings.iter_mut().flat_map(|r| r.p.iter_mut()) {
                let (x, y) = sub(*p, center);
                *p = (
                    x * cos - y * sin + center.0 + shift.0,
                    x * sin + y * cos + center.1 + shift.1,
                )
            }
            Shape::new(&[ring.vertices()?])?.object()?
        }
        _ => return Err(bad()),
    };
    Ok(vec![result])
}

pub(super) fn inpolygon(args: &[V]) -> Result<V> {
    let x = super::construct::dense(&args[0])?;
    let y = super::construct::dense(&args[1])?;
    if x.complex() || y.complex() || x.rows != y.rows || x.cols != y.cols {
        return Err("Coordonnées réelles de même taille attendues".into());
    }
    let shape = Shape::new(&args[2..])?;
    let n = shape.rings.iter().map(|r| r.p.len()).sum::<usize>();
    if x.data.len() > 16_777_216 / n {
        return Err("Trop de points pour ce contour".into());
    }
    Ok(V::Num(
        Matrix::new(x.rows, x.cols, |r, c| {
            let p = (x.get(r, c).re, y.get(r, c).re);
            f64::from(p.0.is_finite() && p.1.is_finite() && shape.locate(p).0)
        })?
        .typed(true),
    ))
}
