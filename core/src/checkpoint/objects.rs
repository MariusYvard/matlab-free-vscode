//! Data-only object graph. References in the tree are ids, never nested
//! definitions. A cycle therefore costs exactly one table entry per object.
//! All integer fields and the individual IEEE-754 words are little endian.
use super::{Data, Session, LIMIT};
use crate::{
    arrays::volume,
    matrix::{Matrix, Z},
    script::{references, valid_name},
    value::{check, MAX_CELLS},
    Workspace,
};
use std::collections::BTreeMap;

pub(super) const PREFIX: &[u8] = b"MFVS0003";
pub(super) const EXTENDED: &[u8] = b"MFVS0004";
const NUMBERS: usize = 65_536;
const NODES: usize = 65_536;
const TEXT: usize = 256 * 1024;
const FIELDS: usize = 256;
const ROOTS: usize = 128;
const MAX_DEPTH: usize = 16;

fn class_name(name: &str) -> bool {
    name.split('.').count() <= 5 && name.split('.').all(valid_name)
}

struct Writer<'a> {
    out: Vec<u8>,
    store: &'a references::Store,
    numbers: usize,
    nodes: usize,
    chars: usize,
    object: bool,
}

impl Writer<'_> {
    fn bytes(&mut self, bytes: &[u8]) -> Option<()> {
        if self.out.len() + bytes.len() > LIMIT {
            return None;
        }
        self.out.extend_from_slice(bytes);
        Some(())
    }
    fn count(&mut self, n: usize) -> Option<()> {
        self.bytes(&u32::try_from(n).ok()?.to_le_bytes())
    }
    fn text(&mut self, s: &str) -> Option<()> {
        self.chars = self.chars.checked_sub(s.len())?;
        self.count(s.len())?;
        self.bytes(s.as_bytes())
    }
    fn class(&mut self, s: &str) -> Option<()> {
        if !class_name(s) {
            return None;
        }
        self.object = true;
        self.text(s)
    }
    fn fields(&mut self, map: &Workspace, depth: usize) -> Option<()> {
        if map.len() > FIELDS {
            return None;
        }
        self.count(map.len())?;
        for (key, value) in map {
            if !valid_name(key) {
                return None;
            }
            self.text(key)?;
            self.value(value, depth)?;
        }
        Some(())
    }
    fn shape(&mut self, r: usize, c: usize, n: usize) -> Option<()> {
        if r.checked_mul(c) != Some(n) || n > MAX_CELLS || r > MAX_CELLS || c > MAX_CELLS {
            return None;
        }
        self.count(r)?;
        self.count(c)
    }
    fn extended(&mut self) {
        self.object = true;
        self.out[..8].copy_from_slice(EXTENDED);
    }

    fn sparse(&mut self, s: &crate::sparse::Sparse) -> Option<()> {
        self.extended();
        self.numbers = self.numbers.checked_sub(s.ptr.len() + s.val.len())?;
        self.bytes(if s.logical { b"Q" } else { b"P" })?;
        self.count(s.rows)?;
        self.count(s.cols)?;
        self.count(s.val.len())?;
        // Column endpoints and sorted rows, never a dense allocation.
        for &end in &s.ptr[1..] {
            self.count(end)?;
        }
        for (&row, z) in s.row.iter().zip(&s.val) {
            self.count(row)?;
            if s.logical {
                if z.re != 1. || z.im.to_bits() != 0 {
                    return None;
                }
            } else {
                self.bytes(&z.re.to_le_bytes())?;
                self.bytes(&z.im.to_le_bytes())?;
            }
        }
        Some(())
    }

    fn value(&mut self, v: &Data, depth: usize) -> Option<()> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.nodes = self.nodes.checked_sub(1)?;
        match v {
            Data::Empty => self.bytes(b"E"),
            Data::Integer(k, v) => {
                self.extended();
                self.bytes(&[b'I', *k as u8])?;
                self.value(v, depth + 1)
            }
            Data::Vacant(_, _, kind, Some(dims)) => {
                self.extended();
                self.bytes(b"K")?;
                self.count(dims.len())?;
                for &n in dims.iter() {
                    self.count(n)?;
                }
                self.text(kind.name())
            }
            Data::Vacant(r, c, kind, None) => {
                self.extended();
                self.bytes(b"J")?;
                self.count(*r)?;
                self.count(*c)?;
                self.text(kind.name())
            }
            Data::EmptyRow => {
                self.extended();
                self.bytes(b"W")
            }
            Data::Missing => self.bytes(b"M"),
            Data::Text(s) => {
                self.bytes(b"T")?;
                self.text(s)
            }
            Data::Num(m) | Data::Tensor(_, m) => {
                let dims = v.dims();
                let n = volume(&dims).ok()?;
                if n != m.data.len() {
                    return None;
                }
                self.numbers = self.numbers.checked_sub(n)?;
                if m.single && m.logical {
                    return None;
                }
                let plane = m.data.explicit_plane();
                if m.single || plane {
                    self.extended();
                }
                self.bytes(if m.logical {
                    b"L"
                } else if plane {
                    if m.single {
                        b"Y"
                    } else {
                        b"X"
                    }
                } else if m.single {
                    b"U"
                } else {
                    b"N"
                })?;
                self.count(dims.len())?;
                for d in dims {
                    self.count(d)?
                }
                for z in m.data.iter() {
                    if m.single {
                        for value in [z.re, z.im] {
                            let f = value as f32;
                            if f64::from(f).to_bits() != value.to_bits() {
                                return None;
                            }
                            self.bytes(&f.to_le_bytes())?;
                        }
                    } else if m.logical {
                        if z.im.to_bits() != 0 || ![0u64, 1f64.to_bits()].contains(&z.re.to_bits())
                        {
                            return None;
                        }
                        self.bytes(&[z.re as u8])?;
                    } else {
                        self.bytes(&z.re.to_le_bytes())?;
                        self.bytes(&z.im.to_le_bytes())?;
                    }
                }
                Some(())
            }
            Data::Reference(class, id) => {
                self.bytes(if self.store.live(class, *id) {
                    b"H"
                } else {
                    b"D"
                })?;
                self.class(class)?;
                self.bytes(&id.to_le_bytes())
            }
            Data::Object(class, fields, controlled) => {
                self.bytes(if *controlled { b"O" } else { b"V" })?;
                self.class(class)?;
                self.fields(fields, depth + 1)
            }
            Data::Record(fields) => {
                self.bytes(b"R")?;
                self.fields(fields, depth + 1)
            }
            Data::Records(r, c, rows) => {
                self.bytes(b"F")?;
                self.shape(*r, *c, rows.len())?;
                self.nodes = self.nodes.checked_sub(rows.len())?;
                for row in rows {
                    self.fields(row, depth + 1)?
                }
                Some(())
            }
            Data::Cells(r, c, items) | Data::Objects(r, c, items) | Data::Strings(r, c, items) => {
                self.bytes(match v {
                    Data::Objects(..) => b"A",
                    Data::Strings(..) => b"S",
                    _ => b"C",
                })?;
                self.shape(*r, *c, items.len())?;
                for item in items {
                    self.value(item, depth + 1)?
                }
                Some(())
            }
            // Never encode source, function names or captured closures.
            Data::Handle(_) => None,
            Data::Sparse(s) => self.sparse(s),
        }
    }
}

pub(super) fn needs_signed_plane(v: &Data) -> bool {
    matches!(v,Data::Num(m) if !m.logical && !m.single && !m.complex()
        && m.data.iter().any(|z| z.im.to_bits() == (-0.0f64).to_bits()))
}

pub(super) fn encode(session: &Session) -> Option<Vec<u8>> {
    if session.vars.len() > ROOTS {
        return None;
    }
    let mut store = session.references.clone();
    store.retain_reachable(&session.vars).ok()?;
    let mut w = Writer {
        out: PREFIX.to_vec(),
        store: &store,
        numbers: NUMBERS,
        nodes: NODES,
        chars: TEXT,
        object: false,
    };
    w.bytes(&store.cursor().to_le_bytes())?;
    w.fields(&session.vars, 0)?;
    if !w.object {
        // Preserve the canonical bytes of existing mixed snapshots. A bare
        // N-D double or logical cannot use the 2-D MAT recovery path.
        if !session
            .vars
            .values()
            .any(|v| matches!(v, Data::Tensor(..)) || needs_signed_plane(v))
        {
            return None;
        }
        w.extended();
    }
    w.count(store.entries().len())?;
    for (id, class, fields) in store.entries() {
        w.bytes(&id.to_le_bytes())?;
        w.class(class)?;
        w.fields(fields, 0)?;
    }
    Some(w.out)
}

struct Reader<'a> {
    data: &'a [u8],
    numbers: usize,
    nodes: usize,
    chars: usize,
    cursor: u64,
    // Both live and deleted aliases must agree on their class and status.
    ids: BTreeMap<u64, (String, bool)>,
}
impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.data.split_at_checked(n)?;
        self.data = rest;
        Some(head)
    }
    fn byte(&mut self) -> Option<u8> {
        Some(self.bytes(1)?[0])
    }
    fn word(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.bytes(8)?.try_into().ok()?))
    }
    fn count(&mut self, limit: usize) -> Option<usize> {
        let n = u32::from_le_bytes(self.bytes(4)?.try_into().ok()?) as usize;
        (n <= limit).then_some(n)
    }
    fn text(&mut self, limit: usize) -> Option<String> {
        let n = self.count(limit)?;
        self.chars = self.chars.checked_sub(n)?;
        Some(std::str::from_utf8(self.bytes(n)?).ok()?.into())
    }
    fn class(&mut self) -> Option<String> {
        let name = self.text(5 * 63 + 4)?;
        class_name(&name).then_some(name)
    }
    fn fields(&mut self, limit: usize, depth: usize) -> Option<Workspace> {
        let n = self.count(limit.min(self.nodes))?;
        let mut fields = Workspace::new();
        for _ in 0..n {
            let key = self.text(63)?;
            if !valid_name(&key) || fields.contains_key(&key) {
                return None;
            }
            fields.insert(key, self.value(depth)?);
        }
        Some(fields)
    }
    fn sparse(&mut self, logical: bool) -> Option<Data> {
        use crate::{matrix::MAX, sparse::Sparse};
        let rows = self.count(MAX)?;
        let cols = self.count(NUMBERS)?;
        rows.checked_mul(cols)?;
        let n = self.count(NUMBERS)?;
        self.numbers = self.numbers.checked_sub(cols + 1 + n)?;
        let mut ptr = Vec::with_capacity(cols + 1);
        ptr.push(0);
        for _ in 0..cols {
            let end = self.count(n)?;
            if end < *ptr.last()? {
                return None;
            }
            ptr.push(end);
        }
        if *ptr.last()? != n {
            return None;
        }
        let mut row = Vec::with_capacity(n);
        let mut val = Vec::with_capacity(n);
        for j in 0..cols {
            for k in ptr[j]..ptr[j + 1] {
                let i = self.count(rows.checked_sub(1)?)?;
                if k > ptr[j] && i <= row[k - 1] {
                    return None;
                }
                let z = if logical {
                    Z::from(1.)
                } else {
                    Z::new(f64::from_bits(self.word()?), f64::from_bits(self.word()?))
                };
                if z == Z::default() {
                    return None;
                }
                row.push(i);
                val.push(z);
            }
        }
        Some(Data::Sparse(
            Sparse {
                rows,
                cols,
                ptr,
                row,
                val,
                logical,
            }
            .into(),
        ))
    }
    fn numeric(&mut self, logical: bool, single: bool) -> Option<Data> {
        let ndim = self.count(16)?;
        let dims = (0..ndim)
            .map(|_| self.count(NUMBERS))
            .collect::<Option<Vec<_>>>()?;
        let n = volume(&dims).ok()?;
        self.numbers = self.numbers.checked_sub(n)?;
        let bytes = self.bytes(
            n * if logical {
                1
            } else if single {
                8
            } else {
                16
            },
        )?;
        if logical && bytes.iter().any(|&b| b > 1) {
            return None;
        }
        let mut data = Vec::with_capacity(n);
        if single {
            for z in bytes.as_chunks::<8>().0 {
                data.push(Z::new(
                    f32::from_le_bytes(z[..4].try_into().ok()?).into(),
                    f32::from_le_bytes(z[4..].try_into().ok()?).into(),
                ));
            }
        } else if logical {
            data.extend(bytes.iter().map(|&b| Z::from(f64::from(b))));
        } else {
            for z in bytes.as_chunks::<16>().0 {
                let re = f64::from_le_bytes(z[..8].try_into().ok()?);
                let im = f64::from_le_bytes(z[8..].try_into().ok()?);
                data.push(Z::new(re, im));
            }
        }
        Data::shaped(
            dims,
            Matrix {
                rows: 1,
                cols: n,
                logical,
                single,
                data: data.into(),
            },
        )
        .ok()
    }
    fn value(&mut self, depth: usize) -> Option<Data> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.nodes = self.nodes.checked_sub(1)?;
        let tag = self.byte()?;
        match tag {
            b'E' => Some(Data::Empty),
            b'I' => {
                let k = crate::value::IntegerKind::from_id(self.byte()? as usize)?;
                let v = self.value(depth + 1)?;
                k.valid(&v).then(|| Data::Integer(k, Box::new(v)))
            }
            b'K' => {
                let dims = (0..self.count(16)?)
                    .map(|_| self.count(crate::matrix::MAX))
                    .collect::<Option<Vec<_>>>()?;
                Data::vacant_nd(dims, &self.text(14)?).ok()
            }
            b'J' => Data::vacant(
                self.count(crate::matrix::MAX)?,
                self.count(crate::matrix::MAX)?,
                &self.text(14)?,
            )
            .ok(),
            b'W' => Some(Data::EmptyRow),
            b'M' => Some(Data::Missing),
            b'T' => Some(Data::Text(self.text(TEXT)?)),
            b'X' | b'Y' => {
                let mut v = self.numeric(false, tag == b'Y')?;
                if let Data::Num(m) | Data::Tensor(_, m) = &mut v {
                    m.data.mark_complex();
                }
                Some(v)
            }
            b'N' | b'L' | b'U' => self.numeric(tag == b'L', tag == b'U'),
            b'P' | b'Q' => self.sparse(tag == b'Q'),
            b'H' | b'D' => {
                let class = self.class()?;
                let id = self.word()?;
                if id == 0 || id > self.cursor {
                    return None;
                }
                let state = self
                    .ids
                    .entry(id)
                    .or_insert_with(|| (class.clone(), tag == b'H'));
                if state.0 != class || state.1 != (tag == b'H') {
                    return None;
                }
                Some(Data::Reference(class, id))
            }
            b'O' | b'V' => Some(Data::Object(
                self.class()?,
                self.fields(FIELDS, depth + 1)?,
                tag == b'O',
            )),
            b'R' => Some(Data::Record(self.fields(FIELDS, depth + 1)?)),
            b'A' | b'C' | b'S' | b'F' => {
                let r = self.count(MAX_CELLS)?;
                let c = self.count(MAX_CELLS)?;
                let n = r.checked_mul(c)?;
                if n > MAX_CELLS || n > self.nodes || n > self.data.len() || (n == 0 && tag != b'C')
                {
                    return None;
                }
                if tag == b'F' {
                    self.nodes -= n;
                    let rows = (0..n)
                        .map(|_| self.fields(FIELDS, depth + 1))
                        .collect::<Option<Vec<_>>>()?;
                    if rows.iter().any(|row| row.keys().ne(rows[0].keys())) {
                        return None;
                    }
                    return Some(Data::Records(r, c, rows));
                }
                let items = (0..n)
                    .map(|_| self.value(depth + 1))
                    .collect::<Option<Vec<_>>>()?;
                match tag {
                    b'A' if n > 1
                        && items.iter().all(|v| {
                            matches!(v, Data::Object(..) | Data::Reference(..))
                                && v.kind() == items[0].kind()
                                && v.reference() == items[0].reference()
                        }) =>
                    {
                        Some(Data::Objects(r, c, items))
                    }
                    b'S' if items
                        .iter()
                        .all(|v| matches!(v, Data::Text(_) | Data::Missing)) =>
                    {
                        Some(Data::Strings(r, c, items))
                    }
                    b'C' => Some(Data::Cells(r, c, items)),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

pub(super) fn decode(raw: &[u8]) -> Option<Session> {
    let mut r = Reader {
        data: raw,
        numbers: NUMBERS,
        nodes: NODES,
        chars: TEXT,
        cursor: 0,
        ids: BTreeMap::new(),
    };
    r.cursor = r.word()?;
    if r.cursor > u64::MAX - references::LIMIT as u64 {
        return None;
    }
    let vars = r.fields(ROOTS, 0)?;
    check(&vars).ok()?;
    let count = r.count(references::LIMIT)?;
    let mut entries = Vec::new();
    for _ in 0..count {
        entries.push((r.word()?, r.class()?, r.fields(FIELDS, 0)?));
    }
    if !r.data.is_empty() {
        return None;
    }
    // A deleted id must never keep a live entry reachable under another
    // class name. Every table slot must have a matching live edge.
    if r.ids.values().filter(|(_, live)| *live).count() != count {
        return None;
    }
    let mut store = references::Store::from_checkpoint(r.cursor, entries)?;
    for (id, (name, live)) in r.ids {
        if live != store.live(&name, id) {
            return None;
        }
    }
    // A disconnected or unreferenced entry cannot be part of this workspace.
    store.retain_reachable(&vars).ok()?;
    if store.entries().len() != count {
        return None;
    }
    Some(Session {
        vars,
        references: store,
        ..Session::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn specimen() -> Session {
        let mut s = Session::default();
        let fields = Workspace::from([(
            "N".into(),
            Data::scalar(Z::new(-0., f64::from_bits(0x7ff8000000000032))),
        )]);
        s.references =
            references::Store::from_checkpoint(13, vec![(12, "Test".into(), fields)]).unwrap();
        s.vars
            .insert("a".into(), Data::Reference("Test".into(), 12));
        s.vars
            .insert("b".into(), Data::Reference("Test".into(), 13));
        s
    }
    #[test]
    fn extended_graph_is_canonical_and_rejects_malformed_sparse_columns() {
        let mut session = specimen();
        session.run("x=sparse([1 8],[1 1],[3+4i -2],8,3); y=sparse(logical([0 1;1 0])); f=single(1.25); bag={x y f};").unwrap();
        let frame = session.snapshot().unwrap();
        assert_eq!(&frame[..8], EXTENDED);
        let mut restored = Session::default();
        for n in 0..frame.len() {
            assert!(restored.restore_checkpoint(&frame[..n]).is_err());
            assert!(restored.vars.is_empty());
        }
        let start = frame
            .windows(9)
            .position(|w| w == b"P\x08\0\0\0\x03\0\0\0")
            .unwrap();
        for (index, word) in [(0, 0u32), (13, 3), (17, 0), (21, 1), (25, 8), (45, 0)] {
            let mut bad = frame.clone();
            if index == 0 {
                bad[..8].copy_from_slice(PREFIX);
            } else {
                bad[start + index..start + index + 4].copy_from_slice(&word.to_le_bytes());
            }
            assert!(restored.restore_checkpoint(&bad).is_err());
        }
        restored.restore_checkpoint(&frame).unwrap();
        assert_eq!(restored.snapshot().unwrap(), frame);
        assert!(
            matches!(&restored.vars["x"],Data::Sparse(m) if m.val==[Z::new(3.,4.),Z::from(-2.)])
        );
        assert!(matches!(&restored.vars["y"],Data::Sparse(m) if m.logical));
        assert!(matches!(&restored.vars["f"],Data::Num(m) if m.single));
    }
    #[test]
    fn exact_float_bits_and_all_truncated_frames() {
        let src = specimen();
        let bytes = src.snapshot().unwrap();
        let mut dst = Session::default();
        for n in 0..bytes.len() {
            assert!(dst.restore_checkpoint(&bytes[..n]).is_err());
            assert!(dst.vars.is_empty());
        }
        dst.restore_checkpoint(&bytes).unwrap();
        assert_eq!(dst.snapshot().unwrap(), bytes);
        let (_, _, fields) = dst.references.entries().next().unwrap();
        let Data::Num(m) = &fields["N"] else { panic!() };
        assert_eq!(m.data[0].re.to_bits(), (-0f64).to_bits());
        assert_eq!(m.data[0].im.to_bits(), 0x7ff8000000000032);
    }
    #[test]
    fn rejects_dangling_and_inconsistent_aliases_without_installing_data() {
        let bytes = specimen().snapshot().unwrap();
        let marker = |tag: u8| {
            bytes
                .windows(9)
                .position(|v| v[0] == tag && &v[5..] == b"Test")
                .unwrap()
        };
        let active = marker(b'H');
        let deleted = marker(b'D');
        let mut dst = Session::default();
        for (i, b) in [
            (active, b'D'),
            (active, b'!'),
            (deleted, b'H'),
            (active + 5, b'X'),
            (active + 9, 0),
            (active + 9, 11),
            (deleted + 9, 12),
            (deleted + 9, 14),
            (active + 1, 255),
            (active - 1, b'!'),
            (deleted - 1, b'a'),
            (16, 255),
        ] {
            let mut damaged = bytes.clone();
            damaged[i] = b;
            assert_eq!(
                dst.restore_checkpoint(&damaged).unwrap_err(),
                "MFV_INVALID_CHECKPOINT",
                "offset {i}"
            );
            assert!(dst.vars.is_empty());
        }
        let mut trailing = bytes;
        trailing.push(0);
        assert!(dst.restore_checkpoint(&trailing).is_err());
        assert!(dst.restore_checkpoint(&vec![0; LIMIT + 1]).is_err());
    }
}
