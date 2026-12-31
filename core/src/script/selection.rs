//! Numeric selections in MATLAB storage order. Store each subscript once,
//! without expanding the Cartesian product into a vector of cell offsets.
use super::{Parser, Result, M, MAX, V, Z};

enum Axis {
    All(usize),
    List(Vec<usize>),
}

impl Axis {
    fn len(&self) -> usize {
        match self {
            Self::All(n) => *n,
            Self::List(ids) => ids.len(),
        }
    }

    fn consecutive(&self) -> Option<usize> {
        match self {
            Self::All(_) => Some(0),
            Self::List(ids) if ids.windows(2).all(|p| p[0] + 1 == p[1]) => ids.first().copied(),
            _ => None,
        }
    }
}

pub(super) struct Selection {
    shape: Vec<usize>,
    linear: bool,
    resize: Option<(usize, usize)>,
    count: usize,
    base: usize,
    width: usize,
    axes: Vec<(Axis, usize)>,
}

impl Selection {
    pub(super) fn single_cell(&self) -> bool {
        self.count == 1 && self.axes.is_empty() && self.resize.is_none()
    }

    fn push(&mut self, axis: Axis, stride: usize) -> Result<()> {
        let len = axis.len();
        if self.count.saturating_mul(len) > MAX {
            return Err("Sélection trop grande".into());
        }
        self.count *= len;
        if self.count == 0 {
            return Ok(());
        }
        if len == 1 || (self.axes.is_empty() && self.width == stride) {
            if let Some(first) = axis.consecutive() {
                self.base += first * stride;
                self.width *= len;
                return Ok(());
            }
        }
        self.axes.push((axis, stride));
        Ok(())
    }

    // At most 16 axes. The last axis is the outer loop, including for
    // unsorted and repeated indices. Later writes therefore win.
    fn blocks(&self, mut visit: impl FnMut(usize)) {
        fn walk(axes: &[(Axis, usize)], base: usize, visit: &mut impl FnMut(usize)) {
            match axes.split_last() {
                Some(((Axis::All(n), stride), rest)) => {
                    for i in 0..*n {
                        walk(rest, base + i * stride, visit);
                    }
                }
                Some(((Axis::List(ids), stride), rest)) => {
                    for &i in ids {
                        walk(rest, base + i * stride, visit);
                    }
                }
                None => visit(base),
            }
        }
        if self.count != 0 {
            walk(&self.axes, self.base, &mut visit);
        }
    }

    fn covers(&self, m: &M) -> bool {
        self.axes.is_empty() && self.base == 0 && self.width == m.data.len()
    }

    pub(super) fn read(self, mut m: M) -> Result<V> {
        if self.count == 0 {
            return Ok(V::Empty);
        }
        if !self.covers(&m) {
            let mut values = Vec::with_capacity(self.count);
            self.blocks(|at| values.extend_from_slice(&m.data[at..at + self.width]));
            m.data = values.into();
        }
        V::shaped(self.shape, m)
    }

    pub(super) fn apply(self, m: &mut M, rhs: M) {
        if self.count == 0 {
            return;
        }
        if let Some((rows, cols)) = self.resize {
            // The common case is a contiguous extension. Preserve spare
            // capacity across loop iterations and detach shared buffers once.
            m.data.resize(rows * cols, Z::default());
            if rows != m.rows && m.cols > 1 {
                // Relocate the old columns backwards before clearing the gap
                // below each one. The new columns already contain zeros.
                let data = m.data.as_mut_slice();
                for j in (0..m.cols).rev() {
                    data.copy_within(j * m.rows..(j + 1) * m.rows, j * rows);
                    data[j * rows + m.rows..(j + 1) * rows].fill(Z::default());
                }
            }
            m.rows = rows;
            m.cols = cols;
        }
        let rhs = if m.single && !rhs.single {
            rhs.precision(true)
        } else {
            rhs
        };
        if self.covers(m) && rhs.data.len() == self.count && m.logical == rhs.logical {
            m.data = rhs.data;
            return;
        }
        if self.single_cell() {
            m.data.assign(&[self.base], &rhs.data, m.logical);
            return;
        }
        // Keep exact index provenance on short assignments to support the
        // incremental product cache. Long updates invalidate it once.
        if self.count <= crate::matrix::MAX_EDITS {
            let mut indices = [0; crate::matrix::MAX_EDITS];
            let mut p = 0;
            self.blocks(|at| {
                for k in at..at + self.width {
                    indices[p] = k;
                    p += 1;
                }
            });
            m.data.assign(&indices[..p], &rhs.data, m.logical);
            return;
        }
        // For large ordered writes into a shared snapshot, skip the old
        // contents of every overwritten run. Repeated or reversed indices
        // must still use the original last-write-wins loop below.
        if self.width >= 16
            && self.count >= m.data.len() / 4
            && m.data.shared()
            && self.axes.iter().all(|(axis, _)| match axis {
                Axis::All(_) => true,
                Axis::List(ids) => ids.windows(2).all(|p| p[0] < p[1]),
            })
        {
            m.data
                .replace_ordered(self.width, &rhs.data, m.logical, |visit| self.blocks(visit));
            return;
        }
        let dst = m.data.as_mut_slice();
        let logical = |v: Z| Z::from((v != Z::default()) as u8 as f64);
        if let [v] = rhs.data.as_slice() {
            let value = if m.logical { logical(*v) } else { *v };
            self.blocks(|at| dst[at..at + self.width].fill(value));
        } else {
            let mut from = rhs.data.chunks_exact(self.width);
            self.blocks(|at| {
                let src = from.next().expect("prevalidated selection");
                let block = &mut dst[at..at + self.width];
                if m.logical && !rhs.logical {
                    for (to, &v) in block.iter_mut().zip(src) {
                        *to = logical(v);
                    }
                } else {
                    block.copy_from_slice(src);
                }
            });
        }
    }
}

impl Parser<'_> {
    pub(super) fn selection(&mut self, dims: &[usize]) -> Result<Selection> {
        self.select_numeric(dims, false)
    }

    fn select_numeric(&mut self, dims: &[usize], assignment: bool) -> Result<Selection> {
        let mut depth = 0;
        let mut axes = 1;
        for token in &self.t[self.at..] {
            match token.s {
                "(" | "[" | "{" => depth += 1,
                ")" if depth == 0 => break,
                ")" | "]" | "}" => depth -= 1,
                "," if depth == 0 => axes += 1,
                _ => {}
            }
        }
        if axes > 16 {
            return Err("Trop d’indices".into());
        }
        let mut result = Selection {
            shape: Vec::with_capacity(axes.max(2)),
            linear: axes == 1,
            resize: None,
            count: 1,
            base: 0,
            width: 1,
            axes: Vec::new(),
        };
        // Preserve the original value of end on each axis. Grow only dense
        // matrices in two dimensions and unambiguous linear vectors.
        let grow = assignment && dims.len() == 2 && (axes == 2 || axes == 1 && dims.contains(&1));
        let mut target = (dims[0], dims[1]);
        let mut stride = 1;
        for axis in 0..axes {
            if axis > 0 {
                self.expect(",")?;
            }
            let n = if axis + 1 == axes && axis < dims.len() {
                dims[axis..].iter().product()
            } else {
                dims.get(axis).copied().unwrap_or(1)
            };
            let colon = self.take(":");
            let (idx, mut r, mut c) = if colon {
                (Axis::All(n), n, 1)
            } else {
                let (ids, r, c) = self.indices_with_limit(n, if grow { MAX } else { n })?;
                if grow {
                    let required = ids.iter().max().map_or(n, |i| n.max(i + 1));
                    if axes == 2 && axis == 0 || axes == 1 && dims[0] > 1 {
                        target.0 = required;
                    } else {
                        target.1 = required;
                    }
                    if target.0.saturating_mul(target.1) > MAX {
                        return Err("Matrice agrandie trop grande".into());
                    }
                }
                (Axis::List(ids), r, c)
            };
            if axes == 1 {
                if (r, c) == (0, 0) {
                    (r, c) = (idx.len(), 1);
                }
                if !colon && dims.len() == 2 && (r == 1 || c == 1) {
                    if dims[0] == 1 {
                        (r, c) = (1, idx.len());
                    } else if dims[1] == 1 {
                        (r, c) = (idx.len(), 1);
                    }
                }
                result.shape.extend([r, c]);
            } else {
                result.shape.push(idx.len());
            }
            result.push(idx, stride)?;
            stride *= if grow && axis == 0 { target.0 } else { n };
        }
        if grow && result.count > 0 && target != (dims[0], dims[1]) {
            result.resize = Some(target);
        }
        self.expect(")")?;
        Ok(result)
    }

    pub(super) fn numeric_update(
        &mut self,
        dims: &[usize],
        logical: bool,
    ) -> Result<(Selection, M)> {
        let selection = self.select_numeric(dims, true)?;
        self.expect("=")?;
        let rhs = self.expr(0, false)?;
        let compatible = |shape: &[usize]| {
            selection.linear
                || selection
                    .shape
                    .iter()
                    .filter(|&&d| d != 1)
                    .eq(shape.iter().filter(|&&d| d != 1))
        };
        let value = match rhs {
            V::Missing if !logical => M::scalar(f64::NAN),
            V::Num(m) if m.data.len() == 1 || compatible(&[m.rows, m.cols]) => m,
            V::Tensor(shape, m) if compatible(&shape) => m,
            V::Num(_) | V::Tensor(..) => {
                return Err("Dimensions incompatibles pour l’affectation".into())
            }
            _ => return Err("Valeurs numériques attendues".into()),
        };
        if value.data.len() != 1 && value.data.len() != selection.count {
            return Err("Dimensions incompatibles pour l’affectation".into());
        }
        Ok((selection, value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cache::Cache, script, Session, Workspace};

    fn get<'a>(vars: &'a Workspace, id: &str) -> &'a M {
        match &vars[id] {
            V::Num(m) | V::Tensor(_, m) => m,
            _ => panic!("numeric variable expected"),
        }
    }

    #[test]
    fn blocks_and_pages_reuse_unique_storage_until_aliasing() {
        let mut vars = Workspace::new();
        let mut cache = Cache::default();
        let mut run = |vars: &mut Workspace, code: &str| {
            script::run(
                code,
                vars,
                &Default::default(),
                &mut cache,
                &mut Default::default(),
            )
            .unwrap();
        };
        run(&mut vars, "A=zeros(128,128); T=zeros(32,16,4,8);");
        let a = get(&vars, "A").data.as_ptr();
        let t = get(&vars, "T").data.as_ptr();
        run(
            &mut vars,
            "A(9:89,2:7)=5; A(:,end)=1:128; T(:,:,2:3,:)=2; T(:,:,:,1)=reshape(1:2048,32,16,4);",
        );
        assert_eq!(get(&vars, "A").data.as_ptr(), a);
        assert_eq!(get(&vars, "T").data.as_ptr(), t);
        assert_eq!(get(&vars, "A").get(8, 1), Z::from(5.));
        assert_eq!(get(&vars, "A").get(127, 127), Z::from(128.));
        let before = get(&vars, "T").data.to_vec();
        run(
            &mut vars,
            "saved=T; T(:,:,2:4,1)=T(:,:,1:3,1); T(:,:,1,end)=4i;",
        );
        assert_ne!(get(&vars, "T").data.as_ptr(), t);
        assert_eq!(get(&vars, "saved").data.as_ptr(), t);
        assert_eq!(get(&vars, "saved").data.as_slice(), before);
        assert_eq!(&get(&vars, "T").data[512..2048], &before[..1536]);
        assert!(get(&vars, "T").complex());
        assert!(!get(&vars, "saved").complex());
        run(&mut vars, "U=T(:); B=zeros(128,128); B(:)=U;");
        assert_eq!(get(&vars, "T").data.as_ptr(), get(&vars, "U").data.as_ptr());
        assert_eq!(get(&vars, "B").data.as_ptr(), get(&vars, "U").data.as_ptr());
    }

    #[test]
    fn masks_repeated_indices_and_collapsed_axes_follow_column_order() {
        let mut s = Session::default();
        s.run("T=reshape(1:24,2,3,4); T(2,:,[2 4])=[7 10;8 11;9 12]; T(:,[1 1],1)=[3 5;4 6]; C=T(:,end); E=T(:,2:3,4,1); L=false(2,3,4); L(:,:,3)=[1 0 2; 0 0 3]; P=[true false]; T(P,:,1)=0;").unwrap();
        assert_eq!(get(&s.vars, "C").data.as_slice(), [23., 12.].map(Z::from));
        assert_eq!(
            get(&s.vars, "E").data.as_slice(),
            [21., 11., 23., 12.].map(Z::from)
        );
        assert_eq!(
            &get(&s.vars, "T").data[..6],
            [0., 6., 0., 4., 0., 6.].map(Z::from)
        );
        assert!(get(&s.vars, "L").logical);
        assert_eq!(
            &get(&s.vars, "L").data[12..18],
            [1., 0., 0., 0., 1., 1.].map(Z::from)
        );
    }

    #[test]
    fn failed_block_updates_keep_shapes_aliases_and_old_values() {
        let mut s = Session::default();
        s.run("T=reshape(1:60,3,4,5); S=T;").unwrap();
        let initial = get(&s.vars, "T").data.clone();
        for invalid in [
            "T(:,:,3)=ones(4,3);",
            "T(:,1,:)=ones(5,3);",
            "T(1:2,:,1:3)=ones(3,4,2);",
            "T(1:2,:,1:3)=ones(2,4);",
            "T(:,2,1)=10; T(:,:,6)=1;",
            "T(:,:,1)=T(:,:,2); T(1,1,1)=noSuchValue;",
            "T(1:1000,1:1001,:)=0;",
        ] {
            assert!(s.run(invalid).is_err(), "{invalid}");
            for id in ["T", "S"] {
                assert_eq!(s.vars[id].dims(), [3, 4, 5]);
                assert_eq!(get(&s.vars, id).data.as_ptr(), initial.as_ptr());
                assert_eq!(get(&s.vars, id).data.as_slice(), initial.as_slice());
            }
        }
    }
}
