//! Share immutable column buffers across the transaction snapshot, aliases and
//! expression inputs. Mutation detaches the writer, including indexed writes.
use super::Z;
use std::{
    ops::{Deref, DerefMut},
    sync::Arc,
};

#[derive(Clone, Debug, Default)]
pub struct Buffer(Arc<Vec<Z>>, std::sync::OnceLock<bool>);
impl Buffer {
    pub(crate) fn shared(&self) -> bool {
        Arc::strong_count(&self.0) > 1
    }
    pub fn complex(&self) -> bool {
        *self.1.get_or_init(|| self.0.iter().any(|z| z.im != 0.))
    }
}

impl From<Vec<Z>> for Buffer {
    fn from(values: Vec<Z>) -> Self {
        Self(Arc::new(values), Default::default())
    }
}
impl FromIterator<Z> for Buffer {
    fn from_iter<I: IntoIterator<Item = Z>>(values: I) -> Self {
        Self::from(values.into_iter().collect::<Vec<_>>())
    }
}
impl Deref for Buffer {
    type Target = Vec<Z>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Buffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.1.take();
        Arc::make_mut(&mut self.0)
    }
}
impl IntoIterator for Buffer {
    type Item = Z;
    type IntoIter = std::vec::IntoIter<Z>;
    fn into_iter(self) -> Self::IntoIter {
        Arc::unwrap_or_clone(self.0).into_iter()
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
        assert!(Arc::ptr_eq(&a.0, &b.0));
        b[0] = Z::new(3., 1.);
        assert!(b.complex() && !a.complex());
        assert!(!Arc::ptr_eq(&a.0, &b.0));
        assert_eq!(a[0], Z::from(2.));
    }
}
