pub(crate) use crate::decode::validate::MarkerValidationConfig;
pub(crate) use crate::dictionary::{hamming_bytes, packed_marker_bytes};
pub(crate) use crate::{
    ArucoDetection2d, ArucoDetections, ArucoDictionary, ArucoQuad, ArucoQuads, EidosResult, PointF,
    RefinedCorners, RefinedQuad,
};
use alloc::boxed::Box;
use alloc::vec::Vec;
use eidos_core::sync::Arc;
pub(crate) use eidos_core::{EidosError, FrameRef};
pub(crate) use eidos_frame::{LumaPolicy, LumaRows, luma_source_ref};
pub(crate) use eidos_sampling::{
    BorderMode, SamplePoint, SampleQuad, sample_luma, sample_quad_point,
};
#[cfg(feature = "rayon")]
use rayon::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitGrid {
    pub(crate) size: u8,
    pub(crate) bits: Vec<bool>,
}

/// A dictionary match of one sampled bit grid ([`QuadDecoder`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodedMarker {
    pub id: u32,
    /// Quarter turns between the sampled grid and the marker: with the grid
    /// sampled along corners `c`, marker corner `i` is `c[(i + 4 -
    /// rotation) % 4]` ([`crate::marker_order`]). [`QuadDetectionDecoder`]
    /// applies it to the corners it reports, and reports rotation 0.
    pub rotation: u8,
    pub hamming_distance: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeReject {
    WrongSize {
        expected: u8,
        actual: u8,
    },
    TooManyCorrections {
        best_distance: u8,
        max: u8,
    },
    EmptyDictionary,
    /// More than [`MAX_BRIGHT_BORDER_PERCENT`] of the sampled border reads
    /// bright at the grid's Otsu level, so no dictionary lookup was made
    /// ([`QuadDecodePolicy::require_dark_border`]).
    BorderNotDark,
}

pub struct QuadDecoder {
    dictionary: &'static ArucoDictionary,
    max_correction_bits: u8,
    /// The dictionary's lookup tables, built once and shared by every
    /// decoder of the dictionary while one holds them.
    pub(super) tables: Arc<DecodeTables>,
    /// Shared the same way, per dictionary and `max_correction_bits`.
    correction_index: Arc<Option<CorrectionIndex>>,
}

/// The lookup tables of one dictionary, which never change once built.
pub(super) struct DecodeTables {
    /// Sorted unique code keys of every marker and rotation, in ascending key
    /// order, shared across exact hashing, border masked search, and linear
    /// Hamming scans without duplicating the 8-byte keys.
    pub(super) exact_keys: Vec<u64>,
    /// Packed `(id << 2) | (rotation & 3)` parallel to `exact_keys` (4 B/entry).
    pub(super) exact_meta: Vec<u32>,
    exact_hash: ExactLookupHash,
    hamming1_first_lookup: Hamming1FirstLookup,
    /// Smallest and largest bit population count across `exact_keys`, for O(1)
    /// Hamming lower-bound rejection before scanning.
    pub(super) min_pop: u8,
    pub(super) max_pop: u8,
    /// Highest bit width (`1..=64`) used by any code in `exact_keys`.
    pub(super) key_bits: u8,
    /// Start offsets in `pop_order` for each popcount `0..=64` (length 66,
    /// last entry holds `pop_order.len()`).
    pub(super) pop_buckets: [u16; 66],
    /// Indices into `exact_keys` grouped by popcount (ascending index within
    /// each bucket); empty when `exact_keys.len() < 64` or `> u16::MAX`.
    pub(super) pop_order: Vec<u16>,
}

impl DecodeTables {
    #[inline(always)]
    pub(super) fn entry(&self, index: usize) -> ExactLookupEntry {
        let meta = self.exact_meta[index];
        ExactLookupEntry {
            key: self.exact_keys[index],
            id: meta >> 2,
            rotation: (meta & 3) as u8,
        }
    }

    #[inline(always)]
    pub(super) fn lookup_exact(&self, key: u64) -> Option<ExactLookupEntry> {
        self.exact_hash
            .lookup(key, &self.exact_keys, &self.exact_meta)
    }

    #[inline(always)]
    pub(super) fn lookup_hamming1(&self, key: u64) -> Option<DecodedMarker> {
        self.hamming1_first_lookup
            .lookup(key, &self.exact_hash, &self.exact_keys, &self.exact_meta)
    }
}

/// Multi-index search for the nearest code: the used key bits are split
/// into `chunk_count` contiguous chunks, and every code within
/// `chunk_count - 1` bits of a key equals it on at least one chunk
/// (pigeonhole), so the codes sharing a chunk value with the key are the
/// only candidates to check.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CorrectionIndex {
    /// `(shift, width)` of each chunk.
    chunks: Vec<(u32, u32)>,
    /// Start of each chunk's buckets in `bucket_starts`.
    chunk_bases: Vec<usize>,
    /// Per chunk value, the start of its entries in `entries` (or
    /// `compact_entries` on `no_std` / 32-bit targets); one past the last
    /// value holds the end.
    bucket_starts: Vec<u32>,
    /// Indices into `exact_keys` / `exact_meta`, ascending within each bucket
    /// (desktop 64-bit `std` path).
    entries: Vec<u32>,
    /// `exact_keys[entries[i]]`, so a bucket scan reads keys in order (desktop
    /// 64-bit `std` path).
    keys: Vec<u64>,
    /// Compact `u16` indices into `exact_keys` / `exact_meta` for `no_std` /
    /// 32-bit MCUs (~33 KiB for AprilTag 36h11 instead of ~197 KiB).
    compact_entries: Vec<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ExactLookupEntry {
    pub(super) key: u64,
    pub(super) id: u32,
    pub(super) rotation: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum ExactLookupHashSlots {
    #[default]
    Empty,
    /// Compact 2-byte index into `exact_keys`/`exact_meta` (`u16::MAX` = empty),
    /// covering all dictionaries with `< 65,535` rotated codes (e.g. AprilTag36h11,
    /// ArUco 4x4..7x7 up to 1000 markers) at 8x smaller RAM than 16-byte slots.
    Compact16(Vec<u16>),
    /// 4-byte index for very large dictionaries (`>= 65,535` rotated codes, `u32::MAX` = empty).
    Wide32(Vec<u32>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ExactLookupHash {
    slots: ExactLookupHashSlots,
    mask: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Hamming1FirstLookup {
    slots: Vec<Hamming1FirstLookupSlot>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Hamming1FirstLookupSlot {
    id: u32,
    rotation: u8,
    occupied: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitGridSamplerConfig {
    pub marker_size: u8,
    pub threshold: u8,
    pub border_bits: u8,
    pub sample_mode: BitGridSampleMode,
}

/// How [`BitGridSampler`] reads each bit cell and picks the bright/dark
/// threshold.
///
/// [`QuadDetectionDecoder::new`] uses [`QuadDecodePolicy::default`]:
/// [`Self::Mean3x3Otsu`] with [`MarkerValidationConfig::default`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, eidos_core::ParamEnum)]
pub enum BitGridSampleMode {
    /// One pixel per cell against the fixed `threshold`. The decoder default
    /// before the per-quad adaptive default; select it explicitly (for
    /// example [`QuadDecodePolicy::POINT_128`]) to keep that behaviour.
    Point,
    /// Mean of a five-pixel cross per cell against the fixed `threshold`.
    #[param(name = "cross5_mean")]
    Cross5Mean,
    /// 3x3 mean per cell against the fixed `threshold`.
    #[param(name = "mean3x3")]
    Mean3x3,
    /// 3x3 mean per cell, thresholded per quad with Otsu's method over the
    /// whole sampled grid (border ring and payload), so the dark border
    /// always populates the dark class. A cell is bright when it is above
    /// the Otsu dark level.
    #[param(name = "mean3x3_otsu")]
    Mean3x3Otsu,
    #[param(name = "mean3x3_border_adaptive")]
    Mean3x3BorderAdaptive,
    #[param(name = "mean3x3_border_sweep3")]
    Mean3x3BorderSweep3,
    #[param(name = "mean3x3_minmax")]
    Mean3x3MinMax,
    #[param(name = "mean3x3_threshold_sweep5")]
    Mean3x3ThresholdSweep5,
    #[param(name = "mean3x3_threshold_sweep7")]
    Mean3x3ThresholdSweep7,
    /// 3x3 mean per cell; tries every threshold between adjacent sampled
    /// values and keeps the decode with the lowest Hamming distance.
    ///
    /// **Unsafe for small code spaces on its own.** Picking the best of up
    /// to 49 thresholds per quad lets background texture match one of the
    /// few 4x4 codes: on a 20-frame 4x4_50 replay set of markers composited
    /// over real OV9782 backgrounds it decodes dozens of
    /// false positives (none on 36h11). Pair it with
    /// [`QuadDetectionDecoder::with_validation`] (or downstream gates, as
    /// the live detector does) whenever the dictionary is small.
    #[param(name = "mean3x3_best_hamming")]
    Mean3x3BestHamming,
    /// [`Self::Mean3x3BestHamming`] with perspective-correct cell centres;
    /// the same caveat applies.
    #[param(name = "mean3x3_best_hamming_perspective")]
    Mean3x3BestHammingPerspective,
}

/// Bit sampling, threshold and validation policy for
/// [`QuadDetectionDecoder`], independent of the dictionary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QuadDecodePolicy {
    pub sample_mode: BitGridSampleMode,
    /// Fixed threshold for the fixed-threshold modes, and the fallback for
    /// adaptive modes when a grid has no split.
    pub threshold: u8,
    pub validation: Option<MarkerValidationConfig>,
    /// Refine the corners of weak decodes and decode them again
    /// ([`QuadDetectionDecoder::with_weak_decode_refine`] with
    /// [`crate::CornerRefinerConfig::DEFAULT`]).
    pub refine_weak: bool,
    /// With [`BitGridSampleMode::Mean3x3Otsu`], reject a quad before the
    /// dictionary lookup when more than [`MAX_BRIGHT_BORDER_PERCENT`] of its
    /// border cells read bright at the grid's Otsu level: a marker's border
    /// is dark, and validation would reject such a decode anyway (it allows
    /// 35 % at its own level). Most background candidates stop here.
    pub require_dark_border: bool,
}

impl QuadDecodePolicy {
    /// The default: per-quad adaptive decode with
    /// [`BitGridSampleMode::Mean3x3Otsu`], [`MarkerValidationConfig::DEFAULT`]
    /// and weak decodes refined and decoded again.
    pub const ADAPTIVE: Self = Self {
        sample_mode: BitGridSampleMode::Mean3x3Otsu,
        threshold: 128,
        validation: Some(MarkerValidationConfig::DEFAULT),
        refine_weak: true,
        require_dark_border: true,
    };

    /// The decoder default before the per-quad adaptive default: one pixel
    /// per cell against a global threshold of 128, no validation.
    pub const POINT_128: Self = Self {
        sample_mode: BitGridSampleMode::Point,
        threshold: 128,
        validation: None,
        refine_weak: false,
        require_dark_border: false,
    };
}

impl Default for QuadDecodePolicy {
    fn default() -> Self {
        Self::ADAPTIVE
    }
}

pub fn parse_bit_grid_sample_mode(
    value: &str,
) -> Result<BitGridSampleMode, Box<dyn core::error::Error>> {
    match value {
        "point" | "single" => Ok(BitGridSampleMode::Point),
        "cross5" | "cross-5" | "cross" => Ok(BitGridSampleMode::Cross5Mean),
        "mean3x3" | "mean-3x3" | "3x3" => Ok(BitGridSampleMode::Mean3x3),
        "mean3x3-otsu" | "mean3x3_otsu" | "otsu" => Ok(BitGridSampleMode::Mean3x3Otsu),
        "mean3x3-border-adaptive" | "mean3x3_border_adaptive" | "border-adaptive" => {
            Ok(BitGridSampleMode::Mean3x3BorderAdaptive)
        }
        "mean3x3-border-sweep3" | "mean3x3_border_sweep3" | "border-sweep3" => {
            Ok(BitGridSampleMode::Mean3x3BorderSweep3)
        }
        "mean3x3-minmax" | "mean3x3_minmax" | "minmax" => Ok(BitGridSampleMode::Mean3x3MinMax),
        "mean3x3-threshold-sweep5" | "mean3x3_threshold_sweep5" | "threshold-sweep5" => {
            Ok(BitGridSampleMode::Mean3x3ThresholdSweep5)
        }
        "mean3x3-threshold-sweep7" | "mean3x3_threshold_sweep7" | "threshold-sweep7" => {
            Ok(BitGridSampleMode::Mean3x3ThresholdSweep7)
        }
        "mean3x3-best-hamming" | "mean3x3_best_hamming" | "best-hamming" => {
            Ok(BitGridSampleMode::Mean3x3BestHamming)
        }
        "mean3x3-best-hamming-perspective"
        | "mean3x3_best_hamming_perspective"
        | "best-hamming-perspective"
        | "perspective-best-hamming"
        | "perspective" => Ok(BitGridSampleMode::Mean3x3BestHammingPerspective),
        _ => Err("--decode-sample-mode is unknown".into()),
    }
}

pub struct BitGridSampler {
    config: BitGridSamplerConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuadDetectionDecoderConfig {
    pub max_correction_bits: u8,
    pub sampler: BitGridSamplerConfig,
}

pub struct BitGridSamplerArgs<'a> {
    pub frame: FrameRef<'a>,
    pub quad: &'a ArucoQuad,
}

pub struct DecodeQuadsArgs<'a> {
    pub frame: FrameRef<'a>,
    pub quads: &'a ArucoQuads,
}

/// Input of [`QuadDetectionDecoder::apply_subpixel_into`]: candidate quads
/// with sub-pixel corners on the full-resolution `frame` (pixel centres at
/// integer coordinates), for example from
/// [`crate::CornerRefiner::apply_quads_into`] or
/// [`crate::rescale_quads_subpixel`].
pub struct DecodeSubpixelQuadsArgs<'a> {
    pub frame: FrameRef<'a>,
    pub quads: &'a RefinedCorners,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecodeQuadsReport {
    pub input_count: usize,
    pub decoded_count: usize,
    pub rejected_count: usize,
    pub sampler_out_of_bounds_count: usize,
    pub correction_reject_count: usize,
    pub empty_dictionary_reject_count: usize,
    pub wrong_size_reject_count: usize,
    /// Decodes dropped by [`MarkerValidationConfig`].
    pub validation_reject_count: usize,
    /// Failed quads whose corners were refined for a second decode
    /// ([`QuadDetectionDecoder::with_weak_decode_refine`]).
    pub weak_refine_count: usize,
    /// Of those, the ones that decoded.
    pub weak_refine_improved_count: usize,
    /// Quads rejected for a bright border before the dictionary lookup.
    pub border_reject_count: usize,
    pub output_capacity: usize,
    pub output_capacity_bytes: usize,
    pub packed_marker_scratch_bytes: usize,
    /// Sub-step times with the `stage-timing` feature, zero without it.
    pub substage_ns: crate::DecodeSubstageNs,
}

#[cfg(feature = "rayon")]
#[derive(Clone, Copy, Debug)]
struct ParallelDecodeOutcome {
    quad: ArucoQuad,
    out_of_bounds: bool,
    sampled: Result<DecodedMarker, DecodeReject>,
}

#[derive(Default)]
pub(super) struct DecodeBandWorker {
    pub(super) detections: ArucoDetections,
    pub(super) corners: RefinedCorners,
    pub(super) matched: Vec<usize>,
    pub(super) side_lines: Vec<(usize, Option<(crate::decode::corner_refine::Line, f32)>)>,
    pub(super) report: DecodeQuadsReport,
    pub(super) active: bool,
}

pub struct QuadDetectionDecoder {
    decoder: QuadDecoder,
    sampler: BitGridSampler,
    validation: Option<MarkerValidationConfig>,
    weak_refine: Option<crate::CornerRefinerConfig>,
    require_dark_border: bool,
    detections: ArucoDetections,
    last_report: DecodeQuadsReport,
    band_workers: Vec<eidos_core::sync::Mutex<DecodeBandWorker>>,
}

/// The settings and lookup tables of [`QuadDetectionDecoder`]'s decode
/// (a GPU route's): what its `apply`, `apply_into` and
/// `apply_subpixel_into` read besides the frame and the quads.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub struct DecodeRoute {
    pub sampler: BitGridSamplerConfig,
    /// The decoder's correction limit.
    pub max_correction_bits: u8,
    /// The dictionary's own limit, which validation scales.
    pub dictionary_max_correction_bits: u8,
    pub marker_size: u8,
    /// Markers in the dictionary.
    pub marker_count: usize,
    pub validation: Option<MarkerValidationConfig>,
    pub weak_refine: Option<crate::CornerRefinerConfig>,
    pub require_dark_border: bool,
    /// Every code at every rotation as `(key, id, rotation)`, in the
    /// lookup's order (ascending keys).
    pub codes: Vec<(u64, u32, u8)>,
    /// The farthest distance the correction index measures exactly
    /// (its chunk count less one), `None` without an index.
    pub index_exact_limit: Option<u32>,
    /// The exact 4x4 threshold sweep's first probes: 0 none, 1 threshold
    /// 128, 2 min-max midpoint, 3 both, 4 every value, 5 all three.
    pub exact16_probe: u8,
}

impl QuadDetectionDecoder {
    /// See [`DecodeRoute`].
    #[doc(hidden)]
    pub fn decode_route(&self) -> DecodeRoute {
        let tables = &self.decoder.tables;
        DecodeRoute {
            sampler: self.sampler.config(),
            max_correction_bits: self.decoder.max_correction_bits,
            dictionary_max_correction_bits: self.decoder.dictionary.max_correction_bits,
            marker_size: self.decoder.dictionary.marker_size,
            marker_count: self.decoder.dictionary.marker_len(),
            validation: self.validation,
            weak_refine: self.weak_refine,
            require_dark_border: self.require_dark_border,
            codes: (0..tables.exact_keys.len())
                .map(|i| {
                    let entry = tables.entry(i);
                    (entry.key, entry.id, entry.rotation)
                })
                .collect(),
            index_exact_limit: (*self.decoder.correction_index)
                .as_ref()
                .map(|index| index.chunks.len() as u32 - 1),
            exact16_probe: detection::exact16_probe_code(),
        }
    }
}

mod border;
mod detection;
mod dictionary_decode;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod dictionary_neon;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod dictionary_x86;
pub(super) mod grid;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod grid_neon;
mod sampler;

pub use detection::{
    MAX_BRIGHT_BORDER_PERCENT, RelockCandidate, WEAK_REFINE_MAX_BRIGHT_BORDER_PERCENT,
};
pub use dictionary_decode::decode_packed_bytes;
