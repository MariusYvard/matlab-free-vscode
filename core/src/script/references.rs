//! Session-local identity. The transactional copy shares immutable entries
//! until first write. Objects contain ids, never owning pointers to objects.
use super::*;
use std::{collections::BTreeSet, sync::Arc};

pub(crate) const LIMIT: usize = 4096;

#[derive(Clone)]
struct Entry {
    class: String,
    fields: Workspace,
    weight: usize,
}

#[derive(Clone, Default)]
pub(crate) struct Store {
    // The generator has the same lifetime and rollback policy as handles.
    pub(crate) random: Option<Arc<super::uniform::Twister>>,
    next: u64,
    entries: BTreeMap<u64, Arc<Entry>>,
    weight: usize,
}

impl Store {
    pub(super) fn delete(&mut self, object: &V) -> Result<()> {
        if !object.reference() {
            return Err("delete attend uniquement un objet handle MATLAB".into());
        }
        for item in object.objects() {
            let V::Reference(class, id) = item else {
                unreachable!()
            };
            if self.live(class, *id) {
                self.weight -= self.entries.remove(id).unwrap().weight;
            }
        }
        Ok(())
    }

    pub(super) fn isvalid(&self, object: &V) -> Result<V> {
        if !object.reference() {
            return Err("isvalid attend un objet handle".into());
        }
        let (r, c) = object.shape();
        let objects = object.objects();
        Ok(V::Num(
            M::new(r, c, |i, j| {
                let V::Reference(class, id) = &objects[i + j * r] else {
                    unreachable!()
                };
                f64::from(self.live(class, *id))
            })?
            .typed(true),
        ))
    }

    pub(super) fn compare(&self, left: &V, right: &V, op: &str) -> Result<V> {
        if !left.reference() || !right.reference() {
            return Err("Deux références handle attendues".into());
        }
        let (r, c) = left.shape();
        let (h, w) = right.shape();
        if op == "isequal" && (r, c) != (h, w) {
            return Ok(V::boolean(false));
        }
        if (r, c) != (h, w) && r * c != 1 && h * w != 1 {
            return Err("Dimensions de handles incompatibles".into());
        }
        let (a, b) = (left.objects(), right.objects());
        let eq = |k: usize| {
            let V::Reference(class, id) = &a[k % a.len()] else {
                unreachable!()
            };
            let V::Reference(other, value) = &b[k % b.len()] else {
                unreachable!()
            };
            class == other && id == value
        };
        if op == "isequal" {
            return Ok(V::boolean((0..a.len()).all(eq)));
        }
        let rows = r.max(h);
        Ok(V::Num(
            M::new(rows, c.max(w), |i, j| {
                f64::from(eq(i + j * rows) != (op == "ne"))
            })?
            .typed(true),
        ))
    }

    pub(super) fn create(&mut self, class: &str, fields: Workspace) -> Result<V> {
        let id = self
            .next
            .checked_add(1)
            .ok_or("Identités handle épuisées")?;
        self.insert(id, class, fields)?;
        self.next = id;
        Ok(V::Reference(class.into(), id))
    }

    fn insert(&mut self, id: u64, class: &str, fields: Workspace) -> Result<()> {
        let weight = fields
            .values()
            .try_fold(8 * fields.len() + 1, |sum, v| v.weight(0).map(|w| sum + w))?;
        if self.entries.len() >= LIMIT || self.weight + weight > 2 * MAX {
            return Err("Budget des objets handle dépassé".into());
        }
        self.entries.insert(
            id,
            Arc::new(Entry {
                class: class.into(),
                fields,
                weight,
            }),
        );
        self.weight += weight;
        Ok(())
    }

    pub(crate) fn cursor(&self) -> u64 {
        self.next
    }

    pub(crate) fn entries(&self) -> impl ExactSizeIterator<Item = (u64, &str, &Workspace)> {
        self.entries
            .iter()
            .map(|(&id, e)| (id, e.class.as_str(), &e.fields))
    }

    // Only the checkpoint reader may rebuild existing identities. Deleted
    // references remain absent from the table, below the allocation cursor.
    pub(crate) fn from_checkpoint(
        next: u64,
        entries: Vec<(u64, String, Workspace)>,
    ) -> Option<Self> {
        let mut store = Self {
            next,
            ..Self::default()
        };
        let mut previous = 0;
        for (id, class, fields) in entries {
            if id <= previous || id > next {
                return None;
            }
            store.insert(id, &class, fields).ok()?;
            previous = id;
        }
        Some(store)
    }

    pub(crate) fn live(&self, class: &str, id: u64) -> bool {
        self.entries.get(&id).is_some_and(|e| e.class == class)
    }

    pub(super) fn fields(&self, class: &str, id: u64) -> Result<&Workspace> {
        self.entries
            .get(&id)
            .filter(|e| e.class == class)
            .map(|e| &e.fields)
            .ok_or_else(|| format!("Objet {class} supprimé ou invalide"))
    }

    pub(super) fn update_class(
        &mut self,
        class: &str,
        build: impl Fn(&Workspace) -> Result<Workspace>,
    ) -> Result<()> {
        for entry in self.entries.values_mut().filter(|e| e.class == class) {
            let fields = build(&entry.fields)?;
            let weight = fields
                .values()
                .try_fold(8 * fields.len() + 1, |sum, v| v.weight(0).map(|w| sum + w))?;
            let total = self.weight - entry.weight + weight;
            if total > 2 * MAX {
                return Err("Budget des objets handle dépassé".into());
            }
            *entry = Arc::new(Entry {
                class: class.to_owned(),
                fields,
                weight,
            });
            self.weight = total;
        }
        Ok(())
    }

    pub(super) fn write(&mut self, class: &str, id: u64, key: &str, value: V) -> Result<()> {
        let old = self
            .fields(class, id)?
            .get(key)
            .ok_or("Propriété inconnue")?
            .weight(0)?;
        let new = value.weight(0)?;
        if self.weight - old + new > 2 * MAX {
            return Err("Budget des objets handle dépassé".into());
        }
        let entry = Arc::make_mut(self.entries.get_mut(&id).unwrap());
        entry.fields.insert(key.into(), value);
        entry.weight = entry.weight - old + new;
        self.weight = self.weight - old + new;
        Ok(())
    }

    // Trace by id instead of recursive dereference: cycles terminate, aliases
    // count once and references captured by anonymous functions remain live.
    pub(crate) fn retain_reachable(&mut self, vars: &Workspace) -> Result<()> {
        if self.entries.is_empty() {
            return Ok(());
        }
        fn mark(v: &V, ids: &mut Vec<u64>) {
            match v {
                V::Reference(_, id) => ids.push(*id),
                V::Object(_, fields, _) | V::Record(fields) => {
                    fields.values().for_each(|v| mark(v, ids))
                }
                V::Objects(_, _, items) | V::Cells(_, _, items) => {
                    items.iter().for_each(|v| mark(v, ids))
                }
                V::Records(_, _, rows) => rows
                    .iter()
                    .flat_map(|m| m.values())
                    .for_each(|v| mark(v, ids)),
                V::Handle(f) => {
                    if let value::Handle::Anonymous { captured, .. } = f.as_ref() {
                        captured.values().for_each(|v| mark(v, ids))
                    }
                }
                _ => {}
            }
        }
        let mut pending = Vec::new();
        let mut seen = BTreeSet::new();
        for value in vars.values() {
            mark(value, &mut pending)
        }
        while let Some(id) = pending.pop() {
            if seen.insert(id) {
                if let Some(entry) = self.entries.get(&id) {
                    for v in entry.fields.values() {
                        mark(v, &mut pending)
                    }
                }
            }
        }
        self.entries.retain(|id, _| seen.contains(id));
        self.weight = self.entries.values().map(|e| e.weight).sum();
        let total = vars
            .values()
            .try_fold(self.weight, |sum, v| v.weight(0).map(|w| sum + w))?;
        if total > 2 * MAX {
            return Err("Budget cumulé des variables et des objets handle dépassé".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_are_reclaimed_and_ids_are_not_reused() {
        let mut store = Store::default();
        let fields = || Workspace::from([("Peer".into(), V::Empty)]);
        let a = store.create("Counter", fields()).unwrap();
        let b = store.create("Counter", fields()).unwrap();
        let (V::Reference(_, i), V::Reference(_, j)) = (&a, &b) else {
            unreachable!()
        };
        store.write("Counter", *i, "Peer", b.clone()).unwrap();
        store.write("Counter", *j, "Peer", a.clone()).unwrap();
        let snapshot = store.clone();
        store
            .retain_reachable(&Workspace::from([("a".into(), a)]))
            .unwrap();
        assert_eq!(store.entries.len(), 2);
        store.retain_reachable(&Workspace::new()).unwrap();
        assert!(store.entries.is_empty());
        assert_eq!(store.weight, 0);
        assert!(snapshot.fields("Counter", *j).is_ok());
        assert!(snapshot.fields("Other", *j).is_err());
        store.create("Counter", fields()).unwrap();
        assert!(store.fields("Counter", *j).is_err());
    }
}
