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

    pub(super) fn object_array(rows: usize, cols: usize, mut items: Vec<V>) -> Result<V> {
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

    pub(super) fn reshape_objects(mut args: Vec<V>, repeat: bool) -> Result<V> {
        let object = args.remove(0);
        let count = object.objects().len();
        let (rows, cols) = match args.as_slice() {
            [V::Num(m)] if m.data.len() <= 2 => {
                let dims = m.real_data()?;
                match dims.as_slice() {
                    [n] if repeat => (matrix::count(*n)?, matrix::count(*n)?),
                    [r, c] => (matrix::count(*r)?, matrix::count(*c)?),
                    _ => return Err("Deux dimensions attendues".into()),
                }
            }
            [V::Empty, n] if !repeat => {
                let cols = matrix::count(n.clone().number()?)?;
                (count / cols, cols)
            }
            [n, V::Empty] if !repeat => {
                let rows = matrix::count(n.clone().number()?)?;
                (rows, count / rows)
            }
            [r, c] => (
                matrix::count(r.clone().number()?)?,
                matrix::count(c.clone().number()?)?,
            ),
            _ => return Err("Deux dimensions attendues".into()),
        };
        object.object_shape(rows, cols, repeat)
    }

    fn object_shape(self, rows: usize, cols: usize, repeat: bool) -> Result<V> {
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
    // Filling a gap calls the default constructor once. Each missing
    // element of a handle array receives its own identity and a field copy.
    pub(super) fn fill_objects(&mut self, shape: (usize, usize), mut items: Vec<V>) -> Result<V> {
        if let Some(first) = items.iter().position(|v| matches!(v, V::Empty)) {
            let exemplar = items
                .iter()
                .find(|v| v.object())
                .ok_or("Objet initial attendu")?;
            let prototype = self.construct(exemplar.kind(), Vec::new(), 1)?.remove(0);
            exemplar.same_class(&prototype)?;
            let weight = prototype.weight(0)?;
            if weight > 2 * MAX / items.iter().filter(|v| matches!(v, V::Empty)).count() {
                return Err("Tableau d’objets trop grand".into());
            }
            for item in &mut items[first + 1..] {
                if matches!(item, V::Empty) {
                    *item = if let V::Reference(class, id) = &prototype {
                        let fields = self.references.fields(class, *id)?.clone();
                        self.references.create(class, fields)?
                    } else {
                        prototype.clone()
                    }
                }
            }
            items[first] = prototype;
        }
        V::object_array(shape.0, shape.1, items)
    }

    pub(super) fn object_set(&mut self, slot: &mut V, depth: usize) -> Result<()> {
        let (r, c) = slot.shape();
        let mut shape = (r, c);
        let (nr, nc, indices) = self.offsets(r, c, false, Some(&mut shape))?;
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
            if shape != (r, c) {
                let mut expanded = vec![V::Empty; shape.0 * shape.1];
                for (k, item) in items.into_iter().enumerate() {
                    expanded[k % r + k / r * shape.0] = item;
                }
                items = expanded;
            }
            let mut weight = items
                .iter()
                .try_fold(0, |sum, v| v.weight(0).map(|w| sum + w))?;
            for (k, &index) in indices.iter().enumerate() {
                let value = &values[k % values.len()];
                weight = weight - items[index].weight(0)? + value.weight(0)?;
                if weight > 2 * MAX {
                    return Err("Tableau d’objets trop grand".into());
                }
                items[index] = value.clone();
            }
        } else {
            if indices.len() != 1 || shape != (r, c) {
                return Err("Sélectionnez un seul objet pour écrire sa propriété".into());
            }
            self.set(&mut items[indices[0]], depth + 1)?;
        }
        *slot = self.fill_objects(shape, items)?;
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
        Self::combine_list(values)
    }

    pub(super) fn combine_list(values: Vec<V>) -> Result<V> {
        if values.is_empty() {
            return Ok(V::Empty);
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
