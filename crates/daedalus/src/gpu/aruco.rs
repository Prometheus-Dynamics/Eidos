//! `aruco.decode` on the GPU: the corner refinement of [`CornerRefiner`]
//! ([`GpuCornerRefine`], `shaders/aruco_refine.wgsl`; see its docs) and,
//! in `shaders/aruco_decode.wgsl`, the marker decode of
//! [`QuadDetectionDecoder`] (`apply_into` on integer quads,
//! `apply_subpixel_into` on sub-pixel ones), one invocation per candidate
//! quad in each of a chain of small stage entries (start, border read, grid
//! read, corner retry, retry reads, payload read, cross read, validation;
//! once per placement), dispatched in one submission, with each quad's
//! state and grid in storage buffers between them. One entry doing all of
//! it was miscompiled on RADV (see docs/gpu.md, "Rules for the kernels").
//!
//! The stages run the CPU's steps for each quad in order: the winding,
//! the sample mode's grid or payload read (all eleven modes), the
//! dictionary lookup with the CPU's tie and reject rules (exact hit, the
//! binary search's pick of equal keys for the byte modes, the one-bit table
//! of 4x4 codes, the correction index's reach, the linear scan), the border
//! candidates with their off-frame cells, the near-miss perspective
//! re-read, the weak-decode corner retry (the refiner's wide and peak line
//! passes, with this machine's glibc `atan2f`, `sinf`, `cosf` and `hypotf`
//! from `shaders/aruco_libm.wgsl`), the cross-placement read and the
//! validation gates (the perimeter in soft f64). The decoder's settings and
//! code table come from [`QuadDetectionDecoder::decode_route`]; the host
//! keeps the decodes in input order and sums the report's counters.
//!
//! Refused where the CPU runs: a frame wider or taller than 16384 or empty,
//! a corner coordinate of magnitude over 16383 or not finite, a grid over
//! 9x9 cells where a grid is read (the CPU refuses it once a quad reaches
//! the grid) and a weak-refine radius range the CPU's clamp panics on. The
//! plane is tight: the CPU reads a tight frame's payloads as here, a
//! strided frame's perspective payloads ([`BitGridSampleMode::Mean3x3BestHammingPerspective`])
//! bilinearly. `tests/backend_conformance.rs` holds the decode to the CPU,
//! detection for detection with the same report counters, and the retry
//! ([`GpuArucoDecode::retry`] against [`eidos_aruco::weak_decode_retry`])
//! and the libm ([`GpuArucoDecode::libm`]) to it on their own; written,
//! untested on board.

use eidos_aruco::{
    ArucoDetection2d, ArucoQuad, BitGridSampleMode, CornerRefineReport, CornerRefiner,
    CornerRefinerConfig, DecodeQuadsReport, MarkerValidationConfig, PointF, PointI,
    QuadDetectionDecoder, RefinedQuad,
};

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/exact_fma.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/aruco_libm.wgsl"),
    include_str!("shaders/aruco_plane.wgsl"),
    include_str!("shaders/aruco_decode.wgsl"),
);

const LUMA: usize = 0;
const QUADS: usize = 1;
const CODES: usize = 2;
const OUT: usize = 3;
const STATE: usize = 4;
const GRIDS: usize = 5;
const SLOTS: usize = 6;
const PARAMS_LEN: u64 = 112;
const OUT_WORDS: usize = 32;
const OUT_COUNTERS: usize = 20;
const STATE_WORDS: usize = 44;
const GRID_WORDS: usize = 81;
// The stage entries of one placement, in dispatch order.
const PLACEMENT_STAGES: [usize; 7] = [1, 2, 3, 4, 5, 6, 7];
const STAGE_INIT: usize = 0;
const STAGE_FINISH: usize = 8;
const STAGE_OUTPUT: usize = 9;
const ENTRY_LIBM: usize = 10;
const ENTRY_RETRY: usize = 11;

/// Largest frame side the kernel takes.
pub const GPU_ARUCO_MAX_SIDE: usize = 16384;
/// Largest corner coordinate magnitude the kernel takes.
pub const GPU_ARUCO_MAX_COORDINATE: f32 = 16383.0;

const FLAG_SUBPIXEL: u32 = 1;
const FLAG_VALIDATE: u32 = 2;
const FLAG_WEAK_REFINE: u32 = 4;
const FLAG_DARK_BORDER: u32 = 8;
const NO_INDEX: u32 = u32::MAX;

/// Candidate quads of one decode: integer corners
/// ([`QuadDetectionDecoder::apply_into`]) or sub-pixel ones
/// ([`QuadDetectionDecoder::apply_subpixel_into`]).
#[derive(Clone, Copy, Debug)]
pub enum GpuDecodeQuads<'a> {
    Integer(&'a [ArucoQuad]),
    Subpixel(&'a [RefinedQuad]),
}

/// A decode's result: the detections in input order, for sub-pixel input
/// their sampling corners (`corners[k]` for `detections[k]`), and the
/// report's counters (its capacity and timing counts stay zero).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpuDecoded {
    pub detections: Vec<ArucoDetection2d>,
    pub corners: Vec<RefinedQuad>,
    pub report: DecodeQuadsReport,
}

/// The decode kernels with their buffers, kept across calls.
pub struct GpuArucoDecode {
    kernel: ComputeKernel,
}

fn u32_bytes(values: impl IntoIterator<Item = u32>) -> Vec<u8> {
    values.into_iter().flat_map(u32::to_le_bytes).collect()
}

fn mode_code(mode: BitGridSampleMode) -> u32 {
    match mode {
        BitGridSampleMode::Point => 0,
        BitGridSampleMode::Cross5Mean => 1,
        BitGridSampleMode::Mean3x3 => 2,
        BitGridSampleMode::Mean3x3Otsu => 3,
        BitGridSampleMode::Mean3x3BorderAdaptive => 4,
        BitGridSampleMode::Mean3x3BorderSweep3 => 5,
        BitGridSampleMode::Mean3x3MinMax => 6,
        BitGridSampleMode::Mean3x3ThresholdSweep5 => 7,
        BitGridSampleMode::Mean3x3ThresholdSweep7 => 8,
        BitGridSampleMode::Mean3x3BestHamming => 9,
        BitGridSampleMode::Mean3x3BestHammingPerspective => 10,
    }
}

fn coordinate_ok(v: f32) -> bool {
    v.is_finite() && v.abs() <= GPU_ARUCO_MAX_COORDINATE
}

impl GpuArucoDecode {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.aruco.decode",
                SOURCE,
                &[
                    ("stage_init", &[QUADS, STATE]),
                    ("stage_begin", &[QUADS, STATE]),
                    ("stage_border", &[LUMA, CODES, STATE, GRIDS]),
                    ("stage_grid", &[LUMA, CODES, STATE, GRIDS]),
                    ("stage_refine", &[LUMA, STATE]),
                    ("stage_second", &[LUMA, CODES, STATE, GRIDS]),
                    ("stage_payload", &[LUMA, CODES, STATE]),
                    ("stage_cross", &[LUMA, CODES, STATE, GRIDS]),
                    ("stage_finish", &[LUMA, OUT, STATE, GRIDS]),
                    ("stage_output", &[QUADS, OUT, STATE]),
                    ("libm", &[QUADS, OUT]),
                    ("retry", &[LUMA, QUADS, OUT]),
                ],
                PARAMS_LEN,
                SLOTS,
            )?,
        })
    }

    /// `decoder`'s decode of `quads` on the `width` x `height` plane `luma`
    /// (tight rows): what `apply_into` (integer quads) or
    /// `apply_subpixel_into` (sub-pixel quads) leaves, and its report.
    pub fn decode(
        &mut self,
        gpu: &GpuDevice,
        decoder: &QuadDetectionDecoder,
        luma: &[u8],
        width: usize,
        height: usize,
        quads: GpuDecodeQuads<'_>,
    ) -> Result<GpuDecoded, String> {
        if width == 0 || height == 0 || width > GPU_ARUCO_MAX_SIDE || height > GPU_ARUCO_MAX_SIDE {
            return Err("aruco decode: a frame side of 0 or over 16384".into());
        }
        if luma.len() != width * height {
            return Err("aruco decode: a plane of other than width x height bytes".into());
        }
        let route = decoder.decode_route();
        let sampler = route.sampler;
        let n = usize::from(sampler.marker_size) + 2 * usize::from(sampler.border_bits);
        let grid_read =
            sampler.sample_mode == BitGridSampleMode::Mean3x3Otsu || route.validation.is_some();
        if grid_read && (n == 0 || n * n > 81) {
            return Err("aruco decode: a grid over 9x9 cells".into());
        }
        if let Some(refine) = route.weak_refine
            && (refine.min_radius.is_nan()
                || refine.max_radius.is_nan()
                || refine.min_radius > refine.max_radius)
        {
            return Err("aruco decode: a weak-refine radius range the CPU refuses".into());
        }
        let mut words: Vec<u32> = Vec::new();
        let (count, subpixel) = match quads {
            GpuDecodeQuads::Integer(items) => {
                for quad in items {
                    for c in &quad.corners {
                        if !coordinate_ok(c.x as f32) || !coordinate_ok(c.y as f32) {
                            return Err("aruco decode: a corner past 16383".into());
                        }
                        words.extend([c.x as u32, c.y as u32]);
                    }
                    words.push(0);
                }
                (items.len(), false)
            }
            GpuDecodeQuads::Subpixel(items) => {
                for quad in items {
                    for c in &quad.corners {
                        if !coordinate_ok(c.x) || !coordinate_ok(c.y) {
                            return Err("aruco decode: a corner past 16383 or not finite".into());
                        }
                        words.extend([c.x.to_bits(), c.y.to_bits()]);
                    }
                    words.push(u32::from(quad.refined));
                }
                (items.len(), true)
            }
        };
        let mut decoded = GpuDecoded {
            report: DecodeQuadsReport {
                input_count: count,
                ..DecodeQuadsReport::default()
            },
            ..GpuDecoded::default()
        };
        if count == 0 {
            return Ok(decoded);
        }
        // Each code with the index the CPU's binary search returns for its
        // key: equal keys (a symmetric marker's rotations) name the one the
        // byte modes report.
        let mut codes = Vec::with_capacity(route.codes.len() * 4);
        for &(key, id, rotation) in &route.codes {
            let pick = route
                .codes
                .binary_search_by_key(&key, |code| code.0)
                .unwrap_or(0) as u32;
            codes.extend([
                key as u32,
                (key >> 32) as u32,
                id,
                u32::from(rotation) | (pick << 2),
            ]);
        }
        if codes.is_empty() {
            codes.extend([0, 0, 0, 0]);
        }
        let validation = route.validation.unwrap_or(MarkerValidationConfig::DEFAULT);
        let refine = route.weak_refine.unwrap_or_default();
        let flags = [
            (subpixel, FLAG_SUBPIXEL),
            (route.validation.is_some(), FLAG_VALIDATE),
            (route.weak_refine.is_some(), FLAG_WEAK_REFINE),
            (route.require_dark_border, FLAG_DARK_BORDER),
        ]
        .iter()
        .filter(|(on, _)| *on)
        .fold(0, |flags, (_, flag)| flags | flag);
        let params = u32_bytes([
            width as u32,
            height as u32,
            count as u32,
            flags,
            mode_code(sampler.sample_mode),
            u32::from(sampler.threshold),
            u32::from(sampler.border_bits),
            u32::from(sampler.marker_size),
            u32::from(route.max_correction_bits),
            u32::from(route.dictionary_max_correction_bits),
            route.codes.len() as u32,
            route.index_exact_limit.unwrap_or(NO_INDEX),
            u32::from(validation.require_convex),
            u32::from(validation.min_perimeter_permille),
            u32::from(validation.min_corner_distance_permille),
            u32::from(validation.min_distance_to_border),
            u32::from(validation.error_correction_percent),
            u32::from(validation.max_border_error_percent),
            u32::from(validation.min_contrast),
            u32::from(route.exact16_probe),
            refine.search_rate.to_bits(),
            refine.min_radius.to_bits(),
            refine.max_radius.to_bits(),
            refine.polish_radius.to_bits(),
            refine.min_step.to_bits(),
            refine.max_side_samples.min(64) as u32,
            0.0f32.to_bits(),
            route.marker_count.min(u32::MAX as usize) as u32,
        ]);
        let mut plane = luma.to_vec();
        plane.resize(luma.len().div_ceil(4) * 4, 0);
        let k = &mut self.kernel;
        k.write(gpu, LUMA, &plane)?;
        k.write(gpu, QUADS, &u32_bytes(words))?;
        k.write(gpu, CODES, &u32_bytes(codes))?;
        let out_bytes = count * OUT_WORDS * 4;
        k.reserve(gpu, OUT, out_bytes as u64)?;
        k.reserve(gpu, STATE, (count * STATE_WORDS * 4) as u64)?;
        k.reserve(gpu, GRIDS, (count * GRID_WORDS * 4) as u64)?;
        let g = groups(count, 64);
        let mut stages = vec![STAGE_INIT];
        for _ in 0..2 {
            stages.extend(PLACEMENT_STAGES);
            stages.push(STAGE_FINISH);
        }
        stages.push(STAGE_OUTPUT);
        let dispatches: Vec<Dispatch> = stages
            .into_iter()
            .map(|entry| Dispatch { entry, groups: g })
            .collect();
        let read = k.run(gpu, &params, &dispatches, &[(OUT, out_bytes)])?;
        let out: Vec<u32> = bytes_u32(&read[0]).collect();
        let report = &mut decoded.report;
        for w in out.as_chunks::<OUT_WORDS>().0 {
            let c = &w[OUT_COUNTERS..];
            report.sampler_out_of_bounds_count += c[0] as usize;
            report.rejected_count += c[1] as usize;
            report.correction_reject_count += c[2] as usize;
            report.empty_dictionary_reject_count += c[3] as usize;
            report.border_reject_count += c[4] as usize;
            report.validation_reject_count += c[5] as usize;
            report.weak_refine_count += c[6] as usize;
            report.weak_refine_improved_count += c[7] as usize;
            report.decoded_count += c[8] as usize;
            if w[0] != 1 {
                continue;
            }
            decoded.detections.push(ArucoDetection2d {
                id: w[1],
                rotation: 0,
                hamming_distance: w[2] as u8,
                quad: ArucoQuad {
                    corners: core::array::from_fn(|i| PointI {
                        x: w[3 + 2 * i] as i32,
                        y: w[4 + 2 * i] as i32,
                    }),
                },
            });
            if subpixel {
                decoded.corners.push(RefinedQuad {
                    corners: core::array::from_fn(|i| PointF {
                        x: f32::from_bits(w[11 + 2 * i]),
                        y: f32::from_bits(w[12 + 2 * i]),
                    }),
                    refined: w[19] != 0,
                });
            }
        }
        Ok(decoded)
    }

    /// The kernels' libm on `(x, y, s)` triples: `[x.atan2(y), x.hypot(y),
    /// s.sin(), s.cos()]` each, for |s| under 2^7 (the conformance probe
    /// against the CPU's libm).
    #[doc(hidden)]
    pub fn libm(
        &mut self,
        gpu: &GpuDevice,
        pairs: &[(f32, f32, f32)],
    ) -> Result<Vec<[f32; 4]>, String> {
        if pairs.is_empty() {
            return Ok(Vec::new());
        }
        let k = &mut self.kernel;
        k.write(
            gpu,
            QUADS,
            &u32_bytes(
                pairs
                    .iter()
                    .flat_map(|&(x, y, s)| [x.to_bits(), y.to_bits(), s.to_bits()]),
            ),
        )?;
        let out_bytes = pairs.len() * 16;
        k.reserve(gpu, OUT, out_bytes as u64)?;
        let mut params = u32_bytes([0, 0, pairs.len() as u32, 0]);
        params.resize(PARAMS_LEN as usize, 0);
        let read = k.run(
            gpu,
            &params,
            &[Dispatch {
                entry: ENTRY_LIBM,
                groups: groups(pairs.len(), 64),
            }],
            &[(OUT, out_bytes)],
        )?;
        Ok(bytes_u32(&read[0])
            .collect::<Vec<u32>>()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| w.map(f32::from_bits))
            .collect())
    }

    /// The weak-decode corner retry alone (`config`'s wide pass and peak
    /// polish, as [`eidos_aruco::weak_decode_retry`]) on each of `quads` on
    /// the `width` x `height` plane `luma` (tight rows): the refined
    /// corners, `None` where the retry fails (the conformance probe of the
    /// retry the decode runs on weak reads).
    #[doc(hidden)]
    pub fn retry(
        &mut self,
        gpu: &GpuDevice,
        config: CornerRefinerConfig,
        luma: &[u8],
        width: usize,
        height: usize,
        quads: &[[PointF; 4]],
    ) -> Result<Vec<Option<[PointF; 4]>>, String> {
        if width == 0 || height == 0 || width > GPU_ARUCO_MAX_SIDE || height > GPU_ARUCO_MAX_SIDE {
            return Err("aruco retry: a frame side of 0 or over 16384".into());
        }
        if luma.len() != width * height {
            return Err("aruco retry: a plane of other than width x height bytes".into());
        }
        if config.min_radius.is_nan()
            || config.max_radius.is_nan()
            || config.min_radius > config.max_radius
        {
            return Err("aruco retry: a radius range the CPU refuses".into());
        }
        if quads
            .iter()
            .flatten()
            .any(|c| !coordinate_ok(c.x) || !coordinate_ok(c.y))
        {
            return Err("aruco retry: a corner past 16383 or not finite".into());
        }
        if quads.is_empty() {
            return Ok(Vec::new());
        }
        let mut params = u32_bytes([width as u32, height as u32, quads.len() as u32, 0]);
        params.resize(80, 0);
        params.extend(u32_bytes([
            config.search_rate.to_bits(),
            config.min_radius.to_bits(),
            config.max_radius.to_bits(),
            config.polish_radius.to_bits(),
            config.min_step.to_bits(),
            config.max_side_samples.min(64) as u32,
            0.0f32.to_bits(),
            0,
        ]));
        let mut plane = luma.to_vec();
        plane.resize(luma.len().div_ceil(4) * 4, 0);
        let k = &mut self.kernel;
        k.write(gpu, LUMA, &plane)?;
        k.write(
            gpu,
            QUADS,
            &u32_bytes(
                quads
                    .iter()
                    .flatten()
                    .flat_map(|c| [c.x.to_bits(), c.y.to_bits()]),
            ),
        )?;
        let out_bytes = quads.len() * 9 * 4;
        k.reserve(gpu, OUT, out_bytes as u64)?;
        let read = k.run(
            gpu,
            &params,
            &[Dispatch {
                entry: ENTRY_RETRY,
                groups: groups(quads.len(), 64),
            }],
            &[(OUT, out_bytes)],
        )?;
        Ok(bytes_u32(&read[0])
            .collect::<Vec<u32>>()
            .as_chunks::<9>()
            .0
            .iter()
            .map(|w| {
                (w[8] != 0).then(|| {
                    core::array::from_fn(|i| PointF {
                        x: f32::from_bits(w[2 * i]),
                        y: f32::from_bits(w[2 * i + 1]),
                    })
                })
            })
            .collect())
    }
}

// ---------------------------------------------------------------- refine

const REFINE_SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/exact_fma.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/aruco_libm.wgsl"),
    include_str!("shaders/aruco_plane.wgsl"),
    include_str!("shaders/aruco_refine.wgsl"),
);

const REFINE_LUMA: usize = 0;
const REFINE_QUADS: usize = 1;
const REFINE_OUT: usize = 2;
const REFINE_STATE: usize = 3;
const REFINE_SLOTS: usize = 4;
const REFINE_STATE_WORDS: usize = 33;
// The stage entries in dispatch order: the wide pass, two centroid passes,
// four lobe passes, the clipping correction and the output.
const REFINE_STAGES: [usize; 9] = [0, 1, 1, 2, 2, 2, 2, 3, 4];
const REFINE_PARAMS_LEN: u64 = 48;
const REFINE_OUT_WORDS: usize = 10;
const STATUS_REFINED: u32 = 1;
const STATUS_POLISH_FALLBACK: u32 = 2;

/// Quads of one corner refinement: integer corners
/// ([`CornerRefiner::apply_quads_into`], or [`CornerRefiner::apply_into`]
/// with the detections' quads) or sub-pixel ones
/// ([`CornerRefiner::apply_corners_into`], with its clipping correction).
#[derive(Clone, Copy, Debug)]
pub enum GpuRefineQuads<'a> {
    Integer(&'a [ArucoQuad]),
    Corners(&'a [RefinedQuad]),
}

/// A refinement's result: one entry per input quad in order, and the
/// report's counters (its timing counts stay zero).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpuRefined {
    pub corners: Vec<RefinedQuad>,
    pub report: CornerRefineReport,
}

/// The corner refinement kernels with their buffers, kept across calls.
pub struct GpuCornerRefine {
    kernel: ComputeKernel,
}

impl GpuCornerRefine {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.aruco.corner_refine",
                REFINE_SOURCE,
                &[
                    ("stage_wide", &[REFINE_QUADS, REFINE_LUMA, REFINE_STATE]),
                    ("stage_centroid", &[REFINE_LUMA, REFINE_STATE]),
                    ("stage_lobe", &[REFINE_LUMA, REFINE_STATE]),
                    ("stage_clip", &[REFINE_LUMA, REFINE_STATE]),
                    ("stage_output", &[REFINE_OUT, REFINE_STATE]),
                ],
                REFINE_PARAMS_LEN,
                REFINE_SLOTS,
            )?,
        })
    }

    /// `refiner`'s refinement of `quads` on the `width` x `height` plane
    /// `luma` (tight rows): what `apply_quads_into` (integer quads) or
    /// `apply_corners_into` (sub-pixel ones) leaves, and its report.
    pub fn refine(
        &mut self,
        gpu: &GpuDevice,
        refiner: &CornerRefiner,
        luma: &[u8],
        width: usize,
        height: usize,
        quads: GpuRefineQuads<'_>,
    ) -> Result<GpuRefined, String> {
        if width == 0 || height == 0 || width > GPU_ARUCO_MAX_SIDE || height > GPU_ARUCO_MAX_SIDE {
            return Err("corner refine: a frame side of 0 or over 16384".into());
        }
        if luma.len() != width * height {
            return Err("corner refine: a plane of other than width x height bytes".into());
        }
        let config = refiner.config();
        if config.min_radius.is_nan()
            || config.max_radius.is_nan()
            || config.min_radius > config.max_radius
        {
            return Err("corner refine: a radius range the CPU's clamp refuses".into());
        }
        let mut words: Vec<u32> = Vec::new();
        let (count, cells) = match quads {
            GpuRefineQuads::Integer(items) => {
                for quad in items {
                    let quad = RefinedQuad::unrefined(quad);
                    for c in &quad.corners {
                        if !coordinate_ok(c.x) || !coordinate_ok(c.y) {
                            return Err("corner refine: a corner past 16383".into());
                        }
                        words.extend([c.x.to_bits(), c.y.to_bits()]);
                    }
                    words.push(0);
                }
                (items.len(), 0)
            }
            GpuRefineQuads::Corners(items) => {
                for quad in items {
                    for c in &quad.corners {
                        if !coordinate_ok(c.x) || !coordinate_ok(c.y) {
                            return Err("corner refine: a corner past 16383 or not finite".into());
                        }
                        words.extend([c.x.to_bits(), c.y.to_bits()]);
                    }
                    words.push(u32::from(quad.refined));
                }
                (items.len(), u32::from(refiner.marker_cells()))
            }
        };
        let mut refined = GpuRefined {
            report: CornerRefineReport {
                input_count: count,
                ..CornerRefineReport::default()
            },
            ..GpuRefined::default()
        };
        if count == 0 {
            return Ok(refined);
        }
        let mut params = u32_bytes([
            width as u32,
            height as u32,
            count as u32,
            cells,
            config.search_rate.to_bits(),
            config.min_radius.to_bits(),
            config.max_radius.to_bits(),
            config.polish_radius.to_bits(),
            config.min_step.to_bits(),
            config.max_side_samples.min(64) as u32,
            0.0f32.to_bits(),
            0,
        ]);
        params.resize(REFINE_PARAMS_LEN as usize, 0);
        let mut plane = luma.to_vec();
        plane.resize(luma.len().div_ceil(4) * 4, 0);
        let k = &mut self.kernel;
        k.write(gpu, REFINE_LUMA, &plane)?;
        k.write(gpu, REFINE_QUADS, &u32_bytes(words))?;
        let out_bytes = count * REFINE_OUT_WORDS * 4;
        k.reserve(gpu, REFINE_OUT, out_bytes as u64)?;
        k.reserve(gpu, REFINE_STATE, (count * REFINE_STATE_WORDS * 4) as u64)?;
        let g = groups(count, 64);
        let dispatches: Vec<Dispatch> = REFINE_STAGES
            .iter()
            .map(|&entry| Dispatch { entry, groups: g })
            .collect();
        let read = k.run(gpu, &params, &dispatches, &[(REFINE_OUT, out_bytes)])?;
        let out: Vec<u32> = bytes_u32(&read[0]).collect();
        let report = &mut refined.report;
        for w in out.as_chunks::<REFINE_OUT_WORDS>().0 {
            match w[9] {
                STATUS_REFINED => report.refined_count += 1,
                STATUS_POLISH_FALLBACK => {
                    report.refined_count += 1;
                    report.polish_fallback_count += 1;
                }
                _ => report.unrefined_count += 1,
            }
            refined.corners.push(RefinedQuad {
                corners: core::array::from_fn(|i| PointF {
                    x: f32::from_bits(w[2 * i]),
                    y: f32::from_bits(w[2 * i + 1]),
                }),
                refined: w[8] != 0,
            });
        }
        Ok(refined)
    }
}
