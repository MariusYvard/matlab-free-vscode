//! Angular units, inverse trigonometry and Cartesian coordinate transforms.
use super::{Matrix, Z};
use crate::{arrays::volume, value::Data as V, Result};
use std::f64::consts::{FRAC_PI_2, PI};

// Reduce in degrees before converting. This keeps cardinal angles exact,
// even for large inputs and for small displacements near multiples of 90°.
fn sin_cos_deg(x: f64) -> (f64, f64) {
    let a = x % 360.;
    let quadrant = (a / 90.).round();
    let (s, c) = (a - 90. * quadrant).to_radians().sin_cos();
    match (quadrant as i32).rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

pub(crate) fn inverse_sine(z: Z) -> Z {
    if z.im != 0. {
        z.asin()
    } else if z.re.abs() > 1. {
        Z::new(FRAC_PI_2.copysign(z.re), -z.re.abs().acosh().copysign(z.re))
    } else {
        Z::from(z.re.asin())
    }
}

pub(crate) fn inverse_cosine(z: Z) -> Z {
    if z.im != 0. {
        z.acos()
    } else if z.re.abs() > 1. {
        Z::new(
            if z.re < 0. { PI } else { 0. },
            z.re.abs().acosh().copysign(z.re),
        )
    } else {
        Z::from(z.re.acos())
    }
}

fn inverse_tangent(z: Z) -> Z {
    if z.im != 0. {
        z.atan()
    } else {
        Z::from(z.re.atan())
    }
}

pub(crate) fn unary(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if args.len() != 1 || nout != 1 {
        return Err(format!("{name} attend une entrée et une sortie"));
    }
    let mut input = args.pop().unwrap();
    let m = match &mut input {
        V::Num(m) | V::Tensor(_, m) if !m.logical => m,
        V::Empty => return Ok(vec![input]),
        _ => return Err(format!("{name} attend un tableau numérique dense")),
    };
    let f: fn(Z) -> Z = match name {
        "deg2rad" => |z| z * (PI / 180.),
        "rad2deg" => |z| z * (180. / PI),
        "asin" => inverse_sine,
        "acos" => inverse_cosine,
        "atan" => inverse_tangent,
        "asind" => |z| inverse_sine(z) * (180. / PI),
        "acosd" => |z| inverse_cosine(z) * (180. / PI),
        "atand" => |z| inverse_tangent(z) * (180. / PI),
        "sind" => |z| {
            let (s, c) = sin_cos_deg(z.re);
            let b = z.im.to_radians();
            if b == 0. {
                Z::from(s)
            } else {
                Z::new(s * b.cosh(), c * b.sinh())
            }
        },
        "cosd" => |z| {
            let (s, c) = sin_cos_deg(z.re);
            let b = z.im.to_radians();
            if b == 0. {
                Z::from(c)
            } else {
                Z::new(c * b.cosh(), -s * b.sinh())
            }
        },
        "tand" => |z| {
            let (s, c) = sin_cos_deg(z.re);
            if z.im != 0. {
                (Z::new(z.re % 180., z.im) * (PI / 180.)).tan()
            } else if c == 0. {
                Z::from(f64::INFINITY.copysign(s))
            } else {
                Z::from(s / c)
            }
        },
        _ => unreachable!(),
    };
    for z in &mut m.data {
        *z = f(*z);
    }
    Ok(vec![input])
}

fn angle(y: f64, x: f64) -> f64 {
    // MATLAB defines the origin as zero even when x is negative zero.
    if y == 0. && x == 0. {
        0.
    } else {
        y.atan2(x)
    }
}

fn radius(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        f64::NAN
    } else {
        x.hypot(y)
    }
}

// All outputs share a single pass through the broadcast grid. A stride of zero
// repeats an input along a singleton axis without materialising a tiled array.
pub(crate) fn coordinates(name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    let valid = match name {
        "cart2pol" | "pol2cart" => (2..=3).contains(&args.len()) && nout <= args.len(),
        "cart2sph" | "sph2cart" => args.len() == 3 && nout <= 3,
        _ => args.len() == 2 && nout == 1,
    };
    if !valid || nout == 0 {
        return Err(format!(
            "Nombre d’entrées ou de sorties invalide pour {name}"
        ));
    }
    let mut dims = vec![1; 2];
    let mut strides = vec![[0usize; 3]; 2];
    let zero = [Z::default()];
    let mut single = false;
    let mut inputs: [&[Z]; 3] = [&zero; 3];
    for (i, input) in args.iter().enumerate() {
        let m = match input {
            V::Num(m) | V::Tensor(_, m)
                if !m.logical && (matches!(name, "hypot" | "pol2cart") || !m.complex()) =>
            {
                m
            }
            _ => return Err(format!("Type de coordonnées incompatible avec {name}")),
        };
        single |= m.single;
        inputs[i] = &m.data;
        let shape = input.dims();
        if shape.len() > dims.len() {
            dims.resize(shape.len(), 1);
            strides.resize(shape.len(), [0; 3]);
        }
        let mut stride = 1;
        for (axis, d) in shape.into_iter().enumerate() {
            if d != 1 {
                if dims[axis] != 1 && dims[axis] != d {
                    return Err(format!("Dimensions incompatibles pour {name}"));
                }
                dims[axis] = d;
                strides[axis][i] = stride;
                stride *= d;
            }
        }
    }
    let size = volume(&dims)?;
    let transform: fn(Z, Z, f64) -> [f64; 3] = match name {
        "atan2" => |y, x, _| [angle(y.re, x.re), 0., 0.],
        "atan2d" => |y, x, _| [angle(y.re, x.re).to_degrees(), 0., 0.],
        "hypot" => |a, b, _| [radius(radius(a.re, a.im), radius(b.re, b.im)), 0., 0.],
        "cart2pol" => |x, y, z| [angle(y.re, x.re), radius(x.re, y.re), z],
        "pol2cart" => |theta, r, z| {
            let (s, c) = theta.re.sin_cos();
            [r.re * c, r.re * s, z]
        },
        "cart2sph" => |x, y, z| {
            let r = radius(x.re, y.re);
            [angle(y.re, x.re), angle(z, r), radius(r, z)]
        },
        "sph2cart" => |azimuth, elevation, r| {
            let (s, c) = azimuth.re.sin_cos();
            let (se, ce) = elevation.re.sin_cos();
            [r * ce * c, r * ce * s, r * se]
        },
        _ => unreachable!(),
    };
    let mut outputs = (0..nout)
        .map(|_| Vec::with_capacity(size))
        .collect::<Vec<_>>();
    let mut offsets = [0; 3];
    let mut index = vec![0; dims.len()];
    for _ in 0..size {
        let a = inputs[0][offsets[0]];
        let b = inputs[1][offsets[1]];
        let c = inputs[2][offsets[2]];
        let values = if name == "pol2cart" && (a.im != 0. || b.im != 0. || c.im != 0.) {
            [b * a.cos(), b * a.sin(), c]
        } else {
            transform(a, b, c.re).map(Z::from)
        };
        for (out, val) in outputs.iter_mut().zip(values) {
            out.push(val);
        }
        for axis in 0..dims.len() {
            index[axis] += 1;
            if index[axis] < dims[axis] {
                for (offset, stride) in offsets.iter_mut().zip(strides[axis]) {
                    *offset += stride;
                }
                break;
            }
            index[axis] = 0;
            for (offset, stride) in offsets.iter_mut().zip(strides[axis]) {
                *offset -= (dims[axis] - 1) * stride;
            }
        }
    }
    outputs
        .into_iter()
        .map(|data| {
            V::shaped(
                dims.clone(),
                Matrix {
                    rows: dims[0],
                    cols: size / dims[0],
                    single: false,
                    logical: false,
                    data: data.into(),
                }
                .precision(single),
            )
        })
        .collect()
}
