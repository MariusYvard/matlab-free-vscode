//! Homogeneous, column-major arrays of MATLAB value and handle objects.
use super::*;

impl V {
    pub(super) fn objects(&self) -> &[V] {
        if let V::Objects(_, _, items) = self {
            items
        } else {
            std::slice::from_ref(self)
        }
    }

    fn into_objects(self) -> Vec<V> {
        if let V::Objects(_, _, items) = self {
            items
        } else {
            vec![self]
        }
    }

    fn object_array(rows: usize, cols: usize, mut items: Vec<V>) -> Result<V> {
        if items.is_empty()
            || items.len() > MAX_CELLS
            || rows.checked_mul(cols) != Some(items.len())
        {
            return Err("Tableau d’objets vide, trop grand ou de forme incorrecte".into());
        }
        if items.len() == 1 {
            return Ok(items.pop().unwrap());
        }
        let out = V::Objects(rows, cols, items);
        if out.weight(0)? > 2 * MAX {
            return Err("Tableau d’objets trop grand".into());
        }
        Ok(out)
    }

    fn same_class(&self, other: &V) -> Result<()> {
        if self.object()
            && other.object()
            && self.kind() == other.kind()
            && self.reference() == other.reference()
        {
            Ok(())
        } else {
            Err("Un tableau d’objets doit contenir une seule classe".into())
        }
    }

    pub(super) fn join_objects(self, other: V, vertical: bool) -> Result<V> {
        self.same_class(&other)?;
        let (r, c) = self.shape();
        let (h, w) = other.shape();
        if (!vertical && r != h) || (vertical && c != w) {
            return Err("Dimensions d’objets incompatibles".into());
        }
        let mut a = self.into_objects();
        let b = other.into_objects();
        if !vertical {
            a.extend(b);
            return Self::object_array(r, c + w, a);
        }
        let mut out = Vec::with_capacity(a.len() + b.len());
        let (mut left, mut right) = (a.into_iter(), b.into_iter());
        for _ in 0..c {
            out.extend(left.by_ref().take(r));
            out.extend(right.by_ref().take(h));
        }
        Self::object_array(r + h, c, out)
    }

    pub(super) fn select_objects(&self, rows: usize, cols: usize, ids: &[usize]) -> Result<V> {
        if ids.is_empty() || ids.len() > MAX_CELLS {
            return Err("Sélection d’objets vide ou trop grande".into());
        }
        let items = self.objects();
        let mut out = Vec::with_capacity(ids.len());
        let mut weight = 0;
        for &id in ids {
            let item = &items[id];
            weight += item.weight(0)? + 8;
            if weight > 2 * MAX {
                return Err("Sélection d’objets trop grande".into());
            }
            out.push(item.clone())
        }
        Self::object_array(rows, cols, out)
    }

    pub(super) fn object_shape(self, rows: usize, cols: usize, repeat: bool) -> Result<V> {
        if !repeat {
            return Self::object_array(rows, cols, self.into_objects());
        }
        let (r, c) = self.shape();
        if rows > MAX_CELLS / r || cols > MAX_CELLS / c || r * rows > MAX_CELLS / (c * cols) {
            return Err("Répétition d’objets trop grande".into());
        }
        let nr = r * rows;
        let ids = (0..nr * c * cols)
            .map(|k| k % r + (k / nr % c) * r)
            .collect::<Vec<_>>();
        self.select_objects(nr, c * cols, &ids)
    }
}

impl Parser<'_> {
    pub(super) fn object_set(&mut self, slot: &mut V, depth: usize) -> Result<()> {
        let (mut r, mut c) = slot.shape();
        let (nr, nc, indices) = self.offsets(r, c, false, true)?;
        if indices.is_empty() || indices.len() > MAX_CELLS {
            return Err("Sélection d’objets vide ou trop grande".into());
        }
        let mut items = std::mem::replace(slot, V::Empty).into_objects();
        if self.take("=") {
            let rhs = self.expr(0, false)?;
            items[0].same_class(&rhs)?;
            let values = rhs.objects();
            if values.len() != 1
                && (values.len() != indices.len() || nr > 1 && nc > 1 && rhs.shape() != (nr, nc))
            {
                return Err("Dimensions incompatibles pour l’affectation d’objets".into());
            }
            let mut weight = items
                .iter()
                .try_fold(0, |sum, v| v.weight(0).map(|w| sum + w))?;
            for (k, &index) in indices.iter().enumerate() {
                let value = &values[k % values.len()];
                if index == items.len() {
                    if indices.len() != 1 || items.len() >= MAX_CELLS {
                        return Err("Extension d’un seul objet à la fois".into());
                    }
                    if r == 1 {
                        c += 1
                    } else {
                        r += 1
                    }
                    items.push(value.clone());
                } else {
                    weight = weight - items[index].weight(0)? + value.weight(0)?;
                    if weight > 2 * MAX {
                        return Err("Tableau d’objets trop grand".into());
                    }
                    items[index] = value.clone();
                }
            }
        } else {
            if indices.len() != 1 || indices[0] >= items.len() {
                return Err("Sélectionnez un seul objet pour écrire sa propriété".into());
            }
            self.set(&mut items[indices[0]], depth + 1)?;
        }
        *slot = V::object_array(r, c, items)?;
        Ok(())
    }

    // Inside brackets a property reference is a comma-separated list.
    // Combine the common scalar-numeric case without repeated concatenation.
    pub(super) fn object_list(&mut self, items: Vec<V>, field: &str) -> Result<V> {
        let mut values = Vec::with_capacity(items.len());
        let mut weight = 0;
        for object in items {
            let value = self.read_property(object, field)?;
            weight += value.weight(0)?;
            if weight > 2 * MAX {
                return Err("Liste de propriétés trop grande".into());
            }
            values.push(value);
        }
        if values
            .iter()
            .all(|v| matches!(v,V::Num(m) if m.data.len()==1))
        {
            let logical = values.iter().all(|v| matches!(v,V::Num(m) if m.logical));
            return Ok(V::Num(
                M::new(1, values.len(), |_, i| match &values[i] {
                    V::Num(m) => m.data[0],
                    _ => unreachable!(),
                })?
                .typed(logical),
            ));
        }
        let mut values = values.into_iter();
        let first = values.next().unwrap();
        values.try_fold(first, |a, b| text::join_literal(a, b, false))
    }
}
