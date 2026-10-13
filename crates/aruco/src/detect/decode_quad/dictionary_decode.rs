use super::*;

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
    pub fn new(dictionary: &'static ArucoDictionary) -> Self {
        let exact_lookup = build_exact_lookup(dictionary);
        let exact_hash = ExactLookupHash::new(&exact_lookup);
        let hamming1_first_lookup = Hamming1FirstLookup::new(dictionary, &exact_hash);
        let correction_index = CorrectionIndex::new(&exact_lookup, dictionary.max_correction_bits);
        let exact_keys = exact_lookup.iter().map(|entry| entry.key).collect();
        Self {
            dictionary,
            max_correction_bits: dictionary.max_correction_bits,
            exact_lookup,
            exact_keys,
            exact_hash,
            hamming1_first_lookup,
            correction_index,
        }
    }

    /// Smallest Hamming distance from `key` to any code and rotation.
    pub(crate) fn nearest_distance(&self, key: u64) -> u32 {
        self.exact_keys
            .iter()
            .map(|&code| (code ^ key).count_ones())
            .min()
            .unwrap_or(u32::MAX)
    }

    pub fn max_correction_bits(mut self, max_correction_bits: u8) -> Self {
        if max_correction_bits != self.max_correction_bits {
            self.correction_index = CorrectionIndex::new(&self.exact_lookup, max_correction_bits);
        }
        self.max_correction_bits = max_correction_bits;
        self
    }

    pub fn decode_packed_bytes(&self, bytes: [u8; 7]) -> Result<DecodedMarker, DecodeReject> {
        decode_packed_bytes_with_lookup(
            self.dictionary,
            self.max_correction_bits,
            &self.exact_lookup,
            bytes,
        )
    }

    /// Nearest code of `key`. A miss reports the exact best distance when it
    /// is at most `max_correction_bits + 1`, and a lower bound above that
    /// when the dictionary has a correction index.
    pub(crate) fn decode_packed_key(&self, key: u64) -> Result<DecodedMarker, DecodeReject> {
        if let Some(index) = &self.correction_index
            && self.max_correction_bits > 1
        {
            if let Some(entry) = self.exact_hash.lookup(key) {
                return Ok(DecodedMarker {
                    id: entry.id,
                    rotation: entry.rotation,
                    hamming_distance: 0,
                });
            }
            return index.nearest(&self.exact_lookup, key, self.max_correction_bits);
        }
        decode_packed_key_with_lookup_and_hash(
            self.dictionary,
            self.max_correction_bits,
            &self.exact_lookup,
            &self.exact_hash,
            &self.hamming1_first_lookup,
            key,
        )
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
pub fn decode_packed_bytes(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    candidate: [u8; 7],
) -> Result<DecodedMarker, DecodeReject> {
    let exact_lookup = build_exact_lookup(dictionary);
    decode_packed_bytes_with_lookup(dictionary, max_correction_bits, &exact_lookup, candidate)
}

fn decode_packed_bytes_with_lookup(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    exact_lookup: &[ExactLookupEntry],
    candidate: [u8; 7],
) -> Result<DecodedMarker, DecodeReject> {
    if dictionary.marker_len() == 0 {
        return Err(DecodeReject::EmptyDictionary);
    }
    let byte_count = packed_marker_bytes(dictionary.marker_size);
    let candidate_key = exact_lookup_key(candidate, byte_count);
    if !exact_lookup.is_empty() {
        return decode_packed_key_with_lookup(
            dictionary,
            max_correction_bits,
            exact_lookup,
            candidate_key,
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

fn decode_packed_key_with_lookup(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    exact_lookup: &[ExactLookupEntry],
    candidate_key: u64,
) -> Result<DecodedMarker, DecodeReject> {
    decode_packed_key_with_exact_hit(
        dictionary,
        max_correction_bits,
        exact_lookup,
        candidate_key,
        exact_lookup
            .binary_search_by_key(&candidate_key, |entry| entry.key)
            .ok()
            .map(|index| exact_lookup[index]),
    )
}

fn decode_packed_key_with_lookup_and_hash(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    exact_lookup: &[ExactLookupEntry],
    exact_hash: &ExactLookupHash,
    hamming1_first_lookup: &Hamming1FirstLookup,
    candidate_key: u64,
) -> Result<DecodedMarker, DecodeReject> {
    let exact_hit = exact_hash.lookup(candidate_key);
    if exact_hit.is_none()
        && max_correction_bits == 1
        && dictionary.marker_size == 4
        && packed_marker_bytes(dictionary.marker_size) == 2
    {
        if let Some(decoded) = hamming1_first_lookup.lookup(candidate_key) {
            return Ok(decoded);
        }
        return Err(DecodeReject::TooManyCorrections {
            best_distance: 2,
            max: 1,
        });
    }
    decode_packed_key_with_exact_hit(
        dictionary,
        max_correction_bits,
        exact_lookup,
        candidate_key,
        exact_hit,
    )
}

fn decode_packed_key_with_exact_hit(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    exact_lookup: &[ExactLookupEntry],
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

    let mut best = DecodedMarker {
        id: 0,
        rotation: 0,
        hamming_distance: u8::MAX,
    };
    for entry in exact_lookup {
        let distance = (candidate_key ^ entry.key).count_ones() as u8;
        if distance < best.hamming_distance {
            best = DecodedMarker {
                id: entry.id,
                rotation: entry.rotation,
                hamming_distance: distance,
            };
            if distance == 0 {
                return Ok(best);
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

impl ExactLookupHash {
    fn new(entries: &[ExactLookupEntry]) -> Self {
        if entries.is_empty() {
            return Self::default();
        }
        let slot_count = entries.len().saturating_mul(2).next_power_of_two().max(1);
        let mut table = Self {
            slots: vec![ExactLookupHashSlot::default(); slot_count],
            mask: slot_count - 1,
        };
        for entry in entries.iter().copied() {
            table.insert(entry);
        }
        table
    }

    #[inline(always)]
    pub(crate) fn lookup(&self, key: u64) -> Option<ExactLookupEntry> {
        if self.slots.is_empty() {
            return None;
        }
        let mut index = exact_hash_index(key) & self.mask;
        loop {
            let slot = &self.slots[index];
            if !slot.occupied {
                return None;
            }
            if slot.key == key {
                return Some(ExactLookupEntry {
                    key: slot.key,
                    id: slot.id,
                    rotation: slot.rotation,
                });
            }
            index = (index + 1) & self.mask;
        }
    }

    fn insert(&mut self, entry: ExactLookupEntry) {
        let mut index = exact_hash_index(entry.key) & self.mask;
        loop {
            let slot = &mut self.slots[index];
            if !slot.occupied {
                *slot = ExactLookupHashSlot {
                    key: entry.key,
                    id: entry.id,
                    rotation: entry.rotation,
                    occupied: true,
                };
                return;
            }
            if slot.key == entry.key {
                return;
            }
            index = (index + 1) & self.mask;
        }
    }
}

impl Hamming1FirstLookup {
    fn new(dictionary: &ArucoDictionary, exact_hash: &ExactLookupHash) -> Self {
        if dictionary.marker_size != 4 || packed_marker_bytes(dictionary.marker_size) != 2 {
            return Self::default();
        }
        let mut table = Self {
            slots: vec![Hamming1FirstLookupSlot::default(); 1usize << 16],
        };
        for key in 0u64..(1u64 << 16) {
            let mut bit = 0u32;
            while bit < 16 {
                if let Some(entry) = exact_hash.lookup(key ^ (1u64 << bit)) {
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
    pub(super) fn lookup(&self, candidate_key: u64) -> Option<DecodedMarker> {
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
    key.wrapping_mul(0x9E37_79B9_7F4A_7C15) as usize
}

fn build_exact_lookup(dictionary: &ArucoDictionary) -> Vec<ExactLookupEntry> {
    let byte_count = packed_marker_bytes(dictionary.marker_size);
    let mut lookup = Vec::with_capacity(dictionary.marker_len().saturating_mul(4));
    for marker in dictionary.marker_iter() {
        for (rotation, marker_bytes) in marker.rotations.iter().enumerate() {
            lookup.push(ExactLookupEntry {
                key: exact_lookup_key(*marker_bytes, byte_count),
                id: marker.id,
                rotation: rotation as u8,
            });
        }
    }
    lookup.sort_unstable_by_key(|entry| entry.key);
    lookup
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
    /// as fast).
    fn new(exact_lookup: &[ExactLookupEntry], max_correction_bits: u8) -> Option<Self> {
        if max_correction_bits < 2
            || exact_lookup.len() < 256
            || exact_lookup.len() > u32::MAX as usize
        {
            return None;
        }
        let used = exact_lookup
            .iter()
            .fold(0u64, |bits, entry| bits | entry.key);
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
        let mut entries = Vec::with_capacity(exact_lookup.len() * chunks.len());
        for &(shift, width) in &chunks {
            let values = 1usize << width;
            let mask = (values - 1) as u64;
            chunk_bases.push(bucket_starts.len());
            let mut counts = vec![0u32; values];
            for entry in exact_lookup {
                counts[((entry.key >> shift) & mask) as usize] += 1;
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
            for (index, entry) in exact_lookup.iter().enumerate() {
                let value = ((entry.key >> shift) & mask) as usize;
                entries[fill[value] as usize] = index as u32;
                fill[value] += 1;
            }
        }
        let keys = entries
            .iter()
            .map(|&index| exact_lookup[index as usize].key)
            .collect();
        Some(Self {
            chunks,
            chunk_bases,
            bucket_starts,
            entries,
            keys,
        })
    }

    /// The code nearest `key` among those sharing a chunk with it; ties go
    /// to the lowest `exact_lookup` index, as in the linear scan.
    fn nearest(
        &self,
        exact_lookup: &[ExactLookupEntry],
        key: u64,
        max_correction_bits: u8,
    ) -> Result<DecodedMarker, DecodeReject> {
        // First the nearest distance over the candidate buckets (a branch-free
        // scan of contiguous keys), then, only for a decode, the lowest
        // `exact_lookup` index at that distance, as the linear scan picks it.
        let bucket = |chunk: usize| {
            let (shift, width) = self.chunks[chunk];
            let value = ((key >> shift) & ((1u64 << width) - 1)) as usize;
            let bucket = self.chunk_bases[chunk] + value;
            self.bucket_starts[bucket] as usize..self.bucket_starts[bucket + 1] as usize
        };
        let mut best_distance = u32::MAX;
        for chunk in 0..self.chunks.len() {
            let distance = self.keys[bucket(chunk)]
                .iter()
                .map(|candidate| (key ^ candidate).count_ones())
                .min()
                .unwrap_or(u32::MAX);
            best_distance = best_distance.min(distance);
        }
        // Every code within `chunks.len() - 1` bits shares a chunk with the
        // key, so a farther best is only known to be at least that far.
        let exact_limit = self.chunks.len() as u32 - 1;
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
        let entry = exact_lookup[best_index as usize];
        Ok(DecodedMarker {
            id: entry.id,
            rotation: entry.rotation,
            hamming_distance: best_distance as u8,
        })
    }
}
