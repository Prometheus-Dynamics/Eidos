pub(crate) use crate::dictionary::{hamming_bytes, packed_marker_bytes};
pub(crate) use crate::{
    ArucoDetection2d, ArucoDetections, ArucoDictionary, ArucoQuad, ArucoQuads, EidosResult,
};
pub(crate) use eidos_core::{EidosError, FrameLease};
pub(crate) use eidos_frame::{LumaPolicy, LumaRows, luma_source};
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodedMarker {
    pub id: u32,
    pub rotation: u8,
    pub hamming_distance: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeReject {
    WrongSize { expected: u8, actual: u8 },
    TooManyCorrections { best_distance: u8, max: u8 },
    EmptyDictionary,
}

pub struct QuadDecoder {
    dictionary: &'static ArucoDictionary,
    max_correction_bits: u8,
    exact_lookup: Vec<ExactLookupEntry>,
    exact_hash: ExactLookupHash,
    hamming1_first_lookup: Hamming1FirstLookup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ExactLookupEntry {
    key: u64,
    id: u32,
    rotation: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ExactLookupHash {
    slots: Vec<ExactLookupHashSlot>,
    mask: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ExactLookupHashSlot {
    key: u64,
    id: u32,
    rotation: u8,
    occupied: bool,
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
/// [`Self::Mean3x3Otsu`] with [`DecodeVerificationConfig::default`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BitGridSampleMode {
    /// One pixel per cell against the fixed `threshold`. The decoder default
    /// before the per-quad adaptive default; select it explicitly (for
    /// example [`QuadDecodePolicy::POINT_128`]) to keep that behaviour.
    Point,
    Cross5Mean,
    /// 3x3 mean per cell against the fixed `threshold`.
    Mean3x3,
    /// 3x3 mean per cell, thresholded per quad with Otsu's method over the
    /// whole sampled grid (border ring and payload), so the dark border
    /// always populates the dark class. A cell is bright when it is above
    /// the Otsu dark level.
    Mean3x3Otsu,
    Mean3x3BorderAdaptive,
    Mean3x3BorderSweep3,
    Mean3x3MinMax,
    Mean3x3ThresholdSweep5,
    Mean3x3ThresholdSweep7,
    /// 3x3 mean per cell; tries every threshold between adjacent sampled
    /// values and keeps the decode with the lowest Hamming distance.
    ///
    /// **Unsafe for small code spaces on its own.** Picking the best of up
    /// to 49 thresholds per quad lets background texture match one of the
    /// few 4x4 codes: on a 20-frame 4x4_50 replay set of markers composited
    /// over real OV9782 backgrounds it decodes dozens of
    /// false positives (none on 36h11). Pair it with
    /// [`QuadDetectionDecoder::with_verification`] (or downstream gates, as
    /// the live detector does) whenever the dictionary is small.
    Mean3x3BestHamming,
    /// [`Self::Mean3x3BestHamming`] with perspective-correct cell centres;
    /// the same caveat applies.
    Mean3x3BestHammingPerspective,
}

/// Post-decode check that the sampled grid really looks like the decoded
/// marker. It needs the full grid (border ring and payload) as 3x3 means;
/// the per-quad adaptive mode samples it anyway, other modes sample it again
/// for decoded quads only.
///
/// Let *bright* be the payload cells the decoded code (at its rotation)
/// expects bright, and *dark* the border ring plus the payload cells it
/// expects dark. A decode passes when
/// - `mean(bright) - mean(dark) >= min_contrast`;
/// - at most `max_border_error_percent` % of the border cells read at or
///   above the midpoint of the two means;
/// - at that midpoint, at most the decoder's `max_correction_bits` payload
///   cells disagree with the code, so the decode holds at the grid's own
///   threshold and not only at the one a threshold sweep picked.
///
/// On two 20-frame replay sets of markers composited over real OV9782
/// backgrounds (4x4_50 and 36h11) this removes every false positive of every
/// sample mode (68 for [`BitGridSampleMode::Mean3x3BestHamming`] on 4x4_50)
/// without losing a true detection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DecodeVerificationConfig {
    /// Largest share of border cells, in percent, allowed to read bright
    /// (OpenCV's `maxErroneousBitsInBorderRate` default is 35 %).
    pub max_border_error_percent: u8,
    /// Smallest luma difference between the bright and dark class means.
    pub min_contrast: u8,
}

impl DecodeVerificationConfig {
    /// 35 % border errors (OpenCV's default rate) and a contrast of 20.
    pub const DEFAULT: Self = Self {
        max_border_error_percent: 35,
        min_contrast: 20,
    };
}

impl Default for DecodeVerificationConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Bit sampling, threshold and verification policy for
/// [`QuadDetectionDecoder`], independent of the dictionary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QuadDecodePolicy {
    pub sample_mode: BitGridSampleMode,
    /// Fixed threshold for the fixed-threshold modes, and the fallback for
    /// adaptive modes when a grid has no split.
    pub threshold: u8,
    pub verification: Option<DecodeVerificationConfig>,
}

impl QuadDecodePolicy {
    /// The default: per-quad adaptive decode with
    /// [`BitGridSampleMode::Mean3x3Otsu`] and
    /// [`DecodeVerificationConfig::DEFAULT`].
    pub const ADAPTIVE: Self = Self {
        sample_mode: BitGridSampleMode::Mean3x3Otsu,
        threshold: 128,
        verification: Some(DecodeVerificationConfig::DEFAULT),
    };

    /// The decoder default before the per-quad adaptive default: one pixel
    /// per cell against a global threshold of 128, no verification.
    pub const POINT_128: Self = Self {
        sample_mode: BitGridSampleMode::Point,
        threshold: 128,
        verification: None,
    };
}

impl Default for QuadDecodePolicy {
    fn default() -> Self {
        Self::ADAPTIVE
    }
}

pub fn parse_bit_grid_sample_mode(
    value: &str,
) -> Result<BitGridSampleMode, Box<dyn std::error::Error>> {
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
    pub frame: &'a FrameLease,
    pub quad: &'a ArucoQuad,
}

pub struct DecodeQuadsArgs<'a> {
    pub frame: &'a FrameLease,
    pub quads: &'a ArucoQuads,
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
    /// Decodes dropped by [`DecodeVerificationConfig`].
    pub verification_reject_count: usize,
    pub output_capacity: usize,
    pub output_capacity_bytes: usize,
    pub packed_marker_scratch_bytes: usize,
}

#[cfg(feature = "rayon")]
#[derive(Clone, Copy, Debug)]
struct ParallelDecodeOutcome {
    quad: ArucoQuad,
    out_of_bounds: bool,
    sampled: Result<DecodedMarker, DecodeReject>,
}

pub struct QuadDetectionDecoder {
    decoder: QuadDecoder,
    sampler: BitGridSampler,
    verification: Option<DecodeVerificationConfig>,
    detections: ArucoDetections,
    last_report: DecodeQuadsReport,
}

mod detection;
mod dictionary_decode;
mod grid;
mod sampler;

pub use dictionary_decode::decode_packed_bytes;
