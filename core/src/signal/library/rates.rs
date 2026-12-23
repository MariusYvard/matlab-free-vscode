use super::*;

// A row is one channel. In a matrix, each column is a channel.
struct Channels(M);
impl Channels {
    fn new(v: &V) -> Result<Self> {
        Ok(Self(v.clone().matrix()?))
    }
    fn len(&self) -> usize {
        if self.0.rows == 1 {
            self.0.cols
        } else {
            self.0.rows
        }
    }
    fn count(&self) -> usize {
        self.0.data.len() / self.len()
    }
    fn channel(&self, j: usize) -> &[Z] {
        let start = if self.count() == 1 { 0 } else { j * self.len() };
        &self.0.data[start..start + self.len()]
    }
    fn orient(&self, mut out: M) -> V {
        if self.0.rows == 1 && out.cols == 1 {
            std::mem::swap(&mut out.rows, &mut out.cols);
        }
        V::Num(out)
    }
}

pub(super) fn sample(args: &[V], up: bool) -> Result<V> {
    let x = Channels::new(&args[0])?;
    let n = integer(&args[1])?;
    let phase = if args.len() == 3 {
        args[2].clone().number()?
    } else {
        0.
    };
    if phase.fract() != 0. || !(0. ..n as f64).contains(&phase) {
        return Err("Phase entière attendue de 0 à n-1".into());
    }
    let phase = phase as usize;
    let rows = if up {
        x.len().saturating_mul(n)
    } else {
        x.len().saturating_sub(phase).div_ceil(n)
    };
    if rows == 0 {
        return Ok(V::Empty);
    }
    let out = M::new(rows, x.count(), |i, j| {
        if !up {
            x.channel(j)[i * n + phase]
        } else if i % n == phase {
            x.channel(j)[i / n]
        } else {
            Z::default()
        }
    })?;
    Ok(x.orient(out.typed(x.0.logical)))
}

pub(super) fn convmtx(args: &[V]) -> Result<V> {
    let h = args[0].clone().matrix()?;
    vector(&h)?;
    let n = integer(&args[1])?;
    let len = h.data.len() + n - 1;
    let at = |i: usize, j: usize| {
        if i >= j && i - j < h.data.len() {
            h.data[i - j]
        } else {
            Z::default()
        }
    };
    Ok(V::Num(if h.rows == 1 {
        M::new(n, len, |i, j| at(j, i))?
    } else {
        M::new(len, n, at)?
    }))
}

pub(super) fn filter(args: &[V], fft: bool) -> Result<V> {
    let x = Channels::new(&args[usize::from(fft)])?;
    let h = Channels::new(&args[usize::from(!fft)])?;
    let cols = x.count().max(h.count());
    if x.count() != h.count() && x.count().min(h.count()) != 1 {
        return Err("Nombre de signaux et de filtres incompatible".into());
    }
    let out = if fft {
        overlap_add(&x, &h, cols, args.get(2).map(integer).transpose()?)?
    } else {
        let p = args.get(2).map(integer).transpose()?.unwrap_or(1) as u64;
        let q = args.get(3).map(integer).transpose()?.unwrap_or(1) as u64;
        // The intermediate expanded sequence may exceed 32-bit memory.
        // Generate only nonzero terms at each retained time instant.
        let rows = ((x.len() - 1) as u64 * p + h.len() as u64).div_ceil(q);
        if rows > (MAX / cols) as u64 {
            return Err("Résultat upfirdn trop grand".into());
        }
        check_work(
            rows as usize * cols,
            x.len().min(h.len().div_ceil(p as usize)),
        )?;
        M::new(rows as usize, cols, |i, j| {
            let t = i as u64 * q;
            let first = t.saturating_sub(h.len() as u64 - 1).div_ceil(p);
            let last = (t / p).min(x.len() as u64 - 1);
            let (src, taps) = (x.channel(j), h.channel(j));
            (first..=last)
                .map(|k| src[k as usize] * taps[(t - k * p) as usize])
                .sum::<Z>()
        })?
    };
    Ok(x.orient(out))
}

fn overlap_add(x: &Channels, h: &Channels, cols: usize, requested: Option<usize>) -> Result<M> {
    let n = requested
        .unwrap_or(2 * h.len())
        .max(h.len())
        .next_power_of_two();
    let step = n - h.len() + 1;
    if n > MAX || x.len() > MAX / cols || x.len().div_ceil(step) * cols > 16_000_000 / n {
        return Err("Budget FFT dépassé".into());
    }
    let mut out = M::new(x.len(), cols, |_, _| 0.)?;
    let mut taps = vec![Z::default(); n];
    let mut data = taps.clone();
    let real = !x.0.complex() && !h.0.complex();
    for (j, dst) in out.data.chunks_exact_mut(x.len()).enumerate() {
        if j == 0 || h.count() > 1 {
            taps[..h.len()].copy_from_slice(h.channel(j));
            taps[h.len()..].fill(Z::default());
            axis(&mut taps, 1, n, false);
        }
        for (i, block) in x.channel(j).chunks(step).enumerate() {
            data[..block.len()].copy_from_slice(block);
            data[block.len()..].fill(Z::default());
            axis(&mut data, 1, n, false);
            for (v, w) in data.iter_mut().zip(&taps) {
                *v *= w;
            }
            axis(&mut data, 1, n, true);
            for (v, w) in dst[i * step..].iter_mut().zip(&data) {
                v.re += w.re;
                if !real {
                    v.im += w.im;
                }
            }
        }
    }
    Ok(out)
}
