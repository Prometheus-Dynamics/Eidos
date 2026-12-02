use super::*;
use alloc::vec;
use alloc::vec::Vec;
use eidos_core::sync::{Arc, Mutex, PoisonError, Weak};

impl BitGrid {
    pub fn new(size: u8, bits: Vec<bool>) -> Result<Self, DecodeReject> {
        if bits.len() != size as usize * size as usize {
            return Err(DecodeReject::WrongSize {
                expected: size,
                actual: crate::dictionary::integer_sqrt(bits.len()) as u8,
            });
        }
        Ok(Self { size, bits })
    }

    pub fn from_marker(
        dictionary: &'static ArucoDictionary,
        id: u32,
        rotation: u8,
    ) -> Option<Self> {
        let marker = dictionary.marker_iter().find(|marker| marker.id == id)?;
        let bytes = marker.rotations.get(rotation as usize)?;
        Some(Self::from_packed_bytes(dictionary.marker_size, bytes))
    }

    pub fn size(&self) -> u8 {
        self.size
    }

    pub fn bit(&self, x: usize, y: usize) -> bool {
        self.bits[y * self.size as usize + x]
    }

    pub fn packed_bytes(&self) -> [u8; 7] {
        let mut packed = [0u8; 7];
        for (i, bit) in self.bits.iter().enumerate() {
            if *bit {
                packed[i / 8] |= 1 << (7 - (i % 8));
            }
        }
        packed
    }

    pub(crate) fn from_packed_bytes(size: u8, bytes: &[u8; 7]) -> Self {
        let len = size as usize * size as usize;
        let mut bits = Vec::with_capacity(len);
        for i in 0..len {
            bits.push(bytes[i / 8] & (1 << (7 - (i % 8))) != 0);
        }
        Self { size, bits }
    }
}

impl QuadDecoder {
    /// A decoder of `dictionary`. Its lookup tables are those another
    /// decoder of `dictionary` already holds, else built here and shared
    /// with the next ones.
    pub fn new(dictionary: &'static ArucoDictionary) -> Self {
        let tables = shared(&DECODE_TABLES, (dictionary, 0), || {
            let (exact_keys, exact_meta) = build_exact_tables(dictionary);
            let exact_hash = ExactLookupHash::new(&exact_keys);
            let hamming1_first_lookup =
                Hamming1FirstLookup::new(dictionary, &exact_hash, &exact_keys, &exact_meta);
            let (min_pop, max_pop, key_bits, pop_buckets, pop_order) = build_pop_index(&exact_keys);
            DecodeTables {
                exact_keys,
                exact_meta,
                exact_hash,
                hamming1_first_lookup,
                min_pop,
                max_pop,
                key_bits,
                pop_buckets,
                pop_order,
            }
        });
        let correction_index =
            correction_index(dictionary, &tables, dictionary.max_correction_bits);
        Self {
            dictionary,
            max_correction_bits: dictionary.max_correction_bits,
            tables,
            correction_index,
        }
    }

    /// Smallest Hamming distance from `key` to any code and rotation.
    #[allow(dead_code)]
    pub(crate) fn nearest_distance(&self, key: u64) -> u32 {
        min_distance(&self.tables.exact_keys, key)
    }

    /// Returns `true` iff any code and rotation in this dictionary lies within
    /// Hamming distance `<= max_dist` of `key`. Exact equivalent of
    /// `self.nearest_distance(key) <= max_dist`, using O(1) popcount-bound
    /// rejection, O(1) / 16-probe Hamming-1 lookup for 4×4 dictionaries, and
    /// narrow popcount-bucket scanning with `fast_popcount` + early exit.
    #[inline(never)]
    pub(crate) fn has_code_within(&self, key: u64, max_dist: u32) -> bool {
        if self.tables.exact_keys.is_empty() {
            return false;
        }
        let key_bits = self.tables.key_bits;
        let cand_pop = fast_popcount(key, key_bits) as u8;
        let pop_lb = self
            .tables
            .min_pop
            .saturating_sub(cand_pop)
            .max(cand_pop.saturating_sub(self.tables.max_pop));
        if u32::from(pop_lb) > max_dist {
            return false;
        }
        if max_dist == 0 {
            return self.tables.lookup_exact(key).is_some();
        }
        if max_dist == 1
            && self.dictionary.marker_size == 4
            && packed_marker_bytes(self.dictionary.marker_size) == 2
        {
            return self.tables.lookup_exact(key).is_some()
                || self.tables.lookup_hamming1(key).is_some();
        }
        if !self.tables.pop_order.is_empty() {
            let exact_keys = &self.tables.exact_keys;
            let pop_order = &self.tables.pop_order;
            let delta = max_dist.min(64) as u8;
            let lo = usize::from(cand_pop.saturating_sub(delta));
            let hi = usize::from(cand_pop.saturating_add(delta).min(64));
            let start = usize::from(self.tables.pop_buckets[lo]);
            let end = usize::from(self.tables.pop_buckets[hi + 1]);
            if let Some(indices) = pop_order.get(start..end) {
                for &idx_u16 in indices {
                    if let Some(&code) = exact_keys.get(usize::from(idx_u16))
                        && fast_popcount(code ^ key, key_bits) <= max_dist
                    {
                        return true;
                    }
                }
                return false;
            }
        }
        min_distance(&self.tables.exact_keys, key) <= max_dist
    }

    /// O(1) verification of a single expected marker ID (its 4 rotations) for
    /// `direct_relock`. Because every dictionary's `max_correction_bits` lies
    /// strictly inside its unique Voronoi radius (`2 * max_correction_bits <
    /// min_hamming_distance`), any match with `best_dist <= min(max_correction_bits,
    /// dictionary.max_correction_bits)` and no self-rotation tie is guaranteed
    /// unique across the entire dictionary by the triangle inequality. Falls
    /// back to [`Self::decode_packed_key`] outside that radius, and returns
    /// `Err(best_dist)` on mismatch.
    pub(crate) fn verify_expected_id(
        &self,
        key: u64,
        expected_id: u32,
        max_correction_bits: u8,
    ) -> Result<DecodedMarker, u8> {
        let mut best_rot = 0u8;
        let mut best_dist = u8::MAX;
        let mut tied = false;

        // O(1) direct lookup of `expected_id`'s 4 rotated codes in the static
        // dictionary chunks (note: `self.tables.exact_keys` is sorted by key,
        // not by marker ID).
        let mut remaining = expected_id as usize;
        let mut marker = None;
        for chunk in self.dictionary.marker_chunks {
            if remaining < chunk.len() {
                marker = chunk.get(remaining).filter(|m| m.id == expected_id);
                break;
            }
            remaining -= chunk.len();
        }
        let marker = marker.or_else(|| self.dictionary.marker_iter().find(|m| m.id == expected_id));
        if let Some(marker) = marker {
            let byte_count = packed_marker_bytes(self.dictionary.marker_size);
            let key_bits = self.tables.key_bits;
            for (rot, bytes) in marker.rotations.iter().enumerate() {
                let mut target = 0u64;
                for &b in bytes.iter().take(byte_count) {
                    target = (target << 8) | u64::from(b);
                }
                let d = fast_popcount(key ^ target, key_bits) as u8;
                if d < best_dist {
                    best_dist = d;
                    best_rot = rot as u8;
                    tied = false;
                } else if d == best_dist {
                    tied = true;
                }
            }
        }
        if best_dist > max_correction_bits {
            return Err(best_dist);
        }
        if !tied && best_dist <= self.dictionary.max_correction_bits {
            return Ok(DecodedMarker {
                id: expected_id,
                rotation: best_rot,
                hamming_distance: best_dist,
            });
        }
        match self.decode_packed_key(key) {
            Ok(decoded)
                if decoded.id == expected_id && decoded.hamming_distance <= max_correction_bits =>
            {
                Ok(decoded)
            }
            _ => Err(best_dist),
        }
    }

    pub fn max_correction_bits(mut self, max_correction_bits: u8) -> Self {
        if max_correction_bits != self.max_correction_bits {
            self.correction_index =
                correction_index(self.dictionary, &self.tables, max_correction_bits);
        }
        self.max_correction_bits = max_correction_bits;
        self
    }

    pub fn decode_packed_bytes(&self, bytes: [u8; 7]) -> Result<DecodedMarker, DecodeReject> {
        decode_packed_bytes_with_tables(
            self.dictionary,
            self.max_correction_bits,
            &self.tables.exact_keys,
            &self.tables.exact_meta,
            bytes,
        )
    }

    /// Nearest code of `key`. A miss reports the exact best distance when it
    /// is at most `max_correction_bits + 1`, and a lower bound above that
    /// when the dictionary has a correction index.
    pub(crate) fn decode_packed_key(&self, key: u64) -> Result<DecodedMarker, DecodeReject> {
        if let Some(entry) = self.tables.lookup_exact(key) {
            return Ok(DecodedMarker {
                id: entry.id,
                rotation: entry.rotation,
                hamming_distance: 0,
            });
        }
        if !self.tables.exact_keys.is_empty() {
            let cand_pop = fast_popcount(key, self.tables.key_bits) as u8;
            let pop_lb = self
                .tables
                .min_pop
                .saturating_sub(cand_pop)
                .max(cand_pop.saturating_sub(self.tables.max_pop));
            // Keep misses exact up to `max_correction_bits + 1` (weak-refine
            // near-miss contract), short-circuiting immediately past that.
            if pop_lb > self.max_correction_bits.saturating_add(1) {
                return Err(DecodeReject::TooManyCorrections {
                    best_distance: pop_lb,
                    max: self.max_correction_bits,
                });
            }
        }
        if let Some(index) = &*self.correction_index
            && self.max_correction_bits > 1
        {
            return index.nearest(&self.tables, key, self.max_correction_bits);
        }
        decode_packed_key_with_tables(self.dictionary, self.max_correction_bits, &self.tables, key)
    }

    pub fn decode_bits(&self, bits: &BitGrid) -> Result<DecodedMarker, DecodeReject> {
        if bits.size != self.dictionary.marker_size {
            return Err(DecodeReject::WrongSize {
                expected: self.dictionary.marker_size,
                actual: bits.size,
            });
        }
        self.decode_packed_bytes(bits.packed_bytes())
    }
}
/// The smallest Hamming distance from `key` to any of `codes`, `u32::MAX`
/// for none: sixteen codes a step on NEON lanes
/// (`dictionary_neon::min_distance`), else one at a time.
#[inline]
fn min_distance(codes: &[u64], key: u64) -> u32 {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return super::dictionary_neon::min_distance(codes, key);
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    return super::dictionary_x86::min_distance(codes, key);
    #[allow(unreachable_code)]
    codes
        .iter()
        .map(|&code| (code ^ key).count_ones())
        .min()
        .unwrap_or(u32::MAX)
}

/// Tables shared by the decoders of one dictionary (and, for the
/// correction index, one `max_correction_bits`), each held weakly: the
/// last decoder to drop them frees them.
type SharedTables<T> = Mutex<Vec<(usize, u8, Weak<T>)>>;

static DECODE_TABLES: SharedTables<DecodeTables> = Mutex::new(Vec::new());
static CORRECTION_INDEXES: SharedTables<Option<CorrectionIndex>> = Mutex::new(Vec::new());

/// The `T` of `(dictionary, bits)` a decoder still holds, or the one `build`
/// gives, shared from then on.
fn shared<T>(
    cache: &SharedTables<T>,
    (dictionary, bits): (&'static ArucoDictionary, u8),
    build: impl FnOnce() -> T,
) -> Arc<T> {
    // Dictionaries are `'static`: the address names one for the process.
    let key = (core::ptr::from_ref(dictionary) as usize, bits);
    let mut cache = cache.lock().unwrap_or_else(PoisonError::into_inner);
    cache.retain(|(.., held)| held.strong_count() > 0);
    if let Some(held) = cache
        .iter()
        .filter(|(address, held_bits, _)| (*address, *held_bits) == key)
        .find_map(|(.., held)| held.upgrade())
    {
        return held;
    }
    let built = Arc::new(build());
    cache.push((key.0, key.1, Arc::downgrade(&built)));
    built
}

/// The correction index of `dictionary` at `max_correction_bits`
/// ([`CorrectionIndex::new`]), shared like the tables.
fn correction_index(
    dictionary: &'static ArucoDictionary,
    tables: &DecodeTables,
    max_correction_bits: u8,
) -> Arc<Option<CorrectionIndex>> {
    shared(
        &CORRECTION_INDEXES,
        (dictionary, max_correction_bits),
        || CorrectionIndex::new(&tables.exact_keys, max_correction_bits),
    )
}

pub fn decode_packed_bytes(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    candidate: [u8; 7],
) -> Result<DecodedMarker, DecodeReject> {
    let (exact_keys, exact_meta) = build_exact_tables(dictionary);
    decode_packed_bytes_with_tables(
        dictionary,
        max_correction_bits,
        &exact_keys,
        &exact_meta,
        candidate,
    )
}

fn decode_packed_bytes_with_tables(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    exact_keys: &[u64],
    exact_meta: &[u32],
    candidate: [u8; 7],
) -> Result<DecodedMarker, DecodeReject> {
    if dictionary.marker_len() == 0 {
        return Err(DecodeReject::EmptyDictionary);
    }
    let byte_count = packed_marker_bytes(dictionary.marker_size);
    let candidate_key = exact_lookup_key(candidate, byte_count);
    if !exact_keys.is_empty() {
        let exact_hit = exact_keys.binary_search(&candidate_key).ok().map(|i| {
            let meta = exact_meta[i];
            ExactLookupEntry {
                key: exact_keys[i],
                id: meta >> 2,
                rotation: (meta & 3) as u8,
            }
        });
        return decode_packed_key_with_exact_hit(
            dictionary,
            max_correction_bits,
            exact_keys,
            exact_meta,
            candidate_key,
            exact_hit,
        );
    }
    if max_correction_bits == 0 {
        for marker in dictionary.marker_iter() {
            for (rotation, marker_bytes) in marker.rotations.iter().enumerate() {
                if candidate[..byte_count] == marker_bytes[..byte_count] {
                    return Ok(DecodedMarker {
                        id: marker.id,
                        rotation: rotation as u8,
                        hamming_distance: 0,
                    });
                }
            }
        }
        return Err(DecodeReject::TooManyCorrections {
            best_distance: 1,
            max: 0,
        });
    }
    let mut best = DecodedMarker {
        id: 0,
        rotation: 0,
        hamming_distance: u8::MAX,
    };
    for marker in dictionary.marker_iter() {
        for (rotation, marker_bytes) in marker.rotations.iter().enumerate() {
            let distance = hamming_bytes(candidate, *marker_bytes, byte_count);
            if distance < best.hamming_distance {
                best = DecodedMarker {
                    id: marker.id,
                    rotation: rotation as u8,
                    hamming_distance: distance,
                };
                if distance == 0 {
                    return Ok(best);
                }
            }
        }
    }
    if best.hamming_distance > max_correction_bits {
        return Err(DecodeReject::TooManyCorrections {
            best_distance: best.hamming_distance,
            max: max_correction_bits,
        });
    }
    Ok(best)
}

const NIBBLE_POP: [u8; 16] = [0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4];

#[inline(always)]
fn fast_popcount(x: u64, key_bits: u8) -> u32 {
    if key_bits <= 32 {
        (x as u32).count_ones()
    } else if key_bits <= 36 {
        (x as u32).count_ones() + u32::from(NIBBLE_POP[((x >> 32) as usize) & 15])
    } else {
        x.count_ones()
    }
}

fn build_pop_index(exact_keys: &[u64]) -> (u8, u8, u8, [u16; 66], Vec<u16>) {
    if exact_keys.is_empty() {
        return (0, 0, 0, [0u16; 66], Vec::new());
    }
    let mut used = 0u64;
    let mut min_pop = u8::MAX;
    let mut max_pop = 0u8;
    let mut counts = [0u16; 65];
    for &key in exact_keys {
        used |= key;
        let pop = key.count_ones() as u8;
        min_pop = min_pop.min(pop);
        max_pop = max_pop.max(pop);
        counts[usize::from(pop)] = counts[usize::from(pop)].saturating_add(1);
    }
    let key_bits = (64 - used.leading_zeros()) as u8;
    if exact_keys.len() < 64 || exact_keys.len() > usize::from(u16::MAX) {
        return (min_pop, max_pop, key_bits, [0u16; 66], Vec::new());
    }
    let mut buckets = [0u16; 66];
    let mut acc = 0u16;
    for p in 0..=64 {
        buckets[p] = acc;
        acc = acc.wrapping_add(counts[p]);
    }
    buckets[65] = acc;
    let mut fill = buckets;
    let mut order = vec![0u16; exact_keys.len()];
    for (idx, &key) in exact_keys.iter().enumerate() {
        let p = key.count_ones() as usize;
        let pos = usize::from(fill[p]);
        order[pos] = idx as u16;
        fill[p] += 1;
    }
    (min_pop, max_pop, key_bits, buckets, order)
}

fn decode_packed_key_with_tables(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    tables: &DecodeTables,
    candidate_key: u64,
) -> Result<DecodedMarker, DecodeReject> {
    if max_correction_bits == 1
        && dictionary.marker_size == 4
        && packed_marker_bytes(dictionary.marker_size) == 2
    {
        if let Some(decoded) = tables.lookup_hamming1(candidate_key) {
            return Ok(decoded);
        }
        return Err(DecodeReject::TooManyCorrections {
            best_distance: 2,
            max: 1,
        });
    }
    if max_correction_bits > 0 && !tables.pop_order.is_empty() {
        let cand_pop = fast_popcount(candidate_key, tables.key_bits) as u8;
        let scan_limit = max_correction_bits.saturating_add(3);
        let mut best_distance = u8::MAX;
        let mut best_index = usize::MAX;
        let key_bits = tables.key_bits;
        let exact_keys = &tables.exact_keys;
        let pop_order = &tables.pop_order;
        let scan_pop = |pop: usize, best_distance: &mut u8, best_index: &mut usize| {
            if pop >= 65 {
                return;
            }
            let start = usize::from(tables.pop_buckets[pop]);
            let end = usize::from(tables.pop_buckets[pop + 1]);
            let Some(bucket) = pop_order.get(start..end) else {
                return;
            };
            for &idx_u16 in bucket {
                let index = usize::from(idx_u16);
                let Some(&entry_key) = exact_keys.get(index) else {
                    continue;
                };
                let distance = fast_popcount(candidate_key ^ entry_key, key_bits) as u8;
                if distance < *best_distance || (distance == *best_distance && index < *best_index)
                {
                    *best_distance = distance;
                    *best_index = index;
                }
            }
        };
        // Outward popcount-bucket scan (`delta = 0, +1, -1, +2, -2, ...`):
        // since `popcount(a ^ b) >= |pop(a) - pop(b)|`, once `delta > best_distance`
        // no farther bucket can improve `best_distance` (or tie at a lower index).
        scan_pop(usize::from(cand_pop), &mut best_distance, &mut best_index);
        for delta in 1..=scan_limit {
            if delta > best_distance {
                break;
            }
            if let Some(hi) = cand_pop.checked_add(delta)
                && hi <= 64
            {
                scan_pop(usize::from(hi), &mut best_distance, &mut best_index);
            }
            if let Some(lo) = cand_pop.checked_sub(delta) {
                scan_pop(usize::from(lo), &mut best_distance, &mut best_index);
            }
        }
        if best_distance > max_correction_bits {
            return Err(DecodeReject::TooManyCorrections {
                best_distance: best_distance.min(scan_limit.saturating_add(1)),
                max: max_correction_bits,
            });
        }
        if let Some(&meta) = tables.exact_meta.get(best_index) {
            return Ok(DecodedMarker {
                id: meta >> 2,
                rotation: (meta & 3) as u8,
                hamming_distance: best_distance,
            });
        }
    }
    decode_packed_key_with_exact_hit(
        dictionary,
        max_correction_bits,
        &tables.exact_keys,
        &tables.exact_meta,
        candidate_key,
        None,
    )
}

fn decode_packed_key_with_exact_hit(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    exact_keys: &[u64],
    exact_meta: &[u32],
    candidate_key: u64,
    exact_hit: Option<ExactLookupEntry>,
) -> Result<DecodedMarker, DecodeReject> {
    if dictionary.marker_len() == 0 {
        return Err(DecodeReject::EmptyDictionary);
    }
    if let Some(entry) = exact_hit {
        return Ok(DecodedMarker {
            id: entry.id,
            rotation: entry.rotation,
            hamming_distance: 0,
        });
    }
    if max_correction_bits == 0 {
        return Err(DecodeReject::TooManyCorrections {
            best_distance: 1,
            max: 0,
        });
    }

    let mut best_distance = u8::MAX;
    let mut best_index = 0usize;
    for (index, &entry_key) in exact_keys.iter().enumerate() {
        let distance = (candidate_key ^ entry_key).count_ones() as u8;
        if distance < best_distance {
            best_distance = distance;
            best_index = index;
            if distance == 0 {
                let meta = exact_meta[index];
                return Ok(DecodedMarker {
                    id: meta >> 2,
                    rotation: (meta & 3) as u8,
                    hamming_distance: 0,
                });
            }
        }
    }
    if best_distance > max_correction_bits {
        return Err(DecodeReject::TooManyCorrections {
            best_distance,
            max: max_correction_bits,
        });
    }
    let meta = exact_meta[best_index];
    Ok(DecodedMarker {
        id: meta >> 2,
        rotation: (meta & 3) as u8,
        hamming_distance: best_distance,
    })
}

impl ExactLookupHash {
    fn new(exact_keys: &[u64]) -> Self {
        if exact_keys.is_empty() {
            return Self::default();
        }
        let slot_count = exact_keys
            .len()
            .saturating_mul(2)
            .next_power_of_two()
            .max(1);
        let mask = slot_count - 1;
        let slots = if exact_keys.len() < usize::from(u16::MAX) {
            let mut table = vec![u16::MAX; slot_count];
            for (entry_idx, &key) in exact_keys.iter().enumerate() {
                let mut index = exact_hash_index(key) & mask;
                loop {
                    let slot = table[index];
                    if slot == u16::MAX {
                        table[index] = entry_idx as u16;
                        break;
                    }
                    if exact_keys[usize::from(slot)] == key {
                        break;
                    }
                    index = (index + 1) & mask;
                }
            }
            ExactLookupHashSlots::Compact16(table)
        } else {
            let mut table = vec![u32::MAX; slot_count];
            for (entry_idx, &key) in exact_keys.iter().enumerate() {
                let mut index = exact_hash_index(key) & mask;
                loop {
                    let slot = table[index];
                    if slot == u32::MAX {
                        table[index] = entry_idx as u32;
                        break;
                    }
                    if exact_keys[slot as usize] == key {
                        break;
                    }
                    index = (index + 1) & mask;
                }
            }
            ExactLookupHashSlots::Wide32(table)
        };
        Self { slots, mask }
    }

    #[inline(always)]
    pub(crate) fn lookup(
        &self,
        key: u64,
        exact_keys: &[u64],
        exact_meta: &[u32],
    ) -> Option<ExactLookupEntry> {
        let mask = self.mask;
        let mut index = exact_hash_index(key) & mask;
        match &self.slots {
            ExactLookupHashSlots::Empty => None,
            ExactLookupHashSlots::Compact16(slots) => loop {
                let slot = *slots.get(index)?;
                if slot == u16::MAX {
                    return None;
                }
                let entry_idx = usize::from(slot);
                if exact_keys.get(entry_idx).copied() == Some(key) {
                    let meta = *exact_meta.get(entry_idx)?;
                    return Some(ExactLookupEntry {
                        key,
                        id: meta >> 2,
                        rotation: (meta & 3) as u8,
                    });
                }
                index = (index + 1) & mask;
            },
            ExactLookupHashSlots::Wide32(slots) => loop {
                let slot = *slots.get(index)?;
                if slot == u32::MAX {
                    return None;
                }
                let entry_idx = slot as usize;
                if exact_keys.get(entry_idx).copied() == Some(key) {
                    let meta = *exact_meta.get(entry_idx)?;
                    return Some(ExactLookupEntry {
                        key,
                        id: meta >> 2,
                        rotation: (meta & 3) as u8,
                    });
                }
                index = (index + 1) & mask;
            },
        }
    }
}

impl Hamming1FirstLookup {
    fn new(
        dictionary: &ArucoDictionary,
        exact_hash: &ExactLookupHash,
        exact_keys: &[u64],
        exact_meta: &[u32],
    ) -> Self {
        if dictionary.marker_size != 4
            || packed_marker_bytes(dictionary.marker_size) != 2
            || dictionary.max_correction_bits == 0
        {
            return Self::default();
        }
        // Skip the 512 KiB 65,536-entry table on `no_std` or 32-bit MCU targets;
        // `lookup` falls back to 16 single-bit probes into `exact_hash` with
        // identical tie-breaking and zero heap overhead.
        if cfg!(any(not(feature = "std"), target_pointer_width = "32")) {
            return Self::default();
        }
        let mut table = Self {
            slots: vec![Hamming1FirstLookupSlot::default(); 1usize << 16],
        };
        for key in 0u64..(1u64 << 16) {
            let mut bit = 0u32;
            while bit < 16 {
                if let Some(entry) = exact_hash.lookup(key ^ (1u64 << bit), exact_keys, exact_meta)
                {
                    table.slots[key as usize] = Hamming1FirstLookupSlot {
                        id: entry.id,
                        rotation: entry.rotation,
                        occupied: true,
                    };
                    break;
                }
                bit += 1;
            }
        }
        table
    }

    #[inline(always)]
    pub(super) fn lookup(
        &self,
        candidate_key: u64,
        exact_hash: &ExactLookupHash,
        exact_keys: &[u64],
        exact_meta: &[u32],
    ) -> Option<DecodedMarker> {
        if self.slots.is_empty() {
            let key = candidate_key & 0xffff;
            for bit in 0u32..16 {
                if let Some(entry) = exact_hash.lookup(key ^ (1u64 << bit), exact_keys, exact_meta)
                {
                    return Some(DecodedMarker {
                        id: entry.id,
                        rotation: entry.rotation,
                        hamming_distance: 1,
                    });
                }
            }
            return None;
        }
        let slot = self.slots.get((candidate_key & 0xffff) as usize)?;
        slot.occupied.then_some(DecodedMarker {
            id: slot.id,
            rotation: slot.rotation,
            hamming_distance: 1,
        })
    }
}

#[inline(always)]
fn exact_hash_index(key: u64) -> usize {
    // Mix upper bits down before Fibonacci multiply and take upper bits so
    // `& mask` sees uniform entropy across all 36..64 code bits.
    let mixed = (key ^ (key >> 18)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    ((mixed ^ (mixed >> 32)) >> 32) as usize
}

fn build_exact_tables(dictionary: &ArucoDictionary) -> (Vec<u64>, Vec<u32>) {
    let byte_count = packed_marker_bytes(dictionary.marker_size);
    let cap = dictionary.marker_len().saturating_mul(4);
    let mut pairs = Vec::with_capacity(cap);
    for marker in dictionary.marker_iter() {
        for (rotation, marker_bytes) in marker.rotations.iter().enumerate() {
            let meta = (marker.id << 2) | (rotation as u32 & 3);
            pairs.push((exact_lookup_key(*marker_bytes, byte_count), meta));
        }
    }
    pairs.sort_unstable_by_key(|&(key, _)| key);
    let mut keys = Vec::with_capacity(pairs.len());
    let mut meta = Vec::with_capacity(pairs.len());
    for (k, m) in pairs {
        keys.push(k);
        meta.push(m);
    }
    (keys, meta)
}

fn exact_lookup_key(bytes: [u8; 7], byte_count: usize) -> u64 {
    let mut key = 0u64;
    for byte in bytes.iter().take(byte_count) {
        key = (key << 8) | u64::from(*byte);
    }
    key
}

impl CorrectionIndex {
    /// Index for searches up to `max_correction_bits + 1` bits, or `None`
    /// when chunks would be narrower than four bits (a linear scan is then
    /// as fast). On `no_std` / 32-bit MCU targets, builds a compact `u16`
    /// index (~33 KiB for AprilTag 36h11, 6x smaller than the desktop table)
    /// without duplicating the 64-bit key array.
    fn new(exact_keys: &[u64], max_correction_bits: u8) -> Option<Self> {
        let compact = cfg!(any(not(feature = "std"), target_pointer_width = "32"));
        if max_correction_bits < 2 || exact_keys.len() < 256 || exact_keys.len() > u32::MAX as usize
        {
            return None;
        }
        if compact && exact_keys.len() > u16::MAX as usize {
            return None;
        }
        let used = exact_keys.iter().fold(0u64, |bits, &key| bits | key);
        if used == 0 {
            return None;
        }
        let low = used.trailing_zeros();
        let span = 64 - used.leading_zeros() - low;
        let chunk_count = u32::from(max_correction_bits) + 2;
        if span / chunk_count < 4 {
            return None;
        }
        let mut chunks = Vec::with_capacity(chunk_count as usize);
        let mut shift = low;
        for chunk in 0..chunk_count {
            let width = span / chunk_count + u32::from(chunk < span % chunk_count);
            chunks.push((shift, width));
            shift += width;
        }
        let mut chunk_bases = Vec::with_capacity(chunks.len());
        let mut bucket_starts = Vec::new();
        let total_entries = exact_keys.len().checked_mul(chunks.len())?;
        if compact {
            let mut compact_entries = Vec::with_capacity(total_entries);
            for &(shift, width) in &chunks {
                let values = 1usize << width;
                let mask = (values - 1) as u64;
                chunk_bases.push(bucket_starts.len());
                let mut counts = vec![0u32; values];
                for &key in exact_keys {
                    counts[((key >> shift) & mask) as usize] += 1;
                }
                let base = compact_entries.len() as u32;
                let mut start = base;
                let first_bucket = bucket_starts.len();
                for count in &counts {
                    bucket_starts.push(start);
                    start += count;
                }
                bucket_starts.push(start);
                compact_entries.resize(start as usize, 0);
                let mut fill: Vec<u32> =
                    bucket_starts[first_bucket..first_bucket + values].to_vec();
                for (index, &key) in exact_keys.iter().enumerate() {
                    let value = ((key >> shift) & mask) as usize;
                    compact_entries[fill[value] as usize] = index as u16;
                    fill[value] += 1;
                }
            }
            return Some(Self {
                chunks,
                chunk_bases,
                bucket_starts,
                entries: Vec::new(),
                keys: Vec::new(),
                compact_entries,
            });
        }

        let mut entries = Vec::with_capacity(total_entries);
        for &(shift, width) in &chunks {
            let values = 1usize << width;
            let mask = (values - 1) as u64;
            chunk_bases.push(bucket_starts.len());
            let mut counts = vec![0u32; values];
            for &key in exact_keys {
                counts[((key >> shift) & mask) as usize] += 1;
            }
            let base = entries.len() as u32;
            let mut start = base;
            let first_bucket = bucket_starts.len();
            for count in &counts {
                bucket_starts.push(start);
                start += count;
            }
            bucket_starts.push(start);
            entries.resize(start as usize, 0);
            let mut fill: Vec<u32> = bucket_starts[first_bucket..first_bucket + values].to_vec();
            for (index, &key) in exact_keys.iter().enumerate() {
                let value = ((key >> shift) & mask) as usize;
                entries[fill[value] as usize] = index as u32;
                fill[value] += 1;
            }
        }
        let keys = entries
            .iter()
            .map(|&index| exact_keys[index as usize])
            .collect();
        Some(Self {
            chunks,
            chunk_bases,
            bucket_starts,
            entries,
            keys,
            compact_entries: Vec::new(),
        })
    }

    /// The code nearest `key` among those sharing a chunk with it; ties go
    /// to the lowest `exact_keys` index, as in the linear scan.
    fn nearest(
        &self,
        tables: &DecodeTables,
        key: u64,
        max_correction_bits: u8,
    ) -> Result<DecodedMarker, DecodeReject> {
        let bucket = |chunk: usize| {
            let (shift, width) = self.chunks[chunk];
            let value = ((key >> shift) & ((1u64 << width) - 1)) as usize;
            let bucket = self.chunk_bases[chunk] + value;
            self.bucket_starts[bucket] as usize..self.bucket_starts[bucket + 1] as usize
        };
        let exact_limit = self.chunks.len() as u32 - 1;
        if !self.compact_entries.is_empty() {
            let key_bits = tables.key_bits;
            let exact_keys = &tables.exact_keys;
            let mut best_distance = u32::MAX;
            let mut best_index = u32::MAX;
            for chunk in 0..self.chunks.len() {
                for &idx_u16 in &self.compact_entries[bucket(chunk)] {
                    let idx = usize::from(idx_u16);
                    let dist = fast_popcount(key ^ exact_keys[idx], key_bits);
                    if dist < best_distance
                        || (dist == best_distance && u32::from(idx_u16) < best_index)
                    {
                        best_distance = dist;
                        best_index = u32::from(idx_u16);
                    }
                }
            }
            if best_distance > exact_limit {
                return Err(DecodeReject::TooManyCorrections {
                    best_distance: (exact_limit + 1) as u8,
                    max: max_correction_bits,
                });
            }
            if best_distance > u32::from(max_correction_bits) {
                return Err(DecodeReject::TooManyCorrections {
                    best_distance: best_distance as u8,
                    max: max_correction_bits,
                });
            }
            let entry = tables.entry(best_index as usize);
            return Ok(DecodedMarker {
                id: entry.id,
                rotation: entry.rotation,
                hamming_distance: best_distance as u8,
            });
        }
        // First the nearest distance over the candidate buckets (a branch-free
        // scan of contiguous keys), then, only for a decode, the lowest
        // `exact_keys` index at that distance, as the linear scan picks it.
        let mut best_distance = u32::MAX;
        for chunk in 0..self.chunks.len() {
            best_distance = best_distance.min(min_distance(&self.keys[bucket(chunk)], key));
        }
        // Every code within `chunks.len() - 1` bits shares a chunk with the
        // key, so a farther best is only known to be at least that far.
        if best_distance > exact_limit {
            return Err(DecodeReject::TooManyCorrections {
                best_distance: (exact_limit + 1) as u8,
                max: max_correction_bits,
            });
        }
        if best_distance > u32::from(max_correction_bits) {
            return Err(DecodeReject::TooManyCorrections {
                best_distance: best_distance as u8,
                max: max_correction_bits,
            });
        }
        let mut best_index = u32::MAX;
        for chunk in 0..self.chunks.len() {
            let range = bucket(chunk);
            for (candidate, &index) in self.keys[range.clone()].iter().zip(&self.entries[range]) {
                if (key ^ candidate).count_ones() == best_distance {
                    best_index = best_index.min(index);
                }
            }
        }
        let entry = tables.entry(best_index as usize);
        Ok(DecodedMarker {
            id: entry.id,
            rotation: entry.rotation,
            hamming_distance: best_distance as u8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArucoDictionaryKind, dictionary};

    #[test]
    fn decoders_of_a_dictionary_share_its_tables_while_one_holds_them() {
        let april = dictionary(ArucoDictionaryKind::AprilTag36h11);
        let first = QuadDecoder::new(april);
        let second = QuadDecoder::new(april).max_correction_bits(april.max_correction_bits);
        assert!(Arc::ptr_eq(&first.tables, &second.tables));
        assert!(Arc::ptr_eq(
            &first.correction_index,
            &second.correction_index
        ));
        // Another correction depth shares the tables, not the index.
        let other = QuadDecoder::new(april).max_correction_bits(2);
        assert!(Arc::ptr_eq(&first.tables, &other.tables));
        assert!(!Arc::ptr_eq(
            &first.correction_index,
            &other.correction_index
        ));
        // Another dictionary has its own.
        let small = QuadDecoder::new(dictionary(ArucoDictionaryKind::AprilTag16h5));
        assert!(!Arc::ptr_eq(&first.tables, &small.tables));

        // A decoder built after these are dropped has the same tables
        // (the shared ones, or rebuilt when no other test holds them).
        let keys = first.tables.exact_keys.clone();
        drop((first, second, other));
        assert_eq!(QuadDecoder::new(april).tables.exact_keys, keys);
    }

    #[test]
    fn has_code_within_matches_nearest_distance_exhaustively() {
        for kind in [
            ArucoDictionaryKind::AprilTag16h5,
            ArucoDictionaryKind::Aruco4x4_50,
        ] {
            let dec = QuadDecoder::new(dictionary(kind));
            // Sweep deterministic 16-bit sample covering all popcounts + exact/1-bit/2-bit hits.
            for k in (0u64..=0xFFFF).step_by(7) {
                let d = dec.nearest_distance(k);
                for limit in 0u32..=4 {
                    assert_eq!(
                        dec.has_code_within(k, limit),
                        d <= limit,
                        "{kind:?} key={k:#06x} limit={limit} d={d}"
                    );
                }
            }
            for &code in &dec.tables.exact_keys {
                for flip in [
                    0u64,
                    1,
                    1 << 7,
                    (1 << 2) | (1 << 11),
                    (1 << 0) | (1 << 5) | (1 << 14),
                ] {
                    let k = code ^ flip;
                    let d = dec.nearest_distance(k);
                    for limit in 0u32..=4 {
                        assert_eq!(dec.has_code_within(k, limit), d <= limit);
                    }
                }
            }
        }
        let dec36 = QuadDecoder::new(dictionary(ArucoDictionaryKind::AprilTag36h11));
        for &code in dec36.tables.exact_keys.iter().step_by(37) {
            for flip in [
                0u64,
                1 << 3,
                (1 << 4) | (1 << 33),
                (1 << 0) | (1 << 17) | (1 << 35),
                0xF_0F0F_0F0Fu64,
            ] {
                let k = (code ^ flip) & ((1u64 << 36) - 1);
                let d = dec36.nearest_distance(k);
                for limit in 0u32..=4 {
                    assert_eq!(dec36.has_code_within(k, limit), d <= limit);
                }
            }
        }
    }
}
