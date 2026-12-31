//! Column-major MATLAB transforms. Contiguous lanes use RustFFT's batched API.
use crate::{
    arrays::volume,
    matrix::{count, Matrix, Z},
    value::Data,
    Result,
};
mod cosine;
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "wasm32",
    target_arch = "aarch64"
))]
mod incremental;
mod kernel;
mod lanes;
#[cfg(any(test, target_arch = "aarch64", target_arch = "wasm32"))]
mod stages;
#[cfg(target_arch = "x86_64")]
pub(crate) use incremental::Stages;
use kernel::{packed, Plan};
#[cfg(any(target_arch = "aarch64", target_arch = "wasm32"))]
pub(crate) use stages::Stages;
use std::cell::RefCell;

impl Plan {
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
        if let Some(last) = plans.last_mut() {
            if last.fft.len() == n && last.inverse == inverse {
                return f(last);
            }
        }
        // The RefCell borrow serializes plan use on this thread. Only the
        // active plan needs mutable staging space. RustFFT permits arbitrary
        // scratch contents and we completely overwrite each gathered lane.
        // Keep twiddles and scratch requirements with their original plans.
        let (scratch, lane) = plans
            .last_mut()
            .map(|p| (std::mem::take(&mut p.scratch), std::mem::take(&mut p.lane)))
            .unwrap_or_default();
        if let Some(i) = plans
            .iter()
            .position(|p| p.fft.len() == n && p.inverse == inverse)
        {
            let hit = plans.remove(i);
            plans.push(hit);
        } else {
            // Alternating three forward/inverse pairs thrashed the old
            // four-entry LRU. A small plan uses one slot, a large one two.
            // At most eight plans, four large, and 4*32768 points in total.
            let cost = |len| if len <= 4096 { 1 } else { 2 };
            let mut used = cost(n) + plans.iter().map(|p| cost(p.fft.len())).sum::<usize>();
            while used > 8 {
                used -= cost(plans.remove(0).fft.len());
            }
            plans.push(Plan::new(n, inverse));
        }
        let active = plans.last_mut().unwrap();
        active.scratch = scratch;
        active.lane = lane;
        f(active);
    })
}

fn real_fft(data: &mut [Z], mirror: bool) {
    let half = data.len() / 2;
    for j in 0..half {
        data[j] = Z::new(data[j * 2].re, data[j * 2 + 1].re);
    }
    if mirror && data.len() >= 4096 {
        return with_plan(half, false, |plan| kernel::finish_real_fused(plan, data));
    }
    let (positive, negative) = data.split_at_mut(half);
    with_plan(half, false, |plan| negative[0] = packed(plan, positive));
    if mirror {
        for (dst, src) in negative[1..].iter_mut().zip(positive[1..].iter().rev()) {
            *dst = src.conj();
        }
    }
}

// Pack directly into the destination. Reuse one plan across all contiguous lanes.
fn real_columns(src: &[Z], n: usize) -> Vec<Z> {
    let mut dst = Vec::with_capacity(src.len());
    with_plan(n / 2, false, |plan| {
        for lane in src.chunks_exact(n) {
            let base = dst.len();
            dst.extend(
                lane.as_chunks::<2>()
                    .0
                    .iter()
                    .map(|[a, b]| Z::new(a.re, b.re)),
            );
            let nyquist = packed(plan, &mut dst[base..]);
            dst.push(nyquist);
            // Reserve the entire lane up front, then mirror contiguous slices.
            dst.resize(base + n, Z::default());
            let (left, right) = dst[base..].split_at_mut(n / 2);
            for (to, from) in right[1..].iter_mut().zip(left[1..].iter().rev()) {
                *to = from.conj();
            }
        }
    });
    dst
}

// Welch needs only the independent bins. Reuse plans and scratch across
// frames, including odd lengths where a packed transform is not applicable.
pub(crate) fn power_spectrum(x: &[f64], w: &[f64], stride: usize, n: usize) -> Vec<f64> {
    let mut buffer = vec![Z::default(); n];
    let mut power = vec![0.; n / 2 + 1];
    let packed = n >= 64 && n.is_multiple_of(2);
    for frame in x.windows(w.len()).step_by(stride) {
        for ((z, &v), &weight) in buffer.iter_mut().zip(frame).zip(w) {
            *z = Z::from(v * weight)
        }
        buffer[w.len()..].fill(Z::default());
        if packed {
            real_fft(&mut buffer, false)
        } else {
            with_plan(n, false, |p| p.run(&mut buffer))
        }
        for (sum, z) in power.iter_mut().zip(&buffer) {
            *sum += z.norm_sqr()
        }
    }
    power
}

// Multiplication by a power-of-two reciprocal is exact as a scale
// factor, including the final rounding for subnormal components. Other
// lengths keep division to preserve per-component IEEE results.
fn normalize_inverse(data: &mut [Z], n: usize) {
    if n.is_power_of_two() {
        let scale = 1. / n as f64;
        for v in data {
            *v *= scale;
        }
    } else {
        for v in data {
            *v /= n as f64;
        }
    }
}

pub(crate) fn axis(data: &mut [Z], stride: usize, n: usize, inverse: bool) {
    if n == 1 {
        return;
    }
    with_plan(n, inverse, |plan| {
        if stride == 1 {
            plan.batch(data);
        } else {
            plan.prepare_inplace();
            // The lane is overwritten in full before every invocation.
            // Reuse it for strided transforms on the same thread.
            // Gather neighbouring rows together. Each complete group
            // reuses the same cache lines and one RustFFT batch call.
            // Bound additional storage to 3 * 4096 complex numbers.
            let grouped = n <= 4096 && stride >= 4;
            let len = if grouped { 4 * n } else { n };
            if plan.lane.len() < len {
                plan.lane.resize(len, Z::default());
            }
            let lane = &mut plan.lane[..len];
            for page in data.chunks_exact_mut(stride * n) {
                let end = if grouped { stride / 4 * 4 } else { 0 };
                for j in (0..end).step_by(4) {
                    lanes::gather(&page[j..], stride, lane);
                    plan.fft.process_with_scratch(lane, &mut plan.scratch);
                    // Normalize while the compact lanes are hot, before
                    // scattering them into a potentially much larger page.
                    if inverse {
                        normalize_inverse(lane, n);
                    }
                    lanes::scatter(lane, &mut page[j..], stride);
                }
                for j in end..stride {
                    let single = &mut lane[..n];
                    for (dst, src) in single.iter_mut().zip(page[j..].iter().step_by(stride)) {
                        *dst = *src;
                    }
                    plan.fft.process_with_scratch(single, &mut plan.scratch);
                    for (dst, src) in page[j..].iter_mut().step_by(stride).zip(single.iter()) {
                        *dst = if inverse { *src / n as f64 } else { *src };
                    }
                }
            }
        }
    });
    if inverse && stride == 1 {
        normalize_inverse(data, n);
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

// Form the analytic signal column by column. A row vector remains a row.
// The discrete Hilbert impulse response is odd. Pair opposite samples
// before multiplication to cancel common offsets, and skip the structurally
// zero even lags of even-length channels. A short lane uses at most 15 pairs
// per output. Longer signals keep the O(n log n) transform.
fn paired_quadrature(samples: &[f64], out: &mut [Z]) -> bool {
    let n = samples.len();
    if !(3..=32).contains(&n)
        || !samples
            .iter()
            .all(|x| x.is_finite() && x.abs() < f64::MAX / 128.)
    {
        return false;
    }
    let peak = samples.iter().map(|x| x.abs()).fold(0., f64::max);
    if peak * f64::EPSILON < 1e-10 {
        return false;
    }
    let mut kernel = [0.; 15];
    let taps = &mut kernel[..(n - 1) / 2];
    let scale = 1. / n as f64;
    for (j, tap) in taps.iter_mut().enumerate() {
        let lag = j + 1;
        let angle = std::f64::consts::PI * lag as f64 * scale;
        *tap = if n.is_multiple_of(2) {
            if lag.is_multiple_of(2) {
                0.
            } else {
                2. * scale / angle.tan()
            }
        } else if lag.is_multiple_of(2) {
            -scale * (angle * 0.5).tan()
        } else {
            scale / (angle * 0.5).tan()
        };
    }
    for (i, z) in out.iter_mut().enumerate() {
        let mut sum = 0_f64;
        let mut correction = 0.;
        for (j, &tap) in taps.iter().enumerate() {
            if tap == 0. {
                continue;
            }
            let lag = j + 1;
            let v = tap * (samples[(i + n - lag) % n] - samples[(i + lag) % n]);
            let t = sum + v;
            correction += if sum.abs() >= v.abs() {
                (sum - t) + v
            } else {
                (v - t) + sum
            };
            sum = t;
        }
        *z = Z::new(samples[i], sum + correction);
    }
    true
}

pub fn hilbert(mut args: Vec<Data>) -> Result<Data> {
    let input = args.remove(0);
    let mut dims = input.dims();
    let mut m = match input {
        Data::Num(m) | Data::Tensor(_, m) => m.typed(false),
        _ => return Err("hilbert attend un tableau numérique dense".into()),
    };
    // Only the real component generates an analytic signal. Preserve the
    // input's aliases and all independent pages, including singleton axes.
    if m.complex() {
        for sample in m.data.as_mut_slice() {
            sample.im = 0.;
        }
    }
    let row = dims.len() == 2 && dims[0] == 1;
    if row {
        dims.swap(0, 1)
    }
    let n = if let Some(arg) = args.pop() {
        count(arg.number()?)?
    } else {
        dims[0]
    };
    resize(&mut m, &mut dims, 0, n)?;
    // Constant channels have only a DC component. Avoid introducing a
    // spurious imaginary component solely from FFT round-off.
    if m.data
        .chunks_exact(n)
        .all(|lane| lane[0].is_finite() && lane[1..].iter().all(|v| *v == lane[0]))
    {
        if row {
            dims.swap(0, 1)
        }
        return Data::shaped(dims, m);
    }
    // The real part is the (resized) real input, exactly. Preserve it
    // across the two transforms so that small samples next to a large
    // transient do not acquire absolute error proportional to that peak.
    let original: Vec<_> = m.data.iter().map(|z| z.re).collect();
    if n <= 32 && original.iter().any(|x| x.abs() * f64::EPSILON >= 1e-10) {
        for (column, samples) in m.data.chunks_exact_mut(n).zip(original.chunks_exact(n)) {
            if paired_quadrature(samples, column) {
                continue;
            }
            analytic_columns(column, samples, n);
        }
    } else {
        analytic_columns(&mut m.data, &original, n);
    }
    if row {
        dims.swap(0, 1);
    }
    Data::shaped(dims, m)
}

fn analytic_columns(data: &mut [Z], original: &[f64], n: usize) {
    // A missing sample contaminates its whole analytic signal. Mark both
    // components before the transform so a mixed Inf/NaN lane cannot retain
    // an infinite quadrature component through a radix-specific shortcut.
    if n > 1 {
        for column in data.chunks_exact_mut(n) {
            if column.iter().any(|z| !z.re.is_finite())
                && (column.iter().any(|z| z.re.is_nan())
                    || (column.iter().any(|z| z.re == f64::INFINITY)
                        && column.iter().any(|z| z.re == f64::NEG_INFINITY)))
            {
                column.fill(Z::new(f64::NAN, f64::NAN));
            }
        }
    }
    axis(data, 1, n, false);
    for column in data.chunks_exact_mut(n) {
        for z in &mut column[1..n.div_ceil(2)] {
            *z *= 2.;
        }
        column[n / 2 + 1..].fill(Z::default());
    }
    axis(data, 1, n, true);
    for (column, samples) in data.chunks_exact_mut(n).zip(original.chunks_exact(n)) {
        if samples.iter().all(|x| x.is_finite()) {
            for (z, &x) in column.iter_mut().zip(samples) {
                z.re = x;
            }
        }
    }
}

fn mirror_spectrum(data: &mut [Z], stride: usize, n: usize) {
    for page in data.chunks_exact_mut(stride * n) {
        for j in 0..stride {
            page[j].im = 0.;
            if n.is_multiple_of(2) {
                page[(n / 2) * stride + j].im = 0.;
            }
            for k in 1..n.div_ceil(2) {
                page[(n - k) * stride + j] = page[k * stride + j].conj();
            }
        }
    }
}

// Conjugation reverses the complete frequency tuple in one operation.
// Choose the positive half of the first non-DC, non-Nyquist coordinate
// in column-major order. Self-conjugate bins have no imaginary component.
// For ifft2 every extra dimension indexes independent pages.
fn mirror_nd(data: &mut [Z], shape: &[usize]) {
    let size = shape.iter().product();
    for page in data.chunks_exact_mut(size) {
        for i in 0..size {
            let mut index = i;
            let mut stride = 1;
            let mut partner = 0;
            let mut positive = None;
            for &n in shape {
                let k = index % n;
                let opposite = if k == 0 { 0 } else { n - k };
                if positive.is_none() && k != opposite {
                    positive = Some(k < opposite);
                }
                partner += stride * opposite;
                stride *= n;
                index /= n;
            }
            match positive {
                Some(true) => page[partner] = page[i].conj(),
                Some(false) => {}
                None => page[i].im = 0.,
            }
        }
    }
}

// RustFFT writes all output bins. The calling thread reuses its scratch
// even when alternating real, complex and inverse transforms.
fn shared_odd(src: &[Z], n: usize, inverse: bool) -> Vec<Z> {
    let mut out = vec![Z::default(); src.len()];
    with_plan(n, inverse, |plan| plan.read_into(src, &mut out));
    if inverse {
        for z in &mut out {
            *z /= n as f64;
        }
    }
    out
}

// A shared 2-D vector has no padding, stride or dimension list to build.
// Reuse only a uniquely owned, bounded output from an earlier transform.
// On even real vectors the packed real path retains its own arithmetic.
pub(crate) fn vector(input: &Matrix, inverse: bool, spare: Option<Matrix>) -> Option<Matrix> {
    vector_using(input, inverse, spare, |src, dst| {
        with_plan(src.len(), inverse, |plan| plan.read_into(src, dst))
    })
}

fn vector_using(
    input: &Matrix,
    inverse: bool,
    spare: Option<Matrix>,
    immutable_fft: impl FnOnce(&[Z], &mut [Z]),
) -> Option<Matrix> {
    let n = input.data.len();
    if input.rows.min(input.cols) != 1 || !(256..=32768).contains(&n) {
        return None;
    }
    // A nonzero imaginary sample proves the signal is complex. Check
    // just the first pair before attempting to write a packed real lane.
    // A zero pair is never enough to infer that a signal is real.
    let direct_even =
        !inverse && n.is_multiple_of(2) && input.data[0].im == 0. && input.data[1].im == 0.;
    // At 512 points copying a complex vector already moves 8 KiB.
    // The power-of-two plans can take immutable input directly, including
    // NEON. Medium odd vectors can also bypass the NEON input copy.
    let immutable = (n.is_power_of_two()
        && (n >= 1024 || (cfg!(target_arch = "x86_64") && n >= 512)))
        || kernel::immutable_odd(n, inverse);
    let fresh_large = spare.is_none() && n >= 1024;
    let mut copied = false;
    let mut out = match spare {
        Some(mut m) if (n..=32768).contains(&m.data.capacity()) && !m.data.shared() => {
            // Shrink or extend within an existing allocation only. A
            // longer output must overwrite every bin before being exposed.
            m.data.resize(n, Z::default());
            m
        }
        // Without a spare, pack directly into a growing vector as before.
        _ if direct_even && !fresh_large && !input.complex() => return None,
        // Other odd NEON and some mixed-radix plans need mutable
        // inputs. A new lane can start as a copy instead of being zeroed
        // and then immediately overwritten.
        _ if !immutable && !direct_even => {
            copied = true;
            Matrix {
                rows: input.rows,
                cols: input.cols,
                single: false,
                logical: false,
                data: input.data.to_vec().into(),
            }
        }
        _ => Matrix {
            rows: input.rows,
            cols: input.cols,
            single: false,
            logical: false,
            data: vec![Z::default(); n].into(),
        },
    };
    out.rows = input.rows;
    out.cols = input.cols;
    out.logical = false;
    // Detach and invalidate metadata exactly once, including a rejected
    // pack followed by a complex transform or an inverse scaling pass.
    let dst = out.data.as_mut_slice();
    // A large variable signal used to be classified before packing.
    // Fold that scan into the pack; a rejected partial write is private.
    if direct_even && n >= 1024 {
        let packed = if input.data.known_real() {
            kernel::pack_known_real(&input.data, &mut dst[..n / 2])
        } else {
            kernel::pack_real(&input.data, &mut dst[..n / 2])
        };
        if packed {
            with_plan(n / 2, false, |plan| kernel::finish_real_fused(plan, dst));
            return Some(out);
        }
        // A nonfinite real signal needs the ordinary transform. Complex
        // signals overwrite every bin through the plan below.
        if !input.complex() {
            return None;
        }
    } else if direct_even && !input.complex() {
        let (positive, negative) = dst.split_at_mut(n / 2);
        for (z, [a, b]) in positive.iter_mut().zip(input.data.as_chunks::<2>().0) {
            // Non-finite real inputs use the general complex plan.
            if !a.re.is_finite() || !b.re.is_finite() {
                return None;
            }
            *z = Z::new(a.re, b.re);
        }
        with_plan(n / 2, false, |plan| negative[0] = packed(plan, positive));
        for (dst, src) in negative[1..].iter_mut().zip(positive[1..].iter().rev()) {
            *dst = src.conj();
        }
        return Some(out);
    }
    if immutable {
        immutable_fft(&input.data, dst);
    } else {
        if !copied {
            dst.copy_from_slice(&input.data);
        }
        with_plan(n, inverse, |p| p.run(dst));
    }
    if inverse {
        normalize_inverse(dst, n);
    }
    Some(out)
}
// A shared input needs a new buffer. Gather the final layout directly,
// instead of detaching and rewriting all the pages once for every axis.
fn shifted_copy(src: &[Z], dims: &[usize], only: Option<usize>, inverse: bool) -> Vec<Z> {
    fn gather(src: &[Z], shape: &[usize], inverse: bool, out: &mut Vec<Z>) {
        let (&n, lower) = shape.split_last().expect("nonempty dimensions");
        let stride = src.len() / n;
        let pivot = if inverse { n / 2 } else { n.div_ceil(2) } * stride;
        for part in [&src[pivot..], &src[..pivot]] {
            if lower.is_empty() || stride == 1 {
                out.extend_from_slice(part);
            } else {
                for page in part.chunks_exact(stride) {
                    gather(page, lower, inverse, out);
                }
            }
        }
    }
    let mut dst = Vec::with_capacity(src.len());
    if let Some(d) = only {
        let page_size = dims[..=d].iter().product();
        for page in src.chunks_exact(page_size) {
            gather(page, &dims[d..=d], inverse, &mut dst);
        }
    } else {
        gather(src, dims, inverse, &mut dst);
    }
    dst
}

// Sample the periodic Fourier interpolant at a new spacing. Fold bins
// modulo the destination length so shorter grids need no oversampled array.
fn interpolate(mut m: Matrix, dims: Vec<usize>, d: usize, n: usize) -> Result<Data> {
    let size = volume(&dims)?;
    let stride: usize = dims[..d].iter().product();
    let target = dims[d];
    if n == target {
        return Data::shaped(dims, m.typed(false));
    }
    let real = !m.complex();
    axis(&mut m.data, stride, n, false);
    let mut dst = vec![Z::default(); size];
    for (input, output) in m
        .data
        .chunks_exact(n * stride)
        .zip(dst.chunks_exact_mut(target * stride))
    {
        for (k, row) in input.chunks_exact(stride).enumerate() {
            let pos = k % target;
            let neg = (target - (n - k) % target) % target;
            if 2 * k == n {
                // The old Nyquist coefficient represents both frequencies.
                for (j, z) in row.iter().enumerate() {
                    output[pos * stride + j] += *z * 0.5;
                    output[neg * stride + j] += *z * 0.5;
                }
            } else {
                let offset = if 2 * k < n { pos } else { neg } * stride;
                for (v, z) in output[offset..offset + stride].iter_mut().zip(row) {
                    *v += *z;
                }
            }
        }
    }
    axis(&mut dst, stride, target, true);
    let scale = target as f64 / n as f64;
    for z in &mut dst {
        *z *= scale;
        if real {
            z.im = 0.;
        }
    }
    m.data = dst.into();
    Data::shaped(dims, m.typed(false))
}

pub fn transform(name: &str, mut args: Vec<Data>) -> Result<Data> {
    if matches!(name, "dftmtx" | "dctmtx") {
        let n = count(args.remove(0).number()?)?;
        let mut basis = Matrix::new(n, n, |i, j| usize::from(i == j) as f64)?;
        if name == "dftmtx" {
            axis(&mut basis.data, 1, n, false);
        } else {
            cosine::transform(&mut basis.data, 1, n, 2, true)?;
        }
        return Ok(Data::Num(basis));
    }
    let mut dims = args[0].dims();
    let mut m = match args.remove(0) {
        Data::Num(m) | Data::Tensor(_, m) => m,
        _ => return Err("Tableau numérique attendu".into()),
    };
    let inverse = name.starts_with('i');
    let cosine = matches!(name, "dct" | "idct" | "dct2" | "idct2");
    let mut kind = 2;
    if matches!(name, "dct" | "idct")
        && args.len() >= 2
        && args[args.len() - 2]
            .text()
            .is_ok_and(|s| s.eq_ignore_ascii_case("type"))
    {
        kind = count(args.pop().unwrap().number()?)?;
        args.pop();
        if kind > 4 {
            return Err("Type de DCT attendu entre 1 et 4".into());
        }
    }
    if matches!(name, "dct2" | "idct2") {
        if dims.len() != 2 {
            return Err("Matrice 2D attendue".into());
        }
        if args.len() == 1 {
            let shape = args.pop().unwrap().matrix()?.real_data()?;
            if shape.len() != 2 {
                return Err("Dimensions [m n] attendues".into());
            }
            args = shape.into_iter().map(Data::scalar).collect();
        }
    }
    let symmetric = if matches!(name, "ifft" | "ifft2" | "ifftn")
        && matches!(args.last(), Some(Data::Text(_) | Data::Strings(1, 1, _)))
    {
        match args.pop().unwrap().text()?.to_ascii_lowercase().as_str() {
            "symmetric" => true,
            "nonsymmetric" => false,
            _ => {
                return Err(format!(
                    "Option {name} attendue · symmetric ou nonsymmetric"
                ))
            }
        }
    } else {
        false
    };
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
        if m.data.shared() && only.is_none_or(|d| dims.get(d).is_some_and(|&n| n > 1)) {
            m.data = shifted_copy(&m.data, &dims, only, inverse).into();
            return Data::shaped(dims, m);
        }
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
        "fft" | "ifft" | "interpft" | "dct" | "idct" if args.len() <= 2 => {
            let d = if args.len() == 2 {
                index(1)?
            } else {
                dims.iter()
                    .position(|&n| n > 1)
                    .unwrap_or(usize::from(matches!(name, "fft" | "ifft")))
            };
            if d >= dims.len() {
                dims.resize(d + 1, 1);
                target.resize(d + 1, 1);
            }
            if name == "interpft" || (!args.is_empty() && !matches!(args[0], Data::Empty)) {
                target[d] = length(0)?;
            }
            if name == "interpft" {
                return interpolate(m, target, d, dims[d]);
            }
            d..d + 1
        }
        "fft2" | "ifft2" | "dct2" | "idct2" if matches!(args.len(), 0 | 2) => {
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
    if cosine {
        let kind = if inverse && matches!(kind, 2 | 3) {
            5 - kind
        } else {
            kind
        };
        let real = !m.complex();
        let row_output = axes.start == 0 && args.len() == 1 && dims.len() > 2 && dims[0] == 1;
        for d in axes {
            cosine::transform(&mut m.data, dims[..d].iter().product(), dims[d], kind, real)?;
        }
        // A one-point DCT along the leading axis returns the row of
        // retained samples in column-major order, even for paged inputs.
        if row_output {
            dims = vec![1, m.data.len()];
        }
        return Data::shaped(dims, m.typed(false));
    }
    if symmetric {
        if axes.len() == 1 {
            let d = axes.start;
            mirror_spectrum(&mut m.data, dims[..d].iter().product(), dims[d]);
        } else {
            mirror_nd(&mut m.data, &dims[axes.clone()]);
        }
    }
    for d in axes {
        let n = dims[d];
        // Match the shared-vector policy for individual odd lanes.
        // For small contiguous batches use a single read-only plan call.
        if (257..=32768).contains(&n)
            && n % 2 == 1
            && m.data.len() < 131072
            && (n != m.data.len() || kernel::immutable_odd(n, inverse))
            && dims[..d].iter().all(|&x| x == 1)
            && m.data.shared()
        {
            m.data = shared_odd(&m.data, n, inverse).into();
            continue;
        }
        if !inverse
            && dims[..d].iter().product::<usize>() == 1
            && (128..=65536).contains(&n)
            && n.is_multiple_of(2)
            // Native RustFFT can vectorize across contiguous lanes. The
            // packed half-length path remains faster for real WebAssembly batches.
            && (n==m.data.len() || cfg!(target_arch="wasm32"))
            && m.data.iter().all(|v| v.im == 0. && v.re.is_finite())
        {
            if m.data.shared() {
                m.data = real_columns(&m.data, n).into();
            } else {
                for lane in m.data.chunks_exact_mut(n) {
                    real_fft(lane, true);
                }
            }
        } else {
            axis(&mut m.data, dims[..d].iter().product(), n, inverse);
        }
    }
    if symmetric {
        for v in &mut m.data {
            v.im = 0.;
        }
    }
    Data::shaped(dims, m.typed(false))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identical(a: &[Z], b: &[Z]) {
        assert_eq!(a.len(), b.len());
        for (i, (x, y)) in a.iter().zip(b).enumerate() {
            assert_eq!(x.re.to_bits(), y.re.to_bits(), "real bin {i}");
            assert_eq!(x.im.to_bits(), y.im.to_bits(), "imaginary bin {i}");
        }
    }

    #[test]
    fn fused_mirror_overwrites_every_bin_and_keeps_signed_zeros() {
        for n in [1024, 1026, 1994, 2048, 4096, 4098, 4102, 8192, 16384, 32768] {
            let mut plan = Plan::new(n / 2, false);
            let mut input = vec![Z::new(0., -0.); n];
            for passage in 0..3 {
                match passage {
                    0 => input[n / 2].re = -1.,
                    1 => input[n - 1].re = 2.,
                    _ => {
                        for (i, z) in input.iter_mut().enumerate() {
                            z.re = (i as f64 / 23.).sin();
                        }
                    }
                }
                let mut reference = vec![Z::new(f64::NAN, f64::INFINITY); n];
                assert!(kernel::pack_real(&input, &mut reference[..n / 2]));
                let mut fused = reference.clone();
                kernel::finish_real_reusing(&mut plan, &mut reference);
                kernel::finish_real_fused(&mut plan, &mut fused);
                identical(&reference, &fused);
                if plan.fft.get_inplace_scratch_len() <= n / 2 {
                    assert_eq!(plan.scratch.capacity(), 0);
                }
            }
        }
    }

    #[test]
    fn private_half_spectrum_replaces_plan_scratch_without_changing_bins() {
        for n in [4096, 4102, 8192, 16384] {
            let mut a = Plan::new(n / 2, false);
            let mut b = Plan::new(n / 2, false);
            let mut input: Vec<Z> = (0..n).map(|i| Z::from((i as f64 / 31.).cos())).collect();
            let mut reference = vec![Z::default(); n];
            let mut test = vec![Z::new(f64::NAN, f64::INFINITY); n];
            for j in [0, 1, n - 1] {
                input[j].re += 1.;
                assert!(kernel::pack_real(&input, &mut test[..n / 2]));
                reference[..n / 2].copy_from_slice(&test[..n / 2]);
                kernel::finish_real(&mut a, &mut reference);
                kernel::finish_real_reusing(&mut b, &mut test);
                identical(&reference, &test);
                if b.fft.get_inplace_scratch_len() <= n / 2 {
                    assert_eq!(b.scratch.capacity(), 0);
                }
            }
            // A later generic in-place call still obtains its full scratch.
            a.run(&mut reference[..n / 2]);
            b.run(&mut test[..n / 2]);
            identical(&reference, &test);
        }
    }

    #[test]
    fn certified_real_packing_checks_nonfinite_values_and_late_complex_edits() {
        for n in [1024, 1026, 1994, 2048, 4096, 4098] {
            let mut input = Matrix::new(1, n, |_, j| Z::new((j as f64 / 19.).sin(), -0.)).unwrap();
            assert!(!input.complex());
            let original = input.clone();
            let expected = real_columns(&input.data, n);
            let out = vector(&input, false, None).unwrap();
            identical(&out.data, &expected);
            input
                .data
                .assign(&[n - 1], &[Z::from(f64::INFINITY)], false);
            assert!(input.data.known_real());
            assert!(vector(&input, false, Some(out)).is_none());
            input.data.assign(&[n - 1], &[Z::new(0., 2.)], false);
            assert!(!input.data.known_real());
            let mut expected = input.data.to_vec();
            axis(&mut expected, 1, n, false);
            let result = vector(&input, false, None).unwrap();
            identical(&result.data, &expected);
            assert_eq!(original.data[n - 1].im.to_bits(), (-0.0f64).to_bits());
        }
    }

    #[test]
    fn power_of_two_immutable_matches_in_place_bits() {
        for n in [512, 1024, 2048, 4096, 8192, 16384, 32768] {
            let x = Matrix::new(1, n, |_, j| {
                Z::new((j as f64 / 31.).sin(), (j as f64 / 17.).cos())
            })
            .unwrap();
            let saved = x.data.to_vec();
            let mut spare = None;
            for inverse in [false, true, false] {
                let mut reference = saved.clone();
                axis(&mut reference, 1, n, inverse);
                let out = vector(&x, inverse, spare).unwrap();
                identical(&out.data, &reference);
                identical(&x.data, &saved);
                spare = Some(out);
            }
        }
    }

    #[test]
    fn fused_real_packing_checks_tails_and_keeps_late_complex_bins() {
        for n in [4096, 4098, 4100, 4102, 8192] {
            let mut input = Matrix::new(1, n, |_, i| Z::new((i as f64 / 31.).cos(), -0.)).unwrap();
            let spare = Matrix::new(1, n, |_, _| 1.).unwrap();
            let out = vector(&input, false, Some(spare)).unwrap();
            identical(&out.data, &real_columns(&input.data, n));
            input.data[n - 1].im = 0.25;
            let mut expected = input.data.to_vec();
            axis(&mut expected, 1, n, false);
            let complex = vector(&input, false, Some(out)).unwrap();
            identical(&complex.data, &expected);
            input.data[n - 1] = Z::from(f64::NAN);
            assert!(vector(&input, false, Some(complex)).is_none());
        }
    }

    #[test]
    fn strided_inverse_preserves_division_order_across_pages() {
        for (step, n) in [(2, 17), (4, 64), (7, 31), (11, 4097)] {
            let mut data: Vec<_> = (0..step * n * 2)
                .map(|j| Z::new((j % 31) as f64, (j % 17) as f64))
                .collect();
            let mut expected = data.clone();
            for page in expected.chunks_exact_mut(step * n) {
                for j in 0..step {
                    let mut line: Vec<_> = page[j..].iter().step_by(step).copied().collect();
                    axis(&mut line, 1, n, true);
                    for (dst, v) in page[j..].iter_mut().step_by(step).zip(line) {
                        *dst = v;
                    }
                }
            }
            axis(&mut data, step, n, true);
            identical(&data, &expected);
        }
    }
    #[test]
    fn grouped_rows_and_tail_match_dft_on_each_page() {
        for stride in [1, 3, 4, 7, 8, 11] {
            let n = 19;
            let mut rows: Vec<_> = (0..2 * stride * n)
                .map(|k| Z::new((k % 17) as f64, (k % 13) as f64))
                .collect();
            let original = rows.clone();
            axis(&mut rows, stride, n, false);
            for (page, input) in rows.chunks(stride * n).zip(original.chunks(stride * n)) {
                for (i, &v) in page.iter().enumerate() {
                    let k = i / stride;
                    let expected: Z = input[i % stride..]
                        .iter()
                        .step_by(stride)
                        .enumerate()
                        .map(|(j, &z)| {
                            let angle = -std::f64::consts::TAU * (j * k) as f64 / n as f64;
                            z * Z::from_polar(1., angle)
                        })
                        .sum();
                    assert!((v - expected).norm() < 1e-10);
                }
            }
            axis(&mut rows, stride, n, true);
            assert!(rows
                .iter()
                .zip(original)
                .all(|(a, b)| (*a - b).norm() < 1e-11));
        }
    }

    #[test]
    fn real_spare_preserves_phase_energy_and_aliases() {
        for n in [512, 1000, 1024, 2048, 4096] {
            let mut x = Matrix::new(n, 1, |i, _| {
                (std::f64::consts::TAU * (7 * i) as f64 / n as f64 + 0.3).cos()
            })
            .unwrap();
            let spare = Matrix::new(1, n, |_, _| 7.).unwrap();
            let alias = spare.clone();
            assert!(vector(&x, false, Some(spare)).is_none());
            assert!(alias.data.iter().all(|z| *z == Z::from(7.)));
            let ptr = alias.data.as_ptr();
            let out = vector(&x, false, Some(alias)).unwrap();
            assert_eq!(out.data.as_ptr(), ptr);
            assert_eq!((out.rows, out.cols), (n, 1));
            assert_eq!(out.data.as_slice(), real_columns(&x.data, n));
            assert!((out.data[7] - Z::from_polar(n as f64 / 2., 0.3)).norm() < 1e-9);
            let energy = |m: &Matrix| m.data.iter().map(|z| z.norm_sqr()).sum::<f64>();
            assert!((energy(&out) / n as f64 - energy(&x)).abs() < 1e-9);
            let inverse = vector(&out, true, None).unwrap();
            assert!(inverse
                .data
                .iter()
                .zip(&x.data)
                .all(|(a, b)| (*a - *b).norm() < 1e-11));
            x.data[n - 1].re = f64::INFINITY;
            assert!(vector(&x, false, Some(out)).is_none());
        }
    }

    #[test]
    fn changing_vectors_match_general_path_and_never_overwrite_an_alias() {
        for n in [257, 315, 997, 1025, 2048] {
            let mut input =
                Matrix::new(1, n, |_, j| Z::new((j % 13) as f64, (j % 17) as f64)).unwrap();
            let original = input.clone();
            for inv in [false, true] {
                let spare = vector(&input, inv, None).unwrap();
                let alias = spare.clone();
                let first = alias.data[0];
                input.data[0].re += 1.;
                let fast = vector(&input, inv, Some(spare)).unwrap();
                let slow = transform(
                    if inv { "ifft" } else { "fft" },
                    vec![Data::Num(input.clone())],
                )
                .unwrap()
                .matrix()
                .unwrap();
                assert_eq!(fast.data.as_slice(), slow.data.as_slice());
                assert_eq!(alias.data[0], first);
                let ptr = fast.data.as_ptr();
                std::mem::swap(&mut input.rows, &mut input.cols);
                let reused = vector(&input, inv, Some(fast)).unwrap();
                assert_eq!(reused.data.as_ptr(), ptr);
                assert_eq!(reused.rows, input.rows);
            }
            assert_eq!(original.data[0].re, 0.);
        }
    }

    #[test]
    fn shared_odd_batches_match_column_plans_and_recover_inverse() {
        for n in [257, 315, 997] {
            let original: Vec<_> = (0..3 * n)
                .map(|k| Z::new((k % 31) as f64, (k % 17) as f64))
                .collect();
            let mut expected = original.clone();
            for lane in expected.chunks_mut(n) {
                axis(lane, 1, n, false);
            }
            let transformed = shared_odd(&original, n, false);
            assert!(transformed
                .iter()
                .zip(expected)
                .all(|(v, w)| (*v - w).norm() < 1e-8));
            let out = shared_odd(&transformed, n, true);
            assert!(out
                .iter()
                .zip(original)
                .all(|(v, w)| (*v - w).norm() < 1e-10));
        }
    }

    #[test]
    fn independent_and_mirrored_bins_agree_with_complex_fft() {
        for n in [64, 66, 128, 130, 1000, 8192] {
            let src: Vec<Z> = (0..3 * n)
                .map(|i| Z::from((i as f64 * 0.17).cos()))
                .collect();
            let got = real_columns(&src, n);
            let mut reference = src.clone();
            axis(&mut reference, 1, n, false);
            assert_eq!(got.len(), reference.len());
            assert!(reference
                .iter()
                .zip(got)
                .all(|(a, b)| (*a - b).norm() < 1e-9));
        }
    }
    #[test]
    fn alternating_spectra_reuse_all_six_plans_and_one_thread_private_scratch() {
        PLANS.with_borrow_mut(Vec::clear);
        let mut saved = Vec::new();
        let mut storage = None;
        for pass in 0..3 {
            for n in [997, 1025, 4096] {
                for inverse in [false, true] {
                    let input: Vec<_> = (0..n)
                        .map(|k| Z::new((k % 17) as f64, (k % 29 + pass) as f64))
                        .collect();
                    let mut reference = input.clone();
                    Plan::new(n, inverse).run(&mut reference);
                    with_plan(n, inverse, |plan| {
                        let mut signal = input.clone();
                        plan.run(&mut signal);
                        identical(&signal, &reference);
                        Plan::new(n, inverse).read_into(&input, &mut reference);
                        plan.read_into(&input, &mut signal);
                        identical(&signal, &reference);
                        if pass == 0 {
                            saved.push(plan.fft.clone());
                        } else {
                            assert!(std::sync::Arc::ptr_eq(&saved[0], &plan.fft));
                            let ptr = plan.scratch.as_ptr();
                            assert_eq!(*storage.get_or_insert(ptr), ptr);
                            saved.rotate_left(1);
                        }
                    });
                }
            }
        }
        PLANS.with_borrow(|p| {
            assert_eq!(p.len(), 6);
            assert!(p[..5].iter().all(|plan| plan.scratch.capacity() == 0));
        });
    }

    #[test]
    fn shorter_strided_transforms_reuse_only_the_live_lane_prefix() {
        PLANS.with_borrow_mut(Vec::clear);
        let mut storage = None;
        for (n, stride) in [(1025, 5), (11, 3), (997, 4), (7, 9), (1025, 5)] {
            let mut input: Vec<_> = (0..n * stride)
                .map(|k| Z::new((k % 17) as f64, (k % 29) as f64))
                .collect();
            let mut reference = input.clone();
            let mut plan = Plan::new(n, false);
            for offset in 0..stride {
                let mut lane: Vec<_> = input[offset..].iter().step_by(stride).copied().collect();
                plan.run(&mut lane);
                for (to, value) in reference[offset..].iter_mut().step_by(stride).zip(lane) {
                    *to = value;
                }
            }
            axis(&mut input, stride, n, false);
            identical(&input, &reference);
            PLANS.with_borrow(|p| {
                let (active, rest) = p.split_last().unwrap();
                assert!(rest.iter().all(|plan| plan.lane.capacity() == 0));
                let ptr = active.lane.as_ptr();
                assert_eq!(*storage.get_or_insert(ptr), ptr);
            });
        }
    }

    #[test]
    fn shared_odd_plans_and_inverse_scales_keep_reference_bits() {
        for n in [997, 1025, 4096] {
            for real in [false, true] {
                let x = Matrix::new(1, n, |_, i| {
                    let im = if real { -0. } else { (i % 31) as f64 / 32. };
                    Z::new((i % 53) as f64 / 64., im)
                })
                .unwrap();
                if !real || n % 2 == 1 {
                    let mut reference = x.data.to_vec();
                    Plan::new(n, false).run(&mut reference);
                    identical(&vector(&x, false, None).unwrap().data, &reference);
                }
            }
            let mut data = vec![
                Z::new(-0., 0.),
                Z::new(f64::MIN_POSITIVE, -f64::MAX),
                Z::new(f64::from_bits(8193), -f64::from_bits(2048)),
                Z::new(1., -2.),
            ];
            let reference: Vec<_> = data.iter().map(|z| *z / n as f64).collect();
            normalize_inverse(&mut data, n);
            identical(&data, &reference);
        }
    }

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
        PLANS.with_borrow(|p| assert_eq!(p.len(), 7));
        for n in [8192, 16384, 32768, 12288] {
            with_plan(n, false, |_| {});
        }
        PLANS.with_borrow(|p| assert_eq!(p.len(), 4));
    }
    #[test]
    fn shared_shift_matches_in_place_rotations_on_all_axes() {
        for dims in [vec![1, 17], vec![8, 5], vec![3, 4, 5], vec![1, 2, 3, 1, 7]] {
            let count = volume(&dims).unwrap();
            let make = || {
                Data::shaped(
                    dims.clone(),
                    Matrix::new(count, 1, |i, _| Z::new(i as f64, 1. - i as f64)).unwrap(),
                )
                .unwrap()
            };
            let shared = make();
            let extract = |v: Data| match v {
                Data::Num(m) | Data::Tensor(_, m) => m,
                _ => panic!(),
            };
            for name in ["fftshift", "ifftshift"] {
                for d in 0..=dims.len() + 1 {
                    let args = |v| {
                        if d == 0 {
                            vec![v]
                        } else {
                            vec![v, Data::scalar(d as f64)]
                        }
                    };
                    let a = extract(transform(name, args(shared.clone())).unwrap());
                    let b = extract(transform(name, args(make())).unwrap());
                    identical(&a.data, &b.data);
                }
            }
            identical(&extract(shared).data, &extract(make()).data);
        }
    }

    #[test]
    fn periodic_sampling_handles_nyquist_aliases_and_complex_negative_bins() {
        for n in [1, 2, 3, 8, 11, 16] {
            for target in [1, 3, 4, 7, 20] {
                let signal = |theta: f64| {
                    if n == 1 {
                        Z::from(2.)
                    } else if n == 2 {
                        Z::from(theta.cos())
                    } else {
                        Z::from_polar(1., -theta) + Z::from((theta * (n / 2) as f64).cos())
                    }
                };
                let m = Matrix::new(1, n, |_, j| {
                    signal(std::f64::consts::TAU * j as f64 / n as f64)
                })
                .unwrap();
                let out = interpolate(m, vec![1, target], 1, n)
                    .unwrap()
                    .matrix()
                    .unwrap();
                for (j, z) in out.data.iter().enumerate() {
                    let expected = signal(std::f64::consts::TAU * j as f64 / target as f64);
                    assert!(
                        (*z - expected).norm() < 1e-11,
                        "n={n} target={target} k={j}"
                    );
                }
            }
        }
    }

    #[test]
    fn symmetric_inverse_reflects_frequency_tuples_and_keeps_pages_independent() {
        let mut data = vec![Z::default(); 5 * 4 * 3 * 2];
        let at = |i, j, k, page| i + 5 * (j + 4 * (k + 3 * page));
        for page in [0usize, 1] {
            data[at(1, 3, 2, page)] = Z::new(1. + page as f64, 4.);
            data[at(4, 1, 1, page)] = Z::new(-8., -3.);
            data[at(0, 2, 1, page)] = Z::new(5., 7.);
            data[at(0, 2, 0, page)] = Z::new(6., 9.);
        }
        mirror_nd(&mut data, &[5, 4, 3]);
        for page in [0usize, 1] {
            assert_eq!(data[at(4, 1, 1, page)], Z::new(1. + page as f64, -4.));
            assert_eq!(data[at(0, 2, 2, page)], Z::new(5., -7.));
            assert_eq!(data[at(0, 2, 0, page)], Z::from(6.));
        }
    }

    #[test]
    fn inverse_modes_accept_sizes_and_reject_invalid_signatures() {
        let mut s = crate::Session::default();
        s.run("A=reshape(sin(1:60),5,4,3); B=ifft2(fft2(A),5,4,'symmetric'); C=ifftn(fftn(A),[5 4 3],\"symmetric\"); D=ifft2([12 0;0 0],3,4,'symmetric');").unwrap();
        let Data::Tensor(_, input) = &s.vars["A"] else {
            panic!()
        };
        for key in ["B", "C"] {
            let Data::Tensor(dims, result) = &s.vars[key] else {
                panic!()
            };
            assert_eq!(dims, &[5, 4, 3]);
            assert!(!result.complex());
            for (x, y) in input.data.iter().zip(&result.data) {
                assert!((*x - *y).norm() < 1e-12);
            }
        }
        let Data::Num(resized) = &s.vars["D"] else {
            panic!()
        };
        assert_eq!((resized.rows, resized.cols), (3, 4));
        assert!(resized.data.iter().all(|z| *z == Z::from(1.)));
        for code in [
            "ifft2(A,'other')",
            "ifftn(A,[5 4 3],'invalid')",
            "fft2(A,'symmetric')",
            "ifft2(A,4,'symmetric')",
            "ifftn(A,[3 4],'symmetric')",
            "ifft2(A,0,3,'symmetric')",
            "ifftn(A,[1000 1000 2],'symmetric')",
        ] {
            assert!(s.run(code).is_err(), "{code}");
        }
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

#[cfg(test)]
mod packed_tests {
    use super::*;
    #[test]
    fn packed_fft_matches_complex_plan_including_quarter_bins() {
        for n in [128, 130, 254, 256, 512, 1000, 8192, 65536] {
            let mut x: Vec<_> = (0..n)
                .map(|k| Z::from(((k * 37) % 109) as f64 / 109. - 0.5))
                .collect();
            let mut reference = x.clone();
            axis(&mut reference, 1, n, false);
            real_fft(&mut x, true);
            for (i, (a, b)) in x.iter().zip(reference).enumerate() {
                assert!((*a - b).norm() < 1e-10, "n={n} bin={i}");
            }
            assert_eq!(x[0].im, 0.);
            assert_eq!(x[n / 2].im, 0.);
            for k in 1..n / 2 {
                assert_eq!(x[n - k], x[k].conj());
            }
        }
    }
}

#[cfg(test)]
mod spectrum_tests {
    use super::*;
    #[test]
    fn short_analytic_signal_rejects_offset_and_even_lag_leakage() {
        for n in 3..=32 {
            let mut x = vec![1e10; n];
            x[1] += 1.;
            let mut y = vec![Z::default(); n];
            assert!(paired_quadrature(&x, &mut y));
            for (i, z) in y.iter().enumerate() {
                let t = std::f64::consts::TAU * (i as f64 - 1.) / n as f64;
                let expected =
                    2. / n as f64 * (1..=(n - 1) / 2).map(|k| (t * k as f64).sin()).sum::<f64>();
                assert!((z.im - expected).abs() < 1e-14);
                assert_eq!(z.re, x[i]);
            }
        }
        let mut y = [Z::default(); 10];
        let mut x = [0.; 10];
        x[0] = 2147483647.;
        x[1] = 1.;
        assert!(paired_quadrature(&x, &mut y));
        assert!((y[2].im - 0.6155367074350507).abs() < 1e-15);
    }

    #[test]
    fn analytic_real_component_preserves_small_transients_and_padding() {
        let signal: [f64; 5] = [1e20, 1., -0., 0.125, -1e20];
        let x = Matrix::new(1, 5, |_, k| Z::from(signal[k])).unwrap();
        let Data::Num(y) = hilbert(vec![
            Data::Num(x),
            Data::Num(Matrix::new(1, 1, |_, _| Z::from(9.)).unwrap()),
        ])
        .unwrap() else {
            panic!()
        };
        for (z, expected) in y.data.iter().zip(signal.into_iter().chain([0.; 4])) {
            assert_eq!(z.re.to_bits(), expected.to_bits());
            assert!(z.im.is_finite());
        }
    }

    #[test]
    fn welch_matches_full_transform_with_overlap_and_padding() {
        let x: Vec<_> = (0..400).map(|k| (k as f64 * 0.17).cos()).collect();
        let w: Vec<_> = (0..63).map(|k| k as f64 / 63.).collect();
        for n in [63, 64, 100, 126, 129, 256] {
            let mut reference = vec![0.; n / 2 + 1];
            for frame in x.windows(w.len()).step_by(21) {
                let mut input = vec![Z::default(); n];
                for i in 0..w.len() {
                    input[i] = Z::from(w[i] * frame[i])
                }
                axis(&mut input, 1, n, false);
                for (p, z) in reference.iter_mut().zip(input) {
                    *p += z.norm_sqr()
                }
            }
            for (p, q) in power_spectrum(&x, &w, 21, n).into_iter().zip(reference) {
                assert!((p - q).abs() < 1e-10, "{n}: {p} != {q}")
            }
        }
    }
}
