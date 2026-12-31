//! Share immutable column buffers across the transaction snapshot, aliases and
//! expression inputs. Mutation detaches the writer, including indexed writes.
use super::Z;
use std::{
    ops::{Deref, DerefMut},
    sync::{Arc, OnceLock},
};

// Optional evidence for sparse indexed writes to a shared snapshot.
// Any write that exposes an unrestricted slice discards the evidence.
pub(crate) const MAX_EDITS: usize = 64;

// A Weak<Dense> forces Arc::make_mut to replace its header even if the
// retired vector has a single owner. Keep only a tiny, lazily allocated
// identity alive across a ping-pong of writes. A tag has no back-pointer
// into the workspace. Its allocation cannot be reused while a trace exists.
#[derive(Debug, Clone, Default)]
struct Version {
    tag: Arc<()>,
    revision: usize,
}

impl Version {
    fn same(&self, other: &Self) -> bool {
        self.revision == other.revision && Arc::ptr_eq(&self.tag, &other.tag)
    }

    fn matches(&self, parent: &Dense) -> bool {
        parent.version.get().is_some_and(|v| self.same(v))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layout {
    Cells,
    Rows(usize),
    Columns(usize),
}

#[derive(Debug)]
struct Edits {
    source: Version,
    indices: [u16; MAX_EDITS],
    count: usize,
    // Row and column indices refer to the height at the time of writing.
    layout: Layout,
}

impl Edits {
    fn new(source: Version) -> Self {
        Self {
            source,
            indices: [0; MAX_EDITS],
            count: 0,
            layout: Layout::Cells,
        }
    }

    fn indices(&self) -> &[u16] {
        &self.indices[..self.count]
    }
}

#[derive(Debug)]
pub struct Dense {
    values: Vec<Z>,
    complex: OnceLock<bool>,
    edits: Option<Box<Edits>>,
    version: OnceLock<Version>,
}

impl Dense {
    fn version(&self) -> Version {
        self.version.get_or_init(Version::default).clone()
    }

    // The single write boundary for shared coefficients and type metadata.
    // Clones start untagged. Never wrap a revision back to a live value.
    fn write(shared: &mut Arc<Self>) -> &mut Self {
        let data = Arc::make_mut(shared);
        if let Some(version) = data.version.get_mut() {
            if let Some(next) = version.revision.checked_add(1) {
                version.revision = next;
            } else {
                data.version.take();
            }
        }
        data
    }
}

impl Clone for Dense {
    fn clone(&self) -> Self {
        Self {
            values: self.values.clone(),
            complex: self.complex.clone(),
            edits: None,
            version: OnceLock::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub enum Buffer {
    // Arithmetic on a scalar never needs a Vec allocation or a refcount.
    Scalar(Z),
    // Aliases share the classification as well as the coefficients. On a
    // write, detach before invalidating it so snapshots keep their answer.
    Dense(Arc<Dense>),
}
// Restrict panel writers to real values. They cannot invalidate a known
// real classification, even when a transaction must first clone the buffer.
pub(super) struct RealPanel<'a>(&'a mut [Z]);

impl RealPanel<'_> {
    #[inline]
    #[cfg(test)]
    pub(super) fn set(&mut self, offset: usize, value: f64) {
        self.0[offset] = Z::from(value);
    }

    #[inline]
    pub(super) fn copy_at(&mut self, offset: usize, values: &[f64]) {
        for (z, &x) in self.0[offset..offset + values.len()].iter_mut().zip(values) {
            *z = Z::from(x);
        }
    }
}
impl Default for Buffer {
    fn default() -> Self {
        Vec::new().into()
    }
}
impl Buffer {
    // Include 32-by-32 panels without introducing trace allocations for
    // small odd-length FFT vectors. All product strips have eight rows.
    fn traceable(len: usize) -> bool {
        (2048..=65536).contains(&len) || (1024..2048).contains(&len) && len.is_multiple_of(8)
    }

    // A trace proves the source is exactly the retired version plus
    // these edits. Check identity before advancing the destination version.
    // Different lineage, untracked writes and overflow require a full copy.
    pub(crate) fn detach_cached(&mut self, slot: &mut Option<Self>, limit: usize, trace: bool) {
        let Self::Dense(src) = self else {
            return;
        };
        let n = src.values.len();
        if n < 256 || src.values.capacity() > limit || Arc::strong_count(src) == 1 {
            *slot = None;
            return;
        }
        let Some(Self::Dense(mut dst)) = slot.replace(Self::Dense(src.clone())) else {
            return;
        };
        if dst.values.len() != n || Arc::strong_count(&dst) != 1 {
            return;
        }
        let delta = src.edits.as_ref().filter(|e| e.source.matches(&dst));
        let data = Dense::write(&mut dst);
        if let Some(edits) = delta {
            match edits.layout {
                Layout::Cells => {
                    for &index in edits.indices() {
                        let i = usize::from(index);
                        data.values[i] = src.values[i];
                    }
                }
                Layout::Rows(height) if edits.count == 1 => {
                    let row = usize::from(edits.indices[0]);
                    for i in (row..n).step_by(height) {
                        data.values[i] = src.values[i];
                    }
                }
                Layout::Rows(height) => {
                    for (to, from) in data
                        .values
                        .chunks_exact_mut(height)
                        .zip(src.values.chunks_exact(height))
                    {
                        for &index in edits.indices() {
                            let i = usize::from(index);
                            to[i] = from[i];
                        }
                    }
                }
                Layout::Columns(height) => {
                    for &index in edits.indices() {
                        let start = usize::from(index) * height;
                        data.values[start..start + height]
                            .copy_from_slice(&src.values[start..start + height]);
                    }
                }
            }
        } else {
            data.values.copy_from_slice(&src.values);
        }
        data.complex = src.complex.clone();
        // Even an odd FFT vector can reuse an existing allocation's trace.
        // Admission remains limited to the session's two retired slots.
        if trace || Self::traceable(n) {
            let source = src.version();
            if let Some(edits) = &mut data.edits {
                edits.source = source;
                edits.count = 0;
                edits.layout = Layout::Cells;
            } else {
                data.edits = Some(Box::new(Edits::new(source)));
            }
        } else {
            data.edits = None;
        }
        *src = dst;
    }

    // A caller can repeatedly start from the same immutable input. Keep the
    // last edited child in the existing retirement slot, never the parent.
    // Reuse a unique older child only if its complete trace points back to
    // this exact parent revision. Restore its writes, including old positions
    // absent from the next update. Any live alias forces normal COW.
    pub(crate) fn detach_rebuilt(
        &mut self,
        previous: &Self,
        slot: &mut Option<Self>,
        limit: usize,
    ) {
        if previous.capacity() > limit || previous.edits_since(self).is_none() {
            return;
        }
        let Some(mut retired) = slot.replace(previous.clone()) else {
            return;
        };
        if retired.len() != self.len() || retired.shared() || retired.edits_since(self).is_none() {
            return;
        }
        let Self::Dense(base) = self else {
            unreachable!()
        };
        let Self::Dense(child) = &mut retired else {
            unreachable!()
        };
        let data = Dense::write(child);
        let edits = data.edits.as_mut().expect("verified scalar edit trace");
        for &idx in edits.indices() {
            let i = usize::from(idx);
            data.values[i] = base.values[i];
        }
        edits.count = 0;
        data.complex = base.complex.clone();
        *self = retired;
    }
    pub(crate) fn shared(&self) -> bool {
        matches!(self, Self::Dense(values) if Arc::strong_count(values) > 1)
    }
    pub(crate) fn known_real(&self) -> bool {
        match self {
            Self::Scalar(z) => z.im == 0.,
            Self::Dense(v) => v.complex.get() == Some(&false),
        }
    }

    // A transaction must keep the original allocation unchanged. Build the
    // detached vector in one pass, skipping all old coefficients we replace.
    // The caller supplies strictly ascending, disjoint, validated blocks.
    pub(crate) fn replace_ordered(
        &mut self,
        width: usize,
        src: &Self,
        logical: bool,
        blocks: impl FnOnce(&mut dyn FnMut(usize)),
    ) {
        let mut values = Vec::with_capacity(self.len());
        let mut offset = 0;
        let convert = |z: Z| Z::from((z != Z::default()) as u8 as f64);
        let scalar = if let [z] = src.as_slice() {
            Some(if logical { convert(*z) } else { *z })
        } else {
            None
        };
        blocks(&mut |at| {
            values.extend_from_slice(&self[values.len()..at]);
            if let Some(value) = scalar {
                values.resize(at + width, value);
            } else {
                let part = &src[offset..offset + width];
                if logical {
                    values.extend(part.iter().copied().map(convert));
                } else {
                    values.extend_from_slice(part);
                }
                offset += width;
            }
        });
        values.extend_from_slice(&self[values.len()..]);
        let real = self.known_real() && (logical || !src.complex());
        *self = values.into();
        if real {
            if let Self::Dense(data) = self {
                let _ = data.complex.set(false);
            }
        }
    }
    // MATLAB may keep an imaginary plane even if every coefficient is
    // real. Preserve that storage class until the next mutation.
    pub(crate) fn mark_complex(&mut self) {
        if let Self::Scalar(z) = self {
            *self = Self::Dense(Arc::new(Dense {
                values: vec![*z],
                complex: OnceLock::new(),
                edits: None,
                version: OnceLock::new(),
            }));
        }
        let Self::Dense(data) = self else {
            unreachable!()
        };
        let data = Dense::write(data);
        data.edits = None;
        data.complex = OnceLock::from(true);
    }
    pub(crate) fn explicit_plane(&self) -> bool {
        matches!(self, Self::Dense(d) if d.complex.get()==Some(&true) && d.values.iter().all(|z| z.im==0.))
    }
    pub fn complex(&self) -> bool {
        match self {
            Self::Scalar(z) => z.im != 0.,
            Self::Dense(v) => *v.complex.get_or_init(|| {
                // Check contiguous runs without a data-dependent branch per
                // coefficient. Both signs of zero classify as real.
                let (blocks, tail) = v.values.as_chunks::<8>();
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
    // Both scatters record a complete overwrite of selected rows or
    // columns. Mixing the two invalidates the first trace.
    pub(super) fn scatter_rows(
        &mut self,
        height: usize,
        rows: &[usize],
        panel: usize,
        updates: &[f64],
    ) {
        let Self::Dense(shared) = self else {
            unreachable!()
        };
        let data = Dense::write(shared);
        debug_assert_eq!(updates.len() * height, data.values.len() * panel);
        if let Some(trace) = &mut data.edits {
            if trace.count == 0 && rows.len() <= MAX_EDITS && height <= u16::MAX as usize {
                trace.layout = Layout::Rows(height);
                trace.count = rows.len();
                for (idx, &row) in trace.indices.iter_mut().zip(rows) {
                    *idx = row as u16;
                }
            } else {
                data.edits = None;
            }
        }
        if data.complex.get() == Some(&true) {
            data.complex.take();
        }
        // A single changed row is already in column order. Avoid
        // constructing two nested short iterators per output column.
        if let ([row], 1) = (rows, panel) {
            for (dst, &x) in data.values[*row..].iter_mut().step_by(height).zip(updates) {
                *dst = Z::from(x);
            }
            return;
        }
        for (dst, values) in data
            .values
            .chunks_exact_mut(height)
            .zip(updates.chunks_exact(panel))
        {
            for (&row, &value) in rows.iter().zip(values) {
                dst[row] = Z::from(value);
            }
        }
    }

    pub(super) fn scatter_columns(&mut self, height: usize, columns: &[usize], updates: &[f64]) {
        let Self::Dense(shared) = self else {
            unreachable!()
        };
        let data = Dense::write(shared);
        debug_assert_eq!(updates.len(), columns.len() * height);
        if let Some(trace) = &mut data.edits {
            if trace.count == 0 && columns.len() <= MAX_EDITS && data.values.len() <= 65536 {
                trace.layout = Layout::Columns(height);
                trace.count = columns.len();
                for (idx, &col) in trace.indices.iter_mut().zip(columns) {
                    *idx = col as u16;
                }
            } else {
                data.edits = None;
            }
        }
        if data.complex.get() == Some(&true) {
            data.complex.take();
        }
        let mut dst = RealPanel(&mut data.values);
        for (&col, values) in columns.iter().zip(updates.chunks_exact(height)) {
            dst.copy_at(col * height, values);
        }
    }

    pub(super) fn real_panel(&mut self) -> RealPanel<'_> {
        match self {
            Self::Scalar(z) => RealPanel(std::slice::from_mut(z)),
            Self::Dense(shared) => {
                let data = Dense::write(shared);
                data.edits = None;
                if data.complex.get() == Some(&true) {
                    data.complex.take();
                }
                RealPanel(&mut data.values)
            }
        }
    }
    pub fn capacity(&self) -> usize {
        match self {
            Self::Scalar(_) => 1,
            Self::Dense(v) => v.values.capacity(),
        }
    }
    pub(crate) fn edits_since(&self, old: &Self) -> Option<&[u16]> {
        let (Self::Dense(new), Self::Dense(old)) = (self, old) else {
            return None;
        };
        let edits = new.edits.as_ref()?;
        (edits.layout == Layout::Cells && edits.source.matches(old)).then_some(edits.indices())
    }

    // Only the union of both edit lists can differ across siblings.
    // Repeated indices are harmless: callers compare final values and
    // deduplicate rows/columns, or copy exactly the same new coefficient.
    pub(crate) fn candidate_cells<'a>(
        &'a self,
        old: &'a Self,
    ) -> Option<impl Iterator<Item = usize> + 'a> {
        let (a, b) = if let Some(indices) = self.edits_since(old) {
            (indices, &[][..])
        } else if let Some(indices) = old.edits_since(self) {
            (indices, &[][..])
        } else {
            let (Self::Dense(new), Self::Dense(old)) = (self, old) else {
                return None;
            };
            let left = new.edits.as_ref()?;
            let right = old.edits.as_ref()?;
            if left.layout != Layout::Cells
                || right.layout != Layout::Cells
                || !left.source.same(&right.source)
            {
                return None;
            }
            (left.indices(), right.indices())
        };
        Some(a.iter().chain(b).map(|&i| usize::from(i)))
    }

    pub(crate) fn assign(&mut self, positions: &[usize], src: &[Z], logical: bool) {
        if positions.is_empty() {
            return;
        }
        let dst = match self {
            Self::Dense(v)
                if (256..=65536).contains(&v.values.len()) && positions.len() <= MAX_EDITS =>
            {
                // Small vectors also benefit from retaining the real flag.
                // Their products still use the ordinary equality check.
                let source = (Self::traceable(v.values.len()) && Arc::strong_count(v) > 1)
                    .then(|| v.version());
                let data = Dense::write(v);
                // A short real-to-real assignment preserves the previous
                // classification used by workspace summaries. Removing a
                // complex sample can change it, even with repeated indices.
                if data.complex.get() != Some(&false)
                    || (!logical && src.iter().any(|z| z.im != 0.))
                {
                    data.complex.take();
                }
                if let Some(source) = source {
                    data.edits = Some(Box::new(Edits::new(source)));
                }
                if let Some(edits) = &mut data.edits {
                    if edits.layout == Layout::Cells && edits.count + positions.len() <= MAX_EDITS {
                        for &pos in positions {
                            edits.indices[edits.count] = pos as u16;
                            edits.count += 1;
                        }
                    } else {
                        data.edits = None;
                    }
                }
                data.values.as_mut_slice()
            }
            _ => self.as_mut_slice(),
        };
        if let ([pos], [z]) = (positions, src) {
            dst[*pos] = if logical {
                Z::from((*z != Z::default()) as u8 as f64)
            } else {
                *z
            };
            return;
        }
        for (&pos, &z) in positions.iter().zip(src.iter().cycle()) {
            dst[pos] = if logical {
                Z::from((z != Z::default()) as u8 as f64)
            } else {
                z
            }
        }
    }

    fn growable(&mut self) -> &mut Vec<Z> {
        if let Self::Scalar(z) = self {
            *self = Self::Dense(Arc::new(Dense {
                values: vec![*z],
                complex: OnceLock::new(),
                edits: None,
                version: OnceLock::new(),
            }));
        }
        let Self::Dense(v) = self else { unreachable!() };
        let data = Dense::write(v);
        data.complex.take();
        data.edits = None;
        &mut data.values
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
            Self::Dense(Arc::new(Dense {
                values,
                complex: OnceLock::new(),
                edits: None,
                version: OnceLock::new(),
            }))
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
            Self::Dense(v) => &v.values,
        }
    }
}
impl DerefMut for Buffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::Scalar(z) => std::slice::from_mut(z),
            Self::Dense(v) => {
                let data = Dense::write(v);
                data.complex.take();
                data.edits = None;
                data.values.as_mut_slice()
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
            Self::Dense(values) => Arc::unwrap_or_clone(values).values,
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

    fn header(b: &Buffer) -> *const Dense {
        let Buffer::Dense(data) = b else {
            unreachable!()
        };
        Arc::as_ptr(data)
    }

    #[test]
    fn retired_signal_reuses_both_headers_and_repairs_only_current_edits() {
        for n in [997, 1025, 4096, 65536] {
            let mut signal = Buffer::from(vec![Z::default(); n]);
            let mut slot = None;
            let mut headers = vec![header(&signal)];
            let mut expected = signal.to_vec();
            for pass in 1..=12 {
                let snapshot = signal.clone();
                signal.detach_cached(&mut slot, 65536, true);
                let i = n - pass;
                let value = Z::new(pass as f64, -(pass as f64));
                signal.assign(&[i], &[value], false);
                if pass >= 2 {
                    assert_eq!(header(&signal), headers[pass - 2]);
                    assert_eq!(signal.edits_since(&snapshot).unwrap(), [i as u16]);
                }
                headers.push(header(&signal));
                assert_eq!(snapshot.as_slice(), expected);
                expected[i] = value;
                assert_eq!(signal.as_slice(), expected);
            }
        }
    }

    #[test]
    fn sibling_deltas_include_reverted_cells_and_require_an_exact_revision() {
        let mut parent = Buffer::from(vec![Z::from(1.); 65536]);
        let mut a = parent.clone();
        let mut b = parent.clone();
        a.assign(&[65535, 7], &[Z::from(-0.)], false);
        b.assign(&[2, 2], &[Z::from(3.)], false);
        assert_eq!(
            b.candidate_cells(&a).unwrap().collect::<Vec<_>>(),
            [2, 2, 65535, 7]
        );
        assert_eq!(
            parent.candidate_cells(&b).unwrap().collect::<Vec<_>>(),
            [2, 2]
        );
        let other = Buffer::from(parent.to_vec());
        let mut c = other.clone();
        c.assign(&[4], &[Z::from(1.)], false);
        assert!(a.candidate_cells(&c).is_none());
        // Same address, distinct revision. Neither trace may be used for
        // the new parent. The two original children still share a version.
        parent.scatter_columns(256, &[0], &[1.; 256]);
        c = parent.clone();
        c.assign(&[4], &[Z::from(1.)], false);
        assert!(a.candidate_cells(&parent).is_none());
        assert!(a.candidate_cells(&c).is_none());
        assert!(a.candidate_cells(&b).is_some());
        b.assign(&[3; MAX_EDITS], &[Z::from(0.)], false);
        assert!(a.candidate_cells(&b).is_none());
    }

    #[test]
    fn rebuilt_input_recovers_a_unique_child_without_mutating_live_aliases() {
        let base = Buffer::from(vec![Z::from(-0.); 4096]);
        assert!(!base.complex());
        let mut prior = base.clone();
        prior.assign(&[1, 21], &[Z::from(2.)], false);
        let mut stale = base.clone();
        stale.assign(&[4095], &[Z::new(1., 3.)], false);
        assert!(stale.complex());
        let id = header(&stale);
        let mut slot = Some(stale);
        let mut current = base.clone();
        current.detach_rebuilt(&prior, &mut slot, 65536);
        assert_eq!(header(&current), id);
        assert!(!current.complex());
        assert_eq!(current[4095].re.to_bits(), (-0.0f64).to_bits());
        current.assign(&[4], &[Z::from(5.)], false);
        assert_eq!(current.edits_since(&base).unwrap(), [4]);
        // The retirement slot still aliases prior.
        let mut next = base.clone();
        next.detach_rebuilt(&current, &mut slot, 65536);
        next.assign(&[2], &[Z::from(7.)], false);
        assert_ne!(header(&next), header(&prior));
        assert_eq!(prior[1].re, 2.);
        assert_eq!(next[1].re.to_bits(), (-0.0f64).to_bits());
        assert_eq!(base[2].re.to_bits(), (-0.0f64).to_bits());
    }

    #[test]
    fn writes_invalidate_parent_even_if_address_and_coefficients_are_unchanged() {
        for route in 0..7 {
            let mut parent = Buffer::from(vec![Z::from(2.); 4096]);
            let mut child = parent.clone();
            child.assign(&[7], &[Z::from(1.)], false);
            let retired = header(&parent);
            assert_eq!(child.edits_since(&parent).unwrap(), [7]);
            let restored = Buffer::from(parent.to_vec());
            assert!(child.edits_since(&restored).is_none());
            match route {
                0 => parent.real_panel().set(0, 2.),
                1 => parent.scatter_rows(64, &[0], 1, &[2.; 64]),
                2 => parent.assign(&[0], &[Z::from(2.)], false),
                3 => parent.mark_complex(),
                4 => parent[..].fill(Z::from(2.)),
                5 => parent.resize(4097, Z::default()),
                _ => parent.truncate(2048),
            }
            assert_eq!(header(&parent), retired);
            assert!(child.edits_since(&parent).is_none());
        }
    }

    #[test]
    fn revision_exhaustion_replaces_the_tag() {
        let mut parent = Buffer::from(vec![Z::default(); 4096]);
        let Buffer::Dense(data) = &parent else {
            unreachable!()
        };
        data.version
            .set(Version {
                revision: usize::MAX,
                ..Version::default()
            })
            .unwrap();
        let old = data.version();
        let mut child = parent.clone();
        child.assign(&[12], &[Z::from(1.)], false);
        assert_eq!(child.edits_since(&parent).unwrap(), [12]);
        parent[4].re = -1.;
        let Buffer::Dense(data) = &parent else {
            unreachable!()
        };
        assert!(!Arc::ptr_eq(&old.tag, &data.version().tag));
        assert!(child.edits_since(&parent).is_none());
    }

    #[test]
    fn real_panel_preserves_known_real_and_rechecks_complex_aliases() {
        let a = Buffer::from(vec![Z::from(2.); 4096]);
        assert!(!a.complex());
        let mut b = a.clone();
        b.assign(&[4095], &[Z::from(1.)], false);
        b.real_panel().copy_at(17, &[1., 2., 3.]);
        assert!(b.edits_since(&a).is_none());
        assert!(matches!(&b, Buffer::Dense(v) if v.complex.get()==Some(&false)));
        b[0].im = -1.;
        assert!(b.complex());
        let alias = b.clone();
        b.real_panel().set(0, -0.);
        assert_eq!(b[0].re.to_bits(), (-0.0f64).to_bits());
        assert!(!b.complex() && alias.complex());
        assert_eq!(a[17].re, 2.);
    }
    #[test]
    fn indexed_history_tracks_only_an_exact_live_parent() {
        let parent = Buffer::from(vec![Z::from(2.); 65536]);
        let mut a = parent.clone();
        a.assign(&[65535, 7, 7], &[Z::new(1., -2.)], false);
        assert_eq!(a.edits_since(&parent).unwrap(), [65535, 7, 7]);
        assert!(a.complex() && !parent.complex());
        let address = a.as_ptr();
        a.assign(&[65535, 7], &[Z::from(3.)], false);
        assert_eq!(a.as_ptr(), address);
        assert_eq!(a.edits_since(&parent).unwrap(), [65535, 7, 7, 65535, 7]);
        assert!(!a.complex());
        let mut b = a.clone();
        b.assign(&[4], &[Z::from(-1.)], false);
        assert_eq!(b.edits_since(&a).unwrap(), [4]);
        assert!(b.edits_since(&parent).is_none());
        a[17].im = 2.;
        assert!(a.edits_since(&parent).is_none());
        assert!(b.edits_since(&a).is_none());
        assert!(a.complex() && !b.complex());
        let mut c = parent.clone();
        c.assign(&[9; MAX_EDITS], &[Z::from(0.)], false);
        assert!(matches!(&c, Buffer::Dense(v) if v.complex.get() == Some(&false)));
        assert_eq!(c.edits_since(&parent).unwrap().len(), MAX_EDITS);
        c.assign(&[10], &[Z::from(1.)], false);
        assert!(c.edits_since(&parent).is_none());
        c.assign(&[11], &[Z::from(0.)], false);
        assert!(c.edits_since(&parent).is_none());
        let mut d = parent.clone();
        d.assign(&[42], &[Z::from(2.)], false);
        d.truncate(128);
        assert!(d.edits_since(&parent).is_none());
    }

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
