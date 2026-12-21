//! Share immutable column buffers across the transaction snapshot, aliases and
//! expression inputs. Mutation detaches the writer, including indexed writes.
use super::Z;
use std::{
    ops::{Deref, DerefMut},
    sync::Arc,
};

#[derive(Clone, Debug)]
pub enum Buffer {
    // Arithmetic on a scalar never needs a Vec allocation or a refcount.
    Scalar(Z),
    // Aliases share the classification as well as the coefficients. On a
    // write, detach before invalidating it so snapshots keep their answer.
    Dense(Arc<(Vec<Z>, std::sync::OnceLock<bool>)>),
}
impl Default for Buffer {
    fn default() -> Self {
        Vec::new().into()
    }
}
impl Buffer {
    pub(crate) fn shared(&self) -> bool {
        matches!(self, Self::Dense(values) if Arc::strong_count(values) > 1)
    }
    pub fn complex(&self) -> bool {
        match self {
            Self::Scalar(z) => z.im != 0.,
            Self::Dense(v) => *v.1.get_or_init(|| {
                // Check contiguous runs without a data-dependent branch per
                // coefficient. Both signs of zero classify as real.
                let (blocks, tail) = v.0.as_chunks::<8>();
                blocks.iter().any(|chunk| {
                    let bits = chunk.iter().fold(0u64, |acc, z| acc | z.im.to_bits());
                    bits << 1 != 0
                }) || tail.iter().any(|z| z.im != 0.)
            }),
        }
    }
    pub fn as_slice(&self) -> &[Z] {
        self
    }
    pub fn as_mut_slice(&mut self) -> &mut [Z] {
        self
    }
    pub fn capacity(&self) -> usize {
        match self {
            Self::Scalar(_) => 1,
            Self::Dense(v) => v.0.capacity(),
        }
    }
    fn growable(&mut self) -> &mut Vec<Z> {
        if let Self::Scalar(z) = self {
            *self = Self::Dense(Arc::new((vec![*z], Default::default())));
        }
        let Self::Dense(v) = self else { unreachable!() };
        let (values, flag) = Arc::make_mut(v);
        flag.take();
        values
    }
    pub fn resize(&mut self, len: usize, value: Z) {
        if self.len() != len {
            self.growable().resize(len, value)
        }
    }
    pub fn truncate(&mut self, len: usize) {
        if self.len() > len {
            self.growable().truncate(len)
        }
    }
    #[cfg(test)]
    pub fn reserve(&mut self, additional: usize) {
        self.growable().reserve(additional)
    }
}

impl From<Vec<Z>> for Buffer {
    fn from(values: Vec<Z>) -> Self {
        if let [z] = values.as_slice() {
            Self::Scalar(*z)
        } else {
            Self::Dense(Arc::new((values, Default::default())))
        }
    }
}
impl FromIterator<Z> for Buffer {
    fn from_iter<I: IntoIterator<Item = Z>>(values: I) -> Self {
        Self::from(values.into_iter().collect::<Vec<_>>())
    }
}
impl Deref for Buffer {
    type Target = [Z];
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Scalar(z) => std::slice::from_ref(z),
            Self::Dense(v) => &v.0,
        }
    }
}
impl DerefMut for Buffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::Scalar(z) => std::slice::from_mut(z),
            Self::Dense(v) => {
                let (values, flag) = Arc::make_mut(v);
                flag.take();
                values.as_mut_slice()
            }
        }
    }
}
impl IntoIterator for Buffer {
    type Item = Z;
    type IntoIter = std::vec::IntoIter<Z>;
    fn into_iter(self) -> Self::IntoIter {
        match self {
            Self::Scalar(z) => vec![z],
            Self::Dense(values) => Arc::unwrap_or_clone(values).0,
        }
        .into_iter()
    }
}
impl<'a> IntoIterator for &'a Buffer {
    type Item = &'a Z;
    type IntoIter = std::slice::Iter<'a, Z>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<'a> IntoIterator for &'a mut Buffer {
    type Item = &'a mut Z;
    type IntoIter = std::slice::IterMut<'a, Z>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clone_only_detaches_on_write() {
        let a = Buffer::from(vec![Z::from(2.); 1024]);
        assert!(!a.complex());
        let mut b = a.clone();
        assert_eq!(a.as_ptr(), b.as_ptr());
        b[0] = Z::new(3., 1.);
        assert!(b.complex() && !a.complex());
        assert_ne!(a.as_ptr(), b.as_ptr());
        assert_eq!(a[0], Z::from(2.));
    }
    #[test]
    fn inline_complex_scalar_promotes_without_aliasing() {
        let a = Buffer::Scalar(Z::new(-0., 3.));
        let mut b = a.clone();
        b[0].im = 0.;
        assert!(!b.complex() && a.complex());
        b.resize(8, Z::from(4.));
        assert_eq!(b[0].re.to_bits(), (-0.0f64).to_bits());
        assert_eq!(b[7].re, 4.);
        b.truncate(0);
        assert!(b.is_empty());
        assert_eq!(a.into_iter().next().unwrap().im, 3.);
    }
}
