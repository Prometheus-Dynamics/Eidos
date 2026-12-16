//! Decoding of border candidates: quads with a corner at or beyond the frame
//! edge. Cells whose centre lies off the frame have no pixels, so they are
//! unknown rather than errors: the codeword is the nearest one over the
//! payload cells that were read, and it must be unique.

#[cfg(test)]
use super::ExactLookupEntry;
use super::grid::{MAX_GRID_CELLS, is_border_cell, key_bit_for_index, otsu_dark_level};
use super::{DecodeReject, DecodedMarker, QuadDecoder};
use crate::decode::validate::{MarkerValidationConfig, off_frame_usable};
use crate::dictionary::packed_marker_bytes;

/// Smallest share of the payload cells, in percent, that must be read for
/// the nearest-codeword search to decide.
const MIN_KNOWN_PAYLOAD_PERCENT: usize = 75;

/// The code nearest to `read` over the `known` bits, among `codes` (with
/// their keys in `keys`, same order), when it is within `allowed` bits and
/// no other code is as near: its distance and entry. The first such entry
/// in order wins, as a strict-`<` scan would pick it. Two passes over the
/// keys, each a plain reduction the compiler runs on vector lanes: the
/// smallest masked distance, then (only when that is within `allowed`) how
/// many codes reach it and the first one.
pub(crate) fn nearest_unique_index(
    keys: &[u64],
    read: u64,
    known: u64,
    allowed: u32,
) -> Option<(u32, usize)> {
    let distance = |key: u64| ((key ^ read) & known).count_ones();
    let best = keys.iter().map(|&key| distance(key)).min()?;
    if best > allowed {
        return None;
    }
    let (mut count, mut first) = (0u32, usize::MAX);
    for (index, &key) in keys.iter().enumerate() {
        let at = distance(key) == best;
        count += u32::from(at);
        first = first.min(if at { index } else { usize::MAX });
    }
    if count != 1 {
        return None;
    }
    Some((best, first))
}

#[cfg(test)]
pub(crate) fn nearest_unique<'a>(
    codes: &'a [ExactLookupEntry],
    keys: &[u64],
    read: u64,
    known: u64,
    allowed: u32,
) -> Option<(u32, &'a ExactLookupEntry)> {
    let (best, first) = nearest_unique_index(keys, read, known, allowed)?;
    codes.get(first).map(|entry| (best, entry))
}

/// Masked decode of one border candidate from its sampled grid (`values`,
/// row-major, `sample_size` cells square, `border_bits` ring). `unknown`
/// marks the cells off the frame (see `off_frame_cells`). Returns the unique
/// codeword nearest over the known payload cells, when that distance is
/// within `allowed` corrections. Before the codeword search, the known cells
/// must look like a marker: a dark ring within `config.max_border_error_percent`
/// and a bright/dark split of at least `config.min_contrast`, so background
/// candidates cost no search.
#[allow(clippy::too_many_arguments)]
pub(crate) fn decode_masked_border(
    decoder: &QuadDecoder,
    marker_size: u8,
    values: &[u8],
    unknown: &[bool],
    sample_size: usize,
    border_bits: usize,
    allowed: u8,
    config: MarkerValidationConfig,
) -> Result<DecodedMarker, DecodeReject> {
    let reject = DecodeReject::TooManyCorrections {
        best_distance: u8::MAX,
        max: allowed,
    };
    let keys = &decoder.tables.exact_keys;
    if keys.is_empty() {
        return Err(DecodeReject::EmptyDictionary);
    }
    let count = sample_size * sample_size;
    if values.len() != count || unknown.len() != count || count > MAX_GRID_CELLS {
        return Err(reject);
    }
    let off = unknown.iter().filter(|off| **off).count();
    if !off_frame_usable(off, count) {
        return Err(reject);
    }

    let mut known = [0u8; MAX_GRID_CELLS];
    let mut known_count = 0usize;
    for (index, value) in values.iter().enumerate() {
        if !unknown[index] {
            known[known_count] = *value;
            known_count += 1;
        }
    }
    let Some(level) = otsu_dark_level(&known[..known_count]) else {
        return Err(reject);
    };

    // Cheap prefilter before the search: the known border ring reads mostly
    // dark, and the two classes of the split differ by the contrast gate.
    let (mut ring_cells, mut ring_bright) = (0usize, 0usize);
    let (mut bright_sum, mut bright_count) = (0u64, 0u64);
    let (mut dark_sum, mut dark_count) = (0u64, 0u64);
    for gy in 0..sample_size {
        for gx in 0..sample_size {
            let cell = gy * sample_size + gx;
            if unknown[cell] {
                continue;
            }
            let value = values[cell];
            if value > level {
                bright_sum += u64::from(value);
                bright_count += 1;
            } else {
                dark_sum += u64::from(value);
                dark_count += 1;
            }
            if is_border_cell(gx, gy, sample_size, border_bits) {
                ring_cells += 1;
                ring_bright += usize::from(value > level);
            }
        }
    }
    if ring_cells == 0
        || ring_bright * 100 > usize::from(config.max_border_error_percent) * ring_cells
        || bright_count == 0
        || dark_count == 0
        || bright_sum * dark_count
            < dark_sum * bright_count + u64::from(config.min_contrast) * bright_count * dark_count
    {
        return Err(reject);
    }

    // Payload reads as bit masks in the codes' key layout: `read` holds the
    // bright known cells, `known_bits` the known cells.
    let marker_size = usize::from(marker_size);
    let payload_cells = marker_size * marker_size;
    let byte_count = packed_marker_bytes(marker_size as u8);
    let (mut read, mut known_bits) = (0u64, 0u64);
    for gy in border_bits..border_bits + marker_size {
        for gx in border_bits..border_bits + marker_size {
            let cell = gy * sample_size + gx;
            if unknown[cell] {
                continue;
            }
            let index = (gy - border_bits) * marker_size + (gx - border_bits);
            let bit = key_bit_for_index(index, byte_count);
            known_bits |= bit;
            if values[cell] > level {
                read |= bit;
            }
        }
    }
    if known_bits.count_ones() as usize * 100 < MIN_KNOWN_PAYLOAD_PERCENT * payload_cells {
        return Err(reject);
    }

    if off == 0 {
        // Every cell known: the plain lookup (exact hash, correction index)
        // finds the code the masked search would, which with all bits known
        // is the nearest within the corrections, unique by the dictionary's
        // minimum distance.
        return match decoder.decode_packed_key(read) {
            Ok(decoded) if decoded.hamming_distance <= allowed => Ok(decoded),
            _ => Err(reject),
        };
    }
    let Some((distance, index)) = nearest_unique_index(keys, read, known_bits, u32::from(allowed))
    else {
        return Err(reject);
    };
    let entry = decoder.tables.entry(index);
    Ok(DecodedMarker {
        id: entry.id,
        rotation: entry.rotation,
        hamming_distance: distance as u8,
    })
}

#[cfg(test)]
mod tests {
    use super::super::QuadDecoder;
    use super::super::grid::{CellPlacement, off_frame_cells};
    use super::*;
    use crate::PointF;
    use crate::decode::validate::MarkerValidationConfig as Config;
    use crate::{ArucoDictionaryKind, BitGrid, dictionary};

    fn entry(key: u64, id: u32) -> ExactLookupEntry {
        ExactLookupEntry {
            key,
            id,
            rotation: 0,
        }
    }

    fn keys(codes: &[ExactLookupEntry]) -> Vec<u64> {
        codes.iter().map(|entry| entry.key).collect()
    }

    #[test]
    fn unique_nearest_code_is_decided() {
        let codes = [entry(0b1111, 1), entry(0b0000, 2)];
        // Distance 1 to code 1 over all bits, distance 3 to code 2.
        let (distance, found) =
            nearest_unique(&codes, &keys(&codes), 0b1110, 0b1111, 4).expect("unique");
        assert_eq!((distance, found.id), (1, 1));
        // Beyond the allowed corrections: no decode.
        assert!(nearest_unique(&codes, &keys(&codes), 0b1110, 0b1111, 0).is_none());
    }

    #[test]
    fn equal_distance_codes_are_a_tie_and_do_not_decode() {
        // Both codes are one bit from the read: a tie, so no decode.
        let codes = [entry(0b0011, 1), entry(0b0110, 2)];
        assert!(
            nearest_unique(&codes, &keys(&codes), 0b0010, 0b1111, 4).is_none(),
            "two codes at equal distance must not decode"
        );
    }

    #[test]
    fn known_mask_ignores_unknown_bits() {
        // Code 1 differs from the read only in bit 3, which is unknown: both
        // codes read at distance 0, a tie.
        let codes = [entry(0b1000, 1), entry(0b0000, 2)];
        assert!(nearest_unique(&codes, &keys(&codes), 0b0000, 0b0111, 4).is_none());
        let (distance, found) =
            nearest_unique(&codes, &keys(&codes), 0b0000, 0b1111, 4).expect("unique");
        assert_eq!((distance, found.id), (0, 2));
    }

    #[test]
    fn the_first_of_the_nearest_codes_in_order_is_reported() {
        // A strict-`<` scan keeps the first entry at the best distance.
        let codes = [entry(0b0111, 1), entry(0b0001, 2), entry(0b0011, 3)];
        let (distance, found) =
            nearest_unique(&codes, &keys(&codes), 0b0001, 0b1111, 4).expect("unique");
        assert_eq!((distance, found.id), (0, 2));
    }

    #[test]
    fn off_frame_share_is_capped_at_the_validation_percent() {
        assert!(off_frame_usable(9, 36)); // 25 %
        assert!(!off_frame_usable(10, 36)); // 27.8 %
        assert!(off_frame_usable(0, 36));
    }

    /// Corners of a `side`-pixel square tag cut by `cut` pixels at `edge`
    /// (0 left, 1 right, 2 top, 3 bottom) of a 100 x 100 frame, in the
    /// sampler's order: top-left, top-right, bottom-right, bottom-left.
    fn cut_square(side: f32, cut: f32, edge: u8) -> [PointF; 4] {
        let (mut x0, mut y0) = (50.0 - side / 2.0, 50.0 - side / 2.0);
        match edge {
            0 => x0 = -cut,
            1 => x0 = 100.0 + cut - side,
            2 => y0 = -cut,
            _ => y0 = 100.0 + cut - side,
        }
        let (x1, y1) = (x0 + side, y0 + side);
        [
            PointF { x: x0, y: y0 },
            PointF { x: x1, y: y0 },
            PointF { x: x1, y: y1 },
            PointF { x: x0, y: y1 },
        ]
    }

    /// Decodes marker 9 of `kind`, a 60-pixel square cut by `cut` at `edge`
    /// of a 100 x 100 frame. Off-frame cells hold junk, as a sampler would
    /// read them.
    fn decode_cut(
        kind: ArucoDictionaryKind,
        cut: f32,
        edge: u8,
    ) -> Result<DecodedMarker, DecodeReject> {
        let dict = dictionary(kind);
        let decoder = QuadDecoder::new(dict);
        let grid = BitGrid::from_marker(dict, 9, 0).expect("marker 9");
        let sample = usize::from(dict.marker_size) + 2;
        let mut unknown = [false; MAX_GRID_CELLS];
        off_frame_cells(
            cut_square(60.0, cut, edge),
            sample,
            CellPlacement::Bilinear,
            (100, 100),
            &mut unknown,
        );
        let mut values = vec![0u8; sample * sample];
        for gy in 0..sample {
            for gx in 0..sample {
                let cell = gy * sample + gx;
                values[cell] = if unknown[cell] {
                    if cell % 2 == 0 { 250 } else { 3 }
                } else if gx == 0 || gy == 0 || gx == sample - 1 || gy == sample - 1 {
                    20
                } else if grid.bit(gx - 1, gy - 1) {
                    220
                } else {
                    20
                };
            }
        }
        let allowed = (u16::from(dict.max_correction_bits)
            * u16::from(Config::DEFAULT.error_correction_percent)
            / 100) as u8;
        decode_masked_border(
            &decoder,
            dict.marker_size,
            &values,
            &unknown[..sample * sample],
            sample,
            1,
            allowed,
            Config::DEFAULT,
        )
    }

    #[test]
    fn tag_cut_by_each_frame_edge_decodes() {
        for kind in [
            ArucoDictionaryKind::AprilTag16h5,
            ArucoDictionaryKind::AprilTag36h11,
        ] {
            // One column of the sample grid lies off the frame: within the cap.
            let cut = 60.0 / (f32::from(dictionary(kind).marker_size) + 2.0);
            for edge in 0..4 {
                let decoded = decode_cut(kind, cut, edge)
                    .unwrap_or_else(|reject| panic!("{kind:?} edge {edge}: {reject:?}"));
                assert_eq!(decoded.id, 9, "{kind:?} edge {edge}");
                assert_eq!(decoded.rotation, 0, "{kind:?} edge {edge}");
            }
        }
    }

    #[test]
    fn tag_with_more_than_a_quarter_off_frame_does_not_decode() {
        // Two columns of the 4x4 sample grid lie off the frame: 12 of 36 cells.
        for edge in 0..4 {
            assert!(
                decode_cut(ArucoDictionaryKind::AprilTag16h5, 25.0, edge).is_err(),
                "edge {edge} decoded with too many off-frame cells"
            );
        }
    }
}
