//! MATLAB dimension order and inverse normalization around RustFFT.
use crate::{
    matrix::{count, Matrix, MAX, Z},
    Result,
};
use rustfft::FftPlanner;

fn axis(m: Matrix, dim: usize, len: Option<usize>, inverse: bool) -> Result<Matrix> {
    if dim == 2 {
        return axis(m.transpose()?, 1, len, inverse)?.transpose();
    }
    if dim != 1 {
        return Err("Dimension FFT attendue : 1 ou 2".into());
    }
    let n = len.unwrap_or(m.rows);
    if n > MAX / m.cols {
        return Err("FFT trop grande".into());
    }
    let mut out = Matrix::new(n, m.cols, |r, c| {
        if r < m.rows {
            m.get(r, c)
        } else {
            Z::default()
        }
    })?;
    let mut planner = FftPlanner::<f64>::new();
    let plan = if inverse {
        planner.plan_fft_inverse(n)
    } else {
        planner.plan_fft_forward(n)
    };
    let mut scratch = vec![Z::default(); plan.get_inplace_scratch_len()];
    for column in out.data.chunks_exact_mut(n) {
        plan.process_with_scratch(column, &mut scratch);
        if inverse {
            for z in column {
                *z /= n as f64
            }
        }
    }
    Ok(out)
}

pub fn transform(name: &str, m: Matrix, args: &[Matrix]) -> Result<Matrix> {
    let inverse = name.starts_with('i');
    let arg = |i: usize| args[i].number().and_then(count);
    match name {
        "fft" | "ifft" if args.len() <= 2 => {
            let dim = if args.len() == 2 {
                arg(1)?
            } else if m.rows == 1 && m.cols != 1 {
                2
            } else {
                1
            };
            let n = if args.is_empty() || args[0].data.is_empty() {
                None
            } else {
                Some(arg(0)?)
            };
            axis(m, dim, n, inverse)
        }
        "fft2" | "ifft2" if matches!(args.len(), 0 | 2) => {
            let (r, c) = if args.is_empty() {
                (m.rows, m.cols)
            } else {
                (arg(0)?, arg(1)?)
            };
            if r > MAX / c {
                return Err("FFT 2D trop grande".into());
            }
            axis(axis(m, 1, Some(r), inverse)?, 2, Some(c), inverse)
        }
        "fftshift" | "ifftshift" if args.len() <= 1 => {
            let dim = if args.is_empty() { 0 } else { arg(0)? };
            if dim > 2 {
                return Err("Dimension FFT attendue : 1 ou 2".into());
            }
            let shift = |n: usize| if inverse { n / 2 } else { n.div_ceil(2) };
            let dr = if dim == 2 { 0 } else { shift(m.rows) };
            let dc = if dim == 1 { 0 } else { shift(m.cols) };
            Matrix::new(m.rows, m.cols, |r, c| {
                m.get((r + dr) % m.rows, (c + dc) % m.cols)
            })
            .map(|out| out.typed(m.logical))
        }
        _ => Err(format!("Signature incorrecte pour {name}")),
    }
}
