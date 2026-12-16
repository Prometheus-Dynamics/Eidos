//! The smoothers' per-id state: a sorted vector, which keeps its storage
//! from frame to frame. A frame holds tens of ids, mostly the ones of the
//! frame before, so a lookup is a short binary search and a steady frame
//! allocates nothing.

use alloc::vec::Vec;

/// Values by id, in id order.
#[derive(Debug, Clone)]
pub(crate) struct IdMap<K, V> {
    entries: Vec<(K, V)>,
}

impl<K, V> Default for IdMap<K, V> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

impl<K: Ord + Copy, V> IdMap<K, V> {
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    /// The index of `id`, or where it would go.
    #[inline]
    fn find(&self, id: K) -> Result<usize, usize> {
        self.entries.binary_search_by(|(key, _)| key.cmp(&id))
    }

    pub(crate) fn get(&self, id: K) -> Option<&V> {
        let index = self.find(id).ok()?;
        self.entries.get(index).map(|(_, value)| value)
    }

    pub(crate) fn get_mut(&mut self, id: K) -> Option<&mut V> {
        let index = self.find(id).ok()?;
        self.entries.get_mut(index).map(|(_, value)| value)
    }

    /// Sets the value of `id`, replacing one that is there.
    pub(crate) fn insert(&mut self, id: K, value: V) {
        match self.find(id) {
            Ok(index) => self.entries[index].1 = value,
            Err(index) => self.entries.insert(index, (id, value)),
        }
    }

    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = (K, &mut V)> {
        self.entries.iter_mut().map(|(id, value)| (*id, value))
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &V> {
        self.entries.iter().map(|(_, value)| value)
    }

    pub(crate) fn retain(&mut self, mut keep: impl FnMut(K, &mut V) -> bool) {
        self.entries.retain_mut(|(id, value)| keep(*id, value));
    }
}

/// A set of ids.
#[derive(Debug, Clone)]
pub(crate) struct IdSet<K> {
    ids: Vec<K>,
}

impl<K> Default for IdSet<K> {
    fn default() -> Self {
        Self { ids: Vec::new() }
    }
}

impl<K: Ord + Copy> IdSet<K> {
    pub(crate) fn clear(&mut self) {
        self.ids.clear();
    }

    /// Adds `id`; `false` when it was there already.
    pub(crate) fn insert(&mut self, id: K) -> bool {
        // Ids mostly come in order, so the end is the place to look first.
        if self.ids.last().is_none_or(|last| *last < id) {
            self.ids.push(id);
            return true;
        }
        match self.ids.binary_search(&id) {
            Ok(_) => false,
            Err(index) => {
                self.ids.insert(index, id);
                true
            }
        }
    }

    pub(crate) fn contains(&self, id: K) -> bool {
        self.ids.binary_search(&id).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_in_any_order_are_kept_once_and_sorted() {
        let (mut map, mut set) = (IdMap::default(), IdSet::default());
        for (n, id) in [7u32, 3, 9, 3, 1, 9, 8].into_iter().enumerate() {
            let new = set.insert(id);
            assert_eq!(new, map.get(id).is_none(), "{id}");
            map.insert(id, n);
        }
        assert_eq!(map.values().copied().collect::<Vec<_>>(), [4, 3, 0, 6, 5]);
        assert_eq!(map.len(), 5);
        map.retain(|id, n| {
            *n += 1;
            id != 8
        });
        assert!(map.get(8).is_none() && set.contains(8) && !set.contains(2));
        assert_eq!(
            map.iter_mut().map(|(id, n)| (id, *n)).collect::<Vec<_>>(),
            [(1, 5), (3, 4), (7, 1), (9, 6)]
        );
        map.clear();
        set.clear();
        assert!(map.get(1).is_none() && !set.contains(1) && set.insert(1));
    }
}
