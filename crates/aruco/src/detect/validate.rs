//! Marker validation: geometric, error-correction and photometric gates on
//! decoded markers, as a public stage and as the decoder's built-in check.
//!
//! The gates follow OpenCV's ArUco detector, whose defaults they mirror:
//!
//! | Gate | OpenCV parameter (default) | Here |
//! |---|---|---|
//! | Convex quad | `isContourConvex` | `require_convex` |
//! | Perimeter | `minMarkerPerimeterRate` (0.03) | `min_perimeter_permille` (38): 48 px of perimeter at 1280 wide, a 12 px side; OpenCV's 0.03 would be 38 px of perimeter |
//! | Corner spacing | `minCornerDistanceRate` (0.05) | `min_corner_distance_permille` (50) |
//! | Frame margin | `minDistanceToBorder` (3) | `min_distance_to_border` (3); a corner this close to the edge makes a border candidate, judged by its grid with off-frame cells unknown |
//! | Corrections | `errorCorrectionRate` (0.6) | `error_correction_percent` (60) |
//! | Dark border | `maxErroneousBitsInBorderRate` (0.35) | `max_border_error_percent` (35) |
//! | Cell contrast | `minOtsuStdDev` (5.0) | `min_contrast` (20, between class means) |
//!
//! and add one check of their own: at the midpoint between the means of the
//! cells the decoded code expects bright and dark, the payload must still
//! read as the code within the allowed corrections, so a threshold sweep
//! cannot cherry-pick a reading of background texture.

use super::decode_quad::grid::{
    CellPlacement, GridSource, MAX_GRID_CELLS, POINT_SAMPLE_MAX_CELL_PX, cell_pitch_lt,
    is_border_cell, key_bit_for_index, off_frame_cells, projective_weights, quad_corners_f32,
    sample_full_grid_mean3x3_at, sample_full_grid_point_at,
};
use crate::dictionary::packed_marker_bytes;
use crate::{
    ArucoDetection2d, ArucoDetections, ArucoDictionary, ArucoQuad, EidosResult, PointF,
    RefinedCorners, RefinedQuad,
};
use eidos_core::FrameRef;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Thresholds of the marker validation gates; see the module table for the
/// OpenCV parameter each one mirrors. Rates are integers (per mille or
/// percent) so the config stays `Eq` and `Hash`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, eidos_core::OpParams)]
pub struct MarkerValidationConfig {
    /// Reject quads that are not strictly convex.
    #[param(default = true)]
    pub require_convex: bool,
    /// Smallest quad perimeter, in per mille of the frame's larger
    /// dimension; 0 turns the gate off.
    #[param(default = 38, range(0, 4000), unit = "‰")]
    pub min_perimeter_permille: u16,
    /// Smallest distance between neighbouring corners, in per mille of the
    /// perimeter; 0 turns the gate off.
    #[param(default = 50, range(0, 250), unit = "‰")]
    pub min_corner_distance_permille: u16,
    /// A corner this close to the frame edge, in pixels, or beyond it,
    /// makes the quad a border candidate: judged by its grid, with the cells
    /// off the frame unknown rather than rejected.
    #[param(default = 3, range(0, 1000), unit = "px")]
    pub min_distance_to_border: u16,
    /// Corrected bits allowed, in percent of the dictionary's
    /// `max_correction_bits`, rounded down: 60 % allows no correction on
    /// 4x4_50 (1 bit), the weakest code space, and 3 of 6 bits on 6x6_50.
    #[param(default = 60, range(0, 100))]
    pub error_correction_percent: u8,
    /// Largest share of border cells, in percent, that may read bright.
    #[param(default = 35, range(0, 100), unit = "%")]
    pub max_border_error_percent: u8,
    /// Smallest luma difference between the mean of the cells the code
    /// expects bright and the mean of those it expects dark (border
    /// included).
    #[param(default = 20)]
    pub min_contrast: u8,
}

impl MarkerValidationConfig {
    /// OpenCV-equivalent defaults (see the module table).
    pub const DEFAULT: Self = Self {
        require_convex: true,
        min_perimeter_permille: 38,
        min_corner_distance_permille: 50,
        min_distance_to_border: 3,
        error_correction_percent: 60,
        max_border_error_percent: 35,
        min_contrast: 20,
    };
}

impl Default for MarkerValidationConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Why a decoded marker failed validation, in gate order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MarkerRejectReason {
    NotConvex,
    PerimeterTooSmall,
    CornersTooClose,
    /// A border candidate has more grid cells off the frame than
    /// `MAX_OFF_FRAME_PERCENT` allows.
    TooManyOffFrameCells,
    /// More corrected bits than `error_correction_percent` allows.
    TooManyCorrections,
    /// The id or rotation is not in the dictionary.
    UnknownMarker,
    LowContrast,
    BorderNotDark,
    /// At its own class midpoint the payload disagrees with the code in
    /// more cells than corrections allow.
    PayloadMismatch,
}

/// A detection that failed validation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RejectedMarker {
    /// Index of the detection in the validator's input.
    pub index: usize,
    pub detection: ArucoDetection2d,
    pub reason: MarkerRejectReason,
}

/// Output of [`MarkerValidator`]: the detections that passed, in input
/// order, and the ones that did not with their reasons.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ValidatedDetections {
    pub kept: ArucoDetections,
    pub rejected: Vec<RejectedMarker>,
}

pub struct MarkerValidateArgs<'a> {
    /// The frame the detections were decoded on (any luma source; one-byte
    /// luma planes are read in place).
    pub frame: FrameRef<'a>,
    pub detections: &'a ArucoDetections,
}

/// Input of [`MarkerValidator::apply_subpixel_into`]: detections with their
/// sub-pixel corners, `corners.items[k]` for `detections.items[k]`, as a
/// decoder's `apply_subpixel_into` writes them.
pub struct MarkerValidateSubpixelArgs<'a> {
    pub frame: FrameRef<'a>,
    pub detections: &'a ArucoDetections,
    pub corners: &'a RefinedCorners,
}

#[derive(Default)]
struct ValidateBandWorker {
    verdicts: Vec<(usize, Result<(), MarkerRejectReason>)>,
    active: bool,
}

/// Validation as a separate stage, for detections from any decoder. It
/// samples each detection's full bit grid (border ring and payload) as 3x3
/// means, exactly as `QuadDetectionDecoder` does when its own validation is
/// on; chain it after a decoder whose validation is off. No heap allocation
/// once the outputs have grown.
pub struct MarkerValidator {
    dictionary: &'static ArucoDictionary,
    config: MarkerValidationConfig,
    border_bits: u8,
    band_workers: Vec<eidos_core::sync::Mutex<ValidateBandWorker>>,
}

impl MarkerValidator {
    /// Validator for markers of `dictionary` with a one-cell border.
    pub fn new(dictionary: &'static ArucoDictionary, config: MarkerValidationConfig) -> Self {
        Self {
            dictionary,
            config,
            border_bits: 1,
            band_workers: Vec::new(),
        }
    }

    pub fn config(&self) -> MarkerValidationConfig {
        self.config
    }

    pub fn apply_into(
        &mut self,
        args: MarkerValidateArgs<'_>,
        out: &mut ValidatedDetections,
    ) -> EidosResult<()> {
        out.kept.items.clear();
        out.rejected.clear();
        out.kept.items.reserve(args.detections.items.len());
        out.rejected.reserve(args.detections.items.len());
        let descriptor = args.frame.descriptor();
        let frame_size = (descriptor.width, descriptor.height);
        let source = GridSource::from_frame(args.frame)?;
        let mut grid = [0u8; MAX_GRID_CELLS];
        for (index, detection) in args.detections.items.iter().enumerate() {
            let verdict = validate_with_perspective_retry(
                self.dictionary,
                self.config,
                self.border_bits,
                &source,
                frame_size,
                detection,
                quad_corners_f32(&detection.quad),
                &mut grid,
            )?;
            match verdict {
                Ok(()) => out.kept.items.push(*detection),
                Err(reason) => out.rejected.push(RejectedMarker {
                    index,
                    detection: *detection,
                    reason,
                }),
            }
        }
        Ok(())
    }

    /// [`Self::apply_into`] sampling each detection's grid at its sub-pixel
    /// corners; the geometric gates read the detection's (rounded) quad.
    /// `kept_corners.items[k]` are the corners of `out.kept.items[k]`. Of
    /// two kept detections of one tag (same id, centres within half a side)
    /// only the one with fewer corrected bits stays (the first on a tie):
    /// two candidate quads of one tag can both decode, its outline twice or,
    /// on a blurred tag, its outline and a smaller inner one, whose corners
    /// are off by a fraction of the tag. No heap allocation once the outputs
    /// have grown.
    pub fn apply_subpixel_into(
        &mut self,
        args: MarkerValidateSubpixelArgs<'_>,
        out: &mut ValidatedDetections,
        kept_corners: &mut RefinedCorners,
    ) -> EidosResult<()> {
        if args.corners.items.len() != args.detections.items.len() {
            return Err(eidos_core::EidosError::InvalidFrameDescriptor {
                reason: "subpixel validation needs one corner set per detection",
            });
        }
        out.kept.items.clear();
        out.rejected.clear();
        kept_corners.items.clear();
        out.kept.items.reserve(args.detections.items.len());
        out.rejected.reserve(args.detections.items.len());
        kept_corners.items.reserve(args.detections.items.len());
        let descriptor = args.frame.descriptor();
        let frame_size = (descriptor.width, descriptor.height);
        let source = GridSource::from_frame(args.frame)?;
        let mut grid = [0u8; MAX_GRID_CELLS];
        for (index, (detection, corners)) in args
            .detections
            .items
            .iter()
            .zip(&args.corners.items)
            .enumerate()
        {
            let verdict = validate_with_perspective_retry(
                self.dictionary,
                self.config,
                self.border_bits,
                &source,
                frame_size,
                detection,
                corners.corners,
                &mut grid,
            )?;
            match verdict {
                Ok(()) => {
                    out.kept.items.push(*detection);
                    kept_corners.items.push(*corners);
                }
                Err(reason) => out.rejected.push(RejectedMarker {
                    index,
                    detection: *detection,
                    reason,
                }),
            }
        }
        drop_repeated_tags(&mut out.kept.items, &mut kept_corners.items);
        drop_nested_reads(&mut out.kept.items, &mut kept_corners.items);
        Ok(())
    }

    /// Parallel [`Self::apply_subpixel_into`]: dispatches per-marker grid
    /// sampling and validation across `exec` when there are multiple markers,
    /// reassembling kept and rejected markers in exact input order before
    /// deduplication for bit-for-bit determinism with serial.
    pub fn apply_subpixel_into_with_executor(
        &mut self,
        args: MarkerValidateSubpixelArgs<'_>,
        out: &mut ValidatedDetections,
        kept_corners: &mut RefinedCorners,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let len = args.detections.items.len();
        if exec.worker_count() <= 1 || len <= 1 {
            return self.apply_subpixel_into(args, out, kept_corners);
        }
        if args.corners.items.len() != len {
            return Err(eidos_core::EidosError::InvalidFrameDescriptor {
                reason: "subpixel validation needs one corner set per detection",
            });
        }
        out.kept.items.clear();
        out.rejected.clear();
        kept_corners.items.clear();
        out.kept.items.reserve(len);
        out.rejected.reserve(len);
        kept_corners.items.reserve(len);
        let descriptor = args.frame.descriptor();
        let frame_size = (descriptor.width, descriptor.height);
        let dictionary = self.dictionary;
        let config = self.config;
        let border_bits = self.border_bits;
        let source = GridSource::from_frame(args.frame)?;
        let dets = &args.detections.items;
        let cors = &args.corners.items;
        let needed_workers = exec.worker_count();
        if self.band_workers.len() < needed_workers {
            self.band_workers.resize_with(needed_workers, || {
                eidos_core::sync::Mutex::new(ValidateBandWorker::default())
            });
        }
        for slot in &mut self.band_workers {
            let w = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            w.active = false;
            w.verdicts.clear();
        }
        let workers_ref = &self.band_workers;
        let overflow = eidos_core::sync::Mutex::new(Vec::<(
            usize,
            Vec<(usize, Result<(), MarkerRejectReason>)>,
        )>::new());
        let first_err = eidos_core::sync::Mutex::new(None::<eidos_core::EidosError>);

        exec.run_bands(len, |band_idx, range| {
            let mut grid = [0u8; MAX_GRID_CELLS];
            if let Some(slot) = workers_ref.get(band_idx) {
                let mut w = match slot.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                for index in range {
                    match validate_with_perspective_retry(
                        dictionary,
                        config,
                        border_bits,
                        &source,
                        frame_size,
                        &dets[index],
                        cors[index].corners,
                        &mut grid,
                    ) {
                        Ok(verdict) => w.verdicts.push((index, verdict)),
                        Err(err) => {
                            let mut g = match first_err.lock() {
                                Ok(g) => g,
                                Err(p) => p.into_inner(),
                            };
                            if g.is_none() {
                                *g = Some(err);
                            }
                            return;
                        }
                    }
                }
                w.active = true;
            } else {
                let mut local = Vec::with_capacity(range.len());
                for index in range {
                    match validate_with_perspective_retry(
                        dictionary,
                        config,
                        border_bits,
                        &source,
                        frame_size,
                        &dets[index],
                        cors[index].corners,
                        &mut grid,
                    ) {
                        Ok(verdict) => local.push((index, verdict)),
                        Err(err) => {
                            let mut g = match first_err.lock() {
                                Ok(g) => g,
                                Err(p) => p.into_inner(),
                            };
                            if g.is_none() {
                                *g = Some(err);
                            }
                            return;
                        }
                    }
                }
                let mut guard = match overflow.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                guard.push((band_idx, local));
            }
        });

        if let Some(err) = match first_err.into_inner() {
            Ok(e) => e,
            Err(p) => p.into_inner(),
        } {
            return Err(err);
        }
        let mut emit = |items: &[(usize, Result<(), MarkerRejectReason>)]| {
            for &(index, verdict) in items {
                match verdict {
                    Ok(()) => {
                        out.kept.items.push(dets[index]);
                        kept_corners.items.push(cors[index]);
                    }
                    Err(reason) => out.rejected.push(RejectedMarker {
                        index,
                        detection: dets[index],
                        reason,
                    }),
                }
            }
        };
        for slot in &mut self.band_workers {
            let w = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            if w.active {
                emit(&w.verdicts);
            }
        }
        let mut extra = match overflow.into_inner() {
            Ok(v) => v,
            Err(p) => p.into_inner(),
        };
        if !extra.is_empty() {
            extra.sort_unstable_by_key(|(idx, _)| *idx);
            for (_, items) in extra {
                emit(&items);
            }
        }
        drop_repeated_tags(&mut out.kept.items, &mut kept_corners.items);
        drop_nested_reads(&mut out.kept.items, &mut kept_corners.items);
        Ok(())
    }
}

/// Drops the second of two detections of one tag (same id, centres within
/// half a side), keeping the copy with fewer corrected bits (the first on a
/// tie) in the first one's place; `corners[k]` belong to `kept[k]`. No
/// allocation.
fn drop_repeated_tags(kept: &mut Vec<ArucoDetection2d>, corners: &mut Vec<RefinedQuad>) {
    fn centre(c: &[PointF; 4]) -> (f32, f32) {
        (
            c.iter().map(|p| p.x).sum::<f32>() * 0.25,
            c.iter().map(|p| p.y).sum::<f32>() * 0.25,
        )
    }
    fn side(c: &[PointF; 4]) -> f32 {
        (0..4)
            .map(|k| {
                let (a, b) = (c[k], c[(k + 1) % 4]);
                ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
            })
            .sum::<f32>()
            * 0.25
    }
    let mut k = 1;
    while k < kept.len().min(corners.len()) {
        let id_k = kept[k].id;
        let mut cached: Option<((f32, f32), f32)> = None;
        let twin = (0..k).find(|&j| {
            if kept[j].id != id_k {
                return false;
            }
            let (c, s) = *cached
                .get_or_insert_with(|| (centre(&corners[k].corners), side(&corners[k].corners)));
            let o = centre(&corners[j].corners);
            let reach = 0.5 * s.max(side(&corners[j].corners));
            let dx = o.0 - c.0;
            let dy = o.1 - c.1;
            dx * dx + dy * dy < reach * reach
        });
        match twin {
            Some(j) => {
                if kept[k].hamming_distance < kept[j].hamming_distance {
                    kept[j] = kept[k];
                    corners[j] = corners[k];
                }
                kept.remove(k);
                corners.remove(k);
            }
            None => k += 1,
        }
    }
}

/// Whether `inner` (at `inner_corners`) is a reading of a marker's own cells
/// inside `outer`: its centre lies inside `outer`'s quad, its side is
/// between [`NESTED_MIN_SIDE_RATIO`] and [`NESTED_SIDE_RATIO`] of `outer`'s,
/// and `outer` needed fewer corrections. A quad inside a marker and smaller
/// than its outline frames a dark payload region (one cell or more) like a
/// border, and the code read there is noise; two outlines of one marker
/// differ in side by far less, and a whole marker a few cells wide inside a
/// much larger quad is not one of its cells. No allocation.
pub fn is_nested_read(
    inner: &ArucoDetection2d,
    inner_corners: &[PointF; 4],
    outer: &ArucoDetection2d,
    outer_corners: &[PointF; 4],
) -> bool {
    if outer.hamming_distance >= inner.hamming_distance {
        return false;
    }
    let x = inner_corners.iter().map(|p| p.x).sum::<f32>() * 0.25;
    let y = inner_corners.iter().map(|p| p.y).sum::<f32>() * 0.25;
    let mut sign = 0.0f32;
    for k in 0..4 {
        let (a, b) = (outer_corners[k], outer_corners[(k + 1) & 3]);
        let cross = (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x);
        if cross != 0.0 {
            if sign != 0.0 && (cross > 0.0) != (sign > 0.0) {
                return false;
            }
            sign = cross;
        }
    }
    fn side(c: &[PointF; 4]) -> f32 {
        (0..4)
            .map(|k| {
                let (a, b) = (c[k], c[(k + 1) & 3]);
                let dx = a.x - b.x;
                let dy = a.y - b.y;
                (dx * dx + dy * dy).sqrt()
            })
            .sum::<f32>()
            * 0.25
    }
    let (outer_side, inner_side) = (side(outer_corners), side(inner_corners));
    !(outer_side * NESTED_SIDE_RATIO <= inner_side
        || outer_side * NESTED_MIN_SIDE_RATIO > inner_side)
}

/// Largest side, as a share of the enclosing detection's side, of a quad
/// [`is_nested_read`] takes for a reading inside a marker: smaller by more
/// than an eighth (a 6x6 code's sub-square is at most 7/8 of its 8-cell
/// grid).
pub const NESTED_SIDE_RATIO: f32 = 0.875;

/// Smallest side, as a share of the enclosing detection's side, of a quad
/// [`is_nested_read`] takes for a reading inside a marker: one cell of an
/// 8-cell grid.
pub const NESTED_MIN_SIDE_RATIO: f32 = 0.125;

/// Drops every detection [`is_nested_read`] finds inside another kept one;
/// `corners[k]` belong to `kept[k]`. No allocation.
fn drop_nested_reads(kept: &mut Vec<ArucoDetection2d>, corners: &mut Vec<RefinedQuad>) {
    let mut k = 0;
    while k < kept.len().min(corners.len()) {
        let nested = (0..kept.len().min(corners.len())).any(|j| {
            j != k && is_nested_read(&kept[k], &corners[k].corners, &kept[j], &corners[j].corners)
        });
        if nested {
            kept.remove(k);
            corners.remove(k);
        } else {
            k += 1;
        }
    }
}

/// Drops repeated tags and nested reads while keeping parallel `indices` in
/// exact lockstep with `kept` and `corners`. Zero heap allocation; precomputes
/// per-quad centres/sides on stack for up to 64 tags and compacts in one O(N)
/// pass to avoid `O(N^2)` `sqrtf` and `Vec::remove` overhead on dense boards.
pub(crate) fn drop_repeated_and_nested_indexed(
    kept: &mut Vec<ArucoDetection2d>,
    corners: &mut Vec<RefinedQuad>,
    indices: &mut Vec<usize>,
) {
    #[derive(Clone, Copy, Default)]
    struct QuadMeta {
        cx: f32,
        cy: f32,
        side: f32,
        min_x: f32,
        max_x: f32,
        min_y: f32,
        max_y: f32,
    }
    #[inline(always)]
    fn compute_meta(c: &[PointF; 4]) -> QuadMeta {
        let cx = (c[0].x + c[1].x + c[2].x + c[3].x) * 0.25;
        let cy = (c[0].y + c[1].y + c[2].y + c[3].y) * 0.25;
        let mut s = 0.0f32;
        for k in 0..4 {
            let (a, b) = (c[k], c[(k + 1) & 3]);
            let dx = a.x - b.x;
            let dy = a.y - b.y;
            s += (dx * dx + dy * dy).sqrt();
        }
        let min_x = c[0].x.min(c[1].x).min(c[2].x).min(c[3].x);
        let max_x = c[0].x.max(c[1].x).max(c[2].x).max(c[3].x);
        let min_y = c[0].y.min(c[1].y).min(c[2].y).min(c[3].y);
        let max_y = c[0].y.max(c[1].y).max(c[2].y).max(c[3].y);
        QuadMeta {
            cx,
            cy,
            side: s * 0.25,
            min_x,
            max_x,
            min_y,
            max_y,
        }
    }

    let n = kept.len().min(corners.len()).min(indices.len());
    if n <= 1 {
        return;
    }

    // Fast zero-alloc stack path for up to 64 concurrent tags (covers dense boards).
    const STACK_CAP: usize = 64;
    if n <= STACK_CAP {
        let mut meta = [QuadMeta::default(); STACK_CAP];
        let mut alive = [true; STACK_CAP];
        for i in 0..n {
            meta[i] = compute_meta(&corners[i].corners);
        }

        // Pass 1: drop same-ID near-duplicates, keeping the lower Hamming distance.
        for k in 1..n {
            let id_k = kept[k].id;
            let mk = meta[k];
            let mut twin = None;
            for j in 0..k {
                if !alive[j] || kept[j].id != id_k {
                    continue;
                }
                let mj = meta[j];
                let reach = 0.5 * mk.side.max(mj.side);
                let dx = mj.cx - mk.cx;
                let dy = mj.cy - mk.cy;
                if dx * dx + dy * dy < reach * reach {
                    twin = Some(j);
                    break;
                }
            }
            if let Some(j) = twin {
                if kept[k].hamming_distance < kept[j].hamming_distance {
                    kept[j] = kept[k];
                    corners[j] = corners[k];
                    indices[j] = indices[k];
                    meta[j] = mk;
                }
                alive[k] = false;
            }
        }

        // Pass 2: skip `is_nested_read` completely when all surviving tags share
        // the same Hamming distance (always true on clean 0-Hamming frames!).
        let mut first_ham = None;
        let mut has_ham_diff = false;
        for i in 0..n {
            if !alive[i] {
                continue;
            }
            let h = kept[i].hamming_distance;
            match first_ham {
                None => first_ham = Some(h),
                Some(fh) if fh != h => {
                    has_ham_diff = true;
                    break;
                }
                _ => {}
            }
        }
        if has_ham_diff {
            for k in 0..n {
                if !alive[k] {
                    continue;
                }
                let mk = meta[k];
                let hk = kept[k].hamming_distance;
                for j in 0..n {
                    if j == k || !alive[j] || hk <= kept[j].hamming_distance {
                        continue;
                    }
                    let mj = meta[j];
                    if mk.cx < mj.min_x
                        || mk.cx > mj.max_x
                        || mk.cy < mj.min_y
                        || mk.cy > mj.max_y
                        || mk.side >= mj.side * 0.75
                    {
                        continue;
                    }
                    if is_nested_read(&kept[k], &corners[k].corners, &kept[j], &corners[j].corners)
                    {
                        alive[k] = false;
                        break;
                    }
                }
            }
        }

        // Single O(N) in-place compaction.
        let mut write = 0usize;
        for read in 0..n {
            if alive[read] {
                if write != read {
                    kept[write] = kept[read];
                    corners[write] = corners[read];
                    indices[write] = indices[read];
                }
                write += 1;
            }
        }
        if write < n {
            let tail = kept.len() - n;
            if tail == 0 {
                kept.truncate(write);
            } else {
                kept.drain(write..n);
            }
            let ctail = corners.len() - n;
            if ctail == 0 {
                corners.truncate(write);
            } else {
                corners.drain(write..n);
            }
            let itail = indices.len() - n;
            if itail == 0 {
                indices.truncate(write);
            } else {
                indices.drain(write..n);
            }
        }
        return;
    }

    let mut k = 1;
    while k < kept.len().min(corners.len()).min(indices.len()) {
        let mk = compute_meta(&corners[k].corners);
        let id_k = kept[k].id;
        let twin = (0..k).find(|&j| {
            if kept[j].id != id_k {
                return false;
            }
            let mj = compute_meta(&corners[j].corners);
            let reach = 0.5 * mk.side.max(mj.side);
            let dx = mj.cx - mk.cx;
            let dy = mj.cy - mk.cy;
            dx * dx + dy * dy < reach * reach
        });
        match twin {
            Some(j) => {
                if kept[k].hamming_distance < kept[j].hamming_distance {
                    kept[j] = kept[k];
                    corners[j] = corners[k];
                    indices[j] = indices[k];
                }
                kept.remove(k);
                corners.remove(k);
                indices.remove(k);
            }
            None => k += 1,
        }
    }
    let mut k = 0;
    while k < kept.len().min(corners.len()).min(indices.len()) {
        let n = kept.len().min(corners.len()).min(indices.len());
        let nested = (0..n).any(|j| {
            j != k && is_nested_read(&kept[k], &corners[k].corners, &kept[j], &corners[j].corners)
        });
        if nested {
            kept.remove(k);
            corners.remove(k);
            indices.remove(k);
        } else {
            k += 1;
        }
    }
}

/// [`validate_marker`] on the bilinear grid, and when that fails on a quad
/// with a perspective, again with the cells placed by the view's
/// perspective (see [`CellPlacement`]).
#[allow(clippy::too_many_arguments)]
fn validate_with_perspective_retry(
    dictionary: &ArucoDictionary,
    config: MarkerValidationConfig,
    border_bits: u8,
    source: &GridSource<'_>,
    frame_size: (u32, u32),
    detection: &ArucoDetection2d,
    corners: [PointF; 4],
    grid: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<Result<(), MarkerRejectReason>> {
    let verdict = validate_marker(
        dictionary,
        config,
        border_bits,
        source,
        frame_size,
        detection,
        corners,
        CellPlacement::Bilinear,
        grid,
        0,
    )?;
    if verdict.is_ok() || projective_weights(corners).is_none() {
        return Ok(verdict);
    }
    // A detection both readings reject keeps the bilinear reading's reason.
    let retry = validate_marker(
        dictionary,
        config,
        border_bits,
        source,
        frame_size,
        detection,
        corners,
        CellPlacement::Perspective,
        grid,
        0,
    )?;
    Ok(if retry.is_ok() { retry } else { verdict })
}

/// All gates for one detection; the outer `Result` carries sampling errors.
/// The geometric gates read `detection.quad`; the grid is sampled at
/// `corners` (the detection's corners, sub-pixel when known), its cells
/// placed by `placement`. When `presampled` equals the grid's cell count,
/// `grid` already holds the detection's samples and is not sampled again.
#[allow(clippy::too_many_arguments)]
pub(crate) fn validate_marker(
    dictionary: &ArucoDictionary,
    config: MarkerValidationConfig,
    border_bits: u8,
    source: &GridSource<'_>,
    frame_size: (u32, u32),
    detection: &ArucoDetection2d,
    corners: [PointF; 4],
    placement: CellPlacement,
    grid: &mut [u8; MAX_GRID_CELLS],
    presampled: usize,
) -> EidosResult<Result<(), MarkerRejectReason>> {
    // A border candidate fails the margin gate by definition; its cells off
    // the frame are unknown instead, and the other gates still apply.
    let border = is_border_quad(&detection.quad, frame_size, config);
    if let Err(reason) = check_geometry(&detection.quad, frame_size, config) {
        return Ok(Err(reason));
    }
    let allowed = allowed_correction_bits(dictionary, config);
    if detection.hamming_distance > allowed {
        return Ok(Err(MarkerRejectReason::TooManyCorrections));
    }
    let Some(expected_key) = expected_marker_key(dictionary, detection.id, detection.rotation)
    else {
        return Ok(Err(MarkerRejectReason::UnknownMarker));
    };
    let marker_size = usize::from(dictionary.marker_size);
    let border_bits = usize::from(border_bits);
    let sample_size = marker_size + 2 * border_bits;
    let count = if presampled == sample_size * sample_size {
        presampled
    } else {
        sample_full_grid_mean3x3_at(source, corners, sample_size, placement, grid)?
    };
    let verdict = check_grid_of(
        &grid[..count],
        sample_size,
        border_bits,
        marker_size,
        expected_key,
        allowed,
        config,
        border,
        corners,
        placement,
        frame_size,
    );
    // Cells under POINT_SAMPLE_MAX_CELL_PX blur into their neighbours in a
    // 3x3 mean and lose their contrast: such a grid that fails is checked
    // again on the cells' centres.
    match (verdict, source.plane()) {
        (Ok(Err(_)), Some(plane))
            if cell_pitch_lt(corners, sample_size, POINT_SAMPLE_MAX_CELL_PX) =>
        {
            let count = sample_full_grid_point_at(plane, corners, sample_size, placement, grid)?;
            Ok(check_grid_of(
                &grid[..count],
                sample_size,
                border_bits,
                marker_size,
                expected_key,
                allowed,
                config,
                border,
                corners,
                placement,
                frame_size,
            )?)
        }
        (verdict, _) => verdict,
    }
}

/// [`check_grid`] of a full grid, the cells off the frame unknown for a
/// border candidate (`border`); the outer `Result` is always `Ok`.
#[allow(clippy::too_many_arguments)]
fn check_grid_of(
    grid: &[u8],
    sample_size: usize,
    border_bits: usize,
    marker_size: usize,
    expected_key: u64,
    allowed: u8,
    config: MarkerValidationConfig,
    border: bool,
    corners: [PointF; 4],
    placement: CellPlacement,
    frame_size: (u32, u32),
) -> EidosResult<Result<(), MarkerRejectReason>> {
    let count = grid.len();
    if !border {
        return Ok(check_grid(
            grid,
            sample_size,
            border_bits,
            marker_size,
            expected_key,
            allowed,
            config,
            None,
        ));
    }
    let mut unknown = [false; MAX_GRID_CELLS];
    let off = off_frame_cells(corners, sample_size, placement, frame_size, &mut unknown);
    if !off_frame_usable(off, count) {
        return Ok(Err(MarkerRejectReason::TooManyOffFrameCells));
    }
    Ok(check_grid(
        grid,
        sample_size,
        border_bits,
        marker_size,
        expected_key,
        allowed,
        config,
        Some(&unknown[..count]),
    ))
}

/// Largest share of a border candidate's grid cells, in percent, that may
/// lie off the frame. A quarter of the grid keeps the payload mostly read.
pub(crate) const MAX_OFF_FRAME_PERCENT: usize = 25;

/// Whether `off` off-frame cells out of `count` leave a grid usable.
pub(crate) fn off_frame_usable(off: usize, count: usize) -> bool {
    off * 100 <= MAX_OFF_FRAME_PERCENT * count
}

/// Whether `quad` has a corner within `config.min_distance_to_border` of the
/// frame edge or beyond it: the candidates the margin gate turns away, and
/// the ones [`validate_marker`] and the decoder treat as border candidates.
pub(crate) fn is_border_quad(
    quad: &ArucoQuad,
    (width, height): (u32, u32),
    config: MarkerValidationConfig,
) -> bool {
    let margin = i64::from(config.min_distance_to_border);
    let (max_x, max_y) = (
        i64::from(width) - 1 - margin,
        i64::from(height) - 1 - margin,
    );
    quad.corners.iter().any(|corner| {
        let (x, y) = (i64::from(corner.x), i64::from(corner.y));
        x < margin || y < margin || x > max_x || y > max_y
    })
}

/// Corrected bits `config` allows for `dictionary`.
pub(crate) fn allowed_correction_bits(
    dictionary: &ArucoDictionary,
    config: MarkerValidationConfig,
) -> u8 {
    (u16::from(dictionary.max_correction_bits) * u16::from(config.error_correction_percent) / 100)
        as u8
}

/// Packed key of marker `id` at `rotation`, in the layout the decoder's
/// lookup uses.
pub(crate) fn expected_marker_key(
    dictionary: &ArucoDictionary,
    id: u32,
    rotation: u8,
) -> Option<u64> {
    let mut remaining = id as usize;
    let mut marker = None;
    for chunk in dictionary.marker_chunks {
        if remaining < chunk.len() {
            marker = chunk.get(remaining).filter(|marker| marker.id == id);
            break;
        }
        remaining -= chunk.len();
    }
    let marker = match marker {
        Some(marker) => marker,
        None => dictionary.marker_iter().find(|marker| marker.id == id)?,
    };
    let bytes = marker.rotations.get(usize::from(rotation))?;
    let byte_count = packed_marker_bytes(dictionary.marker_size);
    let mut key = 0u64;
    for byte in bytes.iter().take(byte_count) {
        key = (key << 8) | u64::from(*byte);
    }
    Some(key)
}

/// Convexity, perimeter and corner spacing of `quad`.
pub(crate) fn check_geometry(
    quad: &ArucoQuad,
    (width, height): (u32, u32),
    config: MarkerValidationConfig,
) -> Result<(), MarkerRejectReason> {
    let corners = quad.corners;
    if config.require_convex {
        let small_coords = corners
            .iter()
            .all(|c| c.x.unsigned_abs() < (1 << 29) && c.y.unsigned_abs() < (1 << 29));
        if small_coords {
            let mut sign = 0i64;
            for i in 0..4 {
                let (a, b, c) = (corners[i], corners[(i + 1) % 4], corners[(i + 2) % 4]);
                let cross = i64::from(b.x - a.x) * i64::from(c.y - b.y)
                    - i64::from(b.y - a.y) * i64::from(c.x - b.x);
                if cross == 0 || (sign != 0 && cross.signum() != sign) {
                    return Err(MarkerRejectReason::NotConvex);
                }
                sign = cross.signum();
            }
        } else {
            let mut sign = 0i128;
            for i in 0..4 {
                let (a, b, c) = (corners[i], corners[(i + 1) % 4], corners[(i + 2) % 4]);
                // Exact fallback for extreme i32 coordinates.
                let d = |p: i32, q: i32| i128::from(i64::from(p) - i64::from(q));
                let cross = d(b.x, a.x) * d(c.y, b.y) - d(b.y, a.y) * d(c.x, b.x);
                if cross == 0 || (sign != 0 && cross.signum() != sign) {
                    return Err(MarkerRejectReason::NotConvex);
                }
                sign = cross.signum();
            }
        }
    }
    let mut perimeter = 0.0f32;
    let mut min_side = f32::MAX;
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        // `|dx|, |dy| <= 2^32`, so `dx*dx + dy*dy <= 2^65 << f32::MAX` — exact
        // across the full `i32` range without invoking software `f64` on MCUs.
        let dx = (b.x as f32) - (a.x as f32);
        let dy = (b.y as f32) - (a.y as f32);
        let side = (dx * dx + dy * dy).sqrt();
        min_side = min_side.min(side);
        perimeter += side;
    }
    let longest = width.max(height) as f32;
    // Cap reference side at 1280 px so `min_perimeter_permille = 38` enforces
    // the intended 48 px perimeter (~12 px side) floor on 1080p/4K frames
    // instead of discarding valid 16..36 px tags at high resolution.
    let ref_side = longest.min(1280.0);
    if perimeter * 1000.0 < (config.min_perimeter_permille as f32) * ref_side {
        return Err(MarkerRejectReason::PerimeterTooSmall);
    }
    let min_distance = perimeter * (config.min_corner_distance_permille as f32) * 0.001;
    if min_side < min_distance {
        return Err(MarkerRejectReason::CornersTooClose);
    }
    Ok(())
}

/// Photometric gates on a full sampled grid (border ring plus payload, 3x3
/// means, or for cells under four pixels that fail on them their centres;
/// row-major). The cells `expected_key` expects bright must beat the
/// cells it expects dark (border included) by `min_contrast` on average; at
/// the midpoint of the two class means at most `max_border_error_percent`
/// of the border may read bright and at most `allowed_bits` payload cells
/// may disagree with the code.
#[allow(clippy::too_many_arguments)]
pub(crate) fn check_grid(
    values: &[u8],
    sample_size: usize,
    border_bits: usize,
    marker_size: usize,
    expected_key: u64,
    allowed_bits: u8,
    config: MarkerValidationConfig,
    unknown: Option<&[bool]>,
) -> Result<(), MarkerRejectReason> {
    let byte_count = packed_marker_bytes(marker_size as u8);
    if unknown.is_none()
        && byte_count > 0
        && marker_size > 0
        && border_bits * 2 + marker_size == sample_size
        && values.len() >= sample_size * sample_size
    {
        let count = sample_size * sample_size;
        let grid = &values[..count];
        let mut total_sum = 0u32;
        for &v in grid {
            total_sum += u32::from(v);
        }
        let (mut bright_sum, mut bright_count) = (0u32, 0u32);
        let mut bit = 1u64 << (byte_count * 8 - 1);
        for py in 0..marker_size {
            let row_start = (py + border_bits) * sample_size + border_bits;
            let row = &grid[row_start..row_start + marker_size];
            for &v in row {
                if (expected_key & bit) != 0 {
                    bright_sum += u32::from(v);
                    bright_count += 1;
                }
                bit >>= 1;
            }
        }
        let dark_count = (count as u32) - bright_count;
        if bright_count == 0 || dark_count == 0 {
            return Err(MarkerRejectReason::LowContrast);
        }
        let dark_sum = total_sum - bright_sum;
        let bright_scaled = bright_sum * dark_count;
        let dark_scaled = dark_sum * bright_count;
        let min_delta = u32::from(config.min_contrast) * bright_count * dark_count;
        if bright_scaled < dark_scaled + min_delta {
            return Err(MarkerRejectReason::LowContrast);
        }
        let midpoint2 = bright_scaled + dark_scaled;
        let scale2 = 2 * bright_count * dark_count;
        // Exact integer threshold: `v * scale2 >= midpoint2` iff `v >= ceil(midpoint2 / scale2)`.
        let thresh_u32 = midpoint2.div_ceil(scale2);
        let thresh = thresh_u32 as u8;
        let (border_cells, border_errors) = if thresh_u32 == 0 {
            let cells = (count - marker_size * marker_size) as u32;
            (cells, cells)
        } else {
            super::decode_quad::grid::border_bright_count(
                grid,
                sample_size,
                border_bits,
                (thresh_u32 - 1) as u8,
            )
        };
        if border_errors * 100 > u32::from(config.max_border_error_percent) * border_cells {
            return Err(MarkerRejectReason::BorderNotDark);
        }
        let mut payload_errors = 0u32;
        let mut bit = 1u64 << (byte_count * 8 - 1);
        for py in 0..marker_size {
            let row_start = (py + border_bits) * sample_size + border_bits;
            let row = &grid[row_start..row_start + marker_size];
            for &v in row {
                let reads_bright = v >= thresh;
                let expects = (expected_key & bit) != 0;
                payload_errors += u32::from(reads_bright != expects);
                bit >>= 1;
            }
        }
        if payload_errors > u32::from(allowed_bits) {
            return Err(MarkerRejectReason::PayloadMismatch);
        }
        return Ok(());
    }

    // Cells off the frame have no pixels; they take part in no mean and no
    // count.
    let is_unknown = |index: usize| unknown.is_some_and(|mask| mask[index]);
    let expects_bright = |gx: usize, gy: usize| {
        !is_border_cell(gx, gy, sample_size, border_bits) && {
            let index = (gy - border_bits) * marker_size + (gx - border_bits);
            expected_key & key_bit_for_index(index, byte_count) != 0
        }
    };
    let (mut bright_sum, mut bright_count) = (0u32, 0u32);
    let (mut dark_sum, mut dark_count) = (0u32, 0u32);
    for gy in 0..sample_size {
        for gx in 0..sample_size {
            if is_unknown(gy * sample_size + gx) {
                continue;
            }
            let value = u32::from(values[gy * sample_size + gx]);
            if expects_bright(gx, gy) {
                bright_sum += value;
                bright_count += 1;
            } else {
                dark_sum += value;
                dark_count += 1;
            }
        }
    }
    if bright_count == 0 || dark_count == 0 {
        return Err(MarkerRejectReason::LowContrast);
    }
    // Class means scaled by both counts, to stay in 32-bit integers
    // (`sample_size <= 9`, so `sum <= 20_655` and `value * scale2 <= 836_400`).
    let bright_scaled = bright_sum * dark_count;
    let dark_scaled = dark_sum * bright_count;
    let min_delta = u32::from(config.min_contrast) * bright_count * dark_count;
    if bright_scaled < dark_scaled + min_delta {
        return Err(MarkerRejectReason::LowContrast);
    }
    // A cell reads bright at or above the class midpoint:
    // 2 * value * bright_count * dark_count >= bright_scaled + dark_scaled.
    let midpoint2 = bright_scaled + dark_scaled;
    let scale2 = 2 * bright_count * dark_count;
    let mut border_cells = 0u32;
    let mut border_errors = 0u32;
    let mut payload_errors = 0u32;
    for gy in 0..sample_size {
        for gx in 0..sample_size {
            if is_unknown(gy * sample_size + gx) {
                continue;
            }
            let reads_bright = u32::from(values[gy * sample_size + gx]) * scale2 >= midpoint2;
            if is_border_cell(gx, gy, sample_size, border_bits) {
                border_cells += 1;
                border_errors += u32::from(reads_bright);
            } else if reads_bright != expects_bright(gx, gy) {
                payload_errors += 1;
            }
        }
    }
    if border_errors * 100 > u32::from(config.max_border_error_percent) * border_cells {
        return Err(MarkerRejectReason::BorderNotDark);
    }
    if payload_errors > u32::from(allowed_bits) {
        return Err(MarkerRejectReason::PayloadMismatch);
    }
    Ok(())
}
