//! Column-major MATLAB transforms. Contiguous lanes use RustFFT's batched API.
use crate::{
    arrays::volume,
    matrix::{count, Matrix, Z},
    value::Data,
    Result,
};
use rustfft::{Fft, FftPlanner};
use std::{cell::RefCell, sync::Arc};

struct Plan {
    fft: Arc<dyn Fft<f64>>,
    inverse: bool,
    scratch: Vec<Z>,
}

impl Plan {
    fn new(n: usize, inverse: bool) -> Self {
        let mut planner = FftPlanner::<f64>::new();
        let fft = if inverse {
            planner.plan_fft_inverse(n)
        } else {
            planner.plan_fft_forward(n)
        };
        let scratch = vec![Z::default(); fft.get_inplace_scratch_len()];
        Self {
            fft,
            inverse,
            scratch,
        }
    }

    fn run(&mut self, data: &mut [Z]) {
        self.fft.process_with_scratch(data, &mut self.scratch);
    }

    fn batch(&mut self, data: &mut [Z]) {
        // Never split a lane. Independent groups share the read-only plan.
        #[cfg(not(target_arch = "wasm32"))]
        if data.len() >= 131072 && data.len() / self.fft.len() >= 4 {
            let workers = std::thread::available_parallelism()
                .map_or(1, usize::from)
                .min(4);
            if workers > 1 {
                let n = self.fft.len();
                let chunk = (data.len() / n).div_ceil(workers) * n;
                std::thread::scope(|scope| {
                    let mut groups = data.chunks_mut(chunk);
                    let first = groups.next().unwrap();
                    for group in groups {
                        let plan = self.fft.clone();
                        scope.spawn(move || {
                            let mut scratch = vec![Z::default(); plan.get_inplace_scratch_len()];
                            plan.process_with_scratch(group, &mut scratch);
                        });
                    }
                    self.run(first);
                });
                return;
            }
        }
        self.run(data);
    }
}

thread_local! {
    static PLANS: RefCell<Vec<Plan>> = const { RefCell::new(Vec::new()) };
}

fn with_plan(n: usize, inverse: bool, f: impl FnOnce(&mut Plan)) {
    // Limit both count and transform size. Unusual large plans die with the call.
    if n > 32768 {
        return f(&mut Plan::new(n, inverse));
    }
    PLANS.with_borrow_mut(|plans| {
        if let Some(i) = plans
            .iter()
            .position(|p| p.fft.len() == n && p.inverse == inverse)
        {
            let hit = plans.remove(i);
            plans.push(hit);
        } else {
            if plans.len() == 4 {
                plans.remove(0);
            }
            plans.push(Plan::new(n, inverse));
        }
        f(plans.last_mut().unwrap());
    })
}

fn axis(data: &mut [Z], stride: usize, n: usize, inverse: bool) {
    if n == 1 {
        return;
    }
    with_plan(n, inverse, |plan| {
        if stride == 1 {
            plan.batch(data);
        } else {
            let mut lane = vec![Z::default(); n];
            for page in data.chunks_exact_mut(stride * n) {
                for j in 0..stride {
                    for (dst, src) in lane.iter_mut().zip(page[j..].iter().step_by(stride)) {
                        *dst = *src;
                    }
                    plan.run(&mut lane);
                    for (dst, src) in page[j..].iter_mut().step_by(stride).zip(&lane) {
                        *dst = *src;
                    }
                }
            }
        }
    });
    if inverse {
        for z in data {
            *z /= n as f64;
        }
    }
}

fn resize(m: &mut Matrix, dims: &mut [usize], axis: usize, n: usize) -> Result<()> {
    let old = dims[axis];
    if old == n {
        return Ok(());
    }
    dims[axis] = n;
    let size = volume(dims)?;
    let stride: usize = dims[..axis].iter().product();
    let mut out = vec![Z::default(); size];
    let len = stride * n.min(old);
    for (dst, src) in out
        .chunks_exact_mut(stride * n)
        .zip(m.data.chunks_exact(stride * old))
    {
        dst[..len].copy_from_slice(&src[..len]);
    }
    m.data = out.into();
    Ok(())
}

pub fn transform(name: &str, mut args: Vec<Data>) -> Result<Data> {
    let mut dims = args[0].dims();
    let mut m = match args.remove(0) {
        Data::Num(m) | Data::Tensor(_, m) => m,
        _ => return Err("Tableau numérique attendu".into()),
    };
    let inverse = name.starts_with('i');
    let length = |i: usize| match &args[i] {
        Data::Num(m) => count(m.number()?),
        _ => Err("Longueur FFT scalaire attendue".into()),
    };
    let index = |i: usize| -> Result<usize> {
        let dim = length(i)?;
        if dim > 16 {
            return Err("Dimension FFT limitée à 16".into());
        }
        Ok(dim - 1)
    };
    if matches!(name, "fftshift" | "ifftshift") && args.len() <= 1 {
        let only = if args.is_empty() {
            None
        } else {
            Some(index(0)?)
        };
        let mut stride = 1;
        for (i, &n) in dims.iter().enumerate() {
            if n > 1 && only.is_none_or(|d| d == i) {
                let shift = if inverse { n / 2 } else { n.div_ceil(2) };
                for page in m.data.chunks_exact_mut(stride * n) {
                    page.rotate_left(shift * stride);
                }
            }
            stride *= n;
        }
        return Data::shaped(dims, m);
    }
    let mut target = dims.clone();
    let axes = match name {
        "fft" | "ifft" if args.len() <= 2 => {
            let d = if args.len() == 2 {
                index(1)?
            } else {
                dims.iter().position(|&n| n > 1).unwrap_or(0)
            };
            if d >= dims.len() {
                dims.resize(d + 1, 1);
                target.resize(d + 1, 1);
            }
            if !args.is_empty() && !matches!(args[0], Data::Empty) {
                target[d] = length(0)?;
            }
            d..d + 1
        }
        "fft2" | "ifft2" if matches!(args.len(), 0 | 2) => {
            if !args.is_empty() {
                target[0] = length(0)?;
                target[1] = length(1)?;
            }
            0..2
        }
        "fftn" | "ifftn" if args.len() <= 1 => {
            if let Some(arg) = args.pop() {
                let shape = arg.matrix()?;
                if shape.rows.min(shape.cols) != 1 || shape.data.len() != dims.len() {
                    return Err("Une longueur FFT par dimension attendue".into());
                }
                target = shape
                    .real_data()?
                    .into_iter()
                    .map(count)
                    .collect::<Result<_>>()?;
            }
            0..dims.len()
        }
        _ => return Err(format!("Signature incorrecte pour {name}")),
    };
    volume(&target)?;
    // Shrink before padding to keep intermediate tensors within the element cap.
    for shrink in [true, false] {
        for d in axes.clone() {
            if (target[d] < dims[d]) == shrink {
                resize(&mut m, &mut dims, d, target[d])?;
            }
        }
    }
    for d in axes {
        axis(&mut m.data, dims[..d].iter().product(), dims[d], inverse);
    }
    Data::shaped(dims, m.typed(false))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_cache_and_native_parallel_batch() {
        PLANS.with_borrow_mut(Vec::clear);
        let mut data: Vec<_> = (0..131072)
            .map(|i| Z::new((i % 13) as f64, (i % 31) as f64))
            .collect();
        let original = data.clone();
        axis(&mut data, 1, 1024, false);
        for (src, dst) in original
            .as_chunks::<1024>()
            .0
            .iter()
            .zip(data.as_chunks::<1024>().0)
        {
            assert!((dst[0] - src.iter().sum::<Z>()).norm() < 1e-8);
        }
        axis(&mut data, 1, 1024, true);
        assert!(data
            .iter()
            .zip(original)
            .all(|(a, b)| (*a - b).norm() < 1e-10));
        for n in [5, 7, 9, 13, 16, 5, 16] {
            axis(&mut vec![Z::default(); n], 1, n, false);
        }
        PLANS.with_borrow(|p| assert_eq!(p.len(), 4));
    }
    #[test]
    fn nd_axes_resize_and_inverse() {
        let v = Data::shaped(
            vec![2, 3, 4],
            Matrix::new(2, 12, |i, j| (i + 2 * j) as f64).unwrap(),
        )
        .unwrap();
        let f = transform("fftn", vec![v.clone()]).unwrap();
        let Data::Tensor(d, m) = transform("ifftn", vec![f]).unwrap() else {
            panic!()
        };
        assert_eq!(d, [2, 3, 4]);
        for (j, a) in m.data.iter().enumerate() {
            assert!((*a - Z::from(j as f64)).norm() < 1e-10);
        }
        let Data::Tensor(shape, out) =
            transform("fft", vec![v.clone(), Data::Empty, Data::scalar(3.)]).unwrap()
        else {
            panic!()
        };
        assert_eq!(shape, d);
        assert_eq!(out.data[0], Z::from(36.));
        assert!(transform("fftn", vec![v.clone(), Data::scalar(2.)]).is_err());
        assert!(transform("fft", vec![v, Data::scalar(1e6), Data::scalar(3.)]).is_err());
    }
}
