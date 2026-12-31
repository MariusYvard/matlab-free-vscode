//! MATLAB-compatible seeded, non-cryptographic uniform stream. State is
//! shared by function frames and copied on first draw in a new transaction.
use super::{value, Result, V};
use std::sync::Arc;
const N: usize = 624;
#[derive(Clone)]
pub(crate) struct Twister {
    words: [u32; N],
    index: usize,
}

impl Twister {
    fn seed(seed: u32) -> Self {
        let mut words = [0; N];
        words[0] = if seed == 0 { 5489 } else { seed };
        for i in 1..N {
            let last = words[i - 1];
            words[i] = 1812433253u32
                .wrapping_mul(last ^ (last >> 30))
                .wrapping_add(i as u32);
        }
        Self { words, index: N }
    }
    fn next_word(&mut self) -> u32 {
        if self.index == N {
            for i in 0..N {
                let bits = (self.words[i] & 0x80000000) | (self.words[(i + 1) % N] & 0x7fffffff);
                self.words[i] = self.words[(i + 397) % N]
                    ^ (bits >> 1)
                    ^ if bits & 1 == 1 { 0x9908b0df } else { 0 };
            }
            self.index = 0;
        }
        let mut x = self.words[self.index];
        self.index += 1;
        x ^= x >> 11;
        x ^= (x << 7) & 0x9d2c5680;
        x ^= (x << 15) & 0xefc60000;
        x ^ (x >> 18)
    }
    fn uniform(&mut self) -> f64 {
        let hi = (self.next_word() >> 5) as u64;
        let lo = (self.next_word() >> 6) as u64;
        ((hi << 26) | lo) as f64 / 9007199254740992.
    }
    pub(crate) fn encode(&self, dst: &mut Vec<u8>) {
        dst.extend((self.index as u32).to_le_bytes());
        for v in self.words {
            dst.extend(v.to_le_bytes());
        }
    }
    pub(crate) fn decode(raw: &[u8]) -> Option<(Arc<Self>, &[u8])> {
        let (data, rest) = raw.split_at_checked(4 * (N + 1))?;
        let mut values = data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&bytes| u32::from_le_bytes(bytes));
        let index = values.next()? as usize;
        if index == 0 || index > N || !index.is_multiple_of(2) {
            return None;
        }
        let words: [u32; N] = std::array::from_fn(|_| values.next().unwrap());
        if words.iter().all(|&x| x == 0) {
            return None;
        }
        Some((Arc::new(Self { words, index }), rest))
    }
}
pub(super) fn configure(args: &[V]) -> Result<Arc<Twister>> {
    let seed = match args {
        [s] if s.text().is_ok_and(|v| v == "default") => 0.,
        [s] => s.clone().number()?,
        [s, g] if g.text()? == "twister" => s.clone().number()?,
        _ => return Err("rng attend default ou une graine et le générateur twister".into()),
    };
    if seed.fract() != 0. || !(0.0..=u32::MAX as f64).contains(&seed) {
        return Err("Graine entière entre 0 et 2^32-1 attendue".into());
    }
    Ok(Arc::new(Twister::seed(seed as u32)))
}
pub(super) fn draw(state: &mut Option<Arc<Twister>>, name: &str, mut args: Vec<V>) -> Result<V> {
    let range = if name == "randi" {
        if args.is_empty() {
            return Err("Bornes de randi absentes".into());
        }
        let limits = args.remove(0).matrix()?;
        let d = limits.real_data()?;
        let (lo, hi) = match d.as_slice() {
            [hi] => (1., *hi),
            [lo, hi] if limits.rows == 1 => (*lo, *hi),
            _ => return Err("Bornes de randi invalides".into()),
        };
        if lo.fract() != 0.
            || hi.fract() != 0.
            || lo > hi
            || lo < i32::MIN as f64
            || hi > i32::MAX as f64
        {
            return Err("Bornes entières ordonnées de 32 bits attendues".into());
        }
        Some((lo, hi - lo + 1.))
    } else {
        None
    };
    if args.iter().any(|a| !matches!(a, V::Num(_))) {
        return Err("Dimensions numériques attendues".into());
    }
    let mut result = if args.is_empty() {
        V::scalar(0.)
    } else {
        value::call("zeros", args)?
    };
    if result.is_vacant() {
        return Ok(result);
    }
    let (V::Num(m) | V::Tensor(_, m)) = &mut result else {
        return Err("Dimensions non prises en charge".into());
    };
    let rng = Arc::make_mut(state.get_or_insert_with(|| Arc::new(Twister::seed(0))));
    for v in m.data.as_mut_slice() {
        let u = rng.uniform();
        v.re = range.map_or(u, |(lo, width)| lo + (u * width).floor());
    }
    Ok(result)
}
