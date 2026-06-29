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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitGridSampleMode {
    Point,
    Cross5Mean,
    Mean3x3,
    Mean3x3Otsu,
    Mean3x3BorderAdaptive,
    Mean3x3BorderSweep3,
    Mean3x3MinMax,
    Mean3x3ThresholdSweep5,
    Mean3x3ThresholdSweep7,
    Mean3x3BestHamming,
    Mean3x3BestHammingPerspective,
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
    detections: ArucoDetections,
    last_report: DecodeQuadsReport,
}

mod detection;
mod dictionary_decode;
mod sampler;

pub use dictionary_decode::decode_packed_bytes;
