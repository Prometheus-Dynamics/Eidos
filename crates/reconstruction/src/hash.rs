//! An open-addressing hash map from packed grid coordinates to `u32`
//! indices: the block table of the volume and the edge-to-vertex table of
//! mesh extraction.
//!
//! Keys are three signed coordinates packed into 20 bits each (plus two tag
//! bits), so a key is never `u64::MAX`, which marks an empty slot. The
//! table probes linearly and doubles at half load; clearing keeps the
//! capacity, so a reused table allocates only when it outgrows itself.

#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Coordinates a key can hold: `-COORD_LIMIT..COORD_LIMIT` on every axis.
pub(crate) const COORD_LIMIT: i32 = 1 << 19;

const EMPTY: u64 = u64::MAX;
const MIN_CAPACITY: usize = 64;

/// `(x, y, z)` and a 2-bit tag as one key; `None` outside [`COORD_LIMIT`].
#[inline]
pub(crate) fn pack(coords: [i32; 3], tag: u32) -> Option<u64> {
    let mut key = u64::from(tag & 3) << 60;
    for (axis, &value) in coords.iter().enumerate() {
        if !(-COORD_LIMIT..COORD_LIMIT).contains(&value) {
            return None;
        }
        key |= ((value + COORD_LIMIT) as u64) << (20 * axis);
    }
    Some(key)
}

#[inline]
fn mix(key: u64) -> u64 {
    // The splitmix64 finaliser: neighbouring coordinates land far apart.
    let mut z = key.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[derive(Clone, Debug, Default)]
pub(crate) struct KeyMap {
    keys: Vec<u64>,
    values: Vec<u32>,
    len: usize,
}

impl KeyMap {
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    /// Empties the table and keeps its capacity.
    /// Room for `len` keys without growing.
    pub(crate) fn reserve(&mut self, len: usize) {
        while self.keys.len() < (len * 2).next_power_of_two() {
            self.grow();
        }
    }

    pub(crate) fn clear(&mut self) {
        if self.len > 0 {
            self.keys.fill(EMPTY);
            self.len = 0;
        }
    }

    pub(crate) fn capacity_bytes(&self) -> usize {
        self.keys.capacity() * 8 + self.values.capacity() * 4
    }

    #[inline]
    pub(crate) fn get(&self, key: u64) -> Option<u32> {
        if self.keys.is_empty() {
            return None;
        }
        let mask = self.keys.len() - 1;
        let mut slot = mix(key) as usize & mask;
        loop {
            let found = self.keys[slot];
            if found == key {
                return Some(self.values[slot]);
            }
            if found == EMPTY {
                return None;
            }
            slot = (slot + 1) & mask;
        }
    }

    /// The value under `key`, or `make()` stored under it; `true` when the
    /// key was new.
    #[inline]
    pub(crate) fn get_or_insert_with(
        &mut self,
        key: u64,
        make: impl FnOnce() -> u32,
    ) -> (u32, bool) {
        if (self.len + 1) * 2 > self.keys.len() {
            self.grow();
        }
        let mask = self.keys.len() - 1;
        let mut slot = mix(key) as usize & mask;
        loop {
            let found = self.keys[slot];
            if found == key {
                return (self.values[slot], false);
            }
            if found == EMPTY {
                let value = make();
                self.keys[slot] = key;
                self.values[slot] = value;
                self.len += 1;
                return (value, true);
            }
            slot = (slot + 1) & mask;
        }
    }

    fn grow(&mut self) {
        let capacity = (self.keys.len() * 2).max(MIN_CAPACITY);
        let old_keys = core::mem::replace(&mut self.keys, vec![EMPTY; capacity]);
        let old_values = core::mem::replace(&mut self.values, vec![0; capacity]);
        let mask = capacity - 1;
        for (key, value) in old_keys.into_iter().zip(old_values) {
            if key == EMPTY {
                continue;
            }
            let mut slot = mix(key) as usize & mask;
            while self.keys[slot] != EMPTY {
                slot = (slot + 1) & mask;
            }
            self.keys[slot] = key;
            self.values[slot] = value;
        }
    }
}
