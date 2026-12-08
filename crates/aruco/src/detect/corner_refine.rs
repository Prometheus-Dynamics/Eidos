//! Edge-fit sub-pixel corner refinement for dark quads on a light
//! background.
//!
//! For each side of a quad, luma is sampled along the side's outward normal
//! at points spread along the side, an edge point is found on each profile,
//! a total-least-squares line is fit through those points and neighbouring
//! lines are intersected.
//!
//! A wide first pass (radius 6 % of the side, 3..12 px, a point every four
//! pixels over the middle 70 % of the side) takes the strongest dark-to-light
//! step of each profile, with parabolic sub-sample interpolation; it
//! recovers corners that polygon approximation or a 2x-downscaled candidate
//! search cut off. The lobe polish follows. Each profile's edge is the
//! centroid of the gradient lobe around its strongest step on a profile
//! sampled a pixel apart (the lobe ends where the gradient falls under a
//! twentieth of the peak, and each gradient weighs its excess over half
//! that floor; once a pass has measured the quad's gradient noise outside
//! the lobes, the floor is twice that noise, at least a fortieth of the
//! peak), each line is
//! fit weighted by the peak and refit once without points about a pixel off
//! it. The first window is a tenth of the side (1.5..`polish_radius` px).
//! Up to three passes of 8 profiles 1.5 px apart follow the measured ramp
//! (window 1.25 ramp widths, at most 5 % of the side, the side's ends
//! trimmed by a ramp width), then one pass of up to 64 profiles a pixel
//! apart. A ramp wider than 0.6 cell that runs past its window (motion
//! blur) is located at the crossing of the mid level between the plateaus
//! half a cell either side. The lobe polish runs on cells of 10 px and up,
//! and from 5 px when the first pass reads a blurred edge.
//!
//! Decoded markers whose quiet zone or border reads clipped get the
//! clipping correction ([`CornerRefiner::with_marker_cells`]): a clipped
//! level moves every edge toward the clipped side alike, and the border's
//! measured width against the quad's cell gives that shift.
//!
//! The gradient lobe, the mid-level crossing and the clipping correction
//! are approaches studied in NAPA (github.com/zwatx/NAPA), written here
//! from the idea.

use crate::decode::luma_plane::{StridedLuma, StridedLumaGuard};
#[allow(unused_imports)]
use eidos_core::prelude::*;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;
use crate::{
    ArucoDetections, ArucoQuad, ArucoQuads, EidosResult, PointF, RefinedCorners, RefinedQuad,
};
use eidos_core::{EidosError, FrameRef};

/// Profile samples along the normal are this far apart, in pixels.
const PROFILE_STEP: f32 = 0.5;
/// Longest profile: a search radius up to `(MAX_PROFILE - 1) / 4` pixels.
const MAX_PROFILE: usize = 64;
/// Most edge points fit per side.
const MAX_SIDE_SAMPLES: usize = 64;
/// Shortest side the refiner accepts, in pixels.
const MIN_SIDE_LENGTH: f32 = 8.0;
/// Polish window radius as a fraction of the side, and its smallest value.
const POLISH_RATE: f32 = 0.1;
const MIN_POLISH_RADIUS: f32 = 1.5;
/// Radius of the decoder retry's single peak polish.
const RETRY_POLISH_RADIUS: f32 = 1.5;
/// Edge points per pixel of side: the stage's first pass, which the
/// polish then corrects, and the decoder retry's first pass, whose corners
/// are read as they are.
const STAGE_WIDE_DENSITY: f32 = 0.25;
const RETRY_WIDE_DENSITY: f32 = 0.5;
/// Polishing passes of quads with cells under [`LOBE_MIN_CELL`]: two on
/// small quads, whose few edge points leave the first polish noisier, one
/// from [`ONE_POLISH_SIDE`] px of mean side up; edge points per pixel of side.
const POLISH_PASSES: usize = 2;
const ONE_POLISH_SIDE: f32 = 32.0;
const POLISH_DENSITY: f32 = 0.5;
/// Smallest cell (shortest side over 8), px, that gets the lobe polish. Under
/// 5 px the lobe's window and ramp hold too few samples and the
/// gradient-centroid polish is the more accurate; from 5 to 10 px the lobe is
/// as accurate per image but its apparent tag size jitters more from frame
/// to frame on video, which a map reads as depth noise.
const LOBE_MIN_CELL: f32 = 10.0;
/// From [`LOBE_BLUR_MIN_CELL`] px cells a quad whose first pass reads a ramp
/// wider than [`LOBE_BLUR_RAMP`] px (a blurred edge, which the
/// gradient-centroid polish truncates) also gets the lobe polish. The ramp
/// is each first-pass profile's contrast over its steepest one-pixel step,
/// averaged over the quad: about 1.5 on a sharp edge and 2.3-2.9 on the
/// recording, so its mid-size tags keep the base refinement.
const LOBE_BLUR_MIN_CELL: f32 = 5.0;
const LOBE_BLUR_RAMP: f32 = 3.2;
/// On quads whose sides are all at least [`ACUTE_MIN_SIDE`] px (4 px cells),
/// the gradient-centroid polish starts a side's profiles past where the
/// adjacent side enters their window: `radius / tan(angle)` from a corner
/// under 90 degrees. Nearer the corner the other edge's falling ramp eats into
/// the inner half of this edge's lobe and pulls its centroid outward, so on
/// a steep view's 30 degree corners the line tilts and the corner moves by
/// up to 0.1 px. On smaller quads the dropped profiles cost more in line
/// noise than the bias they remove.
const ACUTE_MIN_SIDE: f32 = 32.0;
/// The most of a side the acute-corner trim takes from each end.
const ACUTE_MAX_TRIM: f32 = 0.3;

/// Tuning of [`CornerRefiner`].
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct CornerRefinerConfig {
    /// First-pass search radius as a fraction of the side length. Polygon
    /// approximation can cut a corner by several percent of the side; 6 %
    /// stays well under one cell of a 4x4 or 36h11 marker, so inner bit
    /// edges are out of reach.
    #[param(default = 0.06, range(0.0, 0.5))]
    pub search_rate: f32,
    /// Bounds of the first-pass radius in pixels; the lower bound covers the
    /// error of quads found on a 2x or 4x downscaled plane. `max_radius` is
    /// capped at 15.75.
    #[param(default = 3.0, range(0.5, 15.75), unit = "px")]
    pub min_radius: f32,
    #[param(default = 12.0, range(0.5, 15.75))]
    pub max_radius: f32,
    /// Largest radius of the polishing passes, whose window is a tenth of
    /// the side (at least 1.5 px); `0.0` skips them.
    #[param(default = 3.0, range(0.0, 15.75), unit = "px")]
    pub polish_radius: f32,
    /// Weakest accepted step, as the central luma difference across one
    /// pixel (two profile steps).
    #[param(default = 4.0, range(0.0, 255.0))]
    pub min_step: f32,
    /// Most edge points per side (at most 64): the first pass takes one
    /// every four pixels of side, at least 4, and the polishing passes one
    /// every two pixels, at least 8.
    #[param(default = 32, range(4, 64))]
    pub max_side_samples: usize,
}

impl CornerRefinerConfig {
    pub const DEFAULT: Self = Self {
        search_rate: 0.06,
        min_radius: 3.0,
        max_radius: 12.0,
        polish_radius: 3.0,
        min_step: 4.0,
        max_side_samples: 32,
    };

    /// High-FPS single-pass corner refinement preset (`polish_radius: 0.0`,
    /// `max_radius: 6.0`, `min_step: 12.0`, `max_side_samples: 8`).
    ///
    /// Runs only the parabolic-peak `Pass::Wide` edge fit (skipping the
    /// multi-pass gradient-centroid and lobe polish passes), giving ~4x-10x
    /// faster refinement while keeping ~0.11-0.15 px RMS corner accuracy on
    /// sharp/oblique tags (~0.28 px on heavy blur) and rejecting high-gain
    /// sensor noise via `min_step: 12.0` and robust inlier line fitting.
    pub const FAST: Self = Self {
        search_rate: 0.06,
        min_radius: 3.0,
        max_radius: 6.0,
        polish_radius: 0.0,
        min_step: 12.0,
        max_side_samples: 8,
    };
}

impl Default for CornerRefinerConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

pub struct CornerRefineArgs<'a> {
    /// One-byte luma frame (R8, GREY or NV12), tight or strided, read in
    /// place: the full-resolution frame the detections are in.
    pub frame: FrameRef<'a>,
    pub detections: &'a ArucoDetections,
}

pub struct CornerRefineQuadsArgs<'a> {
    pub frame: FrameRef<'a>,
    pub quads: &'a ArucoQuads,
}

/// Input of [`CornerRefiner::apply_corners_into`]: sub-pixel corners to
/// refine further, for example the output of a decoder's
/// `apply_subpixel_into`.
pub struct CornerRefineCornersArgs<'a> {
    pub frame: FrameRef<'a>,
    pub corners: &'a RefinedCorners,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CornerRefineReport {
    pub input_count: usize,
    /// Quads whose first pass succeeded.
    pub refined_count: usize,
    /// Quads that kept their input corners.
    pub unrefined_count: usize,
    /// Refined quads whose polishing pass failed and kept the first pass.
    pub polish_fallback_count: usize,
    /// Sub-step times and sample counts with the `stage-timing` feature,
    /// zero without it.
    pub substage_ns: crate::RefineSubstageNs,
}

#[derive(Default)]
struct RefineBandWorker {
    items: Vec<RefinedQuad>,
    report: CornerRefineReport,
    active: bool,
}

/// Sub-pixel corner refinement stage. Holds no per-frame state besides the
/// last report and reusable per-worker band buffers; the caller holds the
/// output, and steady-state calls (single- or multi-core) make no heap
/// allocations once outputs and band buffers have grown to the input count.
pub struct CornerRefiner {
    config: CornerRefinerConfig,
    last_report: CornerRefineReport,
    /// Cells across a marker's black square (border included) for the
    /// clipping correction of decoded corners; 0 skips it.
    marker_cells: u8,
    band_workers: Vec<eidos_core::sync::Mutex<RefineBandWorker>>,
}

impl CornerRefiner {
    pub fn new(config: CornerRefinerConfig) -> Self {
        Self {
            config,
            last_report: CornerRefineReport::default(),
            marker_cells: 0,
            band_workers: Vec::new(),
        }
    }

    /// Corrects the corners of decoded markers with `cells` cells across
    /// their black square for clipped levels ([`Self::apply_corners_into`]).
    pub fn with_marker_cells(mut self, cells: u8) -> Self {
        self.marker_cells = cells;
        self
    }

    /// [`Self::with_marker_cells`] in place.
    pub fn set_marker_cells(&mut self, cells: u8) {
        self.marker_cells = cells;
    }

    pub fn config(&self) -> CornerRefinerConfig {
        self.config
    }

    pub fn set_config(&mut self, config: CornerRefinerConfig) {
        self.config = config;
    }

    /// The clipping correction's cells ([`Self::with_marker_cells`]), 0
    /// when it is off (a GPU route's setting).
    #[doc(hidden)]
    pub fn marker_cells(&self) -> u8 {
        self.marker_cells
    }

    pub fn last_report(&self) -> CornerRefineReport {
        self.last_report
    }

    /// Refines the corners of every detection into `out.items`, one entry
    /// per detection in the same order.
    pub fn apply_into(
        &mut self,
        args: CornerRefineArgs<'_>,
        out: &mut RefinedCorners,
    ) -> EidosResult<()> {
        let plane_guard = refine_plane(args.frame)?;
        let plane = plane_guard.as_strided();
        self.last_report = CornerRefineReport {
            input_count: args.detections.items.len(),
            ..CornerRefineReport::default()
        };
        out.items.clear();
        out.items.reserve(args.detections.items.len());
        for detection in &args.detections.items {
            let refined = refine_quad(plane, &detection.quad, self.config, &mut self.last_report);
            out.items.push(refined);
        }
        Ok(())
    }

    /// [`Self::apply_into`] for undecoded quads.
    pub fn apply_quads_into(
        &mut self,
        args: CornerRefineQuadsArgs<'_>,
        out: &mut RefinedCorners,
    ) -> EidosResult<()> {
        let plane_guard = refine_plane(args.frame)?;
        let plane = plane_guard.as_strided();
        self.last_report = CornerRefineReport {
            input_count: args.quads.items.len(),
            ..CornerRefineReport::default()
        };
        out.items.clear();
        out.items.reserve(args.quads.items.len());
        for quad in &args.quads.items {
            let refined = refine_quad(plane, quad, self.config, &mut self.last_report);
            out.items.push(refined);
        }
        Ok(())
    }

    /// Runs [`Self::apply_quads_into`] dispatching disjoint quad ranges through
    /// `exec`, reassembling refined corners in exact input order.
    pub fn apply_quads_into_with_executor(
        &mut self,
        args: CornerRefineQuadsArgs<'_>,
        out: &mut RefinedCorners,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        if exec.worker_count() <= 1 || args.quads.items.len() <= 1 {
            return self.apply_quads_into(args, out);
        }
        let plane_guard = refine_plane(args.frame)?;
        let plane = plane_guard.as_strided();
        let config = self.config;
        let quads = &args.quads.items;
        let needed_workers = exec.worker_count();
        if self.band_workers.len() < needed_workers {
            self.band_workers.resize_with(needed_workers, || {
                eidos_core::sync::Mutex::new(RefineBandWorker::default())
            });
        }
        for slot in &mut self.band_workers {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            worker.active = false;
        }
        let workers = &self.band_workers;
        let overflow =
            eidos_core::sync::Mutex::new(
                Vec::<(usize, Vec<RefinedQuad>, CornerRefineReport)>::new(),
            );

        exec.run_bands(quads.len(), |band_idx, range| {
            if let Some(slot) = workers.get(band_idx) {
                let mut worker = match slot.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                let RefineBandWorker {
                    items,
                    report,
                    active,
                } = &mut *worker;
                items.clear();
                *report = CornerRefineReport::default();
                for quad in &quads[range] {
                    items.push(refine_quad(plane, quad, config, report));
                }
                *active = true;
            } else {
                let mut local_report = CornerRefineReport::default();
                let mut local_out = Vec::with_capacity(range.len());
                for quad in &quads[range] {
                    local_out.push(refine_quad(plane, quad, config, &mut local_report));
                }
                let mut guard = match overflow.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                guard.push((band_idx, local_out, local_report));
            }
        });

        let mut extra = match overflow.into_inner() {
            Ok(v) => v,
            Err(p) => p.into_inner(),
        };
        if !extra.is_empty() {
            extra.sort_unstable_by_key(|(idx, ..)| *idx);
        }
        out.items.clear();
        if out.items.capacity() < quads.len() {
            out.items.reserve(quads.len() - out.items.len());
        }
        let mut merged = CornerRefineReport {
            input_count: quads.len(),
            ..CornerRefineReport::default()
        };
        for slot in &mut self.band_workers {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            if worker.active {
                out.items.extend_from_slice(&worker.items);
                merged.refined_count += worker.report.refined_count;
                merged.unrefined_count += worker.report.unrefined_count;
                merged.polish_fallback_count += worker.report.polish_fallback_count;
            }
        }
        for (_, items, rep) in &extra {
            out.items.extend_from_slice(items);
            merged.refined_count += rep.refined_count;
            merged.unrefined_count += rep.unrefined_count;
            merged.polish_fallback_count += rep.polish_fallback_count;
        }
        self.last_report = merged;
        Ok(())
    }

    /// [`Self::apply_quads_into`] starting from sub-pixel corners. An entry
    /// whose refinement fails keeps its input corners and `refined` flag.
    pub fn apply_corners_into(
        &mut self,
        args: CornerRefineCornersArgs<'_>,
        out: &mut RefinedCorners,
    ) -> EidosResult<()> {
        let plane_guard = refine_plane(args.frame)?;
        let plane = plane_guard.as_strided();
        self.last_report = CornerRefineReport {
            input_count: args.corners.items.len(),
            ..CornerRefineReport::default()
        };
        out.items.clear();
        out.items.reserve(args.corners.items.len());
        let run_clip = self.marker_cells > 2 && self.config.polish_radius > 0.0;
        for input in &args.corners.items {
            let mut refined = refine_from(plane, *input, self.config, &mut self.last_report);
            if run_clip
                && refined.refined
                && let Some(corrected) = clip_correct(plane, refined.corners, self.marker_cells)
            {
                refined.corners = corrected;
            }
            out.items.push(refined);
        }
        Ok(())
    }

    /// Runs [`Self::apply_corners_into`] dispatching disjoint corner ranges
    /// through `exec`, reassembling refined corners in exact input order.
    pub fn apply_corners_into_with_executor(
        &mut self,
        args: CornerRefineCornersArgs<'_>,
        out: &mut RefinedCorners,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        if exec.worker_count() <= 1 || args.corners.items.len() <= 1 {
            return self.apply_corners_into(args, out);
        }
        let plane_guard = refine_plane(args.frame)?;
        let plane = plane_guard.as_strided();
        let config = self.config;
        let marker_cells = self.marker_cells;
        let corners = &args.corners.items;
        let needed_workers = exec.worker_count();
        if self.band_workers.len() < needed_workers {
            self.band_workers.resize_with(needed_workers, || {
                eidos_core::sync::Mutex::new(RefineBandWorker::default())
            });
        }
        for slot in &mut self.band_workers {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            worker.active = false;
        }
        let workers = &self.band_workers;
        let overflow =
            eidos_core::sync::Mutex::new(
                Vec::<(usize, Vec<RefinedQuad>, CornerRefineReport)>::new(),
            );

        let run_clip = marker_cells > 2 && config.polish_radius > 0.0;
        exec.run_bands(corners.len(), |band_idx, range| {
            let refine_one = |input: &RefinedQuad, report: &mut CornerRefineReport| {
                let mut refined = refine_from(plane, *input, config, report);
                if run_clip
                    && refined.refined
                    && let Some(corrected) = clip_correct(plane, refined.corners, marker_cells)
                {
                    refined.corners = corrected;
                }
                refined
            };
            if let Some(slot) = workers.get(band_idx) {
                let mut worker = match slot.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                let RefineBandWorker {
                    items,
                    report,
                    active,
                } = &mut *worker;
                items.clear();
                *report = CornerRefineReport::default();
                for input in &corners[range] {
                    items.push(refine_one(input, report));
                }
                *active = true;
            } else {
                let mut local_report = CornerRefineReport::default();
                let mut local_out = Vec::with_capacity(range.len());
                for input in &corners[range] {
                    local_out.push(refine_one(input, &mut local_report));
                }
                let mut guard = match overflow.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                guard.push((band_idx, local_out, local_report));
            }
        });

        let mut extra = match overflow.into_inner() {
            Ok(v) => v,
            Err(p) => p.into_inner(),
        };
        if !extra.is_empty() {
            extra.sort_unstable_by_key(|(idx, ..)| *idx);
        }
        out.items.clear();
        if out.items.capacity() < corners.len() {
            out.items.reserve(corners.len() - out.items.len());
        }
        let mut merged = CornerRefineReport {
            input_count: corners.len(),
            ..CornerRefineReport::default()
        };
        for slot in &mut self.band_workers {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            if worker.active {
                out.items.extend_from_slice(&worker.items);
                merged.refined_count += worker.report.refined_count;
                merged.unrefined_count += worker.report.unrefined_count;
                merged.polish_fallback_count += worker.report.polish_fallback_count;
            }
        }
        for (_, items, rep) in &extra {
            out.items.extend_from_slice(items);
            merged.refined_count += rep.refined_count;
            merged.unrefined_count += rep.unrefined_count;
            merged.polish_fallback_count += rep.polish_fallback_count;
        }
        self.last_report = merged;
        Ok(())
    }
}

impl Default for CornerRefiner {
    fn default() -> Self {
        Self::new(CornerRefinerConfig::DEFAULT)
    }
}

fn refine_plane(frame: FrameRef<'_>) -> EidosResult<StridedLumaGuard<'_>> {
    StridedLumaGuard::from_frame(frame)?.ok_or(EidosError::InvalidFrameDescriptor {
        reason: "corner refinement needs a one-byte luma plane (R8, GREY or NV12)",
    })
}

fn refine_quad(
    plane: StridedLuma<'_>,
    quad: &ArucoQuad,
    config: CornerRefinerConfig,
    report: &mut CornerRefineReport,
) -> RefinedQuad {
    refine_from(plane, RefinedQuad::unrefined(quad), config, report)
}

/// Refines a single sub-pixel quad on an already-opened luma plane (including
/// optional clipping correction when `marker_cells > 2 && config.polish_radius > 0.0`).
#[cold]
#[inline(never)]
pub(crate) fn refine_one_plane(
    plane: StridedLuma<'_>,
    coarse: RefinedQuad,
    config: CornerRefinerConfig,
    marker_cells: u8,
) -> RefinedQuad {
    let mut report = CornerRefineReport::default();
    let mut refined = refine_from(plane, coarse, config, &mut report);
    if marker_cells > 2
        && config.polish_radius > 0.0
        && refined.refined
        && let Some(corrected) = clip_correct(plane, refined.corners, marker_cells)
    {
        refined.corners = corrected;
    }
    refined
}

/// Fast-path relock refiner for locked tracks (`direct_relock`): when single-pass
/// `FAST` refinement (`polish_radius == 0.0`, `max_radius > 3.5`) runs on a
/// non-Bayer plane, tries a tight `3.0 px` (7-sample) interior scan per side
/// first — nearly halving external-RAM reads and profile ops on steady-state
/// locked tracks — and automatically falls back per-side to full
/// `config.max_radius` whenever an edge approaches the tight window boundary
/// or fails residual/contrast checks.
pub(crate) fn refine_one_plane_relock(
    plane: StridedLuma<'_>,
    coarse: RefinedQuad,
    config: CornerRefinerConfig,
    marker_cells: u8,
) -> RefinedQuad {
    if config.polish_radius == 0.0 && config.max_radius > 3.5 && !plane.is_bayer() {
        let sides = [
            refine_wide_side_plane_relock(plane, coarse.corners, 0, config),
            refine_wide_side_plane_relock(plane, coarse.corners, 1, config),
            refine_wide_side_plane_relock(plane, coarse.corners, 2, config),
            refine_wide_side_plane_relock(plane, coarse.corners, 3, config),
        ];
        return match intersect_wide_sides(coarse.corners, sides) {
            Some(corners) => RefinedQuad {
                corners,
                refined: true,
            },
            None => coarse,
        };
    }
    refine_one_plane(plane, coarse, config, marker_cells)
}

/// Refines `coarse`; on failure returns it unchanged.
fn refine_from(
    plane: StridedLuma<'_>,
    coarse: RefinedQuad,
    config: CornerRefinerConfig,
    report: &mut CornerRefineReport,
) -> RefinedQuad {
    let mut clock = crate::stage_record::StageClock::start();
    let phases = &mut report.substage_ns;
    let Some((first, ramp)) = refine_pass_timed(
        plane,
        coarse.corners,
        Pass::Wide(STAGE_WIDE_DENSITY),
        config,
        config.polish_radius > 0.0,
        &mut clock,
        phases,
    ) else {
        report.unrefined_count += 1;
        return coarse;
    };
    if crate::stage_record::StageClock::LIVE {
        phases.corners += 4;
    }
    report.refined_count += 1;
    let corners = if config.polish_radius > 0.0 {
        let min_side_sq = (0..4)
            .map(|k| {
                let (a, b) = (first[k], first[(k + 1) & 3]);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                dx * dx + dy * dy
            })
            .fold(f32::MAX, f32::min);
        const LOBE_MIN_SIDE_SQ: f32 = (8.0 * LOBE_MIN_CELL) * (8.0 * LOBE_MIN_CELL);
        const LOBE_BLUR_MIN_SIDE_SQ: f32 = (8.0 * LOBE_BLUR_MIN_CELL) * (8.0 * LOBE_BLUR_MIN_CELL);
        let lobe = min_side_sq >= LOBE_MIN_SIDE_SQ
            || (min_side_sq >= LOBE_BLUR_MIN_SIDE_SQ && ramp > LOBE_BLUR_RAMP);
        let polished = if lobe {
            lobe_polish(plane, first, config)
        } else {
            polish(plane, first, config, &mut clock, &mut report.substage_ns)
        };
        match polished {
            Some(polished) => polished,
            None => {
                report.polish_fallback_count += 1;
                first
            }
        }
    } else {
        first
    };
    RefinedQuad {
        corners,
        refined: true,
    }
}

/// Polishing passes on the first pass's `corners`: one or
/// [`POLISH_PASSES`] gradient-centroid line fits; `None` when the first of them fails, and a
/// later failure keeps the pass before it.
fn polish<C: StageLapLive>(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    config: CornerRefinerConfig,
    clock: &mut C,
    phases: &mut crate::RefineSubstageNs,
) -> Option<[PointF; 4]> {
    let pass = Pass::Centroid(config.polish_radius);
    let mut current = refine_pass_timed(plane, corners, pass, config, false, clock, phases)?.0;
    let perimeter = (0..4)
        .map(|k| distance(current[k], current[(k + 1) % 4]))
        .sum::<f32>();
    let passes = if perimeter >= 4.0 * ONE_POLISH_SIDE {
        1
    } else {
        POLISH_PASSES
    };
    for _ in 1..passes {
        match refine_pass_timed(plane, current, pass, config, false, clock, phases) {
            Some((next, _)) => current = next,
            None => break,
        }
    }
    Some(current)
}

/// The decoder's corner retry: the first pass of [`CornerRefiner`] and,
/// unless `polish_radius` is `0.0`, one peak polish of
/// [`RETRY_POLISH_RADIUS`]; `None` when the first pass fails. A failed polish
/// keeps the first pass. The retry only resamples the grid, so it keeps the
/// cheaper peak fit, whose corners decode the same tags.
pub(crate) fn refine_corners(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    config: CornerRefinerConfig,
) -> Option<[PointF; 4]> {
    let first = refine_pass(plane, corners, Pass::Wide(RETRY_WIDE_DENSITY), config)?;
    if config.polish_radius > 0.0 {
        return Some(
            refine_pass(plane, first, Pass::Peak(RETRY_POLISH_RADIUS), config).unwrap_or(first),
        );
    }
    Some(first)
}

/// The decoder's weak-decode corner retry on its own, on the tight
/// `width` x `height` plane `luma`: the refined corners, `None` where the
/// retry fails; the outer `None` for a plane of other than
/// `width` x `height` bytes. For the backends' conformance probes.
#[doc(hidden)]
pub fn weak_decode_retry(
    luma: &[u8],
    width: usize,
    height: usize,
    corners: [PointF; 4],
    config: CornerRefinerConfig,
) -> Option<Option<[PointF; 4]>> {
    if luma.len() != width.checked_mul(height)? {
        return None;
    }
    let plane = StridedLuma::new(luma, width, width, height)?;
    Some(refine_corners(plane, corners, config))
}

/// One refinement pass: how far each profile reaches and how its edge
/// point is found.
#[derive(Clone, Copy)]
enum Pass {
    /// The first pass: radius `search_rate` of the side, strongest step,
    /// this many edge points per pixel of side.
    Wide(f32),
    /// Strongest step within this radius.
    Peak(f32),
    /// Gradient centroid within a tenth of the side, at most this radius.
    Centroid(f32),
}

/// A fitted line: a point on it and its unit direction.
#[derive(Clone, Copy)]
pub(crate) struct Line {
    point: PointF,
    dir: PointF,
}

/// Fits one side `side in 0..4` of `corners` using `Pass::Wide(STAGE_WIDE_DENSITY)`
/// (`polish_radius == 0.0`, no ramp measurement) for `direct_relock`: first
/// tries a tight `3.0 px` (7-sample) interior scan on non-Bayer planes and
/// falls back per-side to full `config.max_radius` whenever an edge approaches
/// the tight window boundary, lies near the frame border, or fails robust line
/// fitting.
pub(crate) fn refine_wide_side_plane_relock(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    side: usize,
    config: CornerRefinerConfig,
) -> Option<(Line, f32)> {
    let max_samples = config.max_side_samples.clamp(4, MAX_SIDE_SAMPLES);
    let centre = PointF {
        x: (corners[0].x + corners[1].x + corners[2].x + corners[3].x) * 0.25,
        y: (corners[0].y + corners[1].y + corners[2].y + corners[3].y) * 0.25,
    };
    let (a, b) = (corners[side & 3], corners[(side + 1) & 3]);
    let length = distance(a, b);
    if length.is_nan() || length < MIN_SIDE_LENGTH {
        return None;
    }
    let inv_length = 1.0 / length;
    let dir = PointF {
        x: (b.x - a.x) * inv_length,
        y: (b.y - a.y) * inv_length,
    };
    let mut normal = PointF {
        x: -dir.y,
        y: dir.x,
    };
    let mid = PointF {
        x: (a.x + b.x) * 0.5,
        y: (a.y + b.y) * 0.5,
    };
    if (mid.x - centre.x) * normal.x + (mid.y - centre.y) * normal.y < 0.0 {
        normal = PointF {
            x: -normal.x,
            y: -normal.y,
        };
    }
    let min_rad = config.min_radius.min((0.12 * length).max(1.5));
    let side_radius = (config.search_rate * length)
        .max(min_rad)
        .min(config.max_radius)
        .min(((MAX_PROFILE - 1) as f32 * PROFILE_STEP) * 0.5);
    let samples = ((length * STAGE_WIDE_DENSITY) as usize)
        .max(4)
        .min(max_samples);
    let span = 0.7f32;
    let first = (1.0 - span) * 0.5;
    let needed = samples / 2 + 1;
    // Fast LUT for `samples in 4..=8` (100% of `CornerRefinerConfig::FAST`),
    // eliminating an `fdiv.s` on every side of every tracked tag.
    const INV_SAMPLES_M1: [f32; 9] = [
        0.0,
        0.0,
        1.0,
        0.5,
        1.0 / 3.0,
        0.25,
        0.2,
        1.0 / 6.0,
        1.0 / 7.0,
    ];
    let inv_denom = if samples < INV_SAMPLES_M1.len() {
        INV_SAMPLES_M1[samples]
    } else {
        1.0 / (samples - 1) as f32
    };
    let dx_ab = b.x - a.x;
    let dy_ab = b.y - a.y;
    let step_t = span * inv_denom;
    let start_px = dx_ab * first + a.x;
    let start_py = dy_ab * first + a.y;
    let step_px = dx_ab * step_t;
    let step_py = dy_ab * step_t;

    // Compact 8-sample stack fast path (covers 100% of `CornerRefinerConfig::FAST`
    // without allocating or `memset`-ing 768 bytes of `[PointF; 64]`/`[f32; 64]`
    // on every side).
    if samples <= 8 {
        let mut points = [PointF::default(); 8];
        let mut peaks = [0.0f32; 8];
        if !plane.is_bayer() && side_radius > 3.5 {
            let mut px = start_px;
            let mut py = start_py;
            let mut count = 0usize;
            let mut tight_ok = true;
            for sample_idx in 0..samples {
                let p = PointF { x: px, y: py };
                px += step_px;
                py += step_py;
                if let Some((offset, peak)) =
                    edge_offset_tight3_interior(plane, p, normal, config.min_step)
                {
                    if let (Some(pt_slot), Some(pk_slot)) =
                        (points.get_mut(count), peaks.get_mut(count))
                    {
                        *pt_slot = PointF {
                            x: normal.x * offset + p.x,
                            y: normal.y * offset + p.y,
                        };
                        *pk_slot = peak;
                        count += 1;
                    }
                } else if count + (samples - 1 - sample_idx) < needed {
                    tight_ok = false;
                    break;
                }
            }
            let n = count.min(8);
            if tight_ok
                && n >= needed
                && let Some(line) = fit_wide_side_robust(&points[..n], &peaks[..n], needed)
            {
                return Some((line, side_radius));
            }
        }
        let mut px = start_px;
        let mut py = start_py;
        let mut count = 0usize;
        for sample_idx in 0..samples {
            let p = PointF { x: px, y: py };
            px += step_px;
            py += step_py;
            if let Some((offset, peak, _)) =
                edge_offset(plane, p, normal, side_radius, config.min_step, false, false)
            {
                if let (Some(pt_slot), Some(pk_slot)) =
                    (points.get_mut(count), peaks.get_mut(count))
                {
                    *pt_slot = PointF {
                        x: normal.x * offset + p.x,
                        y: normal.y * offset + p.y,
                    };
                    *pk_slot = peak;
                    count += 1;
                }
            } else if count + (samples - 1 - sample_idx) < needed {
                return None;
            }
        }
        let n = count.min(8);
        if n < needed {
            return None;
        }
        let line = fit_wide_side_robust(&points[..n], &peaks[..n], needed)?;
        return Some((line, side_radius));
    }

    refine_wide_side_plane_relock_many(
        plane,
        normal,
        side_radius,
        config.min_step,
        samples,
        needed,
        (start_px, start_py),
        (step_px, step_py),
    )
}

#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn refine_wide_side_plane_relock_many(
    plane: StridedLuma<'_>,
    normal: PointF,
    side_radius: f32,
    min_step: f32,
    samples: usize,
    needed: usize,
    (start_px, start_py): (f32, f32),
    (step_px, step_py): (f32, f32),
) -> Option<(Line, f32)> {
    let mut points = [PointF::default(); MAX_SIDE_SAMPLES];
    let mut peaks = [0.0f32; MAX_SIDE_SAMPLES];
    if !plane.is_bayer() && side_radius > 3.5 {
        let mut px = start_px;
        let mut py = start_py;
        let mut count = 0usize;
        let mut tight_ok = true;
        for sample_idx in 0..samples {
            let p = PointF { x: px, y: py };
            px += step_px;
            py += step_py;
            if let Some((offset, peak)) = edge_offset_tight3_interior(plane, p, normal, min_step) {
                points[count] = PointF {
                    x: normal.x * offset + p.x,
                    y: normal.y * offset + p.y,
                };
                peaks[count] = peak;
                count += 1;
            } else if count + (samples - 1 - sample_idx) < needed {
                tight_ok = false;
                break;
            }
        }
        if tight_ok
            && count >= needed
            && let Some(line) = fit_wide_side_robust(&points[..count], &peaks[..count], needed)
        {
            return Some((line, side_radius));
        }
    }
    let mut px = start_px;
    let mut py = start_py;
    let mut count = 0usize;
    for sample_idx in 0..samples {
        let p = PointF { x: px, y: py };
        px += step_px;
        py += step_py;
        if let Some((offset, peak, _)) =
            edge_offset(plane, p, normal, side_radius, min_step, false, false)
        {
            points[count] = PointF {
                x: normal.x * offset + p.x,
                y: normal.y * offset + p.y,
            };
            peaks[count] = peak;
            count += 1;
        } else if count + (samples - 1 - sample_idx) < needed {
            return None;
        }
    }
    if count < needed {
        return None;
    }
    let line = fit_wide_side_robust(&points[..count], &peaks[..count], needed)?;
    Some((line, side_radius))
}

/// Tight 3.0 px (7-sample, 1.0 px step) interior-peak edge estimator for
/// steady-state `direct_relock`. Returns `None` if the segment leaves the
/// interior, the peak is below `min_step`, or the peak sits at the boundary
/// (`best == 0` or `best == 4`) so the caller falls back to full `side_radius`.
#[inline]
fn edge_offset_tight3_interior(
    plane: StridedLuma<'_>,
    p: PointF,
    normal: PointF,
    min_step: f32,
) -> Option<(f32, f32)> {
    const RADIUS: f32 = 3.0;
    const Q22_SCALE: f32 = 4_194_304.0;
    const INV_Q22: f32 = 1.0 / Q22_SCALE;
    let start = (p.x - normal.x * RADIUS, p.y - normal.y * RADIUS);
    let end = (normal.x * 6.0 + start.0, normal.y * 6.0 + start.1);
    if !plane.segment_is_interior(start, end) {
        return None;
    }
    let mut q22 = [0i32; 7];
    plane.fast_1d_interior_steps_q22(start, (normal.x, normal.y), &mut q22);
    let mut best = 0usize;
    let mut peak = q22[2] - q22[0];
    for g in 1..5 {
        let value = q22[g + 2] - q22[g];
        if value >= peak {
            peak = value;
            best = g;
        }
    }
    // Reject boundary-pinned peaks (`best == 0` or `best == 4`) so fast motion
    // or edges > 1.5 px away trigger the full-radius fallback cleanly.
    if best == 0 || best == 4 || peak < (min_step * Q22_SCALE) as i32 {
        return None;
    }
    let left = q22[best + 1] - q22[best - 1];
    let right = q22[best + 3] - q22[best + 1];
    // Shift Q22 -> Q20 (|v| <= 255 << 20) so the second difference
    // (<= 4 * (255 << 20) = 1.07e9 < i32::MAX) fits an i32 without overflow
    // and avoids 64-bit int->float software emulation (`__floatdisf`) on 32-bit MCUs.
    let (l, p, r) = (left >> 2, peak >> 2, right >> 2);
    let denom = l - 2 * p + r;
    let shift = if denom != 0 {
        (0.5 * (l - r) as f32 / denom as f32).clamp(-0.5, 0.5)
    } else {
        0.0
    };
    Some((-RADIUS + ((best + 1) as f32 + shift), peak as f32 * INV_Q22))
}

/// Intersects 4 fitted quad side lines using a 4-way Montgomery batch
/// reciprocal (`1 fdiv.s` instead of `4`) and enforces the `2 * max_radius`
/// corner displacement bound. Shared by [`intersect_wide_sides`] and
/// [`refine_pass_timed`] so serial and multi-core paths match bit-for-bit.
#[inline(never)]
fn intersect_four_sides(
    corners: [PointF; 4],
    lines: [Line; 4],
    max_radius: f32,
) -> Option<[PointF; 4]> {
    let [l0, l1, l2, l3] = lines;
    let c0 = l3.dir.x * l0.dir.y - l3.dir.y * l0.dir.x;
    let c1 = l0.dir.x * l1.dir.y - l0.dir.y * l1.dir.x;
    let c2 = l1.dir.x * l2.dir.y - l1.dir.y * l2.dir.x;
    let c3 = l2.dir.x * l3.dir.y - l2.dir.y * l3.dir.x;
    if !(c0.abs() >= 1e-3 && c1.abs() >= 1e-3 && c2.abs() >= 1e-3 && c3.abs() >= 1e-3)
        || !(c0 + c1 + c2 + c3).is_finite()
    {
        return None;
    }
    let p01 = c0 * c1;
    let p23 = c2 * c3;
    let p0123 = p01 * p23;
    let inv_cross = if p0123 != 0.0 && p0123.is_finite() {
        let inv_all = 1.0 / p0123;
        let inv_01 = p23 * inv_all;
        let inv_23 = p01 * inv_all;
        [c1 * inv_01, c0 * inv_01, c3 * inv_23, c2 * inv_23]
    } else {
        [1.0 / c0, 1.0 / c1, 1.0 / c2, 1.0 / c3]
    };
    let mut refined = [PointF::default(); 4];
    let max_disp_sq = (2.0 * max_radius) * (2.0 * max_radius);
    for corner in 0..4 {
        let first = lines[(corner + 3) & 3];
        let second = lines[corner];
        let (p, d) = (first.point, first.dir);
        let (q, e) = (second.point, second.dir);
        let t = ((q.x - p.x) * e.y - (q.y - p.y) * e.x) * inv_cross[corner];
        let point = PointF {
            x: d.x * t + p.x,
            y: d.y * t + p.y,
        };
        refined[corner] = point;
        let dx = point.x - corners[corner].x;
        let dy = point.y - corners[corner].y;
        if dx * dx + dy * dy > max_disp_sq {
            return None;
        }
    }
    Some(refined)
}

/// Intersects the 4 independently fitted sides from [`refine_wide_side_plane_relock`]
/// using a 4-way Montgomery batch reciprocal (`1 fdiv.s` instead of `4`) and
/// checks the `2 * max_radius` corner displacement bound (bit-identical to
/// [`refine_pass_timed`]).
#[inline]
pub(crate) fn intersect_wide_sides(
    corners: [PointF; 4],
    sides: [Option<(Line, f32)>; 4],
) -> Option<[PointF; 4]> {
    let (l0, r0) = sides[0]?;
    let (l1, r1) = sides[1]?;
    let (l2, r2) = sides[2]?;
    let (l3, r3) = sides[3]?;
    intersect_four_sides(corners, [l0, l1, l2, l3], r0.max(r1).max(r2).max(r3))
}

fn refine_pass(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    pass: Pass,
    config: CornerRefinerConfig,
) -> Option<[PointF; 4]> {
    refine_pass_timed(
        plane,
        corners,
        pass,
        config,
        false,
        &mut eidos_core::stage_timing::NoLapClock,
        &mut crate::RefineSubstageNs::default(),
    )
    .map(|(corners, _)| corners)
}

/// [`refine_pass`], lapping `clock` into `phases` after each side's edge
/// profiles, after each line fit and after the intersections; counts the
/// profile loads when the clock is live. Also returns the mean ramp width of
/// a [`Pass::Wide`]'s profiles ([`LOBE_BLUR_RAMP`]), 0 for the other passes.
fn refine_pass_timed<C: StageLapLive>(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    pass: Pass,
    config: CornerRefinerConfig,
    need_ramp: bool,
    clock: &mut C,
    phases: &mut crate::RefineSubstageNs,
) -> Option<([PointF; 4], f32)> {
    let max_samples = config.max_side_samples.clamp(4, MAX_SIDE_SAMPLES);
    let centre = PointF {
        x: (corners[0].x + corners[1].x + corners[2].x + corners[3].x) * 0.25,
        y: (corners[0].y + corners[1].y + corners[2].y + corners[3].y) * 0.25,
    };
    let mut max_radius = 0.0f32;
    let mut lines = [Line {
        point: PointF::default(),
        dir: PointF::default(),
    }; 4];
    let mut points = [PointF::default(); MAX_SIDE_SAMPLES];
    let mut weights = [1.0f32; MAX_SIDE_SAMPLES];
    let mut peaks = [0.0f32; MAX_SIDE_SAMPLES];
    let wide = matches!(pass, Pass::Wide(_));
    let (mut ramp_sum, mut ramp_n) = (0.0f32, 0u32);
    let trim_acute = matches!(pass, Pass::Centroid(_))
        && (0..4).all(|i| distance(corners[i], corners[(i + 1) % 4]) >= ACUTE_MIN_SIDE);
    for side in 0..4 {
        let (a, b) = (corners[side & 3], corners[(side + 1) & 3]);
        let length = distance(a, b);
        if length.is_nan() || length < MIN_SIDE_LENGTH {
            return None;
        }
        let inv_length = 1.0 / length;
        let dir = PointF {
            x: (b.x - a.x) * inv_length,
            y: (b.y - a.y) * inv_length,
        };
        let mut normal = PointF {
            x: -dir.y,
            y: dir.x,
        };
        let mid = PointF {
            x: (a.x + b.x) * 0.5,
            y: (a.y + b.y) * 0.5,
        };
        if (mid.x - centre.x) * normal.x + (mid.y - centre.y) * normal.y < 0.0 {
            normal = PointF {
                x: -normal.x,
                y: -normal.y,
            };
        }
        // The centroid window is a tenth of the side, on the profile grid so
        // it is centred on the current line: wide enough to hold the
        // blurred edge, short of the next cell edge inward.
        let centroid = matches!(pass, Pass::Centroid(_));
        let side_radius = match pass {
            Pass::Wide(_) => {
                let min_rad = config.min_radius.min((0.12 * length).max(1.5));
                (config.search_rate * length).clamp(min_rad, config.max_radius)
            }
            Pass::Peak(radius) => radius,
            Pass::Centroid(largest) => {
                ((POLISH_RATE * length).clamp(MIN_POLISH_RADIUS, largest.max(MIN_POLISH_RADIUS))
                    / PROFILE_STEP)
                    .round()
                    * PROFILE_STEP
            }
        }
        .min(((MAX_PROFILE - 1) as f32 * PROFILE_STEP) * 0.5);
        max_radius = max_radius.max(side_radius);
        let (samples, span) = match pass {
            Pass::Centroid(_) => (
                ((length * POLISH_DENSITY) as usize).clamp(8, max_samples.max(8)),
                0.9,
            ),
            Pass::Wide(density) => (((length * density) as usize).clamp(4, max_samples), 0.7),
            Pass::Peak(_) => (((length / 2.0) as usize).clamp(4, max_samples), 0.7),
        };
        let mut count = 0usize;
        let (mut first, mut span): (f32, f32) = ((1.0 - span) * 0.5, span);
        if trim_acute {
            let start = first.max(acute_trim(
                a,
                corners[(side + 3) % 4],
                b,
                side_radius,
                length,
            ));
            let end = (1.0 - first)
                .min(1.0 - acute_trim(b, corners[(side + 2) % 4], a, side_radius, length));
            (first, span) = (start, end - start);
        }
        let measure_ramp = wide && need_ramp;
        let needed = samples / 2 + 1;
        let inv_denom = 1.0 / (samples - 1) as f32;
        let dx_ab = b.x - a.x;
        let dy_ab = b.y - a.y;
        let step_t = span * inv_denom;
        let mut px = dx_ab * first + a.x;
        let mut py = dy_ab * first + a.y;
        let step_px = dx_ab * step_t;
        let step_py = dy_ab * step_t;
        for sample_idx in 0..samples {
            let p = PointF { x: px, y: py };
            px += step_px;
            py += step_py;
            if C::LIVE {
                // Four plane bytes per bilinear profile sample.
                phases.sample_loads +=
                    4 * (((2.0 * side_radius / PROFILE_STEP) as u64 + 1).min(MAX_PROFILE as u64));
            }
            if let Some((offset, weight, ramp)) = edge_offset(
                plane,
                p,
                normal,
                side_radius,
                config.min_step,
                centroid,
                measure_ramp,
            ) {
                ramp_sum += ramp;
                ramp_n += 1;
                points[count] = PointF {
                    x: normal.x * offset + p.x,
                    y: normal.y * offset + p.y,
                };
                weights[count] = if centroid { weight } else { 1.0 };
                peaks[count] = weight;
                count += 1;
            } else if count + (samples - 1 - sample_idx) < needed {
                // Even if every remaining sample succeeded we could not reach
                // `needed`; reject this clutter/occluded side immediately.
                clock.lap(&mut phases.edges);
                return None;
            }
        }
        clock.lap(&mut phases.edges);
        if count < needed {
            return None;
        }
        lines[side] = if wide {
            let Some(line) = fit_wide_side_robust(&points[..count], &peaks[..count], needed) else {
                clock.lap(&mut phases.fit);
                return None;
            };
            line
        } else {
            fit_line(&points[..count], &weights[..count])
        };
        clock.lap(&mut phases.fit);
    }
    let Some(refined) = intersect_four_sides(corners, lines, max_radius) else {
        clock.lap(&mut phases.intersect);
        return None;
    };
    clock.lap(&mut phases.intersect);
    let ramp = if ramp_n > 0 {
        ramp_sum / ramp_n as f32
    } else {
        0.0
    };
    Some((refined, ramp))
}

/// A lap clock that says whether it measures, so the timed pass counts its
/// samples only when it does.
trait StageLapLive: eidos_core::stage_timing::StageLap {
    const LIVE: bool;
}

impl StageLapLive for eidos_core::stage_timing::LapClock {
    const LIVE: bool = true;
}

impl StageLapLive for eidos_core::stage_timing::NoLapClock {
    const LIVE: bool = false;
}

/// The fraction of the side from `at` to `toward` (of `length` px) whose
/// profiles of `radius` px reach the side from `at` to `other`: 0 when the
/// corner at `at` is 90 degrees or more, at most [`ACUTE_MAX_TRIM`].
fn acute_trim(at: PointF, other: PointF, toward: PointF, radius: f32, length: f32) -> f32 {
    let (ux, uy) = (toward.x - at.x, toward.y - at.y);
    let (vx, vy) = (other.x - at.x, other.y - at.y);
    let dot = ux * vx + uy * vy;
    if dot.is_nan() || dot <= 0.0 || radius <= 0.0 {
        return 0.0;
    }
    // For acute angle `theta`, `tan(theta) = |u x v| / (u . v)`, so
    // `radius / (tan(theta) * length) = (radius * dot) / (|u x v| * length)` —
    // zero `sqrt`, at most one division, and avoids `1 - cos^2` cancellation.
    let cross = (ux * vy - uy * vx).abs();
    let num = radius * dot;
    let denom = cross * length;
    if denom.is_nan() || num >= ACUTE_MAX_TRIM * denom {
        return ACUTE_MAX_TRIM;
    }
    (num / denom).min(ACUTE_MAX_TRIM)
}

/// Signed distance along `normal` from `p` to the dark-to-light edge within
/// `radius`, and the edge's weight: with `centroid`, the centroid of the
/// positive gradient and its sum, else the strongest step with parabolic
/// sub-sample interpolation and its height. With `ramp`, also the profile's
/// contrast over its strongest step (the ramp width in pixels), else 0.
#[inline]
fn peak_from_q22(
    q22: &[i32],
    half_span: usize,
    radius: f32,
    prof_step: f32,
    min_step: f32,
) -> Option<(f32, f32, f32)> {
    const Q22_SCALE: f32 = 4_194_304.0;
    const INV_Q22: f32 = 1.0 / Q22_SCALE;
    let span = half_span * 2;
    let tail = q22.get(span..)?;
    if tail.is_empty() {
        return None;
    }
    let mut best = 0usize;
    let mut peak = tail[0] - q22[0];
    for (g, (&va, &vb)) in q22.iter().zip(tail).enumerate().skip(1) {
        let value = vb - va;
        if value >= peak {
            peak = value;
            best = g;
        }
    }
    let min_step_q22 = (min_step * Q22_SCALE) as i32;
    if peak < min_step_q22 {
        return None;
    }
    let mut shift = 0.0f32;
    if best > 0
        && best + 1 < tail.len()
        && let (Some(&l0), Some(&l1), Some(&r0), Some(&r1)) = (
            q22.get(best - 1),
            q22.get(best + span - 1),
            q22.get(best + 1),
            q22.get(best + span + 1),
        )
    {
        let left = l1 - l0;
        let right = r1 - r0;
        // Shift Q22 -> Q20 (|v| <= 255 << 20) so the second difference
        // (<= 4 * (255 << 20) = 1.07e9 < i32::MAX) fits an i32 without overflow
        // and avoids 64-bit int->float software emulation (`__floatdisf`) on 32-bit MCUs.
        let (l, p, r) = (left >> 2, peak >> 2, right >> 2);
        let denom = l - 2 * p + r;
        if denom != 0 {
            shift = (0.5 * (l - r) as f32 / denom as f32).clamp(-0.5, 0.5);
        }
    }
    Some((
        -radius + ((best + half_span) as f32 + shift) * prof_step,
        peak as f32 * INV_Q22,
        0.0,
    ))
}

#[inline]
fn centroid_from_q22(q22: &[i32], radius: f32, min_step: f32) -> Option<(f32, f32, f32)> {
    const Q22_SCALE: f32 = 4_194_304.0;
    const INV_Q11: f32 = 1.0 / 2048.0;
    let tail = q22.get(2..)?;
    if tail.is_empty() {
        return None;
    }
    let min_step_q22 = (min_step * Q22_SCALE) as i32;
    let mut peak = i32::MIN;
    let mut sum_q11 = 0i32;
    let mut moment_q11 = 0i32;
    for (g, (&va, &vb)) in q22.iter().zip(tail).enumerate() {
        let diff = vb - va;
        if diff > peak {
            peak = diff;
        }
        if diff > 0 {
            // Q22 -> Q11 (max 255 << 11 = 522,240): sum over <= 62 steps <= 3.2e7,
            // weighted moment <= 1.02e9 < i32::MAX/2 (zero i64, zero soft-float).
            let g11 = diff >> 11;
            sum_q11 += g11;
            moment_q11 += g11 * (g as i32 + 1);
        }
    }
    if peak < min_step_q22 || sum_q11 <= 0 {
        return None;
    }
    Some((
        -radius + (moment_q11 as f32 / sum_q11 as f32) * PROFILE_STEP,
        sum_q11 as f32 * INV_Q11,
        0.0,
    ))
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn edge_offset_q22_wide(
    plane: StridedLuma<'_>,
    start: PointF,
    normal: PointF,
    step: PointF,
    radius: f32,
    min_step: f32,
    n: usize,
    fast_interior: bool,
    fast_len: usize,
) -> Option<(f32, f32, f32)> {
    let mut q22 = [0i32; MAX_PROFILE];
    if fast_interior {
        let len = fast_len.min(MAX_PROFILE);
        plane.fast_1d_interior_steps_q22((start.x, start.y), (normal.x, normal.y), &mut q22[..len]);
        return peak_from_q22(&q22[..len], 1, radius, 1.0, min_step);
    }
    let len = n.min(MAX_PROFILE);
    plane.bilinear_interior_steps_q22((start.x, start.y), (step.x, step.y), &mut q22[..len]);
    // Shifted 2×2-box Bayer8 filters a sharp step into a 2 px linear ramp,
    // so a 2 px central difference (`q22[g + 4] - q22[g]`) yields a strictly
    // unimodal triangular peak centered at `g + 2` with zero flat-top bias.
    let hs = if plane.is_bayer() && len >= 5 { 2 } else { 1 };
    peak_from_q22(&q22[..len], hs, radius, PROFILE_STEP, min_step)
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn edge_offset_f32_slow(
    plane: StridedLuma<'_>,
    start: PointF,
    step: PointF,
    radius: f32,
    min_step: f32,
    n: usize,
    interior: bool,
    centroid: bool,
    ramp: bool,
) -> Option<(f32, f32, f32)> {
    let len = n.min(MAX_PROFILE);
    let mut values = [0.0f32; MAX_PROFILE];
    if interior {
        plane.bilinear_interior_steps((start.x, start.y), (step.x, step.y), &mut values[..len]);
    } else {
        for (j, value) in values.iter_mut().enumerate().take(len) {
            let s = j as f32;
            *value = plane.bilinear(step.x * s + start.x, step.y * s + start.y);
        }
    }
    // Central differences over j in 1..n-1; gradient index g is profile
    // index g + 1. On ties the last maximum wins.
    let gradient_at = |g: usize| values[g + 2] - values[g];
    let gradient_len = len - 2;
    let mut best = 0usize;
    let mut peak = gradient_at(0);
    for g in 1..gradient_len {
        let value = gradient_at(g);
        if value >= peak {
            peak = value;
            best = g;
        }
    }
    if peak.is_nan() || peak < min_step {
        return None;
    }
    let width = if ramp {
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for &value in &values[..len] {
            low = low.min(value);
            high = high.max(value);
        }
        (high - low) / peak
    } else {
        0.0
    };
    if centroid {
        let (mut sum, mut moment) = (0.0f32, 0.0f32);
        for g in 0..gradient_len {
            let value = gradient_at(g);
            if value > 0.0 {
                sum += value;
                moment += value * (g + 1) as f32;
            }
        }
        return Some((-radius + moment / sum * PROFILE_STEP, sum, width));
    }
    let mut shift = 0.0f32;
    if best > 0 && best + 1 < gradient_len {
        let (left, right) = (gradient_at(best - 1), gradient_at(best + 1));
        let denom = left - 2.0 * peak + right;
        if denom.abs() > f32::EPSILON {
            shift = (0.5 * (left - right) / denom).clamp(-0.5, 0.5);
        }
    }
    Some((
        -radius + (best + 1) as f32 * PROFILE_STEP + shift * PROFILE_STEP,
        peak,
        width,
    ))
}

/// `None` when the strongest step is under `min_step`.
fn edge_offset(
    plane: StridedLuma<'_>,
    p: PointF,
    normal: PointF,
    radius: f32,
    min_step: f32,
    centroid: bool,
    ramp: bool,
) -> Option<(f32, f32, f32)> {
    let n = ((2.0 * radius / PROFILE_STEP) as usize + 1).min(MAX_PROFILE);
    if n < 3 {
        return None;
    }
    let start = PointF {
        x: p.x - normal.x * radius,
        y: p.y - normal.y * radius,
    };
    let step = PointF {
        x: normal.x * PROFILE_STEP,
        y: normal.y * PROFILE_STEP,
    };
    let last = (n - 1) as f32;
    let end = (step.x * last + start.x, step.y * last + start.y);
    let interior = plane.segment_is_interior((start.x, start.y), end);
    // Pure integer Q22 fast-path for `Pass::Centroid` polish (`interior && centroid && !ramp`),
    // avoiding f32 per-sample bilinear conversions and stack zeroing of `[f32; 64]`.
    if interior && centroid && !ramp {
        if n <= 32 {
            let mut q22 = [0i32; 32];
            plane.bilinear_interior_steps_q22((start.x, start.y), (step.x, step.y), &mut q22[..n]);
            return centroid_from_q22(&q22[..n], radius, min_step);
        }
        let mut q22 = [0i32; MAX_PROFILE];
        plane.bilinear_interior_steps_q22((start.x, start.y), (step.x, step.y), &mut q22[..n]);
        return centroid_from_q22(&q22[..n], radius, min_step);
    }
    // Pure integer Q22 fast-path for `CornerRefinerConfig::FAST` (`!centroid && !ramp`):
    // - On non-Bayer formats with `radius >= 3.0`, step by 1.0 px with 1D
    //   dominant-axis linear interpolation (`fast_1d_interior_steps_q22`),
    //   halving profile samples (`25 -> 13` at `radius = 6.0`) and external-RAM
    //   cache-line touches (`2 rows -> 1 row`) while preserving exact sub-pixel
    //   parabolic peak reconstruction.
    // - On Bayer8 or tiny `radius < 3.0` tags, keep the 0.5 px bilinear path.
    if interior && !centroid && !ramp {
        let use_fast_1d = !plane.is_bayer() && radius >= 3.0;
        let two_r = 2.0 * radius;
        let ceil_2r = {
            let t = two_r as usize;
            if (t as f32) < two_r { t + 1 } else { t }
        };
        let fast_len = (ceil_2r + 1).min(MAX_PROFILE);
        let fast_last = (fast_len - 1) as f32;
        let fast_interior = use_fast_1d
            && fast_len >= 3
            && plane.segment_is_interior(
                (start.x, start.y),
                (
                    normal.x * fast_last + start.x,
                    normal.y * fast_last + start.y,
                ),
            );
        if fast_interior && fast_len <= 16 {
            let mut q22 = [0i32; 16];
            plane.fast_1d_interior_steps_q22(
                (start.x, start.y),
                (normal.x, normal.y),
                &mut q22[..fast_len],
            );
            return peak_from_q22(&q22[..fast_len], 1, radius, 1.0, min_step);
        }
        return edge_offset_q22_wide(
            plane,
            start,
            normal,
            step,
            radius,
            min_step,
            n,
            fast_interior,
            fast_len,
        );
    }
    edge_offset_f32_slow(
        plane, start, step, radius, min_step, n, interior, centroid, ramp,
    )
}

/// Total least squares line through `points`.
fn fit_line(points: &[PointF], weights: &[f32]) -> Line {
    let (mut total, mut sum_x, mut sum_y) = (0.0f32, 0.0f32, 0.0f32);
    for (point, &w) in points.iter().zip(weights) {
        total = total.algebraic_add(w);
        sum_x = sum_x.algebraic_add(w.algebraic_mul(point.x));
        sum_y = sum_y.algebraic_add(w.algebraic_mul(point.y));
    }
    let inv_total = 1.0 / total;
    let mean = PointF {
        x: sum_x.algebraic_mul(inv_total),
        y: sum_y.algebraic_mul(inv_total),
    };
    let (mut sxx, mut sxy, mut syy) = (0.0f32, 0.0f32, 0.0f32);
    for (point, &w) in points.iter().zip(weights) {
        let (dx, dy) = (point.x - mean.x, point.y - mean.y);
        let wdx = w.algebraic_mul(dx);
        let wdy = w.algebraic_mul(dy);
        sxx = sxx.algebraic_add(wdx.algebraic_mul(dx));
        sxy = sxy.algebraic_add(wdx.algebraic_mul(dy));
        syy = syy.algebraic_add(wdy.algebraic_mul(dy));
    }
    Line {
        point: mean,
        dir: principal_unit_dir(sxx, sxy, syy),
    }
}

/// Unweighted total least squares line through `points` (avoids allocating a
/// `ones` weight array and per-point weight multiplications).
fn fit_line_unweighted(points: &[PointF]) -> Line {
    let (mut sum_x, mut sum_y) = (0.0f32, 0.0f32);
    for point in points {
        sum_x = sum_x.algebraic_add(point.x);
        sum_y = sum_y.algebraic_add(point.y);
    }
    const INV_N: [f32; 9] = [
        0.0,
        1.0,
        0.5,
        1.0 / 3.0,
        0.25,
        0.2,
        1.0 / 6.0,
        1.0 / 7.0,
        0.125,
    ];
    let n = points.len();
    let inv_n = if n < INV_N.len() {
        INV_N[n]
    } else {
        1.0 / n as f32
    };
    let mean = PointF {
        x: sum_x.algebraic_mul(inv_n),
        y: sum_y.algebraic_mul(inv_n),
    };
    let (mut sxx, mut sxy, mut syy) = (0.0f32, 0.0f32, 0.0f32);
    for point in points {
        let (dx, dy) = (point.x - mean.x, point.y - mean.y);
        sxx = sxx.algebraic_add(dx.algebraic_mul(dx));
        sxy = sxy.algebraic_add(dx.algebraic_mul(dy));
        syy = syy.algebraic_add(dy.algebraic_mul(dy));
    }
    Line {
        point: mean,
        dir: principal_unit_dir(sxx, sxy, syy),
    }
}

/// Robust zero-allocation line fit for `Pass::Wide` edge samples:
/// 1. Prunes weak noise spikes (`peak < 0.25 * max_peak`).
/// 2. Finds the highest-consensus pairwise line (zero-`sqrtf` M-estimator with
///    1.5 px inlier threshold), defeating even 3/8 high-leverage end outliers.
/// 3. Refits exact total least squares on the consensus inliers.
/// 4. Enforces `inliers >= needed`, RMS residual `<= 1.5 px`, and max inlier
///    residual `<= 2.0 px` — returning `None` on corrupted/drifted edges so
///    direct relock falls back cleanly to contour ROI search.
fn fit_wide_side_robust(points: &[PointF], peaks: &[f32], needed: usize) -> Option<Line> {
    let count = points.len().min(peaks.len()).min(MAX_SIDE_SAMPLES);
    if count < needed || count < 3 {
        return None;
    }
    let pts = &points[..count];
    let pks = &peaks[..count];
    let mut max_peak = 0.0f32;
    for &pk in pks {
        if pk.is_finite() && pk > max_peak {
            max_peak = pk;
        }
    }
    if max_peak <= 0.0 {
        return None;
    }
    let peak_floor = 0.25 * max_peak;
    let all_clean_input = pks
        .iter()
        .zip(pts)
        .all(|(&pk, p)| pk >= peak_floor && p.x.is_finite() && p.y.is_finite());

    // Zero-copy, zero-`memset` fast path for clean collinear sides (99%+ of
    // locked tags): fit directly on `pts` with unweighted TLS and accept
    // immediately when every sample lies within 0.75 px (`d2 <= 0.5625`).
    const CLEAN_ALL_INLIER_SQ: f32 = 0.5625; // 0.75 px
    if all_clean_input {
        let fast_line = fit_line_unweighted(pts);
        if fast_line.dir.x.is_finite()
            && fast_line.dir.y.is_finite()
            && (fast_line.dir.x != 0.0 || fast_line.dir.y != 0.0)
        {
            let mut all_clean = true;
            for p in pts {
                let perp = (p.x - fast_line.point.x) * -fast_line.dir.y
                    + (p.y - fast_line.point.y) * fast_line.dir.x;
                let d2 = perp * perp;
                if !d2.is_finite() || d2 > CLEAN_ALL_INLIER_SQ {
                    all_clean = false;
                    break;
                }
            }
            if all_clean {
                return Some(fast_line);
            }
        }
    }

    fit_wide_side_robust_slow(pts, pks, needed, peak_floor)
}

#[cold]
#[inline(never)]
fn fit_wide_side_robust_slow(
    points: &[PointF],
    peaks: &[f32],
    needed: usize,
    peak_floor: f32,
) -> Option<Line> {
    const CLEAN_ALL_INLIER_SQ: f32 = 0.5625; // 0.75 px
    let mut filtered = [PointF::default(); MAX_SIDE_SAMPLES];
    let mut m = 0usize;
    for (p, &pk) in points.iter().zip(peaks) {
        if pk >= peak_floor && p.x.is_finite() && p.y.is_finite() {
            filtered[m] = *p;
            m += 1;
        }
    }
    if m < needed || m < 3 {
        return None;
    }

    // If peak pruning removed the only weak outlier(s), check clean TLS once
    // before paying for pairwise consensus.
    if m < points.len() {
        let fast_line = fit_line_unweighted(&filtered[..m]);
        if fast_line.dir.x.is_finite()
            && fast_line.dir.y.is_finite()
            && (fast_line.dir.x != 0.0 || fast_line.dir.y != 0.0)
        {
            let mut all_clean = true;
            for p in &filtered[..m] {
                let perp = (p.x - fast_line.point.x) * -fast_line.dir.y
                    + (p.y - fast_line.point.y) * fast_line.dir.x;
                let d2 = perp * perp;
                if !d2.is_finite() || d2 > CLEAN_ALL_INLIER_SQ {
                    all_clean = false;
                    break;
                }
            }
            if all_clean {
                return Some(fast_line);
            }
        }
    }

    // Build up to 8 evenly strided anchor indices so pair evaluation stays O(1)
    // even for 32-sample DEFAULT configs while checking every well-separated
    // pair on 4..=8-sample FAST configs.
    let mut anchors = [0usize; 8];
    let n_anchors = if m <= 8 {
        for (k, slot) in anchors.iter_mut().enumerate().take(m) {
            *slot = k;
        }
        m
    } else {
        for (k, slot) in anchors.iter_mut().enumerate() {
            *slot = k * (m - 1) / 7;
        }
        8
    };

    const INLIER_THRESH_SQ: f32 = 2.25; // 1.5 px
    const OUTLIER_CAP_SQ: f32 = 4.0; // 2.0 px
    const MAX_INLIER_SQ: f32 = 4.0; // 2.0 px
    const MAX_RMS_SQ: f32 = 2.25; // 1.5 px

    let mut best_pair: Option<(PointF, f32, f32, f32)> = None; // (a, dx, dy, inv_len_sq)
    let mut best_inliers = 0usize;
    let mut best_score = f32::MAX;
    let min_gap = if n_anchors >= 4 { 2usize } else { 1usize };

    for ai in 0..n_anchors.saturating_sub(min_gap) {
        let idx_i = anchors[ai];
        let a = filtered[idx_i];
        let start_j = ai + min_gap;
        for &idx_j in &anchors[start_j..n_anchors] {
            let b = filtered[idx_j];
            let dx = b.x - a.x;
            let dy = b.y - a.y;
            let len_sq = dx * dx + dy * dy;
            if len_sq < 1.0 || !len_sq.is_finite() {
                continue;
            }
            let inv_len_sq = 1.0 / len_sq;
            let mut inliers = 0usize;
            let mut score = 0.0f32;
            for p in &filtered[..m] {
                let cross = (p.x - a.x) * dy - (p.y - a.y) * dx;
                let d2 = cross * cross * inv_len_sq;
                if d2 <= INLIER_THRESH_SQ {
                    inliers += 1;
                    score += d2;
                } else {
                    score += OUTLIER_CAP_SQ;
                }
            }
            if inliers > best_inliers || (inliers == best_inliers && score < best_score) {
                best_inliers = inliers;
                best_score = score;
                best_pair = Some((a, dx, dy, inv_len_sq));
            }
        }
    }

    let (a, dx, dy, inv_len_sq) = best_pair?;
    if best_inliers < needed {
        return None;
    }

    let mut inlier_pts = [PointF::default(); MAX_SIDE_SAMPLES];
    let mut n_in = 0usize;
    for p in &filtered[..m] {
        let cross = (p.x - a.x) * dy - (p.y - a.y) * dx;
        let d2 = cross * cross * inv_len_sq;
        if d2 <= INLIER_THRESH_SQ {
            inlier_pts[n_in] = *p;
            n_in += 1;
        }
    }
    if n_in < needed || n_in < 3 {
        return None;
    }

    let line = fit_line_unweighted(&inlier_pts[..n_in]);
    if !line.point.x.is_finite()
        || !line.point.y.is_finite()
        || !line.dir.x.is_finite()
        || !line.dir.y.is_finite()
    {
        return None;
    }

    let mut sum_d2 = 0.0f32;
    let mut max_d2 = 0.0f32;
    for p in &inlier_pts[..n_in] {
        let d = (p.y - line.point.y) * line.dir.x - (p.x - line.point.x) * line.dir.y;
        let d2 = d * d;
        sum_d2 += d2;
        if d2 > max_d2 {
            max_d2 = d2;
        }
    }
    if !sum_d2.is_finite() || max_d2 > MAX_INLIER_SQ || sum_d2 > MAX_RMS_SQ * (n_in as f32) {
        return None;
    }
    Some(line)
}

/// Unit principal eigenvector of the 2x2 symmetric covariance
/// `[[sxx, sxy], [sxy, syy]]`, matching `(0.5 * (2*sxy).atan2(sxx - syy))`
/// without invoking `atan2` or `sin_cos` (which pull in software `f64` math
/// under `no_std`).
///
/// Uses the direct half-angle eigenvector `(d + r, b)` (`d >= 0`) /
/// `(|b|, sign(b) * (r - d))` (`d < 0`) normalized once (`1 fdiv.s + 2 fsqrt.s`
/// instead of `3 fdiv.s + 2 fsqrt.s`), rescaling only on extreme magnitudes.
#[inline(always)]
fn principal_unit_dir(sxx: f32, sxy: f32, syy: f32) -> PointF {
    let mut d = sxx - syy;
    let mut b = 2.0 * sxy;
    let scale = d.abs().max(b.abs());
    if scale == 0.0 || !scale.is_finite() {
        return PointF { x: 1.0, y: 0.0 };
    }
    if !(1e-15..=1e15).contains(&scale) {
        let inv = 1.0 / scale;
        d *= inv;
        b *= inv;
    }
    let r = (d * d + b * b).sqrt();
    let (vx, vy) = if d >= 0.0 {
        (d + r, b)
    } else {
        let vy_mag = r - d;
        (b.abs(), if b < 0.0 { -vy_mag } else { vy_mag })
    };
    let inv_len = 1.0 / (vx * vx + vy * vy).sqrt();
    PointF {
        x: vx * inv_len,
        y: vy * inv_len,
    }
}

#[cfg(test)]
fn intersect(first: Line, second: Line) -> Option<PointF> {
    let (p, d) = (first.point, first.dir);
    let (q, e) = (second.point, second.dir);
    let cross = d.x * e.y - d.y * e.x;
    if cross.is_nan() || cross.abs() < 1e-3 {
        return None;
    }
    let t = ((q.x - p.x) * e.y - (q.y - p.y) * e.x) / cross;
    Some(PointF {
        x: d.x * t + p.x,
        y: d.y * t + p.y,
    })
}

#[inline(always)]
fn distance(a: PointF, b: PointF) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}

/// Experiment: the current refiner's quad entry, for the accuracy harness.
#[cfg(test)]
pub(crate) fn refine_quad_plane(
    plane: StridedLuma<'_>,
    quad: &ArucoQuad,
    config: CornerRefinerConfig,
) -> RefinedQuad {
    refine_quad(plane, quad, config, &mut CornerRefineReport::default())
}

#[cfg(test)]
/// Experiment: every pixel of a band around each side votes for its line.
/// Samples on a 1 px grid across the side's middle 80 %, perpendicular
/// offsets -`radius`..=`radius` px; each sample's weight is the squared
/// outward luma step (dark to light only), and each side is one weighted
/// total least squares fit. Two passes; the second re-centres on the first.
pub(crate) fn refine_quad_band(
    plane: StridedLuma<'_>,
    quad: &ArucoQuad,
    config: CornerRefinerConfig,
) -> RefinedQuad {
    let coarse = RefinedQuad::unrefined(quad).corners;
    let mut current = coarse;
    for radius in [BAND_RADIUS, BAND_RADIUS_LAST] {
        match band_pass(plane, current, radius) {
            Some(next) => current = next,
            None => {
                return RefinedQuad {
                    corners: coarse,
                    refined: false,
                };
            }
        }
    }
    let _ = config;
    RefinedQuad {
        corners: current,
        refined: true,
    }
}

/// Band half-width of the first and second band pass, in pixels.
#[cfg(test)]
const BAND_RADIUS: i32 = 3;
#[cfg(test)]
const BAND_RADIUS_LAST: i32 = 2;

#[cfg(test)]
fn band_pass(plane: StridedLuma<'_>, corners: [PointF; 4], radius: i32) -> Option<[PointF; 4]> {
    let centre = PointF {
        x: (corners[0].x + corners[1].x + corners[2].x + corners[3].x) * 0.25,
        y: (corners[0].y + corners[1].y + corners[2].y + corners[3].y) * 0.25,
    };
    let mut lines = [Line {
        point: PointF::default(),
        dir: PointF::default(),
    }; 4];
    for side in 0..4 {
        let (a, b) = (corners[side & 3], corners[(side + 1) & 3]);
        let length = distance(a, b);
        if length.is_nan() || length < MIN_SIDE_LENGTH {
            return None;
        }
        let inv_length = 1.0 / length;
        let dir = PointF {
            x: (b.x - a.x) * inv_length,
            y: (b.y - a.y) * inv_length,
        };
        let mut normal = PointF {
            x: -dir.y,
            y: dir.x,
        };
        let mid = PointF {
            x: (a.x + b.x) * 0.5,
            y: (a.y + b.y) * 0.5,
        };
        if (mid.x - centre.x) * normal.x + (mid.y - centre.y) * normal.y < 0.0 {
            normal = PointF {
                x: -normal.x,
                y: -normal.y,
            };
        }
        // Accumulators relative to the side's midpoint, in f64.
        let (mut total, mut sum_x, mut sum_y) = (0.0f64, 0.0f64, 0.0f64);
        let (mut sum_xx, mut sum_xy, mut sum_yy) = (0.0f64, 0.0f64, 0.0f64);
        let steps = (length * 0.8) as i32;
        for k in 0..=steps {
            let t = 0.1 * length + k as f32 * (0.8 * length / steps.max(1) as f32);
            let along = PointF {
                x: a.x + dir.x * t,
                y: a.y + dir.y * t,
            };
            for s in -radius..=radius {
                let offset = s as f32;
                let q = PointF {
                    x: along.x + normal.x * offset,
                    y: along.y + normal.y * offset,
                };
                let outside = plane.bilinear(q.x + normal.x, q.y + normal.y);
                let inside = plane.bilinear(q.x - normal.x, q.y - normal.y);
                let step = f64::from(outside - inside);
                if step <= 0.0 {
                    continue;
                }
                let w = step.algebraic_mul(step);
                let (x, y) = (f64::from(q.x - mid.x), f64::from(q.y - mid.y));
                let wx = w.algebraic_mul(x);
                let wy = w.algebraic_mul(y);
                total = total.algebraic_add(w);
                sum_x = sum_x.algebraic_add(wx);
                sum_y = sum_y.algebraic_add(wy);
                sum_xx = sum_xx.algebraic_add(wx.algebraic_mul(x));
                sum_xy = sum_xy.algebraic_add(wx.algebraic_mul(y));
                sum_yy = sum_yy.algebraic_add(wy.algebraic_mul(y));
            }
        }
        if total <= 0.0 {
            return None;
        }
        let (mx, my) = (sum_x / total, sum_y / total);
        let sxx = sum_xx - total * mx * mx;
        let sxy = sum_xy - total * mx * my;
        let syy = sum_yy - total * my * my;
        let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
        lines[side] = Line {
            point: PointF {
                x: (mx as f32) + mid.x,
                y: (my as f32) + mid.y,
            },
            dir: PointF {
                x: angle.cos() as f32,
                y: angle.sin() as f32,
            },
        };
    }
    let mut refined = [PointF::default(); 4];
    for corner in 0..4 {
        let point = intersect(lines[(corner + 3) % 4], lines[corner])?;
        if distance(point, corners[corner]) > 2.0 * radius as f32 + 2.0 {
            return None;
        }
        refined[corner] = point;
    }
    Some(refined)
}

/// One edge point of a lobe pass.
#[derive(Clone, Copy, Default)]
struct LobeEdge {
    offset: f32,
    weight: f32,
    width: f32,
    /// Sum and count of the gradient magnitudes a sample or more outside
    /// the lobe, measured when the floor is not set from the noise.
    noise_sum: f32,
    noise_count: u32,
}

/// Lobe polish: centroid of the positive gradient lobe around the peak
/// (it ends where the gradient falls under `floor` of the peak), in a
/// window that follows the measured ramp width; a ramp wider than the
/// window (motion blur) is located at the crossing of the mid level
/// between the plateaus half a window either side.
fn lobe_polish(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    config: CornerRefinerConfig,
) -> Option<[PointF; 4]> {
    let mut min_side = f32::MAX;
    for k in 0..4 {
        min_side = min_side.min(distance(corners[k], corners[(k + 1) % 4]));
    }
    let cap = (LOBE_CAP_RATE * min_side).max(MIN_POLISH_RADIUS);
    let mut radius = ((POLISH_RATE * min_side).clamp(
        MIN_POLISH_RADIUS,
        config.polish_radius.max(MIN_POLISH_RADIUS),
    ) / PROFILE_STEP)
        .round()
        * PROFILE_STEP;
    let mut width = 0.0f32;
    let mid = LOBE_SAMPLES;
    let mut current = lobe_pass(
        plane,
        corners,
        radius,
        min_side,
        width,
        config,
        mid,
        LOBE_SPACING,
        None,
    )?;
    // The first pass that measures the noise (one with samples outside the
    // lobes) sets the later passes' lobe floor.
    let mut noise = current.2;
    for _ in 1..LOBE_PASSES {
        let w = current.1;
        width = w;
        let next = (1.25 * w).clamp(MIN_POLISH_RADIUS, cap);
        let next = (next / PROFILE_STEP).round() * PROFILE_STEP;
        let settled = (next - radius).abs() < 0.26;
        radius = next;
        match lobe_pass(
            plane,
            current.0,
            radius,
            min_side,
            width,
            config,
            mid,
            LOBE_SPACING,
            noise,
        ) {
            Some(n) => {
                noise = noise.or(n.2);
                current = n;
            }
            None => break,
        }
        if settled {
            break;
        }
    }
    match lobe_pass(
        plane,
        current.0,
        radius,
        min_side,
        current.1,
        config,
        FINAL_SAMPLES,
        1.0,
        noise,
    ) {
        Some(n) => Some(n.0),
        None => Some(current.0),
    }
}

#[allow(clippy::too_many_arguments)]
fn lobe_pass(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    radius: f32,
    min_side: f32,
    blur: f32,
    config: CornerRefinerConfig,
    max_samples: usize,
    spacing: f32,
    noise: Option<f32>,
) -> Option<([PointF; 4], f32, Option<f32>)> {
    let centre = PointF {
        x: (corners[0].x + corners[1].x + corners[2].x + corners[3].x) * 0.25,
        y: (corners[0].y + corners[1].y + corners[2].y + corners[3].y) * 0.25,
    };
    let radius = radius.min(((MAX_PROFILE - 1) as f32 * PROFILE_STEP) * 0.5);
    let mut lines = [Line {
        point: PointF::default(),
        dir: PointF::default(),
    }; 4];
    let mut points = [PointF::default(); MAX_SIDE_SAMPLES];
    let mut weights = [1.0f32; MAX_SIDE_SAMPLES];
    let mut buffers = LobeBuffers::new();
    let (mut width_sum, mut width_n) = (0.0f32, 0usize);
    let (mut noise_sum, mut noise_n) = (0.0f32, 0u32);
    let inv_spacing = 1.0 / spacing;
    for side in 0..4 {
        let (a, b) = (corners[side & 3], corners[(side + 1) & 3]);
        let length = distance(a, b);
        if length.is_nan() || length < MIN_SIDE_LENGTH {
            return None;
        }
        let inv_length = 1.0 / length;
        let dir = PointF {
            x: (b.x - a.x) * inv_length,
            y: (b.y - a.y) * inv_length,
        };
        let mut normal = PointF {
            x: -dir.y,
            y: dir.x,
        };
        let mid = PointF {
            x: (a.x + b.x) * 0.5,
            y: (a.y + b.y) * 0.5,
        };
        if (mid.x - centre.x) * normal.x + (mid.y - centre.y) * normal.y < 0.0 {
            normal = PointF {
                x: -normal.x,
                y: -normal.y,
            };
        }
        // Keep the blurred corner regions out: the side's ends lose a
        // ramp width (at least 5 % of the side).
        let margin = (blur * inv_length).clamp(0.05, 0.2);
        let span = 1.0 - 2.0 * margin;
        let samples =
            ((length * span * inv_spacing) as usize).clamp(8, max_samples.min(MAX_SIDE_SAMPLES));
        let step_t = span / samples as f32;
        let mut count = 0usize;
        let mut k = 0usize;
        while k < samples {
            let group = (samples - k).min(4);
            let mut centres = [PointF::default(); 4];
            for (i, centre) in centres.iter_mut().enumerate().take(group) {
                let t = margin + step_t * ((k + i) as f32 + 0.5);
                *centre = PointF {
                    x: (b.x - a.x) * t + a.x,
                    y: (b.y - a.y) * t + a.y,
                };
            }
            let edges = lobe_edges(
                plane,
                &centres[..group],
                normal,
                radius,
                min_side,
                config.min_step,
                noise,
                &mut buffers,
            );
            for (p, e) in centres.iter().zip(edges).take(group) {
                let Some(e) = e else { continue };
                points[count] = PointF {
                    x: normal.x * e.offset + p.x,
                    y: normal.y * e.offset + p.y,
                };
                weights[count] = e.weight;
                width_sum += e.width;
                width_n += 1;
                noise_sum += e.noise_sum;
                noise_n += e.noise_count;
                count += 1;
            }
            k += group;
        }
        if count < samples / 2 + 1 {
            return None;
        }
        let mut line = fit_line(&points[..count], &weights[..count]);
        let limit = 1.0 + 0.1 * radius;
        let mut kept = 0usize;
        for i in 0..count {
            let (dx, dy) = (points[i].x - line.point.x, points[i].y - line.point.y);
            if (dx * -line.dir.y + dy * line.dir.x).abs() <= limit {
                points[kept] = points[i];
                weights[kept] = weights[i];
                kept += 1;
            }
        }
        if kept < count && kept >= 3 && 2 * kept >= count {
            line = fit_line(&points[..kept], &weights[..kept]);
        }
        lines[side] = line;
    }
    let refined = intersect_four_sides(corners, lines, 2.0 * radius + 1.0)?;
    let width = if width_n > 0 {
        width_sum / width_n as f32
    } else {
        0.0
    };
    let measured = (noise.is_none() && noise_n > 0).then(|| noise_sum / noise_n as f32);
    Some((refined, width, measured))
}

/// Reused profile storage of a lobe pass.
struct LobeBuffers {
    scalar: [f32; 2 * MAX_PROFILE],
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    lanes: neon::Lanes,
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    x86_lanes: x86::Lanes,
}

impl LobeBuffers {
    fn new() -> Self {
        Self {
            scalar: [0.0; 2 * MAX_PROFILE],
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            lanes: [[0.0; 4]; 2 * MAX_PROFILE],
            #[cfg(all(feature = "x86", target_arch = "x86_64"))]
            x86_lanes: [[0.0; 4]; 2 * MAX_PROFILE],
        }
    }
}

/// [`lobe_edge`] for up to four profiles of one window; a full group runs
/// in NEON lanes where the build has them (bit for bit the scalar edges).
fn lobe_edges(
    plane: StridedLuma<'_>,
    centres: &[PointF],
    normal: PointF,
    radius: f32,
    min_side: f32,
    min_step: f32,
    noise: Option<f32>,
    buffers: &mut LobeBuffers,
) -> [Option<LobeEdge>; 4] {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if plane.is_plane_1bpp()
        && let Ok(four) = <&[PointF; 4]>::try_from(centres)
        && let Some(edges) = neon::lobe_edges(
            plane,
            four,
            normal,
            radius,
            min_side,
            min_step,
            noise,
            &mut buffers.lanes,
        )
    {
        return edges;
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if plane.is_plane_1bpp()
        && let Ok(four) = <&[PointF; 4]>::try_from(centres)
        && let Some(edges) = x86::lobe_edges(
            plane,
            four,
            normal,
            radius,
            min_side,
            min_step,
            noise,
            &mut buffers.x86_lanes,
        )
    {
        return edges;
    }
    let mut edges = [None; 4];
    for (edge, &p) in edges.iter_mut().zip(centres) {
        *edge = lobe_edge(
            plane,
            p,
            normal,
            radius,
            min_side,
            min_step,
            noise,
            &mut buffers.scalar,
        );
    }
    edges
}

fn lobe_edge(
    plane: StridedLuma<'_>,
    p: PointF,
    normal: PointF,
    radius: f32,
    min_side: f32,
    min_step: f32,
    noise: Option<f32>,
    buffer: &mut [f32; 2 * MAX_PROFILE],
) -> Option<LobeEdge> {
    const INV_LOBE_STEP: f32 = 1.0 / LOBE_STEP;
    let cell = min_side * 0.125;
    let n = ((2.0 * radius * INV_LOBE_STEP) as usize + 1).min(MAX_PROFILE);
    if n < 3 {
        return None;
    }
    let (values, grads) = buffer.split_at_mut(MAX_PROFILE);
    let values = &mut values[..n];
    let start = PointF {
        x: p.x - normal.x * radius,
        y: p.y - normal.y * radius,
    };
    let step = PointF {
        x: normal.x * LOBE_STEP,
        y: normal.y * LOBE_STEP,
    };
    let last = (n - 1) as f32;
    let end = (step.x * last + start.x, step.y * last + start.y);
    if plane.segment_is_interior((start.x, start.y), end) {
        plane.bilinear_interior_steps((start.x, start.y), (step.x, step.y), values);
    } else {
        for (j, value) in values.iter_mut().enumerate() {
            let s = j as f32;
            *value = plane.bilinear(step.x * s + start.x, step.y * s + start.y);
        }
    }
    let values = &*values;
    let len = n - 2;
    let grads = &mut grads[..len];
    for (g, w) in grads.iter_mut().zip(values.windows(3)) {
        *g = w[2] - w[0];
    }
    let mut best = 0usize;
    let mut peak = grads[0];
    for (g, &value) in grads.iter().enumerate().skip(1) {
        if value > peak {
            peak = value;
            best = g;
        }
    }
    if peak.is_nan() || peak < min_step {
        return None;
    }
    let floor = match noise {
        Some(noise) => (LOBE_NOISE_FLOOR * peak)
            .max(LOBE_NOISE_RATE * noise)
            .min(peak),
        None => LOBE_FLOOR * peak,
    };
    let lo = best
        - grads[..best]
            .iter()
            .rev()
            .take_while(|&&v| v > floor)
            .count();
    let hi = best + grads[best + 1..].iter().take_while(|&&v| v > floor).count();
    let (mut sum, mut moment) = (0.0f32, 0.0f32);
    // Weights less a share of the floor, so a gradient joining or leaving
    // the lobe as the edge moves enters with little weight.
    let soft = LOBE_SOFT * floor;
    for (g, &value) in grads.iter().enumerate().take(hi + 1).skip(lo) {
        let value = value - soft;
        sum += value;
        moment += value * (g + 1) as f32;
    }
    let mut c = moment / sum;
    let (mut noise_sum, mut noise_count) = (0.0f32, 0u32);
    if noise.is_none() {
        for (g, &value) in grads.iter().enumerate() {
            if g + 1 < lo || g > hi + 1 {
                noise_sum += value.abs();
                noise_count += 1;
            }
        }
    }
    let width = (hi - lo + 1) as f32 * LOBE_STEP;
    let truncated = lo == 0 || hi + 1 == len;
    if truncated && width > CROSSING_CELLS * cell {
        // Mid level of the plateaus half a cell either side of the
        // centroid; the crossing of that level nearest the centroid.
        let at = -radius + c * LOBE_STEP;
        let reach = 0.5 * cell;
        let light = plane.bilinear(p.x + normal.x * (at + reach), p.y + normal.y * (at + reach));
        let dark = plane.bilinear(p.x + normal.x * (at - reach), p.y + normal.y * (at - reach));
        let level = 0.5 * (light + dark);
        let mut found = None::<f32>;
        for (j, w) in values.windows(2).enumerate() {
            if w[0] < level && w[1] >= level {
                let x = j as f32 + (level - w[0]) / (w[1] - w[0]);
                if found.is_none_or(|f| (f - c).abs() > (x - c).abs()) {
                    found = Some(x);
                }
            }
        }
        if let Some(x) = found {
            c = x;
        }
    }
    Some(LobeEdge {
        offset: -radius + c * LOBE_STEP,
        weight: peak,
        width,
        noise_sum,
        noise_count,
    })
}

/// Projective map of the unit square onto `q` (corner 0 at (0, 0), then
/// (1, 0), (1, 1), (0, 1)), row-major with `h[8] = 1`.
fn unit_square_to_quad(q: [PointF; 4]) -> [f32; 9] {
    let (x0, y0, x1, y1) = (q[0].x, q[0].y, q[1].x, q[1].y);
    let (x2, y2, x3, y3) = (q[2].x, q[2].y, q[3].x, q[3].y);
    let (sx, sy) = (x0 - x1 + x2 - x3, y0 - y1 + y2 - y3);
    let (dx1, dx2, dy1, dy2) = (x1 - x2, x3 - x2, y1 - y2, y3 - y2);
    let den = dx1 * dy2 - dx2 * dy1;
    let (g, h) = if den.abs() > 1e-9 {
        let inv_den = 1.0 / den;
        (
            (sx * dy2 - dx2 * sy) * inv_den,
            (dx1 * sy - sx * dy1) * inv_den,
        )
    } else {
        (0.0, 0.0)
    };
    [
        x1 - x0 + g * x1,
        x3 - x0 + h * x3,
        x0,
        y1 - y0 + g * y1,
        y3 - y0 + h * y3,
        y0,
        g,
        h,
        1.0,
    ]
}

fn project(h: &[f32; 9], u: f32, v: f32) -> PointF {
    let w = h[6] * u + h[7] * v + h[8];
    PointF {
        x: (h[0] * u + h[1] * v + h[2]) / w,
        y: (h[3] * u + h[4] * v + h[5]) / w,
    }
}

/// Clipping correction. A clipped white (or black) level moves every edge
/// toward the clipped side by the same amount `delta`, so the black square
/// shrinks by `delta` per side while its one-cell border shrinks by
/// `2 delta`: from the border's measured width against the quad's cell,
/// `cell - width = 2 delta (1 - 1 / cells)`. Applied only when the quiet
/// zone or the border reads clipped and all four sides agree.
fn clip_correct(plane: StridedLuma<'_>, corners: [PointF; 4], cells: u8) -> Option<[PointF; 4]> {
    let n_cells = f32::from(cells);
    let inv_n_cells = 1.0 / n_cells;
    let h = unit_square_to_quad(corners);
    let unit = |side: usize, a: f32, t: f32| -> PointF {
        let (a, t) = (a * inv_n_cells, t * inv_n_cells);
        let (u, v) = match side {
            0 => (a, t),
            1 => (1.0 - t, a),
            2 => (1.0 - a, 1.0 - t),
            _ => (t, 1.0 - a),
        };
        project(&h, u, v)
    };
    let sample = |p: PointF| plane.bilinear(p.x, p.y);
    // Levels: the quiet zone and the border, a half cell either side of
    // the outline, at the middle of each side.
    let (mut light, mut dark) = (0.0f32, 0.0f32);
    let mid_a = 0.5 * n_cells;
    for side in 0..4 {
        light += sample(unit(side, mid_a, -0.5));
        dark += sample(unit(side, mid_a, 0.5));
    }
    let (light, dark) = (light * 0.25, dark * 0.25);
    if light < CLIP_LIGHT && dark > CLIP_DARK {
        return None;
    }
    let mut min_side_sq = f32::MAX;
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) & 3]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        min_side_sq = min_side_sq.min(dx * dx + dy * dy);
    }
    let side_len = min_side_sq.sqrt();
    let mid = 0.5 * (light + dark);
    let inv_clip_scale = -0.5 / (1.0 - inv_n_cells);
    const INV_PROFILE_STEP: f32 = 1.0 / PROFILE_STEP;
    let mut side_sum = [0.0f32; 4];
    let mut side_n = [0usize; 4];
    let mut buffer = [0.0f32; 2 * MAX_PROFILE];
    for side in 0..4 {
        for k in 0..3 * usize::from(cells.saturating_sub(2)) {
            let c = 1 + k / 3;
            if sample(unit(side, c as f32 + 0.5, 1.5)) < mid {
                continue;
            }
            let a = c as f32 + 0.25 * (1 + k % 3) as f32;
            // Both border edges with the refinement's own edge estimator,
            // on short profiles along the local inward direction.
            let (p0, p1) = (unit(side, a, 0.0), unit(side, a, 1.0));
            let cell = distance(p0, p1);
            let inv_cell = 1.0 / cell;
            let inward = PointF {
                x: (p1.x - p0.x) * inv_cell,
                y: (p1.y - p0.y) * inv_cell,
            };
            let outward = PointF {
                x: -inward.x,
                y: -inward.y,
            };
            let steps = (0.4 * cell).clamp(MIN_POLISH_RADIUS, 3.0) * INV_PROFILE_STEP;
            let steps_i = steps as i32;
            let radius = (steps_i + i32::from(steps - steps_i as f32 >= 0.5)) as f32 * PROFILE_STEP;
            let (Some(outer), Some(inner)) = (
                lobe_edge(plane, p0, outward, radius, side_len, 4.0, None, &mut buffer),
                lobe_edge(plane, p1, inward, radius, side_len, 4.0, None, &mut buffer),
            ) else {
                continue;
            };
            let d = (outer.offset + inner.offset) * inv_clip_scale;
            side_sum[side] += d;
            side_n[side] += 1;
        }
    }
    let total: usize = side_n.iter().sum();
    if total < 4 {
        return None;
    }
    let delta = side_sum.iter().sum::<f32>() / total as f32;
    for side in 0..4 {
        if side_n[side] >= CLIP_SIDE_SAMPLES
            && (side_sum[side] / side_n[side] as f32 - delta).abs()
                > CLIP_SIDE_SLACK + 0.25 * delta.abs()
        {
            return None;
        }
    }
    if delta.abs() < 0.02 || delta.abs() > 1.5 {
        return None;
    }
    Some(grow_quad(corners, delta))
}

/// A quiet zone at or over this level, or a border at or under the dark
/// one, reads clipped.
const CLIP_LIGHT: f32 = 250.0;
const CLIP_DARK: f32 = 5.0;
/// A side with this many border-width samples must agree with the mean
/// shift within `CLIP_SIDE_SLACK` px plus a quarter of the shift.
const CLIP_SIDE_SAMPLES: usize = 4;
const CLIP_SIDE_SLACK: f32 = 0.1;
/// A gradient lobe ends where the gradient falls under this share of its
/// peak; the centroid weighs each gradient by its excess over
/// `LOBE_SOFT` of that floor. Once a quad's first lobe pass has measured
/// its noise (the mean gradient magnitude a sample or more outside the
/// lobes), the floor is `LOBE_NOISE_RATE` times that noise, at least
/// `LOBE_NOISE_FLOOR` of the peak: a clean edge keeps more of its lobe's
/// tails, whose loss biases the centroid with the pixel phase, while a
/// noisy one keeps its noise out.
const LOBE_FLOOR: f32 = 0.05;
const LOBE_SOFT: f32 = 0.5;
const LOBE_NOISE_FLOOR: f32 = 0.025;
const LOBE_NOISE_RATE: f32 = 2.0;
/// A lobe wider than this many cells that runs past its window is located
/// at the mid-level crossing instead.
const CROSSING_CELLS: f32 = 0.6;
/// Sample step along a lobe profile, px.
const LOBE_STEP: f32 = 1.0;
/// The lobe polish: first window [`POLISH_RATE`] of the side, up to
/// `LOBE_PASSES` passes of `LOBE_SAMPLES` profiles `LOBE_SPACING` px apart in
/// a window following the ramp (at most `LOBE_CAP_RATE` of the side), then
/// one pass of up to `FINAL_SAMPLES` profiles a pixel apart.
const LOBE_CAP_RATE: f32 = 0.05;
const LOBE_PASSES: usize = 3;
const LOBE_SAMPLES: usize = 8;
const LOBE_SPACING: f32 = 1.5;
const FINAL_SAMPLES: usize = 64;

/// Moves every side of the convex quad outward by `d` pixels.
#[cold]
#[inline(never)]
fn grow_quad(q: [PointF; 4], d: f32) -> [PointF; 4] {
    crate::subpixel_quads::offset_outline(q, d)
}

#[cfg(test)]
mod principal_dir_tests {
    use super::principal_unit_dir;

    #[test]
    fn closed_form_principal_dir_matches_trig_reference() {
        let mut seed = 0x1234_5678_9abc_def0u64;
        let mut next_f32 = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((seed >> 40) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0
        };
        let cases: &[(f32, f32, f32)] = &[
            (10.0, 0.0, 2.0),
            (2.0, 0.0, 10.0),
            (5.0, 0.0, 5.0),
            (5.0, 3.0, 5.0),
            (5.0, -3.0, 5.0),
            (1e12, 5e11, 2e11),
            (1e-12, -3e-13, 4e-12),
        ];
        for &(sxx, sxy, syy) in cases {
            let got = principal_unit_dir(sxx, sxy, syy);
            let norm = (got.x * got.x + got.y * got.y).sqrt();
            assert!((norm - 1.0).abs() < 1e-6, "non-unit {got:?}");
            if (sxx - syy).abs() > 0.0 || sxy.abs() > 0.0 {
                let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
                let (sin, cos) = angle.sin_cos();
                let dot = (got.x * cos + got.y * sin).abs();
                assert!(
                    dot > 1.0 - 1e-6,
                    "mismatch for ({sxx}, {sxy}, {syy}): {got:?} vs ({cos}, {sin})"
                );
            }
        }
        for _ in 0..2000 {
            let ax = next_f32() * 100.0;
            let ay = next_f32() * 100.0;
            let bx = next_f32() * 50.0;
            let by = next_f32() * 50.0;
            let sxx = ax * ax + bx * bx;
            let sxy = ax * ay + bx * by;
            let syy = ay * ay + by * by;
            let got = principal_unit_dir(sxx, sxy, syy);
            let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
            let (sin, cos) = angle.sin_cos();
            let dot = (got.x * cos + got.y * sin).abs();
            assert!(
                dot > 1.0 - 1e-5,
                "random mismatch: {got:?} vs ({cos}, {sin})"
            );
        }
    }

    #[test]
    fn fit_wide_side_robust_defeats_high_leverage_end_outliers_and_rejects_corrupted_sides() {
        use super::{PointF, fit_wide_side_robust};
        // 8 samples along y = 100.0, with 3 high-leverage samples on the right
        // end jumped +18 px onto an interior cell: consensus line must recover
        // y = 100.0 with < 0.05 deg tilt and < 0.1 px offset!
        let pts_3_outliers = [
            PointF { x: 100.0, y: 100.1 },
            PointF { x: 130.0, y: 99.9 },
            PointF { x: 160.0, y: 100.0 },
            PointF { x: 190.0, y: 100.2 },
            PointF { x: 220.0, y: 99.8 },
            PointF { x: 250.0, y: 118.0 },
            PointF { x: 280.0, y: 120.5 },
            PointF { x: 310.0, y: 115.0 },
        ];
        let peaks = [120.0f32; 8];
        let line = fit_wide_side_robust(&pts_3_outliers, &peaks, 5)
            .expect("5 collinear inliers out of 8 must succeed");
        assert!(
            (line.point.y - 100.0).abs() < 0.25,
            "corrupted y={}",
            line.point.y
        );
        assert!(line.dir.y.abs() < 0.01, "corrupted tilt dir={:?}", line.dir);

        // Weak sensor-noise spikes (< 25% of max_peak) must be dropped even if
        // they form a fake cluster.
        let pts_weak = [
            PointF { x: 100.0, y: 100.0 },
            PointF { x: 130.0, y: 100.0 },
            PointF { x: 160.0, y: 100.0 },
            PointF { x: 190.0, y: 100.0 },
            PointF { x: 220.0, y: 106.0 },
            PointF { x: 250.0, y: 106.0 },
            PointF { x: 280.0, y: 106.0 },
            PointF { x: 310.0, y: 106.0 },
        ];
        let mixed_peaks = [140.0, 135.0, 145.0, 138.0, 14.0, 15.0, 13.0, 14.0];
        assert!(
            fit_wide_side_robust(&pts_weak, &mixed_peaks, 5).is_none(),
            "only 4 strong points < needed=5 must reject"
        );

        // Scattered noisy samples with no 5-point line within 1.5 px must return None.
        let pts_corrupted = [
            PointF { x: 100.0, y: 100.0 },
            PointF { x: 130.0, y: 104.5 },
            PointF { x: 160.0, y: 95.0 },
            PointF { x: 190.0, y: 108.0 },
            PointF { x: 220.0, y: 92.5 },
            PointF { x: 250.0, y: 106.0 },
            PointF { x: 280.0, y: 96.0 },
            PointF { x: 310.0, y: 103.0 },
        ];
        assert!(
            fit_wide_side_robust(&pts_corrupted, &peaks, 5).is_none(),
            "scattered noise side must be rejected"
        );
    }
}
