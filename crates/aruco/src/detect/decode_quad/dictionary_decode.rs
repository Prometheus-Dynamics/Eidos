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
        Self {
            dictionary,
            max_correction_bits: dictionary.max_correction_bits,
            exact_lookup,
            exact_hash,
            hamming1_first_lookup,
        }
    }

    pub fn max_correction_bits(mut self, max_correction_bits: u8) -> Self {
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

    pub(crate) fn decode_packed_key(&self, key: u64) -> Result<DecodedMarker, DecodeReject> {
        decode_packed_key_with_lookup_and_hash(
            self.dictionary,
            self.max_correction_bits,
            &self.exact_lookup,
            &self.exact_hash,
            &self.hamming1_first_lookup,
            key,
        )
    }

    /// Packed key of marker `id` at `rotation`, as `decode_packed_key`
    /// matches it.
    pub(crate) fn expected_key(&self, id: u32, rotation: u8) -> Option<u64> {
        let mut remaining = id as usize;
        let mut marker = None;
        for chunk in self.dictionary.marker_chunks {
            if remaining < chunk.len() {
                marker = chunk.get(remaining).filter(|marker| marker.id == id);
                break;
            }
            remaining -= chunk.len();
        }
        let marker = match marker {
            Some(marker) => marker,
            None => self
                .dictionary
                .marker_iter()
                .find(|marker| marker.id == id)?,
        };
        let bytes = marker.rotations.get(usize::from(rotation))?;
        Some(exact_lookup_key(
            *bytes,
            packed_marker_bytes(self.dictionary.marker_size),
        ))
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
