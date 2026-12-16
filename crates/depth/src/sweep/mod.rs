//! Multi-view plane-sweep stereo: dense depth for one reference image from
//! neighbouring images of the same camera with known poses.
//!
//! The sweep places `planes` fronto-parallel planes in front of the
//! reference camera, evenly spaced in inverse depth between `max_depth` and
//! `min_depth`. For every plane and neighbour it warps the neighbour into
//! the reference image through the plane (each reference pixel's ray, cut
//! by the plane, projected into the neighbour through the lens model), so a
//! fisheye image needs no rectification. The matching cost is the Hamming
//! distance of census transforms, summed over a small box; the costs of the
//! `best_views` best neighbours are averaged, so a point hidden from some
//! neighbours still matches in the others. Semi-global aggregation
//! ([`crate::sgm`]) then smooths the cost volume, and each pixel takes the
//! plane of least aggregated cost, refined between planes by a parabola.
//!
//! Projecting every pixel at every plane through the lens model would cost
//! more than the matching itself, so the warp is computed exactly
//! ([`project_camera_point_checked`]) on a grid of every `grid_step`-th
//! pixel at every `plane_step`-th plane, and interpolated in between
//! (bilinearly across the image, linearly in inverse depth). The positions
//! vary smoothly in both; the tests bound the interpolation error.

use alloc::vec::Vec;

use eidos_calibration::{
    CalibrationStatus, CameraCalibration, LensModel, Point3, Se3Transform,
    project_camera_point_checked, se3_compose, se3_inverse,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::EidosResult;
use crate::census::{
    FastScale, MAX_CENSUS_RADIUS, PAD_GUARD, box_merge_best, box_merge_seen, box_span_sums,
    census_bits, census_bytes, census_distances, census_planes, census_planes_rows, census_words,
    census_words_u32, pad_into,
};
use crate::depth_map::{DepthMap, Rays};
use crate::image::downsample_halvings;
use crate::sgm::{BandRows, Bands, SgmPaths, aggregate_band_rows};
#[cfg(all(
    feature = "rayon",
    any(feature = "simd", feature = "x86", feature = "neon")
))]
use crate::sgm::{aggregate_band_eight_parallel, aggregate_band_four_parallel};
use eidos_frame::BorrowedLuma;

mod fill;
pub(crate) mod spans;
pub use fill::{FillReport, PlaneFill, PlaneFillConfig};

use spans::RowSpans;

/// Most neighbour views one sweep takes.
pub const MAX_SWEEP_VIEWS: usize = 16;

/// Most sweep directions one sweep takes. Each is swept in both orientations,
/// besides the fronto-parallel family.
pub const MAX_SWEEP_DIRECTIONS: usize = 4;

/// The most plane families of one sweep: fronto-parallel and two per
/// direction.
const FAMILY_SLOTS: usize = 1 + 2 * MAX_SWEEP_DIRECTIONS;

/// Side of the tiles a coarse-to-fine sweep searches on its own band.
const TILE: usize = 16;

/// The cost of a plane no neighbour sees (the highest cost).
const UNSEEN_COST: u8 = u8::MAX;

/// The list marker of a pixel's unseen views in the best-cost merge: above
/// every cost (at most 255), as `i16`.
const UNSEEN_LIST: i16 = i16::MAX;

/// One image of the sweep and its camera pose.
#[derive(Debug)]
pub struct SweepView<'a> {
    pub image: BorrowedLuma<'a>,
    /// The camera's pose in the common reference frame: reference-frame
    /// point `= reference_from_camera * camera point`.
    pub reference_from_camera: Se3Transform,
    /// Optional per-view camera calibration (for heterogeneous multi-camera
    /// sweeps). When `None`, the reference `calibration` passed to
    /// [`PlaneSweep::compute`] or [`PlaneSweep::begin`] is used.
    pub calibration: Option<&'a CameraCalibration>,
}

impl<'a> SweepView<'a> {
    /// Creates a view using the sweep's reference calibration.
    #[inline]
    pub fn new(image: BorrowedLuma<'a>, reference_from_camera: Se3Transform) -> Self {
        Self {
            image,
            reference_from_camera,
            calibration: None,
        }
    }

    /// Creates a view with its own camera calibration (may differ in lens
    /// parameters or resolution from the reference view).
    #[inline]
    pub fn with_calibration(
        image: BorrowedLuma<'a>,
        reference_from_camera: Se3Transform,
        calibration: &'a CameraCalibration,
    ) -> Self {
        Self {
            image,
            reference_from_camera,
            calibration: Some(calibration),
        }
    }

    #[inline]
    pub fn as_borrowed(&self) -> SweepView<'_> {
        SweepView {
            image: self.image.as_borrowed(),
            reference_from_camera: self.reference_from_camera,
            calibration: self.calibration,
        }
    }
}

/// Settings of [`PlaneSweep`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneSweepConfig {
    /// Nearest depth swept, in the poses' length unit.
    pub min_depth: f64,
    /// Farthest depth swept.
    pub max_depth: f64,
    /// Depth planes, evenly spaced in inverse depth (at least 3).
    pub planes: usize,
    /// Census window radius: 2 is 5x5, 3 is 7x7 (1 to 3).
    pub census_radius: usize,
    /// Radius of the box the per-pixel census distances are summed over
    /// (0 to 2).
    pub cost_radius: usize,
    /// The number of lowest neighbour costs averaged per pixel and plane.
    pub best_views: usize,
    /// Fewest neighbours that must see a pixel's point for it to get a
    /// depth.
    pub min_views: usize,
    /// Semi-global aggregation, or `None` for the plane of least raw cost.
    pub paths: Option<SgmPaths>,
    /// SGM penalty for a one-plane step between neighbouring pixels, in
    /// cost units (a box-summed census distance scaled to 0..255).
    pub p1: u16,
    /// SGM penalty for a larger step.
    pub p2: u16,
    /// Smallest cost margin ([`DepthMap::confidence`]) a depth keeps.
    pub min_margin: f32,
    /// Pixel spacing of the exactly projected warp grid.
    pub grid_step: usize,
    /// Plane spacing of the exactly projected warps.
    pub plane_step: usize,
    /// Extra plane families: vectors in the reference frame (normalized
    /// here). Each sweeps planes with that normal and, with `opposite`, with
    /// its opposite, offset from the reference camera's centre over
    /// `min_depth..max_depth` like the fronto-parallel planes, so a floor (the
    /// up axis) and a ceiling are both swept. `None` for none: the
    /// fronto-parallel family alone, which is then the whole sweep.
    pub directions: [Option<[f64; 3]>; MAX_SWEEP_DIRECTIONS],
    /// Sweep each direction's opposite too (a ceiling as well as a floor).
    /// Off, each direction is one family: the sweep costs a third less with
    /// three families (the dense node's default).
    pub opposite: bool,
    /// How the families' depths are chosen per pixel.
    pub combine: FamilyCombine,
    /// How each neighbour's census is compared with the reference's (see
    /// [`CensusCost`]).
    pub census_cost: CensusCost,
    /// The census cost of the plane families after the fronto-parallel one
    /// (the directions' families, a floor and a ceiling). `None`: the same as
    /// `census_cost`. A slanted family's census is distorted by the plane's
    /// homography, so its warp can differ from the word costs.
    pub slanted_cost: Option<CensusCost>,
    /// Maximum 4-connected region size (pixels) cleared as a depth speckle
    /// after picking (`0` disables speckle filtering). Regions whose adjacent
    /// depths agree within [`Self::speckle_rel_diff`] and contain at most this
    /// many pixels are cleared before plane filling / fusion.
    pub speckle_max_size: usize,
    /// Relative depth difference threshold (`|d1 - d0| <= rel * min(d0, d1)`)
    /// linking two adjacent pixels into the same speckle component.
    pub speckle_rel_diff: f32,
    /// Minimum perpendicular plane offset (metres) swept by slanted plane
    /// families (`family > 0`, i.e. [`Self::directions`]). When `None`, slanted
    /// families reuse [`Self::min_depth`].
    ///
    /// For low-mounted cameras sweeping a horizontal floor, the camera's
    /// perpendicular height `h` above the floor is often below `min_depth`
    /// (e.g. `h = 0.15..0.25 m < min_depth = 0.35 m`), even though the optical
    /// ray depth `z = h / (n · ray)` along grazing floor rays is `0.5..5.0 m`.
    /// Setting `slanted_min_offset = Some(0.06)` lets slanted families sweep
    /// the true floor plane while still clamping picked optical depths `z` to
    /// `[min_depth, max_depth]`.
    pub slanted_min_offset: Option<f64>,
    /// Maximum perpendicular plane offset (metres) swept by slanted plane
    /// families (`family > 0`, i.e. [`Self::directions`]). When `None`, slanted
    /// families reuse [`Self::max_depth`].
    ///
    /// Packing slanted planes into `[slanted_min_offset, slanted_max_offset]`
    /// (for instance `[0.06, 1.0] m` for a ground-plane floor family) both
    /// sharpens vertical floor resolution and avoids wasting slanted planes on
    /// distant walls.
    pub slanted_max_offset: Option<f64>,
    /// Minimum perpendicular baseline (metres) between a reference pixel's
    /// viewing ray and a neighbour view's baseline vector for that neighbour
    /// to contribute to the pixel's matching cost (`0.0` disables gating).
    ///
    /// When a sweep mixes wide-baseline simultaneous sibling cameras with
    /// forward-moving temporal frames, pixels near the forward-motion epipole
    /// have near-zero disparity in the temporal frames and produce flat low
    /// costs at wrong depths. Gating views below `min_perp_baseline_m` (with
    /// automatic fallback to the `min_views` largest-parallax views where
    /// fewer pass) prevents degenerate temporal views from masking out
    /// wide-baseline stereo without losing non-overlap coverage.
    pub min_perp_baseline_m: f64,
}

/// How a plane's census cost of a neighbour is computed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CensusCost {
    /// The neighbour is warped (bilinear) to the reference and its census is
    /// computed on the warp, every plane.
    #[default]
    Warp,
    /// The neighbour's census words are computed once per view; each
    /// searched pixel takes the word at the nearest warped position.
    Nearest,
    /// As `Nearest`, but the Hamming distance is blended bilinearly over the
    /// four words around the warped position (u16 fixed point).
    Blend,
    /// As `Blend`, over census words of the neighbour upsampled twice (the
    /// words are the same window at half-pixel positions).
    Upsampled,
}

/// How a pixel's depth is chosen among the plane families of a sweep, each
/// family already semi-global aggregated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FamilyCombine {
    /// The plane of least aggregated cost over all families (the costs are
    /// comparable: every family uses the same penalties and cost scale).
    #[default]
    Cost,
    /// Each family picks its own plane, and the family whose winner has the
    /// largest cost margin (confidence) wins.
    Margin,
}

impl Default for PlaneSweepConfig {
    fn default() -> Self {
        Self {
            min_depth: 0.5,
            max_depth: 10.0,
            planes: 64,
            census_radius: 2,
            cost_radius: 1,
            best_views: 2,
            min_views: 1,
            paths: Some(SgmPaths::Eight),
            p1: 12,
            p2: 96,
            min_margin: 0.0,
            grid_step: 4,
            plane_step: 4,
            directions: [None; MAX_SWEEP_DIRECTIONS],
            opposite: true,
            combine: FamilyCombine::Cost,
            census_cost: CensusCost::Warp,
            slanted_cost: None,
            slanted_min_offset: None,
            slanted_max_offset: None,
            speckle_max_size: 0,
            speckle_rel_diff: 0.05,
            min_perp_baseline_m: 0.0,
        }
    }
}

impl PlaneSweepConfig {
    fn validate(&self) -> EidosResult<()> {
        let invalid = |reason| Err(EidosError::InvalidFrameDescriptor { reason });
        if !(self.min_depth.is_finite() && self.min_depth > 0.0)
            || !(self.max_depth.is_finite() && self.max_depth > self.min_depth)
        {
            return invalid("plane sweep needs 0 < min_depth < max_depth");
        }
        if self.planes < 3 || self.planes > usize::from(u16::MAX) {
            return invalid("plane sweep needs 3 to 65535 planes");
        }
        if !(1..=MAX_CENSUS_RADIUS).contains(&self.census_radius) || self.cost_radius > 2 {
            return invalid("plane sweep census radius is 1 to 3, cost radius 0 to 2");
        }
        if self.best_views == 0 || self.grid_step == 0 || self.plane_step == 0 {
            return invalid("plane sweep best_views, grid_step and plane_step must be positive");
        }
        for dir in self.directions.iter().flatten() {
            let norm2: f64 = dir.iter().map(|v| v * v).sum();
            if !(norm2.is_finite() && norm2 > 1e-12) {
                return invalid("plane sweep directions must be non-zero finite vectors");
            }
        }
        // The word costs of all families share one word grid (the census of
        // the views upsampled, or not).
        let word = |m: CensusCost| m != CensusCost::Warp;
        let up = |m: CensusCost| m == CensusCost::Upsampled;
        let slanted = self.slanted_cost.unwrap_or(self.census_cost);
        if word(self.census_cost) && word(slanted) && up(self.census_cost) != up(slanted) {
            return invalid("plane sweep word costs must all be upsampled or none");
        }
        let slanted_min = self.slanted_min_offset.unwrap_or(self.min_depth);
        let slanted_max = self.slanted_max_offset.unwrap_or(self.max_depth);
        if let Some(off) = self.slanted_min_offset
            && !(off.is_finite() && off > 0.0 && off < slanted_max)
        {
            return invalid("plane sweep slanted_min_offset must satisfy 0 < offset < max_offset");
        }
        if let Some(off) = self.slanted_max_offset
            && !(off.is_finite() && off > slanted_min && off <= self.max_depth)
        {
            return invalid(
                "plane sweep slanted_max_offset must satisfy slanted_min_offset < offset <= max_depth",
            );
        }
        if !(self.min_perp_baseline_m.is_finite() && self.min_perp_baseline_m >= 0.0) {
            return invalid("plane sweep min_perp_baseline_m must be finite and non-negative");
        }
        Ok(())
    }

    /// Minimum plane offset for `family`: [`Self::min_depth`] for the
    /// fronto-parallel family (`family == 0`), or
    /// `slanted_min_offset.unwrap_or(min_depth)` for slanted families
    /// (`family > 0`).
    #[inline]
    pub fn family_min_offset(&self, family: usize) -> f64 {
        if family == 0 {
            self.min_depth
        } else {
            self.slanted_min_offset.unwrap_or(self.min_depth)
        }
    }

    /// Maximum plane offset for `family`: [`Self::max_depth`] for the
    /// fronto-parallel family (`family == 0`), or
    /// `slanted_max_offset.unwrap_or(max_depth)` for slanted families
    /// (`family > 0`).
    #[inline]
    pub fn family_max_offset(&self, family: usize) -> f64 {
        if family == 0 {
            self.max_depth
        } else {
            self.slanted_max_offset.unwrap_or(self.max_depth)
        }
    }

    /// The inverse plane offset of plane `index` (`index` may be fractional)
    /// for `family`: plane 0 is farthest (`1 / family_max_offset(family)`),
    /// plane `planes - 1` is nearest (`1 / family_min_offset(family)`).
    #[inline]
    pub fn family_inverse_offset(&self, family: usize, index: f64) -> f64 {
        let far = 1.0 / self.family_max_offset(family);
        let near = 1.0 / self.family_min_offset(family);
        far + (near - far) * index / (self.planes - 1) as f64
    }

    /// The inverse depth of plane `index` (`index` may be fractional):
    /// plane 0 is the farthest.
    pub fn inverse_depth(&self, index: f64) -> f64 {
        self.family_inverse_offset(0, index)
    }
}

/// What one [`PlaneSweep::compute`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SweepReport {
    /// Reference pixels.
    pub pixels: usize,
    /// Pixels that got a depth.
    pub valid: usize,
    /// Planes swept.
    pub planes: usize,
    /// Neighbour views used.
    pub views: usize,
    /// Cost evaluations, pixels times planes, summed over the plane
    /// families: `pixels * planes * families` for a full search.
    pub plane_pairs: usize,
}

/// The pixel-to-grid-cell tables of one axis: per pixel, the cell's first
/// node and the position within the cell.
#[derive(Clone, Debug, Default)]
struct Axis {
    nodes: Vec<usize>,
    cell: Vec<(usize, f32)>,
}

impl Axis {
    fn build(&mut self, len: usize, step: usize) {
        self.nodes.clear();
        let mut at = 0;
        loop {
            self.nodes.push(at.min(len - 1));
            if at >= len - 1 {
                break;
            }
            at += step;
        }
        if self.nodes.len() == 1 {
            self.nodes.push(len - 1);
        }
        self.cell.clear();
        let mut i = 0;
        for p in 0..len {
            while i + 2 < self.nodes.len() && p >= self.nodes[i + 1] {
                i += 1;
            }
            let (a, b) = (self.nodes[i], self.nodes[i + 1]);
            let t = if b > a {
                (p - a) as f32 / (b - a) as f32
            } else {
                0.0
            };
            self.cell.push((i, t));
        }
    }
}

/// The coarse-to-fine settings of a sweep: the planes either side of the
/// coarse depth its tiles search (`band`), and the coarse sweep's halvings
/// and planes (0 planes: half the sweep's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoarseToFine {
    pub band: usize,
    pub halvings: usize,
    pub planes: usize,
}

/// Where a sweep begun by [`PlaneSweep::begin`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stage {
    #[default]
    Idle,
    /// The coarse sweep of a coarse-to-fine sweep, one unit at a time.
    Coarse,
    /// The reference's census planes, a band of rows a unit.
    Reference,
    /// The pixel rays, `RAY_ROWS` rows a unit, before the first use.
    Rays,
    /// A plane family's set-up (its dots, plane ranges and grids).
    Prologue,
    /// The family's planes, one unit each.
    Planes,
    /// The family's cost volume, handed from the planes to the aggregation.
    Transpose,
    /// The semi-global passes, one row each (`2 * height` of them).
    Aggregate,
    /// The candidate buffer sized to the frame, a few rows a unit, before
    /// the first pick of the sweep (a fresh buffer's first touch is costly).
    Candidates,
    /// Each row's best plane per pixel, for every family.
    Pick,
    /// The output, one row each.
    Output,
    Done,
}

/// Rows of the candidate buffer sized per unit of work (`Stage::Candidates`).
const CANDIDATE_ROWS: usize = 8;

/// Rows of the pixel rays made per unit of work (`Stage::Rays`).
const RAY_ROWS: usize = 8;

/// Rows of a plane's aggregation per unit of work.
const PLANE_ROWS: usize = 40;
/// Rows of one view's warp, and of its census, per unit of work.
const WARP_ROWS: usize = 40;

/// Ends a plane: the next one, or the transpose after the last.
fn end_plane(run: &mut Run, planes: usize) {
    run.plane += 1;
    run.plane_sub = 0;
    run.plane_row = 0;
    if run.plane == planes {
        run.stage = Stage::Transpose;
    }
}

/// A sweep's progress between calls of [`PlaneSweep::advance`].
#[derive(Clone, Debug, Default)]
struct Run {
    stage: Stage,
    width: usize,
    height: usize,
    views: usize,
    families: [[f64; 3]; FAMILY_SLOTS],
    family_count: usize,
    family: usize,
    /// Neighbour views kept per pixel (the best ones).
    k: usize,
    /// The planes of the family's control grids (`usize::MAX`: none yet).
    lower_plane: usize,
    upper_plane: usize,
    /// The next plane to cost; the aggregation's next row; the pick's or
    /// the output's next row.
    plane: usize,
    /// Within the plane: 0 before its first unit, then one per neighbour's
    /// cost, then the aggregation's rows from `plane_row`.
    plane_sub: usize,
    plane_row: usize,
    /// The census rows of the view in turn, after its warp rows.
    census_row: usize,
    /// The family's set-up, in phases (see the prologue's arm): the phase,
    /// the next row of it, and the window offsets' running total and widest
    /// window.
    /// The reference census's next row, and the stage it returns to.
    reference_row: usize,
    after_reference: Stage,
    /// The stage that follows the rays (`Stage::Rays`).
    after_rays: Stage,
    pro_phase: usize,
    pro_row: usize,
    pro_total: usize,
    pro_widest: usize,
    aggregated: usize,
    row: usize,
    valid: usize,
    report: SweepReport,
    coarse_calibration: Option<CameraCalibration>,
    /// The coarse sweep's reference size, per-neighbour sizes and optional
    /// per-neighbour halved calibrations, and the reference's then the
    /// neighbours' poses.
    coarse_size: (usize, usize),
    coarse_nb_sizes: [(usize, usize); MAX_SWEEP_VIEWS],
    coarse_nb_calibrations: [Option<CameraCalibration>; MAX_SWEEP_VIEWS],
    coarse_poses: Vec<Se3Transform>,
    coarse_begun: bool,
    /// Per-neighbour resolved calibrations (`None` falls back to reference),
    /// image dimensions, census-word offsets/grid sizes, and baseline vectors
    /// in the reference camera frame (`-R_v^T t_v`).
    nb_calibrations: [Option<CameraCalibration>; MAX_SWEEP_VIEWS],
    nb_sizes: [(usize, usize); MAX_SWEEP_VIEWS],
    nb_word_offsets: [usize; MAX_SWEEP_VIEWS],
    nb_word_dims: [(usize, usize); MAX_SWEEP_VIEWS],
    view_baselines: [[f64; 3]; MAX_SWEEP_VIEWS],
}

/// Multi-view plane-sweep stereo with semi-global aggregation (see the
/// module docs). It keeps its scratch between calls: once its buffers have
/// grown to the frame size a call allocates nothing.
#[derive(Clone, Debug, Default)]
pub struct PlaneSweep {
    config: PlaneSweepConfig,
    rays: Rays,
    relative: Vec<Se3Transform>,
    xs: Axis,
    ys: Axis,
    /// Per view: the warp grids of the lower and the upper control plane.
    lower: Vec<[f32; 2]>,
    upper: Vec<[f32; 2]>,
    blended: Vec<[f32; 2]>,
    row_nodes: Vec<[f32; 2]>,
    warped: Vec<u8>,
    seen: Vec<u8>,
    /// The warped image with its border replicated (see `pad_into`).
    padded: Vec<u8>,
    /// The reference's census byte planes (see `census_planes`).
    ref_planes: Vec<u8>,
    /// Census words (see `CensusCost`): the reference's, and each view's
    /// concatenated, on the view's grid (twice as fine per axis for
    /// `Upsampled`).
    ref_words: Vec<u64>,
    nb_words: Vec<u64>,
    word_tmp: Vec<u64>,
    /// Compact 32-bit census words used when `census_radius <= 2` (8 or 24 bits)
    /// for 2x cache density and NEON 4-corner `vcntq_u8` popcount.
    ref_words32: Vec<u32>,
    nb_words32: Vec<u32>,
    word_tmp32: Vec<u32>,
    up_grey: Vec<u8>,
    distances: Vec<u16>,
    /// Per box sum, its cost on the 0..255 scale.
    scale: Vec<u16>,
    fast_scale: Option<FastScale>,
    carry: Vec<i16>,
    boxed: Vec<u16>,
    best: Vec<i16>,
    counts: Vec<u8>,
    mean: Vec<i16>,
    /// The cost volume in label windows: pixel `i`'s costs at
    /// `pix_off[i] ..`, its window `pix_base[i] .. + pix_len[i]`.
    planar: Vec<u8>,
    volume: Vec<u8>,
    sums: Vec<i16>,
    rows: BandRows,
    band_stride: usize,
    band_total: usize,
    pix_off: Vec<usize>,
    pix_base: Vec<i32>,
    pix_len: Vec<u16>,
    /// Per pixel, the dot product of the family's normal with the ray.
    dots: Vec<f64>,
    /// Per pixel, the best plane over the families swept so far.
    candidates: Vec<Candidate>,
    /// The planes either side of the coarse depth a coarse-to-fine sweep
    /// searches (`None`: every plane).
    band: Option<usize>,
    /// The half-resolution sweep that gives the coarse depth, and its depth.
    coarse: Option<Box<PlaneSweep>>,
    coarse_out: DepthMap,
    coarse_grey: Vec<Vec<u8>>,
    /// Per tile, the first and the last plane of the current family that
    /// its pixels search, a bitmask of exact active planes (for `planes <= 128`
    /// so depth-edge tiles skip mid-air planes), and the tiles searched at the
    /// current plane.
    tile_lo: Vec<usize>,
    tile_hi: Vec<usize>,
    tile_next_lo: Vec<usize>,
    tile_next_hi: Vec<usize>,
    tile_mask: Vec<u128>,
    tile_next_mask: Vec<u128>,
    tile_on: Vec<bool>,
    /// Per tile, whether any of its pixels has a ray (see `plane_ranges`).
    tile_rays: Vec<bool>,
    /// The pixels searched at the current plane (`active`), the pixels whose
    /// census distances the box sums read (`needed`), and the pixels whose
    /// warps the census reads (`warp`).
    active: RowSpans,
    needed: RowSpans,
    warp: RowSpans,
    scratch_spans: Vec<(usize, usize)>,
    box_cols: Vec<u16>,
    box_cols_i16: Vec<i16>,
    /// Cost evaluations so far in this call (see [`SweepReport::plane_pairs`]).
    evaluated: usize,
    coarse_tmp: Vec<u8>,
    /// Zero-alloc scratch for optional 4-connected depth speckle filtering.
    speckle_visited: Vec<u32>,
    speckle_stamp: u32,
    speckle_queue: Vec<u32>,
    /// Per-view, per-pixel parallax validity mask (`views * pixels`, 1 = valid,
    /// 0 = gated out by `min_perp_baseline_m`); empty when gating is disabled.
    ray_valid: Vec<u8>,
    /// Pre-allocated backward and diagonal SGM scratch for parallel passes.
    #[cfg(feature = "rayon")]
    bwd_rows: BandRows,
    #[cfg(feature = "rayon")]
    bwd_sums: Vec<i16>,
    #[cfg(all(
        feature = "rayon",
        any(feature = "simd", feature = "x86", feature = "neon")
    ))]
    diag_fwd_rows: BandRows,
    #[cfg(all(
        feature = "rayon",
        any(feature = "simd", feature = "x86", feature = "neon")
    ))]
    diag_bwd_rows: BandRows,
    #[cfg(all(
        feature = "rayon",
        any(feature = "simd", feature = "x86", feature = "neon")
    ))]
    diag_fwd_sums: Vec<i16>,
    #[cfg(all(
        feature = "rayon",
        any(feature = "simd", feature = "x86", feature = "neon")
    ))]
    diag_bwd_sums: Vec<i16>,
    /// Pre-allocated buffers for parallel per-plane word-cost evaluation.
    #[cfg(feature = "rayon")]
    par_grids: Vec<[f32; 2]>,
    #[cfg(feature = "rayon")]
    par_plane_costs: Vec<u8>,
    #[cfg(feature = "rayon")]
    par_workers: Vec<PlaneWorkerScratch>,
    /// The progress of the sweep begun by `begin`.
    run: Run,
    /// The CPU time of each stage of the sweep begun last (see
    /// [`PlaneSweep::stage_ms`]).
    #[cfg(feature = "std")]
    clock: StageClock,
}

#[cfg(feature = "rayon")]
#[derive(Clone, Debug, Default)]
struct PlaneWorkerScratch {
    tile_on: Vec<bool>,
    active: RowSpans,
    needed: RowSpans,
    warp: RowSpans,
    scratch_spans: Vec<(usize, usize)>,
    blended: Vec<[f32; 2]>,
    row_nodes: Vec<[f32; 2]>,
    padded: Vec<u8>,
    seen: Vec<u8>,
    distances: Vec<u16>,
    box_cols: Vec<u16>,
    box_cols_i16: Vec<i16>,
    boxed: Vec<u16>,
    carry: Vec<i16>,
    best: Vec<i16>,
    counts: Vec<u8>,
    mean: Vec<i16>,
}

/// Wall time per [`Stage`], summed over the units of one sweep.
#[cfg(feature = "std")]
#[derive(Clone, Debug, Default)]
struct StageClock {
    ns: [u64; STAGES],
    last: Option<(usize, std::time::Instant)>,
}

#[cfg(feature = "std")]
const STAGES: usize = 16;

/// Each [`Stage`]'s name at a bench's stage probe (`eidos_core::stage_probe`),
/// by `Stage as usize`; the units of a stage in a row are one probe stage.
#[cfg(feature = "std")]
const SWEEP_STAGE_NAMES: [&str; 12] = [
    "sweep.idle",
    "sweep.coarse",
    "sweep.reference",
    "sweep.rays",
    "sweep.prologue",
    "sweep.planes",
    "sweep.transpose",
    "sweep.aggregate",
    "sweep.candidates",
    "sweep.pick",
    "sweep.output",
    "sweep.done",
];

#[cfg(feature = "std")]
impl StageClock {
    /// Ends the unit in progress (adding its time to its stage) and starts
    /// one of `stage`.
    fn mark(&mut self, stage: Stage) {
        let now = std::time::Instant::now();
        let next = stage as usize;
        match self.last {
            Some((at, since)) => {
                self.ns[at] += now.duration_since(since).as_nanos() as u64;
                if at != next {
                    eidos_core::stage_probe::leave(SWEEP_STAGE_NAMES[at]);
                    eidos_core::stage_probe::enter(SWEEP_STAGE_NAMES[next]);
                }
            }
            None => eidos_core::stage_probe::enter(SWEEP_STAGE_NAMES[next]),
        }
        self.last = Some((next, now));
    }

    fn stop(&mut self) {
        if let Some((at, since)) = self.last.take() {
            self.ns[at] += since.elapsed().as_nanos() as u64;
            eidos_core::stage_probe::leave(SWEEP_STAGE_NAMES[at]);
        }
    }
}

/// A pixel's best plane so far: its score (lower is better), depth and
/// margin.
#[derive(Clone, Copy, Debug)]
struct Candidate {
    score: f64,
    z: f64,
    margin: f32,
}

impl Candidate {
    const NONE: Self = Self {
        score: f64::INFINITY,
        z: 0.0,
        margin: 0.0,
    };
}

impl PlaneSweep {
    pub fn new(config: PlaneSweepConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    /// The CPU time of each stage of the sweep begun last, milliseconds:
    /// the coarse sweep, the reference census, the rays, the families' set-up, their
    /// planes (warp, census distance and box cost), the transpose, the
    /// semi-global aggregation, the pick and the output.
    #[cfg(feature = "std")]
    pub fn stage_ms(&self) -> [(&'static str, f64); 10] {
        let ms = |s: Stage| self.clock.ns[s as usize] as f64 / 1e6;
        [
            ("coarse", ms(Stage::Coarse)),
            ("reference", ms(Stage::Reference)),
            ("rays", ms(Stage::Rays)),
            ("prologue", ms(Stage::Prologue)),
            ("planes", ms(Stage::Planes)),
            ("transpose", ms(Stage::Transpose)),
            ("aggregate", ms(Stage::Aggregate)),
            ("candidates", ms(Stage::Candidates)),
            ("pick", ms(Stage::Pick)),
            ("output", ms(Stage::Output)),
        ]
    }

    /// The stage that picks the best planes next: the candidate buffer is
    /// sized first, if the sweep has not yet.
    fn pick_stage(&self) -> Stage {
        if self.candidates.len() < self.run.width * self.run.height {
            Stage::Candidates
        } else {
            Stage::Pick
        }
    }

    /// The unit the sweep is at, for step traces (`"idle"` before `begin`).
    pub fn unit_name(&self) -> &'static str {
        match self.run.stage {
            Stage::Idle => "idle",
            Stage::Coarse => "coarse",
            Stage::Reference => "reference",
            Stage::Rays => "rays",
            Stage::Prologue => "prologue",
            Stage::Planes => "planes",
            Stage::Transpose => "transpose",
            Stage::Aggregate => "aggregate",
            Stage::Candidates => "candidates",
            Stage::Pick => "pick",
            Stage::Output => "output",
            Stage::Done => "done",
        }
    }

    pub fn config(&self) -> &PlaneSweepConfig {
        &self.config
    }

    pub fn set_config(&mut self, config: PlaneSweepConfig) {
        self.config = config;
    }

    /// The depth of `reference` from `neighbours` (all images of the camera
    /// `calibration` describes, at its resolution) into `out`.
    pub fn compute(
        &mut self,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        out: &mut DepthMap,
    ) -> EidosResult<SweepReport> {
        self.begin(calibration, reference, neighbours, None)?;
        self.run_to_end(calibration, neighbours, out)
    }

    /// A coarse-to-fine sweep: the sweep at half the resolution (the images
    /// and the calibration halved again) gives each pixel a depth, and this
    /// sweep then searches each tile of the family's planes only within
    /// `band` planes of the coarse depth of its pixels. A tile none of whose
    /// pixels has a coarse depth searches every plane. The depth output is
    /// that of [`compute`](Self::compute) where the band holds the true
    /// plane.
    pub fn compute_coarse_to_fine(
        &mut self,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        out: &mut DepthMap,
        band: usize,
        coarse_halvings: usize,
        coarse_planes: usize,
    ) -> EidosResult<SweepReport> {
        let coarse = CoarseToFine {
            band,
            halvings: coarse_halvings,
            planes: coarse_planes,
        };
        self.begin(calibration, reference, neighbours, Some(coarse))?;
        self.run_to_end(calibration, neighbours, out)
    }

    fn run_to_end(
        &mut self,
        calibration: &CameraCalibration,
        neighbours: &[SweepView<'_>],
        out: &mut DepthMap,
    ) -> EidosResult<SweepReport> {
        loop {
            if let Some(report) = self.advance(calibration, neighbours, out, usize::MAX)? {
                return Ok(report);
            }
        }
    }

    /// Starts a sweep of `reference` from `neighbours`, to be run in steps by
    /// [`advance`](Self::advance) (as [`compute`](Self::compute) runs it in
    /// one). `coarse_to_fine` makes it a coarse-to-fine sweep (see
    /// [`compute_coarse_to_fine`](Self::compute_coarse_to_fine)).
    pub fn begin(
        &mut self,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        coarse_to_fine: Option<CoarseToFine>,
    ) -> EidosResult<()> {
        let config = self.config;
        config.validate()?;
        #[cfg(feature = "std")]
        {
            self.clock = StageClock::default();
        }
        if calibration.status() != CalibrationStatus::Calibrated {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep needs a calibrated camera",
            });
        }
        if neighbours.is_empty() || neighbours.len() > MAX_SWEEP_VIEWS {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep takes 1 to 16 neighbour views",
            });
        }
        let (width, height) = (reference.image.width(), reference.image.height());
        if width < 2 || height < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep image too small",
            });
        }
        if coarse_to_fine.is_some() && (width < 4 || height < 4) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "coarse-to-fine plane sweep image too small",
            });
        }
        for n in neighbours {
            if let Some(nb_cal) = n.calibration {
                if nb_cal.status() != CalibrationStatus::Calibrated {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "plane sweep neighbour needs a calibrated camera",
                    });
                }
                let (nw, nh) = (n.image.width(), n.image.height());
                let min_side = if coarse_to_fine.is_some() { 4 } else { 2 };
                if nw < min_side || nh < min_side {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "plane sweep neighbour image too small",
                    });
                }
            } else if n.image.width() != width || n.image.height() != height {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "plane sweep views differ in size",
                });
            }
        }
        let pixels = width * height;
        pixels
            .checked_mul(config.planes)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep cost volume overflows",
            })?;

        self.evaluated = 0;
        if config.min_perp_baseline_m <= 0.0 {
            self.ray_valid.clear();
        }
        // The rays are made a few rows a unit (`Stage::Rays`) before any use.
        self.rays.begin(calibration, width, height);
        self.xs.build(width, config.grid_step);
        self.ys.build(height, config.grid_step);
        // Neighbour-from-reference transforms, per-view calibrations/sizes, and
        // baseline vectors in the reference camera frame.
        let mut nb_calibrations = [None; MAX_SWEEP_VIEWS];
        let mut nb_sizes = [(0, 0); MAX_SWEEP_VIEWS];
        let mut view_baselines = [[0.0; 3]; MAX_SWEEP_VIEWS];
        self.relative.clear();
        for (v, n) in neighbours.iter().enumerate() {
            let rel = se3_compose(
                se3_inverse(n.reference_from_camera),
                reference.reference_from_camera,
            );
            let ref_from_nb = se3_inverse(rel);
            view_baselines[v] = [
                ref_from_nb.translation.x,
                ref_from_nb.translation.y,
                ref_from_nb.translation.z,
            ];
            nb_calibrations[v] = n.calibration.copied();
            nb_sizes[v] = (n.image.width(), n.image.height());
            self.relative.push(rel);
        }

        reference.image.copy_tight_into(&mut self.warped);
        pad_into(
            &self.warped,
            width,
            height,
            config.census_radius,
            &mut self.padded,
        );
        // The reference's census: words for the word families, bit planes for
        // the warped ones (the reference's padded image is read before the
        // views overwrite it).
        let words = census_words_used(&config);
        let warp_planes =
            config.census_cost == CensusCost::Warp || config.slanted_cost == Some(CensusCost::Warp);
        let upsampled = config.census_cost == CensusCost::Upsampled
            || config.slanted_cost == Some(CensusCost::Upsampled);
        let radius = config.census_radius;
        let use_words32 = words && radius <= 2;
        if words {
            if use_words32 {
                census_words_u32(
                    &self.padded,
                    width,
                    height,
                    radius,
                    radius,
                    1,
                    &mut self.ref_words32,
                );
            } else {
                census_words(
                    &self.padded,
                    width,
                    height,
                    radius,
                    radius,
                    1,
                    &mut self.ref_words,
                );
            }
        }
        // The warp's reference census is taken when the words are not: its
        // census reads the padded reference, which the words overwrite.
        if warp_planes && words {
            census_planes(&self.padded, width, height, radius, &mut self.ref_planes);
        }
        let mut nb_word_offsets = [0usize; MAX_SWEEP_VIEWS];
        let mut nb_word_dims = [(0usize, 0usize); MAX_SWEEP_VIEWS];
        if words {
            if use_words32 {
                self.nb_words32.clear();
            } else {
                self.nb_words.clear();
            }
            for (v, n) in neighbours.iter().enumerate() {
                let (nw, nh) = (n.image.width(), n.image.height());
                nb_word_offsets[v] = if use_words32 {
                    self.nb_words32.len()
                } else {
                    self.nb_words.len()
                };
                n.image.copy_tight_into(&mut self.warped);
                if upsampled {
                    upsample2_into(&self.warped, nw, nh, &mut self.up_grey);
                    pad_into(&self.up_grey, 2 * nw, 2 * nh, 2 * radius, &mut self.padded);
                    if use_words32 {
                        census_words_u32(
                            &self.padded,
                            2 * nw,
                            2 * nh,
                            2 * radius,
                            radius,
                            2,
                            &mut self.word_tmp32,
                        );
                    } else {
                        census_words(
                            &self.padded,
                            2 * nw,
                            2 * nh,
                            2 * radius,
                            radius,
                            2,
                            &mut self.word_tmp,
                        );
                    }
                    nb_word_dims[v] = (2 * nw, 2 * nh);
                } else {
                    pad_into(&self.warped, nw, nh, radius, &mut self.padded);
                    if use_words32 {
                        census_words_u32(
                            &self.padded,
                            nw,
                            nh,
                            radius,
                            radius,
                            1,
                            &mut self.word_tmp32,
                        );
                    } else {
                        census_words(&self.padded, nw, nh, radius, radius, 1, &mut self.word_tmp);
                    }
                    nb_word_dims[v] = (nw, nh);
                }
                if use_words32 {
                    self.nb_words32.extend_from_slice(&self.word_tmp32);
                } else {
                    self.nb_words.extend_from_slice(&self.word_tmp);
                }
            }
        }
        // Word costs are in 1/16 of a census bit (see `view_cost_words`); the
        // warp costs of a mixed sweep are scaled to match.
        let unit: u32 = if words { 16 } else { 1 };
        let bits = census_bits(config.census_radius);
        let box_side = 2 * config.cost_radius as u32 + 1;
        let max_sum = bits * box_side * box_side * unit;
        // The box sums scaled to 0..255 (when they exceed it), per sum.
        self.scale.clear();
        self.scale.extend((0..=max_sum).map(|sum| {
            if max_sum > 255 {
                ((sum * 255 + max_sum / 2) / max_sum) as u16
            } else {
                sum as u16
            }
        }));
        self.fast_scale = FastScale::for_max_sum(max_sum);

        // Every plane family (the fronto-parallel one first) is swept and
        // aggregated on its own; each pixel keeps its best plane over them.
        let (families, family_count) = family_normals(&config, reference.reference_from_camera);
        // Sized by `Stage::Candidates` before the first pick.
        self.candidates.clear();

        self.band = coarse_to_fine.map(|c| c.band);
        self.run = Run {
            stage: Stage::Prologue,
            width,
            height,
            views: neighbours.len(),
            families,
            family_count,
            family: 0,
            k: config.best_views.min(neighbours.len()),
            nb_calibrations,
            nb_sizes,
            nb_word_offsets,
            nb_word_dims,
            view_baselines,
            ..Run::default()
        };
        if let Some(c) = coarse_to_fine {
            let coarse_config = PlaneSweepConfig {
                planes: if c.planes == 0 {
                    (config.planes / 2).max(3)
                } else {
                    c.planes
                },
                census_radius: config.census_radius.min(2),
                cost_radius: config.cost_radius.min(1),
                grid_step: config.grid_step.min(4),
                speckle_max_size: 4,
                ..config
            };
            let coarse = self
                .coarse
                .get_or_insert_with(|| Box::new(PlaneSweep::new(coarse_config)));
            coarse.set_config(coarse_config);
            let coarse_calibration = calibration.halved(c.halvings as u32);
            self.coarse_grey.resize_with(neighbours.len() + 1, Vec::new);
            let size = halve(
                reference.image.as_borrowed(),
                c.halvings,
                &mut self.coarse_tmp,
                &mut self.coarse_grey[0],
            )?;
            for (v, (n, grey)) in neighbours
                .iter()
                .zip(&mut self.coarse_grey[1..])
                .enumerate()
            {
                let nb_size = halve(
                    n.image.as_borrowed(),
                    c.halvings,
                    &mut self.coarse_tmp,
                    grey,
                )?;
                self.run.coarse_nb_sizes[v] = nb_size;
                self.run.coarse_nb_calibrations[v] =
                    n.calibration.map(|cal| cal.halved(c.halvings as u32));
            }
            self.run.coarse_calibration = Some(coarse_calibration);
            self.run.coarse_size = size;
            self.run.coarse_poses.clear();
            self.run.coarse_poses.push(reference.reference_from_camera);
            self.run
                .coarse_poses
                .extend(neighbours.iter().map(|n| n.reference_from_camera));
            self.run.stage = Stage::Coarse;
        }
        if warp_planes && !words {
            // The reference census in row bands, before the first unit that
            // reads it.
            self.run.after_reference = self.run.stage;
            self.run.stage = Stage::Reference;
        }
        if self.rays.rows_made().is_some() {
            self.run.after_rays = self.run.stage;
            self.run.stage = Stage::Rays;
        }
        Ok(())
    }

    /// Advances the sweep begun by [`begin`](Self::begin) by up to `units`
    /// units of work: a plane of a family, a row of the aggregation, a row
    /// of the best-plane pick or of the output (a coarse-to-fine sweep's
    /// coarse sweep takes units too, one each). Returns the report when the
    /// sweep is done, and then `out` holds its depth. `calibration`,
    /// `neighbours` and `out` must be the ones given to `begin` (the same
    /// images in every call).
    pub fn advance(
        &mut self,
        calibration: &CameraCalibration,
        neighbours: &[SweepView<'_>],
        out: &mut DepthMap,
        units: usize,
    ) -> EidosResult<Option<SweepReport>> {
        let relative = core::mem::take(&mut self.relative);
        let result = self.advance_units(calibration, &relative, neighbours, out, units);
        self.relative = relative;
        result
    }

    fn advance_units(
        &mut self,
        calibration: &CameraCalibration,
        relative: &[Se3Transform],
        neighbours: &[SweepView<'_>],
        out: &mut DepthMap,
        units: usize,
    ) -> EidosResult<Option<SweepReport>> {
        let config = self.config;
        let (width, height) = (self.run.width, self.run.height);
        let pixels = width * height;
        let planes = config.planes;
        let grid_len = self.xs.nodes.len() * self.ys.nodes.len();
        let k = self.run.k;
        let mut units = units;
        loop {
            #[cfg(feature = "std")]
            self.clock.mark(self.run.stage);
            match self.run.stage {
                Stage::Idle => {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "plane sweep advanced before it began",
                    });
                }
                Stage::Done => {
                    #[cfg(feature = "std")]
                    self.clock.stop();
                    return Ok(Some(self.run.report));
                }
                _ if units == 0 => {
                    #[cfg(feature = "std")]
                    self.clock.stop();
                    return Ok(None);
                }
                Stage::Coarse => {
                    let take = units;
                    let done = self.coarse_unit(take)?;
                    if done {
                        units = if take == usize::MAX { usize::MAX } else { 0 };
                    } else {
                        units = 0;
                    }
                }
                Stage::Rays => {
                    units -= 1;
                    let made = self.rays.rows_made().unwrap_or(height);
                    if self.rays.build_rows(made + RAY_ROWS) {
                        self.run.stage = self.run.after_rays;
                    }
                }
                Stage::Reference => {
                    units -= 1;
                    let rows_end = (self.run.reference_row + PLANE_ROWS).min(height);
                    let rows = self.run.reference_row..rows_end;
                    if rows.start == 0 {
                        self.ref_planes.clear();
                        self.ref_planes
                            .resize(census_bytes(config.census_radius) * pixels, 0);
                    }
                    census_planes_rows(
                        &self.padded,
                        width,
                        height,
                        config.census_radius,
                        rows,
                        &mut self.ref_planes,
                    );
                    if rows_end == height {
                        self.run.reference_row = 0;
                        self.run.stage = self.run.after_reference;
                    } else {
                        self.run.reference_row = rows_end;
                    }
                }
                Stage::Prologue => {
                    // The family's set-up in units of rows: its inverse-depth
                    // dots (phase 0), its plane ranges (1: the coarse band's
                    // tiles, 2: the tiles' ranges, 3: each pixel's window),
                    // the window offsets (4), then the planar buffers (5).
                    let pixels = width * height;
                    let phase = self.run.pro_phase;
                    let rows_end = if phase == 2 || phase == 5 {
                        units -= 1;
                        height
                    } else {
                        let bands = (height - self.run.pro_row).div_ceil(PLANE_ROWS);
                        let take = units.min(bands);
                        units -= take;
                        self.run
                            .pro_row
                            .saturating_add(take.saturating_mul(PLANE_ROWS))
                            .min(height)
                    };
                    let rows = self.run.pro_row..rows_end;
                    match phase {
                        0 => {
                            let normal = self.run.families[self.run.family];
                            if rows.start == 0 {
                                self.dots.clear();
                                self.dots.resize(pixels, 0.0);
                            }
                            if self.run.family == 0 {
                                self.dots[rows.start * width..rows.end * width].fill(1.0);
                                if config.min_perp_baseline_m > 0.0 {
                                    let nviews = self.run.views;
                                    if rows.start == 0 {
                                        self.ray_valid.clear();
                                        self.ray_valid.resize(nviews * pixels, 0);
                                    }
                                    let min_perp2 =
                                        config.min_perp_baseline_m * config.min_perp_baseline_m;
                                    let need = config.min_views.max(1).min(nviews);
                                    let baselines = &self.run.view_baselines[..nviews];
                                    let b2s: [f64; MAX_SWEEP_VIEWS] = core::array::from_fn(|v| {
                                        if v < nviews {
                                            let b = baselines[v];
                                            b[0] * b[0] + b[1] * b[1] + b[2] * b[2]
                                        } else {
                                            0.0
                                        }
                                    });
                                    let start_px = rows.start * width;
                                    let end_px = rows.end * width;
                                    #[cfg(feature = "rayon")]
                                    let span_px = end_px - start_px;
                                    #[cfg(feature = "rayon")]
                                    let ran_par = if span_px >= 8_000
                                        && rayon::current_num_threads() > 1
                                    {
                                        use rayon::prelude::*;
                                        let num_bands =
                                            (rayon::current_num_threads() * 2).clamp(2, 16);
                                        let band_px = span_px.div_ceil(num_bands);
                                        let mut view_slices: [Option<&mut [u8]>; MAX_SWEEP_VIEWS] =
                                            Default::default();
                                        let mut rem = self.ray_valid.as_mut_slice();
                                        for slot in view_slices.iter_mut().take(nviews) {
                                            let (v_all, rest) = rem.split_at_mut(pixels);
                                            rem = rest;
                                            *slot = Some(&mut v_all[start_px..end_px]);
                                        }
                                        let mut bands: [(
                                            usize,
                                            [Option<&mut [u8]>; MAX_SWEEP_VIEWS],
                                        );
                                            16] = core::array::from_fn(|_| (0, Default::default()));
                                        let mut band_count = 0usize;
                                        let mut off = 0usize;
                                        while off < span_px && band_count < 16 {
                                            let take = (span_px - off).min(band_px);
                                            let mut b_views: [Option<&mut [u8]>; MAX_SWEEP_VIEWS] =
                                                Default::default();
                                            for v in 0..nviews {
                                                if let Some(vs) = view_slices[v].take() {
                                                    let (head, tail) = vs.split_at_mut(take);
                                                    b_views[v] = Some(head);
                                                    view_slices[v] = Some(tail);
                                                }
                                            }
                                            bands[band_count] = (start_px + off, b_views);
                                            band_count += 1;
                                            off += take;
                                        }
                                        let rays = &self.rays.rays;
                                        bands[..band_count].par_iter_mut().for_each(
                                            |(base_i, b_views)| {
                                                let len =
                                                    b_views[0].as_ref().map_or(0, |s| s.len());
                                                for k in 0..len {
                                                    let r = rays[*base_i + k];
                                                    if !r[0].is_finite() {
                                                        continue;
                                                    }
                                                    let inv_norm2 =
                                                        1.0 / (r[0] * r[0] + r[1] * r[1] + 1.0);
                                                    let mut b_perp2 = [0.0f64; MAX_SWEEP_VIEWS];
                                                    let mut passed = 0usize;
                                                    for (v, b) in baselines.iter().enumerate() {
                                                        let br = b[0] * r[0] + b[1] * r[1] + b[2];
                                                        let perp2 =
                                                            (b2s[v] - br * br * inv_norm2).max(0.0);
                                                        b_perp2[v] = perp2;
                                                        if perp2 >= min_perp2 {
                                                            if let Some(vs) =
                                                                b_views[v].as_deref_mut()
                                                            {
                                                                vs[k] = 1;
                                                            }
                                                            passed += 1;
                                                        }
                                                    }
                                                    while passed < need {
                                                        let mut best_v = None;
                                                        let mut best_p2 = -1.0f64;
                                                        for (v, &p2) in
                                                            b_perp2[..nviews].iter().enumerate()
                                                        {
                                                            if b_views[v]
                                                                .as_deref()
                                                                .is_some_and(|vs| vs[k] == 0)
                                                                && p2 > best_p2
                                                            {
                                                                best_p2 = p2;
                                                                best_v = Some(v);
                                                            }
                                                        }
                                                        if let Some(v) = best_v {
                                                            if let Some(vs) =
                                                                b_views[v].as_deref_mut()
                                                            {
                                                                vs[k] = 1;
                                                            }
                                                            passed += 1;
                                                        } else {
                                                            break;
                                                        }
                                                    }
                                                }
                                            },
                                        );
                                        true
                                    } else {
                                        false
                                    };
                                    #[cfg(not(feature = "rayon"))]
                                    let ran_par = false;
                                    if !ran_par {
                                        for i in start_px..end_px {
                                            let r = self.rays.rays[i];
                                            if !r[0].is_finite() {
                                                continue;
                                            }
                                            let inv_norm2 = 1.0 / (r[0] * r[0] + r[1] * r[1] + 1.0);
                                            let mut b_perp2 = [0.0f64; MAX_SWEEP_VIEWS];
                                            let mut passed = 0usize;
                                            for (v, b) in baselines.iter().enumerate() {
                                                let br = b[0] * r[0] + b[1] * r[1] + b[2];
                                                let perp2 = (b2s[v] - br * br * inv_norm2).max(0.0);
                                                b_perp2[v] = perp2;
                                                if perp2 >= min_perp2 {
                                                    self.ray_valid[v * pixels + i] = 1;
                                                    passed += 1;
                                                }
                                            }
                                            // Fallback safety: if fewer than `min_views` pass, enable
                                            // the largest-parallax view(s) so non-overlap regions keep
                                            // coverage.
                                            while passed < need {
                                                let mut best_v = None;
                                                let mut best_p2 = -1.0f64;
                                                for (v, &p2) in b_perp2[..nviews].iter().enumerate()
                                                {
                                                    if self.ray_valid[v * pixels + i] == 0
                                                        && p2 > best_p2
                                                    {
                                                        best_p2 = p2;
                                                        best_v = Some(v);
                                                    }
                                                }
                                                if let Some(v) = best_v {
                                                    self.ray_valid[v * pixels + i] = 1;
                                                    passed += 1;
                                                } else {
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                let start_px = rows.start * width;
                                let end_px = rows.end * width;
                                let rays = &self.rays.rays;
                                #[cfg(feature = "rayon")]
                                if end_px - start_px >= 8_000 && rayon::current_num_threads() > 1 {
                                    use rayon::prelude::*;
                                    let chunk = (end_px - start_px)
                                        .div_ceil(rayon::current_num_threads() * 2)
                                        .max(2048);
                                    self.dots[start_px..end_px]
                                        .par_chunks_mut(chunk)
                                        .enumerate()
                                        .for_each(|(c, dst)| {
                                            let base = start_px + c * chunk;
                                            let src = &rays[base..base + dst.len()];
                                            for (d, r) in dst.iter_mut().zip(src) {
                                                *d =
                                                    normal[0] * r[0] + normal[1] * r[1] + normal[2];
                                            }
                                        });
                                } else {
                                    for i in start_px..end_px {
                                        let r = rays[i];
                                        self.dots[i] =
                                            normal[0] * r[0] + normal[1] * r[1] + normal[2];
                                    }
                                }
                                #[cfg(not(feature = "rayon"))]
                                for i in start_px..end_px {
                                    let r = rays[i];
                                    self.dots[i] = normal[0] * r[0] + normal[1] * r[1] + normal[2];
                                }
                            }
                        }
                        1 => self.plane_tiles(width, height, planes, &config, rows.clone()),
                        2 => self.plane_tiles_finish(width, height, planes),
                        3 => self.plane_windows(width, height, planes, &config, rows.clone()),
                        4 => {
                            if rows.start == 0 {
                                self.run.pro_total = 0;
                                self.run.pro_widest = 0;
                            }
                            let (mut total, mut widest) = (self.run.pro_total, self.run.pro_widest);
                            self.window_offsets(
                                width,
                                height,
                                rows.clone(),
                                &mut total,
                                &mut widest,
                            );
                            self.run.pro_total = total;
                            self.run.pro_widest = widest;
                            if rows_end == height {
                                self.band_stride = widest.max(1);
                                self.band_total = total;
                            }
                        }
                        _ => {
                            self.run.pro_phase = 0;
                            self.run.pro_row = 0;
                            if self.band_total == 0 {
                                // Empty family (e.g. slanted floor normal above horizon):
                                // skip planes, SGM, and pick directly to the next family.
                                if self.candidates.len() < pixels {
                                    self.candidates.clear();
                                    self.candidates.resize(pixels, Candidate::NONE);
                                }
                                self.run.family += 1;
                                if self.run.family < self.run.family_count {
                                    self.run.stage = Stage::Prologue;
                                } else {
                                    self.run.row = 0;
                                    self.run.stage = Stage::Output;
                                }
                            } else {
                                self.planar.resize(self.band_total, UNSEEN_COST);
                                #[cfg(feature = "rayon")]
                                if self.band_total >= 131_072 && rayon::current_num_threads() > 1 {
                                    use rayon::prelude::*;
                                    let chunk = (self.band_total
                                        / (rayon::current_num_threads() * 2))
                                        .max(16_384);
                                    self.planar
                                        .par_chunks_mut(chunk)
                                        .for_each(|c| c.fill(UNSEEN_COST));
                                } else {
                                    self.planar.fill(UNSEEN_COST);
                                }
                                #[cfg(not(feature = "rayon"))]
                                self.planar.fill(UNSEEN_COST);
                                self.lower.clear();
                                self.lower.resize(self.run.views * grid_len, [f32::NAN; 2]);
                                self.upper.clear();
                                self.upper.resize(self.run.views * grid_len, [f32::NAN; 2]);
                                self.run.lower_plane = 0;
                                self.run.upper_plane = usize::MAX;
                                self.run.plane = 0;
                                self.run.stage = Stage::Planes;
                            }
                        }
                    }
                    // A phase's rows are done: the next phase starts (the
                    // planar buffers are one unit, the tile ranges' finish too).
                    if phase == 2 || phase == 5 || rows_end == height {
                        if phase != 5 {
                            self.run.pro_phase += 1;
                        }
                        self.run.pro_row = 0;
                    } else {
                        self.run.pro_row = rows_end;
                    }
                }
                Stage::Planes => {
                    let plane = self.run.plane;
                    let step = config.plane_step;
                    let nviews = neighbours.len();
                    #[cfg(feature = "rayon")]
                    if units >= planes.saturating_mul(nviews + 2)
                        && plane == 0
                        && self.run.plane_sub == 0
                        && planes >= 8
                        && rayon::current_num_threads() > 1
                    {
                        self.run_planes_parallel(
                            calibration,
                            relative,
                            neighbours,
                            &config,
                            grid_len,
                            k,
                        );
                        continue;
                    }
                    if self.run.plane_sub == 0 {
                        units -= 1;
                        // The plane's first unit: its control grids, spans and
                        // the reset of its active pixels.
                        if self.run.upper_plane == usize::MAX || plane > self.run.upper_plane {
                            if self.run.upper_plane == usize::MAX {
                                self.control_grids(relative, calibration, &config, 0, true);
                            } else {
                                core::mem::swap(&mut self.lower, &mut self.upper);
                                self.run.lower_plane = self.run.upper_plane;
                            }
                            self.run.upper_plane = (self.run.lower_plane + step).min(planes - 1);
                            self.control_grids(
                                relative,
                                calibration,
                                &config,
                                self.run.upper_plane,
                                false,
                            );
                        }
                        self.best.resize(k * pixels, UNSEEN_LIST);
                        self.counts.resize(pixels, 0);
                        self.mean.resize(pixels, 0);
                        self.plane_spans(plane, width, height, &config);
                        if self.active.pixels() > 0 {
                            // With every view kept (`k` at least the views) the
                            // mean is the sum of the seen costs: no lists.
                            let keep_all = k >= self.run.views;
                            for y in 0..height {
                                for &(x0, x1) in self.active.row(y) {
                                    if keep_all {
                                        self.mean[y * width + x0..y * width + x1].fill(0);
                                    } else {
                                        for j in 0..k {
                                            self.best[j * pixels + y * width + x0
                                                ..j * pixels + y * width + x1]
                                                .fill(UNSEEN_LIST);
                                        }
                                    }
                                    self.counts[y * width + x0..y * width + x1].fill(0);
                                }
                            }
                            self.run.plane_sub = 1;
                        } else {
                            end_plane(&mut self.run, planes);
                        }
                    } else if self.run.plane_sub <= nviews {
                        // One neighbour's cost on the plane, in order: the
                        // views fold into the best-k lists as they come.
                        let (lower_plane, upper_plane) =
                            (self.run.lower_plane, self.run.upper_plane);
                        let t = if upper_plane > lower_plane {
                            (plane - lower_plane) as f32 / (upper_plane - lower_plane) as f32
                        } else {
                            0.0
                        };
                        let mode = family_cost(&config, self.run.family);
                        let v = self.run.plane_sub - 1;
                        if mode == CensusCost::Warp {
                            // The warp in bands of rows, then the census and
                            // the merge: one unit each (coalesced when units > 1).
                            let image = neighbours[v].image.as_borrowed();
                            if self.run.plane_row < height {
                                let bands = (height - self.run.plane_row).div_ceil(WARP_ROWS);
                                let take = units.min(bands);
                                units -= take;
                                let end = self
                                    .run
                                    .plane_row
                                    .saturating_add(take.saturating_mul(WARP_ROWS))
                                    .min(height);
                                let rows = self.run.plane_row..end;
                                self.view_warp_rows(
                                    image.as_borrowed(),
                                    v,
                                    grid_len,
                                    t,
                                    &config,
                                    rows,
                                );
                                self.run.plane_row = end;
                            } else if self.run.census_row < height {
                                let bands = (height - self.run.census_row).div_ceil(WARP_ROWS);
                                let take = units.min(bands);
                                units -= take;
                                let end = self
                                    .run
                                    .census_row
                                    .saturating_add(take.saturating_mul(WARP_ROWS))
                                    .min(height);
                                let rows = self.run.census_row..end;
                                self.view_census_rows(width, height, &config, rows);
                                self.run.census_row = end;
                            } else {
                                units -= 1;
                                self.view_merge(width, height, &config, k);
                                self.run.plane_row = 0;
                                self.run.census_row = 0;
                                self.run.plane_sub += 1;
                            }
                        } else {
                            units -= 1;
                            self.view_cost(
                                neighbours[v].image.as_borrowed(),
                                v,
                                grid_len,
                                t,
                                &config,
                                mode,
                                k,
                            );
                            self.run.plane_sub += 1;
                        }
                    } else {
                        // A band of rows of the mean of each searched pixel's best
                        // views (the kept ones are first), then its cost on the plane.
                        let bands = (height - self.run.plane_row).div_ceil(PLANE_ROWS);
                        let take = units.min(bands);
                        units -= take;
                        let keep_all = k >= self.run.views;
                        let min_views = config.min_views.max(1);
                        let out_row = &mut self.planar;
                        let pix_base = &self.pix_base;
                        let pix_off = &self.pix_off;
                        let y_end = self
                            .run
                            .plane_row
                            .saturating_add(take.saturating_mul(PLANE_ROWS))
                            .min(height);
                        for y in self.run.plane_row..y_end {
                            for &(x0, x1) in self.active.row(y) {
                                let range = y * width + x0..y * width + x1;
                                if !keep_all {
                                    self.mean[range.clone()].fill(0);
                                    for j in 0..k {
                                        let row = &self.best
                                            [j * pixels + range.start..j * pixels + range.end];
                                        for ((sum, &b), &count) in self.mean[range.clone()]
                                            .iter_mut()
                                            .zip(row)
                                            .zip(&self.counts[range.clone()])
                                        {
                                            if j < usize::from(count) {
                                                *sum += b;
                                            }
                                        }
                                    }
                                }
                                for i in range {
                                    let count = self.counts[i];
                                    if usize::from(count) < min_views {
                                        continue;
                                    }
                                    let offset = plane as i32 - pix_base[i];
                                    if offset < 0 || offset as usize >= usize::from(self.pix_len[i])
                                    {
                                        continue;
                                    }
                                    let kept = usize::from(count).min(k);
                                    // Rounded to nearest; one or two kept views (the
                                    // usual case) without a division.
                                    let sum = self.mean[i] as u32 + kept as u32 / 2;
                                    let mean = match kept {
                                        1 => sum,
                                        2 => sum >> 1,
                                        _ => sum / kept as u32,
                                    };
                                    out_row[pix_off[i] + offset as usize] =
                                        mean.min(u32::from(UNSEEN_COST)) as u8;
                                }
                            }
                        }
                        self.run.plane_row = y_end;
                        if y_end == height {
                            end_plane(&mut self.run, planes);
                        }
                    }
                }
                Stage::Transpose => {
                    units -= 1;
                    // The planar costs are already in the windows' layout.
                    core::mem::swap(&mut self.planar, &mut self.volume);
                    if config.paths.is_some() {
                        self.run.aggregated = 0;
                        self.run.stage = Stage::Aggregate;
                    } else {
                        self.sums.clear();
                        self.sums.extend(self.volume.iter().map(|&c| i16::from(c)));
                        self.run.row = 0;
                        self.run.stage = self.pick_stage();
                    }
                }
                Stage::Aggregate => {
                    let remaining = 2 * height - self.run.aggregated;
                    let take = units.min(remaining);
                    units -= take;
                    if let Some(paths) = config.paths {
                        let row = self.run.aggregated;
                        let bands = Bands {
                            stride: self.band_stride,
                            total: self.band_total,
                            off: &self.pix_off,
                            base: &self.pix_base,
                            len: &self.pix_len,
                        };
                        #[cfg(feature = "rayon")]
                        let ran_parallel = if row == 0
                            && take == 2 * height
                            && height >= 32
                            && rayon::current_num_threads() > 1
                        {
                            let p1 = i32::from(config.p1);
                            let p2 = i32::from(config.p2);
                            #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
                            let ran_nway = if paths == SgmPaths::Four
                                && width >= 32
                                && rayon::current_num_threads() >= 4
                            {
                                aggregate_band_four_parallel(
                                    &self.volume,
                                    &bands,
                                    width,
                                    height,
                                    p1,
                                    p2,
                                    &mut self.bwd_rows,
                                    &mut self.sums,
                                    &mut self.bwd_sums,
                                )
                            } else if paths == SgmPaths::Eight
                                && width >= 32
                                && rayon::current_num_threads() >= 4
                            {
                                aggregate_band_eight_parallel(
                                    &self.volume,
                                    &bands,
                                    width,
                                    height,
                                    p1,
                                    p2,
                                    &mut self.rows,
                                    &mut self.bwd_rows,
                                    &mut self.diag_fwd_rows,
                                    &mut self.diag_bwd_rows,
                                    &mut self.sums,
                                    &mut self.bwd_sums,
                                    &mut self.diag_fwd_sums,
                                    &mut self.diag_bwd_sums,
                                )
                            } else {
                                false
                            };
                            #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
                            let ran_nway = false;
                            if !ran_nway {
                                self.sums.clear();
                                self.sums.resize(self.band_total, 0);
                                self.bwd_sums.clear();
                                self.bwd_sums.resize(self.band_total, 0);
                                let volume = &self.volume;
                                let (fwd_rows, fwd_sums, bwd_rows, bwd_sums) = (
                                    &mut self.rows,
                                    &mut self.sums,
                                    &mut self.bwd_rows,
                                    &mut self.bwd_sums,
                                );
                                rayon::join(
                                    || {
                                        aggregate_band_rows(
                                            volume, &bands, width, height, paths, p1, p2, fwd_rows,
                                            fwd_sums, 0, height,
                                        );
                                    },
                                    || {
                                        aggregate_band_rows(
                                            volume,
                                            &bands,
                                            width,
                                            height,
                                            paths,
                                            p1,
                                            p2,
                                            bwd_rows,
                                            bwd_sums,
                                            height,
                                            2 * height,
                                        );
                                    },
                                );
                                for (s, &b) in self.sums.iter_mut().zip(&self.bwd_sums) {
                                    *s = s.saturating_add(b);
                                }
                            }
                            true
                        } else {
                            false
                        };
                        #[cfg(not(feature = "rayon"))]
                        let ran_parallel = false;
                        if !ran_parallel {
                            aggregate_band_rows(
                                &self.volume,
                                &bands,
                                width,
                                height,
                                paths,
                                i32::from(config.p1),
                                i32::from(config.p2),
                                &mut self.rows,
                                &mut self.sums,
                                row,
                                row + take,
                            );
                        }
                    }
                    self.run.aggregated += take;
                    if self.run.aggregated == 2 * height {
                        self.run.row = 0;
                        self.run.stage = self.pick_stage();
                    }
                }
                Stage::Candidates => {
                    units -= 1;
                    let (width, height) = (self.run.width, self.run.height);
                    let rows = (self.candidates.len() / width.max(1) + CANDIDATE_ROWS).min(height);
                    self.candidates.resize(rows * width, Candidate::NONE);
                    if rows == height {
                        self.run.stage = Stage::Pick;
                    }
                }
                Stage::Pick => {
                    const PICK_ROWS: usize = 8;
                    let remaining = height - self.run.row;
                    let bands = remaining.div_ceil(PICK_ROWS);
                    let take = units.min(bands);
                    units -= take;
                    let path_count = config.paths.map_or(0, SgmPaths::count);
                    let offset = path_count * i32::from(config.p2);
                    let y_start = self.run.row;
                    let y_end = y_start
                        .saturating_add(take.saturating_mul(PICK_ROWS))
                        .min(height);
                    let family = self.run.family;
                    let dots = &self.dots;
                    let rays = &self.rays.rays;
                    let pix_base = &self.pix_base;
                    let pix_len = &self.pix_len;
                    let pix_off = &self.pix_off;
                    let sums = &self.sums;
                    let volume = &self.volume;
                    let eval_pick_row = |y: usize, cand_row: &mut [Candidate]| {
                        let row_off = y * width;
                        for (x, cand) in cand_row.iter_mut().enumerate() {
                            let i = row_off + x;
                            let dot = dots[i];
                            if !(dot > 0.0 && rays[i][0].is_finite()) {
                                continue;
                            }
                            let base = pix_base[i];
                            let len = usize::from(pix_len[i]);
                            if len == 0 {
                                continue;
                            }
                            let o = pix_off[i];
                            let costs = &sums[o..o + len];
                            let Some(Labels {
                                best,
                                position,
                                margin,
                            }) = pick_labels(costs, offset)
                            else {
                                continue;
                            };
                            let absolute = base + best as i32;
                            if absolute == 0
                                || absolute == planes as i32 - 1
                                || margin < config.min_margin
                            {
                                continue;
                            }
                            // The aggregated costs flatten towards their minimum, which
                            // biases the parabola toward whole planes; refine on the raw
                            // costs when they bracket the winner.
                            let raw = &volume[o..o + len];
                            let position = refine_raw(raw, best).unwrap_or(position);
                            let rho = config
                                .family_inverse_offset(family, f64::from(base) + position)
                                * dot;
                            if !(rho.is_finite() && rho > 0.0) {
                                continue;
                            }
                            let z = 1.0 / rho;
                            if !(z >= config.min_depth && z <= config.max_depth) {
                                continue;
                            }
                            let score = match config.combine {
                                FamilyCombine::Cost => f64::from(costs[best]),
                                FamilyCombine::Margin => -f64::from(margin),
                            };
                            if score < cand.score {
                                *cand = Candidate { score, z, margin };
                            }
                        }
                    };
                    #[cfg(feature = "rayon")]
                    if (y_end - y_start) * width >= 8_000 && rayon::current_num_threads() > 1 {
                        use rayon::prelude::*;
                        let band_rows = (y_end - y_start)
                            .div_ceil(rayon::current_num_threads() * 2)
                            .max(8);
                        self.candidates[y_start * width..y_end * width]
                            .par_chunks_mut(band_rows * width)
                            .enumerate()
                            .for_each(|(b, chunk)| {
                                let by0 = y_start + b * band_rows;
                                for (dy, row) in chunk.chunks_mut(width).enumerate() {
                                    eval_pick_row(by0 + dy, row);
                                }
                            });
                    } else {
                        for (dy, row) in self.candidates[y_start * width..y_end * width]
                            .chunks_mut(width)
                            .enumerate()
                        {
                            eval_pick_row(y_start + dy, row);
                        }
                    }
                    #[cfg(not(feature = "rayon"))]
                    for (dy, row) in self.candidates[y_start * width..y_end * width]
                        .chunks_mut(width)
                        .enumerate()
                    {
                        eval_pick_row(y_start + dy, row);
                    }
                    self.run.row = y_end;
                    if self.run.row == height {
                        self.run.family += 1;
                        if self.run.family < self.run.family_count {
                            self.run.stage = Stage::Prologue;
                        } else {
                            self.run.row = 0;
                            self.run.stage = Stage::Output;
                        }
                    }
                }
                Stage::Output => {
                    const OUTPUT_ROWS: usize = 8;
                    let remaining = height - self.run.row;
                    let bands = remaining.div_ceil(OUTPUT_ROWS);
                    let take = units.min(bands);
                    units -= take;
                    if self.run.row == 0 {
                        out.reset(width, height);
                        self.run.valid = 0;
                    }
                    let y_start = self.run.row;
                    let y_end = y_start
                        .saturating_add(take.saturating_mul(OUTPUT_ROWS))
                        .min(height);
                    let mut projs = [FastProject::new(calibration); MAX_SWEEP_VIEWS];
                    let mut rel_f32 = [PoseF32::IDENTITY; MAX_SWEEP_VIEWS];
                    let nviews = relative.len();
                    for v in 0..nviews {
                        let nb_cal = self.run.nb_calibrations[v].as_ref().unwrap_or(calibration);
                        projs[v] = FastProject::new(nb_cal);
                        rel_f32[v] = PoseF32::from_se3(&relative[v]);
                    }
                    let min_views = config.min_views.max(1);
                    const BORDER_EPS: f32 = 0.05;
                    let candidates = &self.candidates;
                    let rays = &self.rays.rays;
                    let ray_valid = &self.ray_valid;
                    let nb_sizes = self.run.nb_sizes;
                    let nb_calibrations = &self.run.nb_calibrations;
                    let eval_output_row = |y: usize,
                                           depth_row: &mut [f32],
                                           conf_row: &mut [f32],
                                           views_row: &mut [u8]|
                     -> usize {
                        let row_off = y * width;
                        let mut valid_row = 0usize;
                        for x in 0..width {
                            let i = row_off + x;
                            let cand = candidates[i];
                            if cand.score == f64::INFINITY {
                                continue;
                            }
                            let ray = rays[i];
                            let z = cand.z;
                            let (px32, py32, pz32) =
                                ((ray[0] * z) as f32, (ray[1] * z) as f32, z as f32);
                            let mut seen = 0usize;
                            for v in 0..nviews {
                                if !ray_valid.is_empty() && ray_valid[v * pixels + i] == 0 {
                                    continue;
                                }
                                let (nb_w, nb_h) = nb_sizes[v];
                                let max_x = (nb_w - 1) as f32;
                                let max_y = (nb_h - 1) as f32;
                                let [cx, cy, cz] = rel_f32[v].apply(px32, py32, pz32);
                                if cz > 1e-4 {
                                    let [u, vv] = projs[v].project(cx, cy, cz);
                                    if u >= BORDER_EPS
                                        && vv >= BORDER_EPS
                                        && u <= max_x - BORDER_EPS
                                        && vv <= max_y - BORDER_EPS
                                    {
                                        seen += 1;
                                        continue;
                                    }
                                    if u < -BORDER_EPS
                                        || vv < -BORDER_EPS
                                        || u > max_x + BORDER_EPS
                                        || vv > max_y + BORDER_EPS
                                    {
                                        continue;
                                    }
                                } else if cz < -1e-4 {
                                    continue;
                                }
                                // Near the image border or z ~= 0: use exact f64 check.
                                let point = Point3 {
                                    x: ray[0] * z,
                                    y: ray[1] * z,
                                    z,
                                };
                                let p = transform(&relative[v], point);
                                let nb_cal = nb_calibrations[v].as_ref().unwrap_or(calibration);
                                if project_camera_point_checked(p, nb_cal).is_some_and(|px| {
                                    px.u >= 0.0
                                        && px.v >= 0.0
                                        && px.u <= (nb_w - 1) as f64
                                        && px.v <= (nb_h - 1) as f64
                                }) {
                                    seen += 1;
                                }
                            }
                            if seen < min_views {
                                continue;
                            }
                            depth_row[x] = z as f32;
                            conf_row[x] = cand.margin;
                            views_row[x] = seen as u8;
                            valid_row += 1;
                        }
                        valid_row
                    };
                    let slice_range = y_start * width..y_end * width;
                    #[cfg(feature = "rayon")]
                    let added: usize =
                        if (y_end - y_start) * width >= 8_000 && rayon::current_num_threads() > 1 {
                            use rayon::prelude::*;
                            let band_rows = (y_end - y_start)
                                .div_ceil(rayon::current_num_threads() * 2)
                                .max(8);
                            out.depth[slice_range.clone()]
                                .par_chunks_mut(band_rows * width)
                                .zip(
                                    out.confidence[slice_range.clone()]
                                        .par_chunks_mut(band_rows * width),
                                )
                                .zip(out.views[slice_range].par_chunks_mut(band_rows * width))
                                .enumerate()
                                .map(|(b, ((dc, cc), vc))| {
                                    let by0 = y_start + b * band_rows;
                                    let mut band_valid = 0usize;
                                    for (dy, ((d, c), v)) in dc
                                        .chunks_mut(width)
                                        .zip(cc.chunks_mut(width))
                                        .zip(vc.chunks_mut(width))
                                        .enumerate()
                                    {
                                        band_valid += eval_output_row(by0 + dy, d, c, v);
                                    }
                                    band_valid
                                })
                                .sum()
                        } else {
                            out.depth[slice_range.clone()]
                                .chunks_mut(width)
                                .zip(out.confidence[slice_range.clone()].chunks_mut(width))
                                .zip(out.views[slice_range].chunks_mut(width))
                                .enumerate()
                                .map(|(dy, ((d, c), v))| eval_output_row(y_start + dy, d, c, v))
                                .sum()
                        };
                    #[cfg(not(feature = "rayon"))]
                    let added: usize = out.depth[slice_range.clone()]
                        .chunks_mut(width)
                        .zip(out.confidence[slice_range.clone()].chunks_mut(width))
                        .zip(out.views[slice_range].chunks_mut(width))
                        .enumerate()
                        .map(|(dy, ((d, c), v))| eval_output_row(y_start + dy, d, c, v))
                        .sum();
                    self.run.valid += added;
                    self.run.row = y_end;
                    if self.run.row == height {
                        if config.speckle_max_size > 0 && config.speckle_rel_diff > 0.0 {
                            let removed = self.filter_speckles(
                                out,
                                config.speckle_max_size,
                                config.speckle_rel_diff,
                            );
                            self.run.valid = self.run.valid.saturating_sub(removed);
                        }
                        self.run.report = SweepReport {
                            pixels,
                            valid: self.run.valid,
                            planes,
                            views: self.run.views,
                            plane_pairs: self.evaluated,
                        };
                        self.band = None;
                        self.run.stage = Stage::Done;
                    }
                }
            }
        }
    }

    /// Clears 4-connected depth islands of at most `max_size` pixels whose
    /// adjacent depths stay within `rel_diff * min(d0, d1)`, returning the
    /// number of cleared pixels. Reuses scratch storage (zero allocations
    /// once grown to `width * height`).
    fn filter_speckles(&mut self, out: &mut DepthMap, max_size: usize, rel_diff: f32) -> usize {
        let (width, height) = (out.width(), out.height());
        let pixels = width * height;
        if pixels == 0 || max_size == 0 || !(rel_diff.is_finite() && rel_diff > 0.0) {
            return 0;
        }
        if self.speckle_visited.len() < pixels {
            self.speckle_visited.resize(pixels, 0);
        }
        if self.speckle_queue.capacity() < pixels {
            self.speckle_queue
                .reserve(pixels - self.speckle_queue.capacity());
        }
        self.speckle_stamp = self.speckle_stamp.wrapping_add(1);
        if self.speckle_stamp == 0 {
            self.speckle_visited[..pixels].fill(0);
            self.speckle_stamp = 1;
        }
        let stamp = self.speckle_stamp;
        let visited = &mut self.speckle_visited[..pixels];
        let queue = &mut self.speckle_queue;
        let mut removed = 0usize;
        for start in 0..pixels {
            if visited[start] == stamp || out.depth[start] <= 0.0 {
                continue;
            }
            visited[start] = stamp;
            queue.clear();
            queue.push(start as u32);
            let mut head = 0usize;
            while head < queue.len() {
                let idx = queue[head] as usize;
                head += 1;
                let d0 = out.depth[idx];
                let y = idx / width;
                let x = idx - y * width;
                let mut try_push = |nidx: usize| {
                    if visited[nidx] != stamp {
                        let d1 = out.depth[nidx];
                        if d1 > 0.0 && (d1 - d0).abs() <= rel_diff * d0.min(d1) {
                            visited[nidx] = stamp;
                            queue.push(nidx as u32);
                        }
                    }
                };
                if x > 0 {
                    try_push(idx - 1);
                }
                if x + 1 < width {
                    try_push(idx + 1);
                }
                if y > 0 {
                    try_push(idx - width);
                }
                if y + 1 < height {
                    try_push(idx + width);
                }
            }
            if queue.len() <= max_size {
                for &idx in queue.iter() {
                    out.clear_pixel(idx as usize);
                }
                removed += queue.len();
            }
        }
        removed
    }

    /// Up to `units` units of the coarse sweep of a coarse-to-fine sweep, and
    /// the start of the fine sweep once it is done. Returns whether the coarse
    /// sweep finished.
    fn coarse_unit(&mut self, units: usize) -> EidosResult<bool> {
        let PlaneSweep {
            coarse,
            coarse_out,
            coarse_grey,
            run,
            ..
        } = self;
        let (Some(coarse), Some(coarse_calibration)) = (coarse.as_mut(), run.coarse_calibration)
        else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "coarse-to-fine plane sweep has no coarse sweep",
            });
        };
        let (cw, ch) = run.coarse_size;
        let neighbours = coarse_grey[1..]
            .iter()
            .zip(&run.coarse_poses[1..])
            .enumerate()
            .map(|(v, (grey, &pose))| {
                let (nw, nh) = run.coarse_nb_sizes[v];
                Ok(SweepView {
                    image: BorrowedLuma::tight_grey(grey, nw, nh)?,
                    reference_from_camera: pose,
                    calibration: run.coarse_nb_calibrations[v].as_ref(),
                })
            })
            .collect::<EidosResult<Vec<_>>>()?;
        if !run.coarse_begun {
            let reference = SweepView {
                image: BorrowedLuma::tight_grey(&coarse_grey[0], cw, ch)?,
                reference_from_camera: run.coarse_poses[0],
                calibration: None,
            };
            coarse.begin(&coarse_calibration, reference, &neighbours, None)?;
            run.coarse_begun = true;
        }
        if coarse
            .advance(&coarse_calibration, &neighbours, coarse_out, units)?
            .is_some()
        {
            run.stage = Stage::Prologue;
            return Ok(true);
        }
        Ok(false)
    }

    /// The warp grids of every view at control plane `plane` (its inverse
    /// offset, the same for every family), into the lower or the upper
    /// grids. A node whose ray cannot meet the plane in front is `NaN`.
    fn control_grids(
        &mut self,
        relative: &[Se3Transform],
        calibration: &CameraCalibration,
        config: &PlaneSweepConfig,
        plane: usize,
        lower: bool,
    ) {
        let inverse_offset = config.family_inverse_offset(self.run.family, plane as f64);
        let (gw, gh) = (self.xs.nodes.len(), self.ys.nodes.len());
        let (width, height) = (self.xs.cell.len(), self.ys.cell.len());
        let (tiles_x, tiles_y) = (width.div_ceil(TILE), height.div_ceil(TILE));
        let step = config.plane_step;
        let p_lo = if lower {
            plane
        } else {
            plane.saturating_sub(step)
        };
        let p_hi = (plane + step).min(config.planes - 1);
        let use_mask = config.planes <= 128 && self.tile_mask.len() == tiles_x * tiles_y;
        let range_mask = if use_mask {
            plane_range_mask(p_lo, p_hi)
        } else {
            0
        };
        self.tile_on.clear();
        let mut any_tile = false;
        for t in 0..tiles_x * tiles_y {
            let on = if use_mask {
                (self.tile_mask[t] & range_mask) != 0
            } else {
                self.tile_lo[t] <= p_hi && self.tile_hi[t] >= p_lo
            };
            any_tile |= on;
            self.tile_on.push(on);
        }
        if !any_tile {
            return;
        }
        let halo = config.cost_radius + config.census_radius;
        let grids = if lower {
            &mut self.lower
        } else {
            &mut self.upper
        };
        let grid_len = gw * gh;
        let mut projs = [FastProject::new(calibration); MAX_SWEEP_VIEWS];
        let mut rel_f32 = [PoseF32::IDENTITY; MAX_SWEEP_VIEWS];
        let nviews = relative.len();
        for v in 0..nviews {
            let nb_cal = self.run.nb_calibrations[v].as_ref().unwrap_or(calibration);
            projs[v] = FastProject::new(nb_cal);
            rel_f32[v] = PoseF32::from_se3(&relative[v]);
        }
        for (j, &ny) in self.ys.nodes.iter().enumerate() {
            let y_min = if j > 0 { self.ys.nodes[j - 1] } else { 0 };
            let y_max = if j + 1 < gh {
                self.ys.nodes[j + 1]
            } else {
                height - 1
            };
            let ty_lo = y_min.saturating_sub(halo) / TILE;
            let ty_hi = (y_max + halo).min(height - 1) / TILE;
            for (i, &nx) in self.xs.nodes.iter().enumerate() {
                let x_min = if i > 0 { self.xs.nodes[i - 1] } else { 0 };
                let x_max = if i + 1 < gw {
                    self.xs.nodes[i + 1]
                } else {
                    width - 1
                };
                let tx_lo = x_min.saturating_sub(halo) / TILE;
                let tx_hi = (x_max + halo).min(width - 1) / TILE;
                let mut needed = false;
                'tile_check: for ty in ty_lo..=ty_hi {
                    let row = ty * tiles_x;
                    for tx in tx_lo..=tx_hi {
                        if self.tile_on[row + tx] {
                            needed = true;
                            break 'tile_check;
                        }
                    }
                }
                let node_idx = j * gw + i;
                if !needed {
                    for v in 0..nviews {
                        grids[v * grid_len + node_idx] = [0.0, 0.0];
                    }
                    continue;
                }
                let ray = self.rays.rays[ny * width + nx];
                let dot = self.dots[ny * width + nx];
                if ray[0].is_finite() && dot > 0.0 {
                    let z = 1.0 / (inverse_offset * dot);
                    let (px32, py32, pz32) = ((ray[0] * z) as f32, (ray[1] * z) as f32, z as f32);
                    for v in 0..nviews {
                        let [cx, cy, cz] = rel_f32[v].apply(px32, py32, pz32);
                        grids[v * grid_len + node_idx] = if cz > 1e-6 {
                            let uv = projs[v].project(cx, cy, cz);
                            if uv[0].is_finite() && uv[1].is_finite() {
                                uv
                            } else {
                                [f32::NAN; 2]
                            }
                        } else {
                            let point = Point3 {
                                x: ray[0] * z,
                                y: ray[1] * z,
                                z,
                            };
                            let nb_cal =
                                self.run.nb_calibrations[v].as_ref().unwrap_or(calibration);
                            project_camera_point_checked(transform(&relative[v], point), nb_cal)
                                .map_or([f32::NAN; 2], |p| [p.u as f32, p.v as f32])
                        };
                    }
                } else {
                    for v in 0..nviews {
                        grids[v * grid_len + node_idx] = [f32::NAN; 2];
                    }
                }
            }
        }
    }

    /// The cost volume's layout for the windows (`pix_base`, `pix_len`, set
    /// by `plane_ranges`): each pixel's costs start at `pix_off`, and the
    /// stride is the longest window.
    /// The window offsets of the pixels of `rows`: each pixel's offset is the
    /// running total of the windows before it (`total`), and `widest` is the
    /// largest window.
    fn window_offsets(
        &mut self,
        width: usize,
        height: usize,
        rows: core::ops::Range<usize>,
        total: &mut usize,
        widest: &mut usize,
    ) {
        if rows.start == 0 {
            self.pix_off.clear();
            self.pix_off.resize(width * height, 0);
        }
        for i in rows.start * width..rows.end * width {
            self.pix_off[i] = *total;
            *total += usize::from(self.pix_len[i]);
            *widest = (*widest).max(usize::from(self.pix_len[i]));
        }
    }

    /// The tile ranges of the current family, phase 1: the tiles' bounds start
    /// empty (or full, without a coarse band), and the coarse band's rows
    /// widen them (`rows`).
    fn plane_tiles(
        &mut self,
        width: usize,
        height: usize,
        planes: usize,
        config: &PlaneSweepConfig,
        rows: core::ops::Range<usize>,
    ) {
        let tiles_x = width.div_ceil(TILE);
        let tiles = tiles_x * height.div_ceil(TILE);
        let use_mask = planes <= 128;
        let slanted_full = self.band.is_none() && self.run.family > 0;
        if rows.start == 0 {
            self.tile_lo.clear();
            self.tile_lo.resize(tiles, 0);
            self.tile_hi.clear();
            self.tile_hi.resize(tiles, planes - 1);
            self.tile_mask.clear();
            if use_mask {
                self.tile_mask
                    .resize(tiles, plane_range_mask(0, planes - 1));
            }
            if self.band.is_some() || slanted_full {
                self.tile_lo.fill(planes);
                self.tile_hi.fill(0);
                if use_mask {
                    self.tile_mask.fill(0);
                }
                self.tile_rays.clear();
                self.tile_rays.resize(tiles, false);
            }
        }
        if slanted_full {
            let full_mask = if use_mask {
                plane_range_mask(0, planes - 1)
            } else {
                0
            };
            let last = planes - 1;
            for y in rows {
                let ty = (y / TILE) * tiles_x;
                for x in 0..width {
                    let i = y * width + x;
                    if self.dots[i] > 0.0 && self.rays.rays[i][0].is_finite() {
                        let t = ty + x / TILE;
                        self.tile_rays[t] = true;
                        self.tile_lo[t] = 0;
                        self.tile_hi[t] = last;
                        if use_mask {
                            self.tile_mask[t] = full_mask;
                        }
                    }
                }
            }
            return;
        }
        if let Some(band) = self.band {
            let (cw, ch) = (self.coarse_out.width(), self.coarse_out.height());
            let min_off = config.family_min_offset(self.run.family);
            let max_off = config.family_max_offset(self.run.family);
            let (far, near) = (1.0 / max_off, 1.0 / min_off);
            let scale = (planes - 1) as f64 / (near - far);
            let last = planes - 1;
            let bound_slanted = self.run.family > 0 && config.slanted_max_offset.is_some();
            let shift_x = if cw > 0 && width.is_multiple_of(cw) && (width / cw).is_power_of_two() {
                Some((width / cw).trailing_zeros())
            } else {
                None
            };
            let shift_y = if ch > 0 && height.is_multiple_of(ch) && (height / ch).is_power_of_two()
            {
                Some((height / ch).trailing_zeros())
            } else {
                None
            };
            let is_fronto = self.run.family == 0;
            let coarse_depth = &self.coarse_out.depth;
            let dots = &self.dots;
            let rays = &self.rays.rays;
            let eval_tile_row = |ty: usize,
                                 t_rays: &mut [bool],
                                 t_lo: &mut [usize],
                                 t_hi: &mut [usize],
                                 t_mask: &mut [u128]| {
                let y0 = (ty * TILE).max(rows.start);
                let y1 = ((ty + 1) * TILE).min(rows.end);
                for y in y0..y1 {
                    let cy_idx = match shift_y {
                        Some(sy) => y >> sy,
                        None => y * ch / height,
                    };
                    let cy = cy_idx * cw;
                    let row_off = y * width;
                    let mut cached_cx = usize::MAX;
                    let mut cached_range: Option<(usize, usize, u128)> = None;
                    for x in 0..width {
                        let i = row_off + x;
                        let dot = dots[i];
                        if !(dot > 0.0 && rays[i][0].is_finite()) {
                            continue;
                        }
                        let tx = x / TILE;
                        t_rays[tx] = true;
                        let cx = match shift_x {
                            Some(sx) => x >> sx,
                            None => x * cw / width,
                        };
                        if is_fronto && cx == cached_cx {
                            if let Some((lo, hi, mask)) = cached_range {
                                t_lo[tx] = t_lo[tx].min(lo);
                                t_hi[tx] = t_hi[tx].max(hi);
                                if use_mask {
                                    t_mask[tx] |= mask;
                                }
                            }
                            continue;
                        }
                        let z = f64::from(coarse_depth[cy + cx]);
                        if z.is_nan() || z <= 0.0 {
                            if is_fronto {
                                cached_cx = cx;
                                cached_range = None;
                            }
                            continue;
                        }
                        let d_off = z * dot;
                        if bound_slanted && (d_off > max_off * 1.25 || d_off < min_off * 0.5) {
                            continue;
                        }
                        let pos = (1.0 / d_off - far) * scale;
                        if !pos.is_finite() {
                            if is_fronto {
                                cached_cx = cx;
                                cached_range = None;
                            }
                            continue;
                        }
                        let center = pos.round().clamp(0.0, last as f64) as usize;
                        let lo = center.saturating_sub(band);
                        let hi = (center + band).min(last);
                        let mask = if use_mask {
                            plane_range_mask(lo, hi)
                        } else {
                            0
                        };
                        if is_fronto {
                            cached_cx = cx;
                            cached_range = Some((lo, hi, mask));
                        }
                        t_lo[tx] = t_lo[tx].min(lo);
                        t_hi[tx] = t_hi[tx].max(hi);
                        if use_mask {
                            t_mask[tx] |= mask;
                        }
                    }
                }
            };
            let ty_start = rows.start / TILE;
            let ty_end = rows.end.div_ceil(TILE);
            #[cfg(feature = "rayon")]
            let tile_range = ty_start * tiles_x..ty_end * tiles_x;
            #[cfg(feature = "rayon")]
            let ran_par = if (rows.end - rows.start) * width >= 8_000
                && ty_end - ty_start >= 4
                && rayon::current_num_threads() > 1
            {
                use rayon::prelude::*;
                if use_mask {
                    self.tile_rays[tile_range.clone()]
                        .par_chunks_mut(tiles_x)
                        .zip(self.tile_lo[tile_range.clone()].par_chunks_mut(tiles_x))
                        .zip(self.tile_hi[tile_range.clone()].par_chunks_mut(tiles_x))
                        .zip(self.tile_mask[tile_range].par_chunks_mut(tiles_x))
                        .enumerate()
                        .for_each(|(dty, (((tr, tl), th), tm))| {
                            eval_tile_row(ty_start + dty, tr, tl, th, tm);
                        });
                } else {
                    self.tile_rays[tile_range.clone()]
                        .par_chunks_mut(tiles_x)
                        .zip(self.tile_lo[tile_range.clone()].par_chunks_mut(tiles_x))
                        .zip(self.tile_hi[tile_range].par_chunks_mut(tiles_x))
                        .enumerate()
                        .for_each(|(dty, ((tr, tl), th))| {
                            eval_tile_row(ty_start + dty, tr, tl, th, &mut []);
                        });
                }
                true
            } else {
                false
            };
            #[cfg(not(feature = "rayon"))]
            let ran_par = false;
            if !ran_par {
                for ty in ty_start..ty_end {
                    let s = ty * tiles_x;
                    let e = s + tiles_x;
                    if use_mask {
                        eval_tile_row(
                            ty,
                            &mut self.tile_rays[s..e],
                            &mut self.tile_lo[s..e],
                            &mut self.tile_hi[s..e],
                            &mut self.tile_mask[s..e],
                        );
                    } else {
                        eval_tile_row(
                            ty,
                            &mut self.tile_rays[s..e],
                            &mut self.tile_lo[s..e],
                            &mut self.tile_hi[s..e],
                            &mut [],
                        );
                    }
                }
            }
        }
    }

    /// The tile ranges of the current family, phase 2: a tile with rays but
    /// no coarse depth inherits the union of its non-empty 8-neighbours'
    /// ranges (widened by `band` on the first hop), propagating outward across
    /// textureless patches so blank walls do not trigger a full 96-plane
    /// fallback. Only if the whole frame has no coarse depth does it fall back
    /// to every plane.
    fn plane_tiles_finish(&mut self, width: usize, height: usize, planes: usize) {
        let Some(band) = self.band else {
            return;
        };
        let last = planes - 1;
        let (tiles_x, tiles_y) = (width.div_ceil(TILE), height.div_ceil(TILE));
        let n = self.tile_lo.len();
        let use_mask = planes <= 128 && self.tile_mask.len() == n;
        let full_mask = if use_mask {
            plane_range_mask(0, last)
        } else {
            0
        };
        let mut any_empty = false;
        let mut any_valid = false;
        for t in 0..n {
            if self.tile_lo[t] <= self.tile_hi[t] {
                any_valid = true;
            } else if self.tile_rays[t] {
                any_empty = true;
            }
        }
        if !any_empty {
            return;
        }
        if !any_valid {
            for t in 0..n {
                if self.tile_rays[t] {
                    self.tile_lo[t] = 0;
                    self.tile_hi[t] = last;
                    if use_mask {
                        self.tile_mask[t] = full_mask;
                    }
                }
            }
            return;
        }
        // Propagate ranges (and exact plane masks) from valid tiles to empty ray-bearing tiles.
        self.tile_next_lo.clear();
        self.tile_next_lo.extend_from_slice(&self.tile_lo);
        self.tile_next_hi.clear();
        self.tile_next_hi.extend_from_slice(&self.tile_hi);
        if use_mask {
            self.tile_next_mask.clear();
            self.tile_next_mask.extend_from_slice(&self.tile_mask);
        }
        let mut first_hop = true;
        loop {
            let mut changed = false;
            let pad = if first_hop { band } else { 0 };
            for ty in 0..tiles_y {
                let y0 = ty.saturating_sub(1);
                let y1 = (ty + 1).min(tiles_y - 1);
                for tx in 0..tiles_x {
                    let t = ty * tiles_x + tx;
                    if !self.tile_rays[t] || self.tile_lo[t] <= self.tile_hi[t] {
                        continue;
                    }
                    let x0 = tx.saturating_sub(1);
                    let x1 = (tx + 1).min(tiles_x - 1);
                    let mut lo = planes;
                    let mut hi = 0usize;
                    let mut mask = 0u128;
                    for ny in y0..=y1 {
                        let row = ny * tiles_x;
                        for nx in x0..=x1 {
                            let nt = row + nx;
                            if self.tile_lo[nt] <= self.tile_hi[nt] {
                                lo = lo.min(self.tile_lo[nt]);
                                hi = hi.max(self.tile_hi[nt]);
                                if use_mask {
                                    mask |= self.tile_mask[nt];
                                }
                            }
                        }
                    }
                    if lo <= hi {
                        self.tile_next_lo[t] = lo.saturating_sub(pad);
                        self.tile_next_hi[t] = (hi + pad).min(last);
                        if use_mask {
                            let mut widened = mask;
                            for k in 1..=pad {
                                widened |= (mask << k) | (mask >> k);
                            }
                            self.tile_next_mask[t] = widened & full_mask;
                        }
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
            self.tile_lo.copy_from_slice(&self.tile_next_lo);
            self.tile_hi.copy_from_slice(&self.tile_next_hi);
            if use_mask {
                self.tile_mask.copy_from_slice(&self.tile_next_mask);
            }
            first_hop = false;
        }
        for t in 0..n {
            if self.tile_rays[t] && self.tile_lo[t] > self.tile_hi[t] {
                self.tile_lo[t] = 0;
                self.tile_hi[t] = last;
                if use_mask {
                    self.tile_mask[t] = full_mask;
                }
            }
        }
    }

    /// Each pixel's window of the rows `rows` (phase 3): its tile's range, or
    /// on depth-edge tiles whose `tile_mask` has mid-air gaps, the contiguous
    /// active run containing that pixel's coarse plane.
    fn plane_windows(
        &mut self,
        width: usize,
        height: usize,
        planes: usize,
        config: &PlaneSweepConfig,
        rows: core::ops::Range<usize>,
    ) {
        let tiles_x = width.div_ceil(TILE);
        if rows.start == 0 {
            self.pix_base.clear();
            self.pix_base.resize(width * height, 0);
            self.pix_len.clear();
            self.pix_len.resize(width * height, 0);
        }
        let use_mask = self.band.is_some()
            && planes <= 128
            && self.tile_mask.len() == tiles_x * height.div_ceil(TILE);
        let (cw, ch) = (self.coarse_out.width(), self.coarse_out.height());
        let (far, near) = (
            1.0 / config.family_max_offset(self.run.family),
            1.0 / config.family_min_offset(self.run.family),
        );
        let scale = (planes - 1) as f64 / (near - far);
        let last = planes - 1;
        let slanted = self.run.family > 0;
        let y_start = rows.start;
        let y_end = rows.end;
        let tile_lo = &self.tile_lo;
        let tile_hi = &self.tile_hi;
        let tile_mask = &self.tile_mask;
        let dots = &self.dots;
        let rays = &self.rays.rays;
        let coarse_depth = &self.coarse_out.depth;
        let shift_x =
            if use_mask && cw > 0 && width.is_multiple_of(cw) && (width / cw).is_power_of_two() {
                Some((width / cw).trailing_zeros())
            } else {
                None
            };
        let shift_y =
            if use_mask && ch > 0 && height.is_multiple_of(ch) && (height / ch).is_power_of_two() {
                Some((height / ch).trailing_zeros())
            } else {
                None
            };
        let eval_win_row = |y: usize, base_row: &mut [i32], len_row: &mut [u16]| {
            let cy = if use_mask {
                let cy_idx = match shift_y {
                    Some(sy) => y >> sy,
                    None => y * ch / height,
                };
                cy_idx * cw
            } else {
                0
            };
            let ty = (y / TILE) * tiles_x;
            let row_off = y * width;
            for x in 0..width {
                let i = row_off + x;
                if slanted && !(dots[i] > 0.0 && rays[i][0].is_finite()) {
                    base_row[x] = 0;
                    len_row[x] = 0;
                    continue;
                }
                let t = ty + x / TILE;
                let (mut lo, mut hi) = (tile_lo[t], tile_hi[t]);
                if use_mask && lo <= hi {
                    let m = tile_mask[t];
                    // If the tile has mid-air gaps (e.g. foreground + background),
                    // narrow pixels with a valid coarse depth to their own island.
                    if m != plane_range_mask(lo, hi) {
                        let cx = match shift_x {
                            Some(sx) => x >> sx,
                            None => x * cw / width,
                        };
                        let z = f64::from(coarse_depth[cy + cx]);
                        let dot = dots[i];
                        if z > 0.0 && dot > 0.0 {
                            let pos = (1.0 / (z * dot) - far) * scale;
                            if pos.is_finite() {
                                let c = pos.round().clamp(0.0, last as f64) as usize;
                                if (m >> c) & 1 != 0 {
                                    let mut r_lo = c;
                                    while r_lo > 0 && (m >> (r_lo - 1)) & 1 != 0 {
                                        r_lo -= 1;
                                    }
                                    let mut r_hi = c;
                                    while r_hi < last && (m >> (r_hi + 1)) & 1 != 0 {
                                        r_hi += 1;
                                    }
                                    lo = r_lo;
                                    hi = r_hi;
                                }
                            }
                        }
                    }
                }
                let (base, len) = if lo <= hi {
                    (lo as i32, (hi - lo + 1) as u16)
                } else {
                    (0, 0)
                };
                base_row[x] = base;
                len_row[x] = len;
            }
        };
        let slice_range = y_start * width..y_end * width;
        #[cfg(feature = "rayon")]
        if (y_end - y_start) * width >= 8_000 && rayon::current_num_threads() > 1 {
            use rayon::prelude::*;
            let band_rows = (y_end - y_start)
                .div_ceil(rayon::current_num_threads() * 2)
                .max(8);
            self.pix_base[slice_range.clone()]
                .par_chunks_mut(band_rows * width)
                .zip(self.pix_len[slice_range].par_chunks_mut(band_rows * width))
                .enumerate()
                .for_each(|(b, (bc, lc))| {
                    let by0 = y_start + b * band_rows;
                    for (dy, (b_row, l_row)) in
                        bc.chunks_mut(width).zip(lc.chunks_mut(width)).enumerate()
                    {
                        eval_win_row(by0 + dy, b_row, l_row);
                    }
                });
        } else {
            for (dy, (b, l)) in self.pix_base[slice_range.clone()]
                .chunks_mut(width)
                .zip(self.pix_len[slice_range].chunks_mut(width))
                .enumerate()
            {
                eval_win_row(y_start + dy, b, l);
            }
        }
        #[cfg(not(feature = "rayon"))]
        for (dy, (b, l)) in self.pix_base[slice_range.clone()]
            .chunks_mut(width)
            .zip(self.pix_len[slice_range].chunks_mut(width))
            .enumerate()
        {
            eval_win_row(y_start + dy, b, l);
        }
    }

    /// The tiles searched at `plane` (`tile_on`), and the pixels of the
    /// plane's work: the searched pixels (`active`), those whose census
    /// distances the box sums read (`needed`), and those whose warps the
    /// census reads (`warp`). Counts the searched pixels into `evaluated`.
    fn plane_spans(
        &mut self,
        plane: usize,
        width: usize,
        height: usize,
        config: &PlaneSweepConfig,
    ) {
        let (tiles_x, tiles_y) = (width.div_ceil(TILE), height.div_ceil(TILE));
        let n = tiles_x * tiles_y;
        let use_mask = plane < 128 && self.tile_mask.len() == n;
        self.tile_on.clear();
        if use_mask {
            let bit = 1u128 << plane;
            self.tile_on
                .extend((0..n).map(|t| (self.tile_mask[t] & bit) != 0));
        } else {
            self.tile_on
                .extend((0..n).map(|t| self.tile_lo[t] <= plane && plane <= self.tile_hi[t]));
        }
        self.active
            .set_tiles(&self.tile_on, tiles_x, TILE, width, height);
        let (cost, census) = (config.cost_radius, config.census_radius);
        self.needed.dilate_from(
            &self.active,
            cost,
            cost,
            width,
            height,
            &mut self.scratch_spans,
        );
        self.warp.dilate_from(
            &self.needed,
            census,
            census,
            width,
            height,
            &mut self.scratch_spans,
        );
        self.evaluated += self.active.pixels();
    }

    /// The cost of every searched reference pixel against view `v` at the
    /// plane `t` of the way from the lower to the upper control plane, into
    /// each pixel's `k` best costs (`best`, ascending) and its count of
    /// views that see it (`counts`). Only the plane's active pixels are
    /// touched; the census reads the warps of the `warp` pixels.
    fn view_cost(
        &mut self,
        image: BorrowedLuma<'_>,
        v: usize,
        grid_len: usize,
        t: f32,
        config: &PlaneSweepConfig,
        mode: CensusCost,
        k: usize,
    ) {
        if mode != CensusCost::Warp {
            return self.view_cost_words(image, v, grid_len, t, config, mode, k);
        }
        let (width, height) = (self.run.width, self.run.height);
        self.view_warp_rows(image, v, grid_len, t, config, 0..height);
        self.view_census_rows(width, height, config, 0..height);
        self.view_merge(width, height, config, k);
    }

    /// The warp of one view's census onto the plane, for the rows `rows`
    /// (`view_cost` in warp mode, one band of rows a unit).
    fn view_warp_rows(
        &mut self,
        image: BorrowedLuma<'_>,
        v: usize,
        grid_len: usize,
        t: f32,
        config: &PlaneSweepConfig,
        rows: core::ops::Range<usize>,
    ) {
        let (width, height) = (self.run.width, self.run.height);
        let (src_width, src_height) = (image.width(), image.height());
        let pixels = width * height;
        let radius = config.census_radius;
        let stride = width + 2 * radius;
        if rows.start == 0 {
            self.blended.clear();
            let lower = &self.lower[v * grid_len..(v + 1) * grid_len];
            let upper = &self.upper[v * grid_len..(v + 1) * grid_len];
            self.blended.extend(
                lower
                    .iter()
                    .zip(upper)
                    .map(|(a, b)| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]),
            );
            self.seen.resize(pixels, 0);
            // The warp lands in the padded image the census reads. Only the warp
            // pixels are written: the census reads nothing else.
            self.padded
                .resize(stride * (height + 2 * radius) + PAD_GUARD, 0);
        }
        let (data, image_stride) = (image.data(), image.stride());
        let warp = core::mem::take(&mut self.warp);
        let mask_rows = rows.clone();
        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
        crate::warp::warp_rows(
            data,
            image_stride,
            src_width,
            src_height,
            width,
            radius,
            &self.blended,
            &self.xs.nodes,
            &self.xs.cell,
            &self.ys.cell,
            &warp,
            rows,
            &mut self.row_nodes,
            &mut self.padded,
            &mut self.seen,
        );
        #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
        {
            let gw = self.xs.nodes.len();
            let (max_x, max_y) = ((src_width - 1) as f32, (src_height - 1) as f32);
            for y in rows {
                let spans = warp.row(y);
                if spans.is_empty() {
                    continue;
                }
                // The grid nodes interpolated to this row; along the row the
                // position is then linear within each cell.
                let (j, ty) = self.ys.cell[y];
                self.row_nodes.clear();
                self.row_nodes.extend(
                    self.blended[j * gw..(j + 1) * gw]
                        .iter()
                        .zip(&self.blended[(j + 1) * gw..(j + 2) * gw])
                        .map(|(a, b)| [a[0] + (b[0] - a[0]) * ty, a[1] + (b[1] - a[1]) * ty]),
                );
                let warped_row = (y + radius) * stride + radius;
                for &(x0, x1) in spans {
                    // The grid cells the span crosses, each cut to the span (the
                    // last cell takes its far node too).
                    for i in self.xs.cell[x0].0..=self.xs.cell[x1 - 1].0 {
                        let (cell_x0, cell_x1) = (self.xs.nodes[i], self.xs.nodes[i + 1]);
                        let last = if i + 2 == gw { cell_x1 + 1 } else { cell_x1 };
                        let (xa, xb) = (x0.max(cell_x0), x1.min(last));
                        let (a, b) = (self.row_nodes[i], self.row_nodes[i + 1]);
                        let span = (cell_x1 - cell_x0).max(1) as f32;
                        let step = [(b[0] - a[0]) / span, (b[1] - a[1]) / span];
                        // The position is monotonic along the cell, so where both
                        // ends sample inside the image away from its last row and
                        // column, every pixel between does: no checks, no clamps.
                        let interior = |x: usize| {
                            let t = (x - cell_x0) as f32;
                            let (px, py) = (a[0] + step[0] * t, a[1] + step[1] * t);
                            px >= 0.0 && py >= 0.0 && px < max_x && py < max_y
                        };
                        if xa < xb && interior(xa) && interior(xb - 1) {
                            // In 1/256 pixel: scaling by 256 is exact, so these
                            // are the positions above times 256, bit for bit.
                            let (ax, ay) = (a[0] * 256.0, a[1] * 256.0);
                            let (sx, sy) = (step[0] * 256.0, step[1] * 256.0);
                            let mut t = (xa - cell_x0) as f32;
                            let dst = &mut self.padded[warped_row + xa..warped_row + xb];
                            for d in dst {
                                *d = sample_interior(data, image_stride, ax + sx * t, ay + sy * t);
                                t += 1.0;
                            }
                            self.seen[y * width + xa..y * width + xb].fill(1);
                            continue;
                        }
                        for x in xa..xb {
                            let t = (x - cell_x0) as f32;
                            let (px, py) = (a[0] + step[0] * t, a[1] + step[1] * t);
                            // NaN fails every comparison.
                            let inside = px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y;
                            self.padded[warped_row + x] = if inside {
                                sample_raw(data, image_stride, (src_width, src_height), px, py)
                            } else {
                                0
                            };
                            self.seen[y * width + x] = u8::from(inside);
                        }
                    }
                }
            }
        }
        if !self.ray_valid.is_empty() {
            let mask_base = v * pixels;
            for y in mask_rows {
                let row_off = y * width;
                for &(x0, x1) in warp.row(y) {
                    for x in x0..x1 {
                        let at = row_off + x;
                        self.seen[at] &= self.ray_valid[mask_base + at];
                    }
                }
            }
        }
        self.warp = warp;
    }

    /// The census distances of one view's warp for the rows `rows` (the
    /// border of the padded warp is replicated first, with the first rows).
    fn view_census_rows(
        &mut self,
        width: usize,
        height: usize,
        config: &PlaneSweepConfig,
        rows: core::ops::Range<usize>,
    ) {
        let bits = census_bits(config.census_radius) as u16;
        if rows.start == 0 {
            let r = config.census_radius;
            let stride = width + 2 * r;
            let mut touch_top = false;
            let mut touch_bot = false;
            for y in 0..r.min(height) {
                if !self.needed.row(y).is_empty() {
                    touch_top = true;
                    break;
                }
            }
            for y in height.saturating_sub(r)..height {
                if !self.needed.row(y).is_empty() {
                    touch_bot = true;
                    break;
                }
            }
            for y in 0..height {
                let spans = self.needed.row(y);
                if spans.is_empty() {
                    continue;
                }
                let need_l = spans[0].0 < r;
                let need_r = spans[spans.len() - 1].1 > width.saturating_sub(r);
                if need_l || need_r {
                    let y0 = y.saturating_sub(r);
                    let y1 = (y + r + 1).min(height);
                    for py in y0..y1 {
                        let row = &mut self.padded[(py + r) * stride..(py + r + 1) * stride];
                        if need_l {
                            let left = row[r];
                            row[..r].fill(left);
                        }
                        if need_r {
                            let right = row[r + width - 1];
                            row[r + width..].fill(right);
                        }
                    }
                }
            }
            if touch_top {
                let first = r * stride;
                for py in 0..r {
                    self.padded.copy_within(first..first + stride, py * stride);
                }
            }
            if touch_bot {
                let last = (r + height - 1) * stride;
                for py in 0..r {
                    self.padded
                        .copy_within(last..last + stride, (r + height + py) * stride);
                }
            }
        }
        census_distances(
            &self.ref_planes,
            &self.padded,
            width,
            height,
            config.census_radius,
            &self.seen,
            bits,
            &self.needed,
            rows,
            &mut self.distances,
        );
    }

    /// The census distances' scaling to the merge's unit and the merge of one
    /// view's costs into the best views (the rest of `view_cost` in warp mode).
    fn view_merge(&mut self, width: usize, height: usize, config: &PlaneSweepConfig, k: usize) {
        if census_words_used(config) {
            // The word costs are in 1/16 of a bit: scale the warp's costs to
            // the same unit where they are read.
            for y in 0..height {
                for &(x0, x1) in self.needed.row(y) {
                    for d in &mut self.distances[y * width + x0..y * width + x1] {
                        *d *= 16;
                    }
                }
            }
        }
        self.merge_costs(width, height, k, config.cost_radius);
    }

    /// `view_cost` on census words (`CensusCost::Nearest`, `Blend`,
    /// `Upsampled`): each needed pixel's cost is looked up in the view's words
    /// at its warped position, in 1/16 of a census bit. No warp, no census
    /// per plane.
    #[allow(unsafe_code)]
    fn view_cost_words(
        &mut self,
        image: BorrowedLuma<'_>,
        v: usize,
        grid_len: usize,
        t: f32,
        config: &PlaneSweepConfig,
        mode: CensusCost,
        k: usize,
    ) {
        // On x86 the Hamming distances take POPCNT where the CPU has it (the
        // `count_ones` of the words is otherwise a SWAR sequence).
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if eidos_core::x86_feature_detected!("popcnt") {
            // SAFETY: POPCNT was detected at run time.
            unsafe { self.view_cost_words_popcnt(image, v, grid_len, t, config, mode, k) };
            return;
        }
        // On riscv64 with Zbb, `cpop` (a SWAR sequence otherwise).
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if eidos_frame::rvv::zbb() && !zbb_off() {
            // SAFETY: riscv_hwprobe reported Zbb.
            unsafe { self.view_cost_words_zbb(image, v, grid_len, t, config, mode, k) };
            return;
        }
        self.view_cost_words_body(image, v, grid_len, t, config, mode, k);
    }

    /// [`Self::view_cost_words_body`] compiled with Zbb (`cpop`).
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    #[allow(unsafe_code)]
    #[target_feature(enable = "zbb")]
    unsafe fn view_cost_words_zbb(
        &mut self,
        image: BorrowedLuma<'_>,
        v: usize,
        grid_len: usize,
        t: f32,
        config: &PlaneSweepConfig,
        mode: CensusCost,
        k: usize,
    ) {
        self.view_cost_words_body(image, v, grid_len, t, config, mode, k);
    }

    /// [`Self::view_cost_words_body`] compiled with POPCNT.
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    #[allow(unsafe_code)]
    #[target_feature(enable = "popcnt")]
    unsafe fn view_cost_words_popcnt(
        &mut self,
        image: BorrowedLuma<'_>,
        v: usize,
        grid_len: usize,
        t: f32,
        config: &PlaneSweepConfig,
        mode: CensusCost,
        k: usize,
    ) {
        self.view_cost_words_body(image, v, grid_len, t, config, mode, k);
    }

    #[inline(always)]
    fn view_cost_words_body(
        &mut self,
        image: BorrowedLuma<'_>,
        v: usize,
        grid_len: usize,
        t: f32,
        config: &PlaneSweepConfig,
        mode: CensusCost,
        k: usize,
    ) {
        let (width, height) = (self.run.width, self.run.height);
        let (src_width, src_height) = (image.width(), image.height());
        let pixels = width * height;
        let gw = self.xs.nodes.len();
        self.blended.clear();
        let lower = &self.lower[v * grid_len..(v + 1) * grid_len];
        let upper = &self.upper[v * grid_len..(v + 1) * grid_len];
        self.blended.extend(
            lower
                .iter()
                .zip(upper)
                .map(|(a, b)| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]),
        );
        self.seen.resize(pixels, 0);
        self.distances.resize(pixels, 0);
        let (max_x, max_y) = ((src_width - 1) as f32, (src_height - 1) as f32);
        // The view's words grid: the image, or twice it per axis.
        let scale = if mode == CensusCost::Upsampled {
            2.0_f32
        } else {
            1.0
        };
        let (grid_w, grid_h) = self.run.nb_word_dims[v];
        let word_off = self.run.nb_word_offsets[v];
        let blend = mode != CensusCost::Nearest;
        let use_words32 = config.census_radius <= 2;
        let unseen = u16::try_from(census_bits(config.census_radius) * 16).unwrap_or(u16::MAX);
        let gated_mask = (!self.ray_valid.is_empty()).then_some(v * pixels);
        let needed = core::mem::take(&mut self.needed);
        for y in 0..height {
            let spans = needed.row(y);
            if spans.is_empty() {
                continue;
            }
            let (j, ty) = self.ys.cell[y];
            self.row_nodes.clear();
            self.row_nodes.extend(
                self.blended[j * gw..(j + 1) * gw]
                    .iter()
                    .zip(&self.blended[(j + 1) * gw..(j + 2) * gw])
                    .map(|(a, b)| [a[0] + (b[0] - a[0]) * ty, a[1] + (b[1] - a[1]) * ty]),
            );
            for &(x0, x1) in spans {
                for i in self.xs.cell[x0].0..=self.xs.cell[x1 - 1].0 {
                    let (cell_x0, cell_x1) = (self.xs.nodes[i], self.xs.nodes[i + 1]);
                    let last = if i + 2 == gw { cell_x1 + 1 } else { cell_x1 };
                    let (xa, xb) = (x0.max(cell_x0), x1.min(last));
                    let (a, b) = (self.row_nodes[i], self.row_nodes[i + 1]);
                    let span = (cell_x1 - cell_x0).max(1) as f32;
                    let step = [(b[0] - a[0]) / span, (b[1] - a[1]) / span];
                    for x in xa..xb {
                        let s = (x - cell_x0) as f32;
                        let (px, py) = (a[0] + step[0] * s, a[1] + step[1] * s);
                        let at = y * width + x;
                        let allowed = gated_mask.is_none_or(|base| self.ray_valid[base + at] != 0);
                        // NaN fails every comparison.
                        let inside =
                            allowed && px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y;
                        self.seen[at] = u8::from(inside);
                        self.distances[at] = if inside {
                            if use_words32 {
                                word_cost_u32(
                                    self.ref_words32[at],
                                    &self.nb_words32[word_off..word_off + grid_w * grid_h],
                                    (grid_w, grid_h),
                                    (px * scale, py * scale),
                                    blend,
                                )
                            } else {
                                word_cost(
                                    self.ref_words[at],
                                    &self.nb_words[word_off..word_off + grid_w * grid_h],
                                    (grid_w, grid_h),
                                    (px * scale, py * scale),
                                    blend,
                                )
                            }
                        } else {
                            unseen
                        };
                    }
                }
            }
        }
        self.needed = needed;
        self.merge_costs(width, height, k, config.cost_radius);
    }

    /// The box sums of the census distances over the active pixels, and the
    /// merge of view `v`'s costs into each active pixel's `k` best (see
    /// `view_cost`).
    fn merge_costs(&mut self, width: usize, height: usize, k: usize, cost_radius: usize) {
        let pixels = width * height;
        let keep_all = k >= self.run.views;
        if keep_all {
            // Every seen view's cost goes into the mean's sum.
            box_merge_seen(
                &self.distances,
                width,
                height,
                cost_radius,
                &self.active,
                &mut self.box_cols,
                &mut self.box_cols_i16,
                &self.seen,
                &self.scale,
                self.fast_scale,
                &mut self.counts,
                &mut self.mean,
            );
            return;
        }
        if box_merge_best(
            &self.distances,
            width,
            height,
            cost_radius,
            &self.active,
            &mut self.box_cols_i16,
            &self.seen,
            self.fast_scale,
            UNSEEN_LIST,
            k,
            &mut self.counts,
            &mut self.best,
        ) {
            return;
        }
        box_span_sums(
            &self.distances,
            width,
            height,
            cost_radius,
            &self.active,
            &mut self.box_cols,
            &mut self.boxed,
        );
        // Merge into each pixel's ascending list of its `k` best costs.
        // An unseen pixel offers the largest cost, which leaves its list as
        // it is. The costs go in `carry`, then each list slot takes the
        // smaller of its value and the carry, and keeps the larger.
        self.carry.resize(pixels, 0);
        for y in 0..height {
            for &(x0, x1) in self.active.row(y) {
                let range = y * width + x0..y * width + x1;
                for i in range.clone() {
                    let seen = self.seen[i];
                    self.counts[i] += seen;
                    self.carry[i] = if seen != 0 {
                        self.scale[usize::from(self.boxed[i])] as i16
                    } else {
                        UNSEEN_LIST
                    };
                }
                for j in 0..k {
                    let best = &mut self.best[j * pixels + range.start..j * pixels + range.end];
                    merge_slot(&mut self.carry[range.clone()], best);
                }
            }
        }
    }

    /// Evaluates all depth planes in parallel across Rayon workers for both
    /// word-based census (`Nearest` / `Blend` / `Upsampled`) and `CensusCost::Warp`
    /// when `units` covers the family. Bit-for-bit identical to the serial
    /// `Stage::Planes` loop and zero steady-state allocations once `par_workers`
    /// is warm.
    #[cfg(feature = "rayon")]
    fn run_planes_parallel(
        &mut self,
        calibration: &CameraCalibration,
        relative: &[Se3Transform],
        neighbours: &[SweepView<'_>],
        config: &PlaneSweepConfig,
        grid_len: usize,
        k: usize,
    ) {
        use rayon::prelude::*;

        let (width, height) = (self.run.width, self.run.height);
        let pixels = width * height;
        let planes = config.planes;
        let step = config.plane_step;
        let nviews = neighbours.len();
        let mode = family_cost(config, self.run.family);
        let is_warp = mode == CensusCost::Warp;
        let census_radius = config.census_radius;
        let census_bits_u16 = census_bits(census_radius) as u16;
        let pad_stride = width + 2 * census_radius;
        let pad_len = pad_stride * (height + 2 * census_radius) + PAD_GUARD;
        let words_used = census_words_used(config);
        let ctrl_stride = nviews * grid_len;
        let num_ctrl = (planes - 1).div_ceil(step) + 1;

        // Precompute control grids at planes `0, step, 2*step, ..., planes - 1`
        // in parallel across Rayon workers (zero steady-state heap allocations).
        self.par_grids.resize(num_ctrl * ctrl_stride, [f32::NAN; 2]);
        {
            let family = self.run.family;
            let (gw, gh) = (self.xs.nodes.len(), self.ys.nodes.len());
            let (tiles_x, tiles_y) = (width.div_ceil(TILE), height.div_ceil(TILE));
            let tile_count = tiles_x * tiles_y;
            let halo = config.cost_radius + config.census_radius;
            let use_mask = planes <= 128 && self.tile_mask.len() == tile_count;
            let mut projs = [FastProject::new(calibration); MAX_SWEEP_VIEWS];
            let mut rel_f32 = [PoseF32::IDENTITY; MAX_SWEEP_VIEWS];
            for v in 0..nviews {
                let nb_cal = self.run.nb_calibrations[v].as_ref().unwrap_or(calibration);
                projs[v] = FastProject::new(nb_cal);
                rel_f32[v] = PoseF32::from_se3(&relative[v]);
            }
            let xs_nodes = &self.xs.nodes;
            let ys_nodes = &self.ys.nodes;
            let rays = &self.rays.rays;
            let dots = &self.dots;
            let tile_lo = &self.tile_lo;
            let tile_hi = &self.tile_hi;
            let tile_mask = &self.tile_mask;
            let nb_calibrations = &self.run.nb_calibrations;

            self.par_grids
                .par_chunks_mut(ctrl_stride)
                .enumerate()
                .for_each(|(g, grids)| {
                    let plane = (g * step).min(planes - 1);
                    let lower = g == 0;
                    let p_lo = if lower {
                        plane
                    } else {
                        plane.saturating_sub(step)
                    };
                    let p_hi = (plane + step).min(planes - 1);
                    let range_mask = if use_mask {
                        plane_range_mask(p_lo, p_hi)
                    } else {
                        0
                    };
                    // Stack bitset for up to 4096 tiles (up to 1024x1024 sweep) -> zero allocs!
                    let mut tile_bits = [0u64; 64];
                    let mut any_tile = false;
                    let use_stack = tile_count <= 4096;
                    if use_stack {
                        for t in 0..tile_count {
                            let on = if use_mask {
                                (tile_mask[t] & range_mask) != 0
                            } else {
                                tile_lo[t] <= p_hi && tile_hi[t] >= p_lo
                            };
                            if on {
                                any_tile = true;
                                tile_bits[t >> 6] |= 1u64 << (t & 63);
                            }
                        }
                    } else {
                        for t in 0..tile_count {
                            let on = if use_mask {
                                (tile_mask[t] & range_mask) != 0
                            } else {
                                tile_lo[t] <= p_hi && tile_hi[t] >= p_lo
                            };
                            if on {
                                any_tile = true;
                                break;
                            }
                        }
                    }
                    if !any_tile {
                        return;
                    }
                    let tile_is_on = |t: usize| -> bool {
                        if use_stack {
                            (tile_bits[t >> 6] >> (t & 63)) & 1 != 0
                        } else if use_mask {
                            (tile_mask[t] & range_mask) != 0
                        } else {
                            tile_lo[t] <= p_hi && tile_hi[t] >= p_lo
                        }
                    };
                    let inverse_offset = config.family_inverse_offset(family, plane as f64);
                    for (j, &ny) in ys_nodes.iter().enumerate() {
                        let y_min = if j > 0 { ys_nodes[j - 1] } else { 0 };
                        let y_max = if j + 1 < gh {
                            ys_nodes[j + 1]
                        } else {
                            height - 1
                        };
                        let ty_lo = y_min.saturating_sub(halo) / TILE;
                        let ty_hi = (y_max + halo).min(height - 1) / TILE;
                        let mut row_has_tile = false;
                        'row_check: for ty in ty_lo..=ty_hi {
                            let row = ty * tiles_x;
                            for tx in 0..tiles_x {
                                if tile_is_on(row + tx) {
                                    row_has_tile = true;
                                    break 'row_check;
                                }
                            }
                        }
                        if !row_has_tile {
                            continue;
                        }
                        for (i, &nx) in xs_nodes.iter().enumerate() {
                            let x_min = if i > 0 { xs_nodes[i - 1] } else { 0 };
                            let x_max = if i + 1 < gw {
                                xs_nodes[i + 1]
                            } else {
                                width - 1
                            };
                            let tx_lo = x_min.saturating_sub(halo) / TILE;
                            let tx_hi = (x_max + halo).min(width - 1) / TILE;
                            let mut needed = false;
                            'tile_check: for ty in ty_lo..=ty_hi {
                                let row = ty * tiles_x;
                                for tx in tx_lo..=tx_hi {
                                    if tile_is_on(row + tx) {
                                        needed = true;
                                        break 'tile_check;
                                    }
                                }
                            }
                            let node_idx = j * gw + i;
                            if !needed {
                                for v in 0..nviews {
                                    grids[v * grid_len + node_idx] = [0.0, 0.0];
                                }
                                continue;
                            }
                            let ray = rays[ny * width + nx];
                            let dot = dots[ny * width + nx];
                            if ray[0].is_finite() && dot > 0.0 {
                                let z = 1.0 / (inverse_offset * dot);
                                let (px32, py32, pz32) =
                                    ((ray[0] * z) as f32, (ray[1] * z) as f32, z as f32);
                                for v in 0..nviews {
                                    let [cx, cy, cz] = rel_f32[v].apply(px32, py32, pz32);
                                    grids[v * grid_len + node_idx] = if cz > 1e-6 {
                                        let uv = projs[v].project(cx, cy, cz);
                                        if uv[0].is_finite() && uv[1].is_finite() {
                                            uv
                                        } else {
                                            [f32::NAN; 2]
                                        }
                                    } else {
                                        let point = Point3 {
                                            x: ray[0] * z,
                                            y: ray[1] * z,
                                            z,
                                        };
                                        let nb_cal =
                                            nb_calibrations[v].as_ref().unwrap_or(calibration);
                                        project_camera_point_checked(
                                            transform(&relative[v], point),
                                            nb_cal,
                                        )
                                        .map_or([f32::NAN; 2], |p| [p.u as f32, p.v as f32])
                                    };
                                }
                            } else {
                                for v in 0..nviews {
                                    grids[v * grid_len + node_idx] = [f32::NAN; 2];
                                }
                            }
                        }
                    }
                });
        }

        self.par_plane_costs.resize(planes * pixels, UNSEEN_COST);

        let workers = rayon::current_num_threads().min(planes / 2).max(1);
        if self.par_workers.len() < workers {
            self.par_workers
                .resize_with(workers, PlaneWorkerScratch::default);
        }
        let chunk_planes = planes.div_ceil(workers);
        self.par_plane_costs
            .resize(workers * chunk_planes * pixels, UNSEEN_COST);

        let (tiles_x, tiles_y) = (width.div_ceil(TILE), height.div_ceil(TILE));
        let tile_count = tiles_x * tiles_y;
        let keep_all = k >= self.run.views;
        let min_views = config.min_views.max(1);
        let scale_factor = if mode == CensusCost::Upsampled {
            2.0_f32
        } else {
            1.0_f32
        };
        let blend = mode != CensusCost::Nearest;
        let unseen = u16::try_from(census_bits(census_radius) * 16).unwrap_or(u16::MAX);
        let gw = self.xs.nodes.len();

        let src_dims: [(usize, usize); MAX_SWEEP_VIEWS] = core::array::from_fn(|v| {
            if v < nviews {
                let img = neighbours[v].image.as_borrowed();
                (img.width(), img.height())
            } else {
                (1, 1)
            }
        });
        let nb_word_dims = self.run.nb_word_dims;
        let nb_word_offsets = self.run.nb_word_offsets;

        let par_grids = &self.par_grids;
        let ref_planes = &self.ref_planes;
        let ref_words = &self.ref_words;
        let nb_words = &self.nb_words;
        let ref_words32 = &self.ref_words32;
        let nb_words32 = &self.nb_words32;
        let use_words32 = census_radius <= 2;
        let ray_valid = &self.ray_valid;
        let tile_lo = &self.tile_lo;
        let tile_hi = &self.tile_hi;
        let tile_mask = &self.tile_mask;
        let xs_nodes = &self.xs.nodes;
        let xs_cell = &self.xs.cell;
        let ys_cell = &self.ys.cell;
        let cost_scale = &self.scale;
        let fast_scale = self.fast_scale;
        let cost_radius = config.cost_radius;
        let views_count = self.run.views;

        let total_evaluated: usize = self
            .par_plane_costs
            .par_chunks_mut(chunk_planes * pixels)
            .zip(self.par_workers[..workers].par_iter_mut())
            .enumerate()
            .map(|(worker_idx, (out_chunk, w))| {
                let mut local_eval = 0usize;

                w.seen.resize(pixels, 0);
                w.distances.resize(pixels, 0);
                w.best.resize(k * pixels, UNSEEN_LIST);
                w.counts.resize(pixels, 0);
                w.mean.resize(pixels, 0);
                if !keep_all {
                    w.carry.resize(pixels, 0);
                }
                if is_warp {
                    w.padded.resize(pad_len, 0);
                }

                // Strided round-robin assignment balances active C2F plane bands
                // evenly across all workers even on fronto-parallel scenes.
                let mut slot = 0usize;
                let mut plane = worker_idx;
                while plane < planes {
                    // Compute `active` and `needed` spans for `plane`.
                    let use_mask = plane < 128 && tile_mask.len() == tile_count;
                    w.tile_on.clear();
                    if use_mask {
                        let bit = 1u128 << plane;
                        w.tile_on
                            .extend((0..tile_count).map(|t| (tile_mask[t] & bit) != 0));
                    } else {
                        w.tile_on.extend(
                            (0..tile_count).map(|t| tile_lo[t] <= plane && plane <= tile_hi[t]),
                        );
                    }
                    w.active.set_tiles(&w.tile_on, tiles_x, TILE, width, height);
                    if w.active.pixels() == 0 {
                        slot += 1;
                        plane += workers;
                        continue;
                    }
                    let plane_out = &mut out_chunk[slot * pixels..(slot + 1) * pixels];
                    local_eval += w.active.pixels();
                    w.needed.dilate_from(
                        &w.active,
                        cost_radius,
                        cost_radius,
                        width,
                        height,
                        &mut w.scratch_spans,
                    );
                    if is_warp {
                        w.warp.dilate_from(
                            &w.needed,
                            census_radius,
                            census_radius,
                            width,
                            height,
                            &mut w.scratch_spans,
                        );
                    }

                    for y in 0..height {
                        for &(x0, x1) in w.active.row(y) {
                            let range = y * width + x0..y * width + x1;
                            if keep_all {
                                w.mean[range.clone()].fill(0);
                            } else {
                                for j in 0..k {
                                    w.best[j * pixels + range.start..j * pixels + range.end]
                                        .fill(UNSEEN_LIST);
                                }
                            }
                            w.counts[range].fill(0);
                        }
                    }

                    let g_lo = plane / step;
                    let lower_p = g_lo * step;
                    let upper_p = (lower_p + step).min(planes - 1);
                    let g_hi = (g_lo + 1).min(num_ctrl - 1);
                    let t = if upper_p > lower_p {
                        (plane - lower_p) as f32 / (upper_p - lower_p) as f32
                    } else {
                        0.0
                    };
                    let lower_grids = &par_grids[g_lo * ctrl_stride..(g_lo + 1) * ctrl_stride];
                    let upper_grids = &par_grids[g_hi * ctrl_stride..(g_hi + 1) * ctrl_stride];

                    let active_j_range = if t > 0.0 {
                        let row_spans = if is_warp { &w.warp } else { &w.needed };
                        let mut j_lo = usize::MAX;
                        let mut j_hi = 0usize;
                        for y in 0..height {
                            if !row_spans.row(y).is_empty() {
                                let j = ys_cell[y].0;
                                if j < j_lo {
                                    j_lo = j;
                                }
                                if j > j_hi {
                                    j_hi = j;
                                }
                            }
                        }
                        if j_lo <= j_hi {
                            Some((j_lo * gw, ((j_hi + 2) * gw).min(grid_len)))
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    if active_j_range.is_some() && w.blended.len() < grid_len {
                        w.blended.resize(grid_len, [0.0; 2]);
                    }

                    for v in 0..nviews {
                        let (src_w, src_h) = src_dims[v];
                        let (max_x, max_y) = ((src_w - 1) as f32, (src_h - 1) as f32);
                        let lo = &lower_grids[v * grid_len..(v + 1) * grid_len];
                        let hi = &upper_grids[v * grid_len..(v + 1) * grid_len];
                        let direct_grid: Option<&[[f32; 2]]> =
                            if let Some((start, end)) = active_j_range {
                                let dst = &mut w.blended[start..end];
                                for ((d, a), b) in
                                    dst.iter_mut().zip(&lo[start..end]).zip(&hi[start..end])
                                {
                                    *d = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                                }
                                None
                            } else {
                                Some(lo)
                            };
                        let gated_mask = (!ray_valid.is_empty()).then_some(v * pixels);

                        if is_warp {
                            let img = neighbours[v].image.as_borrowed();
                            fill_worker_warp_costs(
                                w,
                                direct_grid,
                                img,
                                width,
                                height,
                                gw,
                                census_radius,
                                census_bits_u16,
                                words_used,
                                xs_nodes,
                                xs_cell,
                                ys_cell,
                                ref_planes,
                                gated_mask,
                                ray_valid,
                            );
                        } else if use_words32 {
                            let (grid_w, grid_h) = nb_word_dims[v];
                            let word_off = nb_word_offsets[v];
                            let words = &nb_words32[word_off..word_off + grid_w * grid_h];

                            fill_worker_word_costs_u32(
                                w,
                                direct_grid,
                                width,
                                height,
                                gw,
                                xs_nodes,
                                xs_cell,
                                ys_cell,
                                ref_words32,
                                words,
                                (grid_w, grid_h),
                                (max_x, max_y),
                                scale_factor,
                                blend,
                                unseen,
                                gated_mask,
                                ray_valid,
                            );
                        } else {
                            let (grid_w, grid_h) = nb_word_dims[v];
                            let word_off = nb_word_offsets[v];
                            let words = &nb_words[word_off..word_off + grid_w * grid_h];

                            fill_worker_word_costs(
                                w,
                                direct_grid,
                                width,
                                height,
                                gw,
                                xs_nodes,
                                xs_cell,
                                ys_cell,
                                ref_words,
                                words,
                                (grid_w, grid_h),
                                (max_x, max_y),
                                scale_factor,
                                blend,
                                unseen,
                                gated_mask,
                                ray_valid,
                            );
                        }

                        if keep_all {
                            box_merge_seen(
                                &w.distances,
                                width,
                                height,
                                cost_radius,
                                &w.active,
                                &mut w.box_cols,
                                &mut w.box_cols_i16,
                                &w.seen,
                                cost_scale,
                                fast_scale,
                                &mut w.counts,
                                &mut w.mean,
                            );
                        } else if !box_merge_best(
                            &w.distances,
                            width,
                            height,
                            cost_radius,
                            &w.active,
                            &mut w.box_cols_i16,
                            &w.seen,
                            fast_scale,
                            UNSEEN_LIST,
                            k,
                            &mut w.counts,
                            &mut w.best,
                        ) {
                            box_span_sums(
                                &w.distances,
                                width,
                                height,
                                cost_radius,
                                &w.active,
                                &mut w.box_cols,
                                &mut w.boxed,
                            );
                            for y in 0..height {
                                for &(x0, x1) in w.active.row(y) {
                                    let range = y * width + x0..y * width + x1;
                                    for i in range.clone() {
                                        let seen = w.seen[i];
                                        w.counts[i] += seen;
                                        w.carry[i] = if seen != 0 {
                                            cost_scale[usize::from(w.boxed[i])] as i16
                                        } else {
                                            UNSEEN_LIST
                                        };
                                    }
                                    for j in 0..k {
                                        let best = &mut w.best
                                            [j * pixels + range.start..j * pixels + range.end];
                                        merge_slot(&mut w.carry[range.clone()], best);
                                    }
                                }
                            }
                        }
                    }

                    // Reduce best views into `plane_out`.
                    let _ = views_count;
                    for y in 0..height {
                        for &(x0, x1) in w.active.row(y) {
                            let range = y * width + x0..y * width + x1;
                            if !keep_all {
                                w.mean[range.clone()].fill(0);
                                for j in 0..k {
                                    let row =
                                        &w.best[j * pixels + range.start..j * pixels + range.end];
                                    for ((sum, &b), &count) in w.mean[range.clone()]
                                        .iter_mut()
                                        .zip(row)
                                        .zip(&w.counts[range.clone()])
                                    {
                                        if j < usize::from(count) {
                                            *sum += b;
                                        }
                                    }
                                }
                            }
                            for i in range {
                                let count = w.counts[i];
                                if usize::from(count) < min_views {
                                    plane_out[i] = UNSEEN_COST;
                                    continue;
                                }
                                let kept = usize::from(count).min(k);
                                let sum = w.mean[i] as u32 + kept as u32 / 2;
                                let mean = match kept {
                                    1 => sum,
                                    2 => sum >> 1,
                                    _ => sum / kept as u32,
                                };
                                plane_out[i] = mean.min(u32::from(UNSEEN_COST)) as u8;
                            }
                        }
                    }
                    slot += 1;
                    plane += workers;
                }
                local_eval
            })
            .sum();

        // Scatter worker-strided plane costs into pixel-major banded `self.planar`
        // in parallel across horizontal row bands, traversing one active plane
        // across each 16-pixel tile strip at a time so `par_plane_costs` reads
        // sequentially from L1 cache instead of striding by `worker_stride` per label.
        let worker_stride = chunk_planes * pixels;
        let use_tile_mask = planes <= 128 && self.tile_mask.len() == tile_count;
        let num_bands = (workers * 2).min(16).min(height.max(1));
        let band_rows = height.div_ceil(num_bands);
        type ScatterBand<'a> = (usize, usize, usize, &'a mut [u8]);
        let mut bands: [Option<ScatterBand<'_>>; 16] = Default::default();
        let mut rem_planar = self.planar.as_mut_slice();
        let mut consumed = 0usize;
        let mut band_count = 0usize;
        for b in 0..num_bands {
            let y0 = b * band_rows;
            if y0 >= height {
                break;
            }
            let y1 = (y0 + band_rows).min(height);
            let off0 = self.pix_off[y0 * width];
            let off1 = if y1 < height {
                self.pix_off[y1 * width]
            } else {
                self.band_total
            };
            let take = off1.saturating_sub(consumed);
            let (slice, rest) = rem_planar.split_at_mut(take);
            rem_planar = rest;
            consumed = off1;
            bands[band_count] = Some((y0, y1, off0, slice));
            band_count += 1;
        }
        let par_plane_costs = &self.par_plane_costs;
        let pix_base = &self.pix_base;
        let pix_len = &self.pix_len;
        let pix_off = &self.pix_off;
        let scatter_band = |(y0, y1, off0, planar_band): (usize, usize, usize, &mut [u8])| {
            for y in y0..y1 {
                let ty = (y / TILE) * tiles_x;
                let row_off = y * width;
                for tx in 0..tiles_x {
                    let x0 = tx * TILE;
                    let x1 = (x0 + TILE).min(width);
                    let t = ty + tx;
                    let mut scatter_plane = |p: usize| {
                        let worker_idx = p % workers;
                        let slot = p / workers;
                        let base_src = worker_idx * worker_stride + slot * pixels + row_off;
                        let src_strip = &par_plane_costs[base_src + x0..base_src + x1];
                        let p_i32 = p as i32;
                        for (dx, &cost) in src_strip.iter().enumerate() {
                            if cost == UNSEEN_COST {
                                continue;
                            }
                            let i = row_off + x0 + dx;
                            let d = p_i32 - pix_base[i];
                            if d >= 0 && (d as usize) < usize::from(pix_len[i]) {
                                planar_band[pix_off[i] - off0 + d as usize] = cost;
                            }
                        }
                    };
                    if use_tile_mask {
                        let mut m = tile_mask[t];
                        while m != 0 {
                            let p = m.trailing_zeros() as usize;
                            m &= m - 1;
                            scatter_plane(p);
                        }
                    } else if tile_lo[t] <= tile_hi[t] {
                        for p in tile_lo[t]..=tile_hi[t] {
                            scatter_plane(p);
                        }
                    }
                }
            }
        };
        if band_count > 1 && pixels >= 16_000 {
            bands[..band_count].par_iter_mut().for_each(|slot| {
                if let Some(band) = slot.take() {
                    scatter_band(band);
                }
            });
        } else {
            for slot in &mut bands[..band_count] {
                if let Some(band) = slot.take() {
                    scatter_band(band);
                }
            }
        }

        self.evaluated += total_evaluated;
        self.run.plane = planes;
        self.run.plane_sub = 0;
        self.run.plane_row = 0;
        self.run.census_row = 0;
        self.run.stage = Stage::Transpose;
    }
}

/// Per-worker warp + border replicate + census distance evaluation for
/// `CensusCost::Warp`, matching `view_warp_rows` + `view_census_rows` +
/// `view_merge`'s scaling bit for bit.
#[cfg(feature = "rayon")]
#[allow(clippy::too_many_arguments)]
fn fill_worker_warp_costs(
    w: &mut PlaneWorkerScratch,
    direct_grid: Option<&[[f32; 2]]>,
    image: BorrowedLuma<'_>,
    width: usize,
    height: usize,
    gw: usize,
    radius: usize,
    bits: u16,
    words_used: bool,
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    ref_planes: &[u8],
    gated_mask: Option<usize>,
    ray_valid: &[u8],
) {
    let (src_width, src_height) = (image.width(), image.height());
    let (data, image_stride) = (image.data(), image.stride());
    let stride = width + 2 * radius;
    let blended = direct_grid.unwrap_or(&w.blended);
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    {
        let _ = gw;
        crate::warp::warp_rows(
            data,
            image_stride,
            src_width,
            src_height,
            width,
            radius,
            blended,
            xs_nodes,
            xs_cell,
            ys_cell,
            &w.warp,
            0..height,
            &mut w.row_nodes,
            &mut w.padded,
            &mut w.seen,
        );
    }
    #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
    {
        let (max_x, max_y) = ((src_width - 1) as f32, (src_height - 1) as f32);
        for y in 0..height {
            let spans = w.warp.row(y);
            if spans.is_empty() {
                continue;
            }
            let (j, ty) = ys_cell[y];
            w.row_nodes.clear();
            w.row_nodes.extend(
                blended[j * gw..(j + 1) * gw]
                    .iter()
                    .zip(&blended[(j + 1) * gw..(j + 2) * gw])
                    .map(|(a, b)| [a[0] + (b[0] - a[0]) * ty, a[1] + (b[1] - a[1]) * ty]),
            );
            let warped_row = (y + radius) * stride + radius;
            for &(x0, x1) in spans {
                for i in xs_cell[x0].0..=xs_cell[x1 - 1].0 {
                    let (cell_x0, cell_x1) = (xs_nodes[i], xs_nodes[i + 1]);
                    let last = if i + 2 == gw { cell_x1 + 1 } else { cell_x1 };
                    let (xa, xb) = (x0.max(cell_x0), x1.min(last));
                    let (a, b) = (w.row_nodes[i], w.row_nodes[i + 1]);
                    let span = (cell_x1 - cell_x0).max(1) as f32;
                    let step = [(b[0] - a[0]) / span, (b[1] - a[1]) / span];
                    let interior = |x: usize| {
                        let t = (x - cell_x0) as f32;
                        let (px, py) = (a[0] + step[0] * t, a[1] + step[1] * t);
                        px >= 0.0 && py >= 0.0 && px < max_x && py < max_y
                    };
                    if xa < xb && interior(xa) && interior(xb - 1) {
                        let (ax, ay) = (a[0] * 256.0, a[1] * 256.0);
                        let (sx, sy) = (step[0] * 256.0, step[1] * 256.0);
                        let mut t = (xa - cell_x0) as f32;
                        let dst = &mut w.padded[warped_row + xa..warped_row + xb];
                        for d in dst {
                            *d = sample_interior(data, image_stride, ax + sx * t, ay + sy * t);
                            t += 1.0;
                        }
                        w.seen[y * width + xa..y * width + xb].fill(1);
                        continue;
                    }
                    for x in xa..xb {
                        let t = (x - cell_x0) as f32;
                        let (px, py) = (a[0] + step[0] * t, a[1] + step[1] * t);
                        let inside = px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y;
                        w.padded[warped_row + x] = if inside {
                            sample_raw(data, image_stride, (src_width, src_height), px, py)
                        } else {
                            0
                        };
                        w.seen[y * width + x] = u8::from(inside);
                    }
                }
            }
        }
    }

    if let Some(mask_base) = gated_mask {
        for y in 0..height {
            let row_off = y * width;
            for &(x0, x1) in w.warp.row(y) {
                for x in x0..x1 {
                    let at = row_off + x;
                    w.seen[at] &= ray_valid[mask_base + at];
                }
            }
        }
    }

    let mut touch_top = false;
    let mut touch_bot = false;
    for y in 0..radius.min(height) {
        if !w.needed.row(y).is_empty() {
            touch_top = true;
            break;
        }
    }
    for y in height.saturating_sub(radius)..height {
        if !w.needed.row(y).is_empty() {
            touch_bot = true;
            break;
        }
    }
    for y in 0..height {
        let spans = w.needed.row(y);
        if spans.is_empty() {
            continue;
        }
        let need_l = spans[0].0 < radius;
        let need_r = spans[spans.len() - 1].1 > width.saturating_sub(radius);
        if need_l || need_r {
            let y0 = y.saturating_sub(radius);
            let y1 = (y + radius + 1).min(height);
            for py in y0..y1 {
                let row = &mut w.padded[(py + radius) * stride..(py + radius + 1) * stride];
                if need_l {
                    let left = row[radius];
                    row[..radius].fill(left);
                }
                if need_r {
                    let right = row[radius + width - 1];
                    row[radius + width..].fill(right);
                }
            }
        }
    }
    if touch_top {
        let first = radius * stride;
        for py in 0..radius {
            w.padded.copy_within(first..first + stride, py * stride);
        }
    }
    if touch_bot {
        let last = (radius + height - 1) * stride;
        for py in 0..radius {
            w.padded
                .copy_within(last..last + stride, (radius + height + py) * stride);
        }
    }

    census_distances(
        ref_planes,
        &w.padded,
        width,
        height,
        radius,
        &w.seen,
        bits,
        &w.needed,
        0..height,
        &mut w.distances,
    );
    if words_used {
        for y in 0..height {
            for &(x0, x1) in w.needed.row(y) {
                for d in &mut w.distances[y * width + x0..y * width + x1] {
                    *d *= 16;
                }
            }
        }
    }
}

/// Evaluates per-pixel word census costs for one view inside a parallel plane
/// worker, dispatching to hardware POPCNT on x86_64 when available.
#[cfg(feature = "rayon")]
#[allow(unsafe_code, clippy::too_many_arguments)]
fn fill_worker_word_costs(
    w: &mut PlaneWorkerScratch,
    direct_grid: Option<&[[f32; 2]]>,
    width: usize,
    height: usize,
    gw: usize,
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    ref_words: &[u64],
    words: &[u64],
    grid_dims: (usize, usize),
    max_xy: (f32, f32),
    scale_factor: f32,
    blend: bool,
    unseen: u16,
    gated_mask: Option<usize>,
    ray_valid: &[u8],
) {
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if eidos_core::x86_feature_detected!("popcnt") {
        // SAFETY: POPCNT was detected at run time.
        unsafe {
            fill_worker_word_costs_popcnt(
                w,
                direct_grid,
                width,
                height,
                gw,
                xs_nodes,
                xs_cell,
                ys_cell,
                ref_words,
                words,
                grid_dims,
                max_xy,
                scale_factor,
                blend,
                unseen,
                gated_mask,
                ray_valid,
            );
        }
        return;
    }
    fill_worker_word_costs_body(
        w,
        direct_grid,
        width,
        height,
        gw,
        xs_nodes,
        xs_cell,
        ys_cell,
        ref_words,
        words,
        grid_dims,
        max_xy,
        scale_factor,
        blend,
        unseen,
        gated_mask,
        ray_valid,
    );
}

#[cfg(all(
    feature = "rayon",
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64")
))]
#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "popcnt")]
unsafe fn fill_worker_word_costs_popcnt(
    w: &mut PlaneWorkerScratch,
    direct_grid: Option<&[[f32; 2]]>,
    width: usize,
    height: usize,
    gw: usize,
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    ref_words: &[u64],
    words: &[u64],
    grid_dims: (usize, usize),
    max_xy: (f32, f32),
    scale_factor: f32,
    blend: bool,
    unseen: u16,
    gated_mask: Option<usize>,
    ray_valid: &[u8],
) {
    fill_worker_word_costs_body(
        w,
        direct_grid,
        width,
        height,
        gw,
        xs_nodes,
        xs_cell,
        ys_cell,
        ref_words,
        words,
        grid_dims,
        max_xy,
        scale_factor,
        blend,
        unseen,
        gated_mask,
        ray_valid,
    );
}

#[cfg(feature = "rayon")]
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn fill_worker_word_costs_body(
    w: &mut PlaneWorkerScratch,
    direct_grid: Option<&[[f32; 2]]>,
    width: usize,
    height: usize,
    gw: usize,
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    ref_words: &[u64],
    words: &[u64],
    (grid_w, grid_h): (usize, usize),
    (max_x, max_y): (f32, f32),
    scale_factor: f32,
    blend: bool,
    unseen: u16,
    gated_mask: Option<usize>,
    ray_valid: &[u8],
) {
    let blended = direct_grid.unwrap_or(&w.blended);
    for y in 0..height {
        let spans = w.needed.row(y);
        if spans.is_empty() {
            continue;
        }
        let (j, ty) = ys_cell[y];
        let first_cell = xs_cell[spans[0].0].0;
        let last_cell = xs_cell[spans[spans.len() - 1].1 - 1].0 + 1;
        if w.row_nodes.len() < gw {
            w.row_nodes.resize(gw, [0.0; 2]);
        }
        let b0 = &blended[j * gw..];
        let b1 = &blended[(j + 1) * gw..];
        for idx in first_cell..=last_cell {
            let (a, b) = (b0[idx], b1[idx]);
            w.row_nodes[idx] = [a[0] + (b[0] - a[0]) * ty, a[1] + (b[1] - a[1]) * ty];
        }
        let row_off = y * width;
        let lim_x = ((grid_w - 1) as f32 / scale_factor).min(max_x);
        let lim_y = ((grid_h - 1) as f32 / scale_factor).min(max_y);
        for &(x0, x1) in spans {
            for i in xs_cell[x0].0..=xs_cell[x1 - 1].0 {
                let (cell_x0, cell_x1) = (xs_nodes[i], xs_nodes[i + 1]);
                let last = if i + 2 == gw { cell_x1 + 1 } else { cell_x1 };
                let (xa, xb) = (x0.max(cell_x0), x1.min(last));
                if xa >= xb {
                    continue;
                }
                let (a, b) = (w.row_nodes[i], w.row_nodes[i + 1]);
                let span_u = (cell_x1 - cell_x0).max(1);
                let step_xy = match span_u {
                    1 => [b[0] - a[0], b[1] - a[1]],
                    2 => [(b[0] - a[0]) * 0.5, (b[1] - a[1]) * 0.5],
                    4 => [(b[0] - a[0]) * 0.25, (b[1] - a[1]) * 0.25],
                    8 => [(b[0] - a[0]) * 0.125, (b[1] - a[1]) * 0.125],
                    _ => {
                        let span = span_u as f32;
                        [(b[0] - a[0]) / span, (b[1] - a[1]) / span]
                    }
                };
                let s0 = (xa - cell_x0) as f32;
                let s1 = (xb - 1 - cell_x0) as f32;
                let (px0, py0) = (a[0] + step_xy[0] * s0, a[1] + step_xy[1] * s0);
                let (px1, py1) = (a[0] + step_xy[0] * s1, a[1] + step_xy[1] * s1);
                let interior = px0 >= 0.0
                    && py0 >= 0.0
                    && px0 < lim_x
                    && py0 < lim_y
                    && px1 >= 0.0
                    && py1 >= 0.0
                    && px1 < lim_x
                    && py1 < lim_y;
                if interior {
                    // `scale_factor` (1.0 or 2.0) and `256.0` are exact powers of 2, so
                    // scaling `a` and `step_xy` once produces bit-identical fixed-point coords.
                    let scale256 = scale_factor * 256.0;
                    let (ax, ay) = (a[0] * scale256, a[1] * scale256);
                    let (sx, sy) = (step_xy[0] * scale256, step_xy[1] * scale256);
                    let ref_slice = &ref_words[row_off + xa..row_off + xb];
                    let dist_slice = &mut w.distances[row_off + xa..row_off + xb];
                    let seen_slice = &mut w.seen[row_off + xa..row_off + xb];
                    let valid_slice =
                        gated_mask.map(|base| &ray_valid[base + row_off + xa..base + row_off + xb]);
                    if let Some(vs) = valid_slice {
                        seen_slice.copy_from_slice(vs);
                    } else {
                        seen_slice.fill(1);
                    }
                    if blend {
                        let mut s = s0;
                        for idx in 0..ref_slice.len() {
                            if seen_slice[idx] == 0 {
                                dist_slice[idx] = unseen;
                                s += 1.0;
                                continue;
                            }
                            let xi = (ax + sx * s) as u32;
                            let yi = (ay + sy * s) as u32;
                            let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                            let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                            let r0 = y0w * grid_w + x0w;
                            let r1 = r0 + grid_w;
                            let rw = ref_slice[idx];
                            let d00 = (rw ^ words[r0]).count_ones();
                            let d01 = (rw ^ words[r0 + 1]).count_ones();
                            let d10 = (rw ^ words[r1]).count_ones();
                            let d11 = (rw ^ words[r1 + 1]).count_ones();
                            let wx0 = 256 - fx;
                            let top = d00 * wx0 + d01 * fx;
                            let bot = d10 * wx0 + d11 * fx;
                            let sum = top * (256 - fy) + bot * fy;
                            dist_slice[idx] = ((sum + 2048) >> 12) as u16;
                            s += 1.0;
                        }
                    } else {
                        let mut s = s0;
                        for idx in 0..ref_slice.len() {
                            if seen_slice[idx] == 0 {
                                dist_slice[idx] = unseen;
                                s += 1.0;
                                continue;
                            }
                            let xi = (ax + sx * s) as u32;
                            let yi = (ay + sy * s) as u32;
                            let nx = ((xi + 128) >> 8) as usize;
                            let ny = ((yi + 128) >> 8) as usize;
                            dist_slice[idx] = (16
                                * (ref_slice[idx] ^ words[ny * grid_w + nx]).count_ones())
                                as u16;
                            s += 1.0;
                        }
                    }
                    continue;
                }
                for x in xa..xb {
                    let s = (x - cell_x0) as f32;
                    let (px, py) = (a[0] + step_xy[0] * s, a[1] + step_xy[1] * s);
                    let at = row_off + x;
                    let allowed = gated_mask.is_none_or(|base| ray_valid[base + at] != 0);
                    let inside = allowed && px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y;
                    w.seen[at] = u8::from(inside);
                    w.distances[at] = if inside {
                        word_cost(
                            ref_words[at],
                            words,
                            (grid_w, grid_h),
                            (px * scale_factor, py * scale_factor),
                            blend,
                        )
                    } else {
                        unseen
                    };
                }
            }
        }
    }
}

/// The census cost of a reference word against a view's words at the
/// position `(x, y)` on their grid, in 1/16 of a census bit: the nearest
/// word, or with `blend` the four around it, weighted bilinearly (u16 fixed
/// point: 8-bit weights, the weighted sum shifted back to 1/16 of a bit).
#[inline(always)]
fn word_cost(
    reference: u64,
    words: &[u64],
    (w, h): (usize, usize),
    (x, y): (f32, f32),
    blend: bool,
) -> u16 {
    let (xi, yi) = ((x * 256.0) as u32, (y * 256.0) as u32);
    if !blend {
        let (nx, ny) = (((xi + 128) >> 8) as usize, ((yi + 128) >> 8) as usize);
        let (nx, ny) = (nx.min(w - 1), ny.min(h - 1));
        return (16 * (reference ^ words[ny * w + nx]).count_ones()) as u16;
    }
    let (x0, fx) = ((xi >> 8) as usize, xi & 255);
    let (y0, fy) = ((yi >> 8) as usize, yi & 255);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let row0 = y0 * w;
    let row1 = y1 * w;
    let d00 = (reference ^ words[row0 + x0]).count_ones();
    let d01 = (reference ^ words[row0 + x1]).count_ones();
    let d10 = (reference ^ words[row1 + x0]).count_ones();
    let d11 = (reference ^ words[row1 + x1]).count_ones();
    // Weights sum to 256 per axis: 65536 in all, so 1/16 of a bit is >> 12.
    let (wx0, wy0) = (256 - fx, 256 - fy);
    let top = d00 * wx0 + d01 * fx;
    let bot = d10 * wx0 + d11 * fx;
    let sum = top * wy0 + bot * fy;
    ((sum + 2048) >> 12) as u16
}

/// Computes the 4-corner Hamming distances `[d00, d01, d10, d11]` for compact
/// 32-bit census words (`radius <= 2`). On AArch64 NEON, computes all four in
/// one `vcntq_u8` vector instruction instead of four scalar-to-NEON transfers.
#[inline(always)]
#[allow(unsafe_code)]
fn blend_four_popcnt_u32(rw: u32, w00: u32, w01: u32, w10: u32, w11: u32) -> [u32; 4] {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        use core::arch::aarch64::{
            vcntq_u8, vcombine_u32, vdupq_n_u32, veorq_u32, vld1_u32, vpaddlq_u8, vpaddlq_u16,
            vreinterpretq_u8_u32, vst1q_u32,
        };
        let top = [w00, w01];
        let bot = [w10, w11];
        let mut out = [0u32; 4];
        // SAFETY: NEON is architectural on AArch64 and stack arrays hold 2/4 u32s.
        unsafe {
            let quad = vcombine_u32(vld1_u32(top.as_ptr()), vld1_u32(bot.as_ptr()));
            let diff = veorq_u32(vdupq_n_u32(rw), quad);
            let cnt8 = vcntq_u8(vreinterpretq_u8_u32(diff));
            let cnt16 = vpaddlq_u8(cnt8);
            let cnt32 = vpaddlq_u16(cnt16);
            vst1q_u32(out.as_mut_ptr(), cnt32);
        }
        out
    }
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    {
        [
            (rw ^ w00).count_ones(),
            (rw ^ w01).count_ones(),
            (rw ^ w10).count_ones(),
            (rw ^ w11).count_ones(),
        ]
    }
}

/// Compact 32-bit version of [`word_cost`] for `census_radius <= 2`.
#[inline(always)]
fn word_cost_u32(
    reference: u32,
    words: &[u32],
    (w, h): (usize, usize),
    (x, y): (f32, f32),
    blend: bool,
) -> u16 {
    let (xi, yi) = ((x * 256.0) as u32, (y * 256.0) as u32);
    if !blend {
        let (nx, ny) = (((xi + 128) >> 8) as usize, ((yi + 128) >> 8) as usize);
        let (nx, ny) = (nx.min(w - 1), ny.min(h - 1));
        return (16 * (reference ^ words[ny * w + nx]).count_ones()) as u16;
    }
    let (x0, fx) = ((xi >> 8) as usize, xi & 255);
    let (y0, fy) = ((yi >> 8) as usize, yi & 255);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let row0 = y0 * w;
    let row1 = y1 * w;
    let [d00, d01, d10, d11] = blend_four_popcnt_u32(
        reference,
        words[row0 + x0],
        words[row0 + x1],
        words[row1 + x0],
        words[row1 + x1],
    );
    let (wx0, wy0) = (256 - fx, 256 - fy);
    let top = d00 * wx0 + d01 * fx;
    let bot = d10 * wx0 + d11 * fx;
    let sum = top * wy0 + bot * fy;
    ((sum + 2048) >> 12) as u16
}

/// Compact 32-bit parallel worker word-cost evaluator (`census_radius <= 2`),
/// with x86 POPCNT dispatch and branchless ungated inner loop.
#[cfg(feature = "rayon")]
#[allow(unsafe_code, clippy::too_many_arguments)]
fn fill_worker_word_costs_u32(
    w: &mut PlaneWorkerScratch,
    direct_grid: Option<&[[f32; 2]]>,
    width: usize,
    height: usize,
    gw: usize,
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    ref_words: &[u32],
    words: &[u32],
    grid_dims: (usize, usize),
    max_xy: (f32, f32),
    scale_factor: f32,
    blend: bool,
    unseen: u16,
    gated_mask: Option<usize>,
    ray_valid: &[u8],
) {
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if blend
        && words.len() >= grid_dims.0 * grid_dims.1
        && eidos_core::x86_feature_detected!("avx2")
        && eidos_core::x86_feature_detected!("popcnt")
    {
        // SAFETY: AVX2 and POPCNT were detected at run time.
        unsafe {
            fill_worker_word_costs_u32_avx2(
                w,
                direct_grid,
                width,
                height,
                gw,
                xs_nodes,
                xs_cell,
                ys_cell,
                ref_words,
                words,
                grid_dims,
                max_xy,
                scale_factor,
                unseen,
                gated_mask,
                ray_valid,
            );
        }
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if blend && words.len() >= grid_dims.0 * grid_dims.1 {
        // SAFETY: NEON is architectural on AArch64 and `words` covers `grid_dims`.
        unsafe {
            fill_worker_word_costs_u32_neon(
                w,
                direct_grid,
                width,
                height,
                gw,
                xs_nodes,
                xs_cell,
                ys_cell,
                ref_words,
                words,
                grid_dims,
                max_xy,
                scale_factor,
                unseen,
                gated_mask,
                ray_valid,
            );
        }
        return;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if eidos_core::x86_feature_detected!("popcnt") {
        // SAFETY: POPCNT was detected at run time.
        unsafe {
            fill_worker_word_costs_u32_popcnt(
                w,
                direct_grid,
                width,
                height,
                gw,
                xs_nodes,
                xs_cell,
                ys_cell,
                ref_words,
                words,
                grid_dims,
                max_xy,
                scale_factor,
                blend,
                unseen,
                gated_mask,
                ray_valid,
            );
        }
        return;
    }
    fill_worker_word_costs_u32_body(
        w,
        direct_grid,
        width,
        height,
        gw,
        xs_nodes,
        xs_cell,
        ys_cell,
        ref_words,
        words,
        grid_dims,
        max_xy,
        scale_factor,
        blend,
        unseen,
        gated_mask,
        ray_valid,
    );
}

#[cfg(all(feature = "rayon", feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn avx2_blend4_u32(
    v_xi: core::arch::x86_64::__m128i,
    v_yi: core::arch::x86_64::__m128i,
    ref_ptr: *const u32,
    words_ptr: *const u32,
    grid_w: usize,
    words_len: usize,
    lut: core::arch::x86_64::__m256i,
    mask_0f: core::arch::x86_64::__m256i,
    ones_u8: core::arch::x86_64::__m256i,
    ones_i16: core::arch::x86_64::__m256i,
) -> core::arch::x86_64::__m128i {
    use core::arch::x86_64::{
        __m128i, _mm_and_si128, _mm_loadl_epi64, _mm_or_si128, _mm_packus_epi32, _mm_set1_epi32,
        _mm_shuffle_epi32, _mm_slli_epi32, _mm_storeu_si128, _mm_sub_epi32, _mm_unpacklo_epi32,
        _mm_unpacklo_epi64, _mm256_add_epi8, _mm256_add_epi32, _mm256_and_si256,
        _mm256_castsi256_si128, _mm256_extracti128_si256, _mm256_madd_epi16, _mm256_maddubs_epi16,
        _mm256_packs_epi32, _mm256_set_m128i, _mm256_set1_epi32, _mm256_shuffle_epi8,
        _mm256_srli_epi16, _mm256_srli_epi32, _mm256_xor_si256,
    };

    let mut xi = [0u32; 4];
    let mut yi = [0u32; 4];
    // SAFETY: `xi`/`yi` are 16-byte stack arrays.
    unsafe {
        _mm_storeu_si128(xi.as_mut_ptr().cast(), v_xi);
        _mm_storeu_si128(yi.as_mut_ptr().cast(), v_yi);
    }
    let r0a = (yi[0] >> 8) as usize * grid_w + (xi[0] >> 8) as usize;
    let r0b = (yi[1] >> 8) as usize * grid_w + (xi[1] >> 8) as usize;
    let r0c = (yi[2] >> 8) as usize * grid_w + (xi[2] >> 8) as usize;
    let r0d = (yi[3] >> 8) as usize * grid_w + (xi[3] >> 8) as usize;
    debug_assert!(
        r0a + grid_w + 1 < words_len
            && r0b + grid_w + 1 < words_len
            && r0c + grid_w + 1 < words_len
            && r0d + grid_w + 1 < words_len
    );
    // SAFETY: caller guarantees `interior` bounds (`x0+1 < grid_w`, `y0+1 < grid_h`)
    // and `ref_ptr` has at least 4 readable `u32`s.
    let (quad01, quad23, rw01, rw23) = unsafe {
        let ta = _mm_loadl_epi64(words_ptr.add(r0a).cast::<__m128i>());
        let ba = _mm_loadl_epi64(words_ptr.add(r0a + grid_w).cast::<__m128i>());
        let tb = _mm_loadl_epi64(words_ptr.add(r0b).cast::<__m128i>());
        let bb = _mm_loadl_epi64(words_ptr.add(r0b + grid_w).cast::<__m128i>());
        let tc = _mm_loadl_epi64(words_ptr.add(r0c).cast::<__m128i>());
        let bc = _mm_loadl_epi64(words_ptr.add(r0c + grid_w).cast::<__m128i>());
        let td = _mm_loadl_epi64(words_ptr.add(r0d).cast::<__m128i>());
        let bd = _mm_loadl_epi64(words_ptr.add(r0d + grid_w).cast::<__m128i>());
        (
            _mm256_set_m128i(_mm_unpacklo_epi64(tb, bb), _mm_unpacklo_epi64(ta, ba)),
            _mm256_set_m128i(_mm_unpacklo_epi64(td, bd), _mm_unpacklo_epi64(tc, bc)),
            _mm256_set_m128i(
                _mm_set1_epi32(*ref_ptr.add(1) as i32),
                _mm_set1_epi32(*ref_ptr as i32),
            ),
            _mm256_set_m128i(
                _mm_set1_epi32(*ref_ptr.add(3) as i32),
                _mm_set1_epi32(*ref_ptr.add(2) as i32),
            ),
        )
    };
    let diff01 = _mm256_xor_si256(quad01, rw01);
    let diff23 = _mm256_xor_si256(quad23, rw23);
    let cnt8_01 = _mm256_add_epi8(
        _mm256_shuffle_epi8(lut, _mm256_and_si256(diff01, mask_0f)),
        _mm256_shuffle_epi8(lut, _mm256_and_si256(_mm256_srli_epi16(diff01, 4), mask_0f)),
    );
    let cnt8_23 = _mm256_add_epi8(
        _mm256_shuffle_epi8(lut, _mm256_and_si256(diff23, mask_0f)),
        _mm256_shuffle_epi8(lut, _mm256_and_si256(_mm256_srli_epi16(diff23, 4), mask_0f)),
    );
    let cnt32_01 = _mm256_madd_epi16(_mm256_maddubs_epi16(cnt8_01, ones_u8), ones_i16);
    let cnt32_23 = _mm256_madd_epi16(_mm256_maddubs_epi16(cnt8_23, ones_u8), ones_i16);

    // Pure-SIMD bilinear blend (0 stack spills):
    // `cnt16` lane layout: lo=[a00,a01,a10,a11, c00,c01,c10,c11], hi=[b00,b01,b10,b11, d00,d01,d10,d11]
    let cnt16 = _mm256_packs_epi32(cnt32_01, cnt32_23);
    let mask_ff = _mm_set1_epi32(255);
    let c256 = _mm_set1_epi32(256);
    let v_fx = _mm_and_si128(v_xi, mask_ff);
    let v_wx0 = _mm_sub_epi32(c256, v_fx);
    // Each u32 lane holds `(fx << 16) | wx0` = `[wx0, fx]` as i16 pair.
    let wx_pair = _mm_or_si128(v_wx0, _mm_slli_epi32::<16>(v_fx));
    // lo = [pa, pa, pc, pc], hi = [pb, pb, pd, pd]
    let wx_lo = _mm_shuffle_epi32::<0xA0>(wx_pair);
    let wx_hi = _mm_shuffle_epi32::<0xF5>(wx_pair);
    let tb32 = _mm256_madd_epi16(cnt16, _mm256_set_m128i(wx_hi, wx_lo));
    // Each i32 in `tb32` is `<= 24 * 256 = 6144`, fits in i16.
    // `tb16` low 64 bits of lo=[topa,bota,topc,botc], hi=[topb,botb,topd,botd].
    let tb16 = _mm256_packs_epi32(tb32, tb32);
    let v_fy = _mm_and_si128(v_yi, mask_ff);
    let v_wy0 = _mm_sub_epi32(c256, v_fy);
    let wy_pair = _mm_or_si128(v_wy0, _mm_slli_epi32::<16>(v_fy));
    // lo = [qa, qc, qa, qc], hi = [qb, qd, qb, qd]
    let wy_lo = _mm_shuffle_epi32::<0x88>(wy_pair);
    let wy_hi = _mm_shuffle_epi32::<0xDD>(wy_pair);
    let res32 = _mm256_madd_epi16(tb16, _mm256_set_m128i(wy_hi, wy_lo));
    let rounded = _mm256_srli_epi32::<12>(_mm256_add_epi32(res32, _mm256_set1_epi32(2048)));
    // lo128 = [a, c, a, c], hi128 = [b, d, b, d] -> unpacklo = [a, b, c, d]
    let abcd32 = _mm_unpacklo_epi32(
        _mm256_castsi256_si128(rounded),
        _mm256_extracti128_si256::<1>(rounded),
    );
    _mm_packus_epi32(abcd32, abcd32)
}

#[cfg(all(feature = "rayon", feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "avx2,popcnt")]
unsafe fn fill_worker_word_costs_u32_avx2(
    w: &mut PlaneWorkerScratch,
    direct_grid: Option<&[[f32; 2]]>,
    width: usize,
    height: usize,
    gw: usize,
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    ref_words: &[u32],
    words: &[u32],
    (grid_w, grid_h): (usize, usize),
    (max_x, max_y): (f32, f32),
    scale_factor: f32,
    unseen: u16,
    gated_mask: Option<usize>,
    ray_valid: &[u8],
) {
    use core::arch::x86_64::{
        __m128i, _mm_add_ps, _mm_cvttps_epi32, _mm_loadl_epi64, _mm_mul_ps, _mm_set1_epi32,
        _mm_set1_ps, _mm_setr_ps, _mm_storel_epi64, _mm_storeu_si128, _mm_unpacklo_epi64,
        _mm256_add_epi8, _mm256_add_ps, _mm256_and_si256, _mm256_castsi256_si128,
        _mm256_cvttps_epi32, _mm256_extracti128_si256, _mm256_madd_epi16, _mm256_maddubs_epi16,
        _mm256_mul_ps, _mm256_set_m128i, _mm256_set1_epi8, _mm256_set1_epi16, _mm256_set1_ps,
        _mm256_setr_epi8, _mm256_setr_ps, _mm256_shuffle_epi8, _mm256_srli_epi16,
        _mm256_storeu_si256, _mm256_xor_si256,
    };

    let blended = direct_grid.unwrap_or(&w.blended);
    let ramp4 = _mm_setr_ps(0.0, 1.0, 2.0, 3.0);
    let step4 = _mm_set1_ps(4.0);
    let ramp8 = _mm256_setr_ps(0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0);
    let step8 = _mm256_set1_ps(8.0);

    let lim_x = ((grid_w - 1) as f32 / scale_factor).min(max_x);
    let lim_y = ((grid_h - 1) as f32 / scale_factor).min(max_y);
    let scale256 = scale_factor * 256.0;
    let lut = _mm256_setr_epi8(
        0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3,
        3, 4,
    );
    let mask_0f = _mm256_set1_epi8(0x0f);
    let ones_u8 = _mm256_set1_epi8(1);
    let ones_i16 = _mm256_set1_epi16(1);
    let words_ptr = words.as_ptr();
    let words_len = words.len();

    for y in 0..height {
        let spans = w.needed.row(y);
        if spans.is_empty() {
            continue;
        }
        let (j, ty) = ys_cell[y];
        let first_cell = xs_cell[spans[0].0].0;
        let last_cell = xs_cell[spans[spans.len() - 1].1 - 1].0 + 1;
        if w.row_nodes.len() < gw {
            w.row_nodes.resize(gw, [0.0; 2]);
        }
        let b0 = &blended[j * gw..];
        let b1 = &blended[(j + 1) * gw..];
        for idx in first_cell..=last_cell {
            let (a, b) = (b0[idx], b1[idx]);
            w.row_nodes[idx] = [a[0] + (b[0] - a[0]) * ty, a[1] + (b[1] - a[1]) * ty];
        }
        let row_off = y * width;
        for &(x0, x1) in spans {
            for i in xs_cell[x0].0..=xs_cell[x1 - 1].0 {
                let (cell_x0, cell_x1) = (xs_nodes[i], xs_nodes[i + 1]);
                let last = if i + 2 == gw { cell_x1 + 1 } else { cell_x1 };
                let (xa, xb) = (x0.max(cell_x0), x1.min(last));
                if xa >= xb {
                    continue;
                }
                let (a, b) = (w.row_nodes[i], w.row_nodes[i + 1]);
                let span_u = (cell_x1 - cell_x0).max(1);
                let step_xy = match span_u {
                    1 => [b[0] - a[0], b[1] - a[1]],
                    2 => [(b[0] - a[0]) * 0.5, (b[1] - a[1]) * 0.5],
                    4 => [(b[0] - a[0]) * 0.25, (b[1] - a[1]) * 0.25],
                    8 => [(b[0] - a[0]) * 0.125, (b[1] - a[1]) * 0.125],
                    _ => {
                        let span = span_u as f32;
                        [(b[0] - a[0]) / span, (b[1] - a[1]) / span]
                    }
                };
                let s0 = (xa - cell_x0) as f32;
                let s1 = (xb - 1 - cell_x0) as f32;
                let (px0, py0) = (a[0] + step_xy[0] * s0, a[1] + step_xy[1] * s0);
                let (px1, py1) = (a[0] + step_xy[0] * s1, a[1] + step_xy[1] * s1);
                let interior = px0 >= 0.0
                    && py0 >= 0.0
                    && px0 < lim_x
                    && py0 < lim_y
                    && px1 >= 0.0
                    && py1 >= 0.0
                    && px1 < lim_x
                    && py1 < lim_y;
                if interior {
                    let (ax, ay) = (a[0] * scale256, a[1] * scale256);
                    let (sx, sy) = (step_xy[0] * scale256, step_xy[1] * scale256);
                    let ref_slice = &ref_words[row_off + xa..row_off + xb];
                    let dist_slice = &mut w.distances[row_off + xa..row_off + xb];
                    let seen_slice = &mut w.seen[row_off + xa..row_off + xb];
                    let n = ref_slice.len();
                    let mut idx = 0usize;
                    let mut s = s0;
                    if let Some(mask_base) = gated_mask {
                        let vs = &ray_valid[mask_base + row_off + xa..mask_base + row_off + xb];
                        seen_slice.copy_from_slice(vs);
                        if n >= 8 {
                            let v_ax = _mm256_set1_ps(ax);
                            let v_ay = _mm256_set1_ps(ay);
                            let v_sx = _mm256_set1_ps(sx);
                            let v_sy = _mm256_set1_ps(sy);
                            let mut v_s = _mm256_add_ps(_mm256_set1_ps(s), ramp8);
                            while idx + 8 <= n {
                                let all_on = vs[idx]
                                    & vs[idx + 1]
                                    & vs[idx + 2]
                                    & vs[idx + 3]
                                    & vs[idx + 4]
                                    & vs[idx + 5]
                                    & vs[idx + 6]
                                    & vs[idx + 7];
                                let any_on = vs[idx]
                                    | vs[idx + 1]
                                    | vs[idx + 2]
                                    | vs[idx + 3]
                                    | vs[idx + 4]
                                    | vs[idx + 5]
                                    | vs[idx + 6]
                                    | vs[idx + 7];
                                if all_on != 0 {
                                    let v_xi = _mm256_cvttps_epi32(_mm256_add_ps(
                                        v_ax,
                                        _mm256_mul_ps(v_sx, v_s),
                                    ));
                                    let v_yi = _mm256_cvttps_epi32(_mm256_add_ps(
                                        v_ay,
                                        _mm256_mul_ps(v_sy, v_s),
                                    ));
                                    // SAFETY: `idx + 8 <= n`, `interior` verified above.
                                    unsafe {
                                        let lo4 = avx2_blend4_u32(
                                            _mm256_castsi256_si128(v_xi),
                                            _mm256_castsi256_si128(v_yi),
                                            ref_slice.as_ptr().add(idx),
                                            words_ptr,
                                            grid_w,
                                            words_len,
                                            lut,
                                            mask_0f,
                                            ones_u8,
                                            ones_i16,
                                        );
                                        let hi4 = avx2_blend4_u32(
                                            _mm256_extracti128_si256::<1>(v_xi),
                                            _mm256_extracti128_si256::<1>(v_yi),
                                            ref_slice.as_ptr().add(idx + 4),
                                            words_ptr,
                                            grid_w,
                                            words_len,
                                            lut,
                                            mask_0f,
                                            ones_u8,
                                            ones_i16,
                                        );
                                        _mm_storeu_si128(
                                            dist_slice.as_mut_ptr().add(idx).cast(),
                                            _mm_unpacklo_epi64(lo4, hi4),
                                        );
                                    }
                                } else if any_on == 0 {
                                    dist_slice[idx..idx + 8].fill(unseen);
                                } else {
                                    for k in 0..8 {
                                        if vs[idx + k] == 0 {
                                            dist_slice[idx + k] = unseen;
                                        } else {
                                            let xi = (ax + sx * (s + k as f32)) as u32;
                                            let yi = (ay + sy * (s + k as f32)) as u32;
                                            let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                                            let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                                            let r0 = y0w * grid_w + x0w;
                                            let r1 = r0 + grid_w;
                                            let rw = ref_slice[idx + k];
                                            let d00 = (rw ^ words[r0]).count_ones();
                                            let d01 = (rw ^ words[r0 + 1]).count_ones();
                                            let d10 = (rw ^ words[r1]).count_ones();
                                            let d11 = (rw ^ words[r1 + 1]).count_ones();
                                            let wx0 = 256 - fx;
                                            let top = d00 * wx0 + d01 * fx;
                                            let bot = d10 * wx0 + d11 * fx;
                                            dist_slice[idx + k] =
                                                ((top * (256 - fy) + bot * fy + 2048) >> 12) as u16;
                                        }
                                    }
                                }
                                idx += 8;
                                s += 8.0;
                                v_s = _mm256_add_ps(v_s, step8);
                            }
                        }
                        if idx + 4 <= n {
                            let v_ax = _mm_set1_ps(ax);
                            let v_ay = _mm_set1_ps(ay);
                            let v_sx = _mm_set1_ps(sx);
                            let v_sy = _mm_set1_ps(sy);
                            let mut v_s = _mm_add_ps(_mm_set1_ps(s), ramp4);
                            while idx + 4 <= n {
                                let m0 = vs[idx];
                                let m1 = vs[idx + 1];
                                let m2 = vs[idx + 2];
                                let m3 = vs[idx + 3];
                                if (m0 & m1 & m2 & m3) != 0 {
                                    let v_xi =
                                        _mm_cvttps_epi32(_mm_add_ps(v_ax, _mm_mul_ps(v_sx, v_s)));
                                    let v_yi =
                                        _mm_cvttps_epi32(_mm_add_ps(v_ay, _mm_mul_ps(v_sy, v_s)));
                                    // SAFETY: `idx + 4 <= n`, `interior` verified above.
                                    unsafe {
                                        let packed = avx2_blend4_u32(
                                            v_xi,
                                            v_yi,
                                            ref_slice.as_ptr().add(idx),
                                            words_ptr,
                                            grid_w,
                                            words_len,
                                            lut,
                                            mask_0f,
                                            ones_u8,
                                            ones_i16,
                                        );
                                        _mm_storel_epi64(
                                            dist_slice.as_mut_ptr().add(idx).cast(),
                                            packed,
                                        );
                                    }
                                } else if (m0 | m1 | m2 | m3) == 0 {
                                    dist_slice[idx] = unseen;
                                    dist_slice[idx + 1] = unseen;
                                    dist_slice[idx + 2] = unseen;
                                    dist_slice[idx + 3] = unseen;
                                } else {
                                    for k in 0..4 {
                                        if vs[idx + k] == 0 {
                                            dist_slice[idx + k] = unseen;
                                        } else {
                                            let xi = (ax + sx * (s + k as f32)) as u32;
                                            let yi = (ay + sy * (s + k as f32)) as u32;
                                            let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                                            let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                                            let r0 = y0w * grid_w + x0w;
                                            let r1 = r0 + grid_w;
                                            let rw = ref_slice[idx + k];
                                            let d00 = (rw ^ words[r0]).count_ones();
                                            let d01 = (rw ^ words[r0 + 1]).count_ones();
                                            let d10 = (rw ^ words[r1]).count_ones();
                                            let d11 = (rw ^ words[r1 + 1]).count_ones();
                                            let wx0 = 256 - fx;
                                            let top = d00 * wx0 + d01 * fx;
                                            let bot = d10 * wx0 + d11 * fx;
                                            dist_slice[idx + k] =
                                                ((top * (256 - fy) + bot * fy + 2048) >> 12) as u16;
                                        }
                                    }
                                }
                                idx += 4;
                                s += 4.0;
                                v_s = _mm_add_ps(v_s, step4);
                            }
                        }
                        while idx + 2 <= n {
                            let v0 = vs[idx];
                            let v1 = vs[idx + 1];
                            if v0 != 0 && v1 != 0 {
                                let xi0 = (ax + sx * s) as u32;
                                let yi0 = (ay + sy * s) as u32;
                                let xi1 = (ax + sx * (s + 1.0)) as u32;
                                let yi1 = (ay + sy * (s + 1.0)) as u32;
                                let (x0a, fxa) = ((xi0 >> 8) as usize, xi0 & 255);
                                let (y0a, fya) = ((yi0 >> 8) as usize, yi0 & 255);
                                let (x0b, fxb) = ((xi1 >> 8) as usize, xi1 & 255);
                                let (y0b, fyb) = ((yi1 >> 8) as usize, yi1 & 255);
                                let r0a = y0a * grid_w + x0a;
                                let r1a = r0a + grid_w;
                                let r0b = y0b * grid_w + x0b;
                                let r1b = r0b + grid_w;
                                debug_assert!(r1a + 1 < words_len && r1b + 1 < words_len);
                                // SAFETY: `interior` guarantees `x0+1 < grid_w` and `y0+1 < grid_h`.
                                let (qa, qb) = unsafe {
                                    let ta = _mm_loadl_epi64(words_ptr.add(r0a).cast::<__m128i>());
                                    let ba = _mm_loadl_epi64(words_ptr.add(r1a).cast::<__m128i>());
                                    let tb = _mm_loadl_epi64(words_ptr.add(r0b).cast::<__m128i>());
                                    let bb = _mm_loadl_epi64(words_ptr.add(r1b).cast::<__m128i>());
                                    (_mm_unpacklo_epi64(ta, ba), _mm_unpacklo_epi64(tb, bb))
                                };
                                let quad = _mm256_set_m128i(qb, qa);
                                let rwv = _mm256_set_m128i(
                                    _mm_set1_epi32(ref_slice[idx + 1] as i32),
                                    _mm_set1_epi32(ref_slice[idx] as i32),
                                );
                                let diff = _mm256_xor_si256(quad, rwv);
                                let lo = _mm256_shuffle_epi8(lut, _mm256_and_si256(diff, mask_0f));
                                let hi = _mm256_shuffle_epi8(
                                    lut,
                                    _mm256_and_si256(_mm256_srli_epi16(diff, 4), mask_0f),
                                );
                                let cnt8 = _mm256_add_epi8(lo, hi);
                                let cnt16 = _mm256_maddubs_epi16(cnt8, ones_u8);
                                let cnt32 = _mm256_madd_epi16(cnt16, ones_i16);
                                let mut d = [0u32; 8];
                                // SAFETY: `d` holds 8 u32s = 32 bytes.
                                unsafe { _mm256_storeu_si256(d.as_mut_ptr().cast(), cnt32) };
                                let wx0a = 256 - fxa;
                                let topa = d[0] * wx0a + d[1] * fxa;
                                let bota = d[2] * wx0a + d[3] * fxa;
                                dist_slice[idx] =
                                    ((topa * (256 - fya) + bota * fya + 2048) >> 12) as u16;
                                let wx0b = 256 - fxb;
                                let topb = d[4] * wx0b + d[5] * fxb;
                                let botb = d[6] * wx0b + d[7] * fxb;
                                dist_slice[idx + 1] =
                                    ((topb * (256 - fyb) + botb * fyb + 2048) >> 12) as u16;
                            } else {
                                for k in 0..2 {
                                    if vs[idx + k] == 0 {
                                        dist_slice[idx + k] = unseen;
                                    } else {
                                        let xi = (ax + sx * (s + k as f32)) as u32;
                                        let yi = (ay + sy * (s + k as f32)) as u32;
                                        let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                                        let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                                        let r0 = y0w * grid_w + x0w;
                                        let r1 = r0 + grid_w;
                                        let rw = ref_slice[idx + k];
                                        let d00 = (rw ^ words[r0]).count_ones();
                                        let d01 = (rw ^ words[r0 + 1]).count_ones();
                                        let d10 = (rw ^ words[r1]).count_ones();
                                        let d11 = (rw ^ words[r1 + 1]).count_ones();
                                        let wx0 = 256 - fx;
                                        let top = d00 * wx0 + d01 * fx;
                                        let bot = d10 * wx0 + d11 * fx;
                                        dist_slice[idx + k] =
                                            ((top * (256 - fy) + bot * fy + 2048) >> 12) as u16;
                                    }
                                }
                            }
                            idx += 2;
                            s += 2.0;
                        }
                        if idx < n {
                            if vs[idx] == 0 {
                                dist_slice[idx] = unseen;
                            } else {
                                let xi = (ax + sx * s) as u32;
                                let yi = (ay + sy * s) as u32;
                                let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                                let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                                let r0 = y0w * grid_w + x0w;
                                let r1 = r0 + grid_w;
                                let rw = ref_slice[idx];
                                let d00 = (rw ^ words[r0]).count_ones();
                                let d01 = (rw ^ words[r0 + 1]).count_ones();
                                let d10 = (rw ^ words[r1]).count_ones();
                                let d11 = (rw ^ words[r1 + 1]).count_ones();
                                let wx0 = 256 - fx;
                                let top = d00 * wx0 + d01 * fx;
                                let bot = d10 * wx0 + d11 * fx;
                                dist_slice[idx] =
                                    ((top * (256 - fy) + bot * fy + 2048) >> 12) as u16;
                            }
                        }
                    } else {
                        seen_slice.fill(1);
                        if n >= 8 {
                            let v_ax = _mm256_set1_ps(ax);
                            let v_ay = _mm256_set1_ps(ay);
                            let v_sx = _mm256_set1_ps(sx);
                            let v_sy = _mm256_set1_ps(sy);
                            let mut v_s = _mm256_add_ps(_mm256_set1_ps(s), ramp8);
                            while idx + 8 <= n {
                                let v_xi = _mm256_cvttps_epi32(_mm256_add_ps(
                                    v_ax,
                                    _mm256_mul_ps(v_sx, v_s),
                                ));
                                let v_yi = _mm256_cvttps_epi32(_mm256_add_ps(
                                    v_ay,
                                    _mm256_mul_ps(v_sy, v_s),
                                ));
                                // SAFETY: `idx + 8 <= n`, `interior` verified above.
                                unsafe {
                                    let lo4 = avx2_blend4_u32(
                                        _mm256_castsi256_si128(v_xi),
                                        _mm256_castsi256_si128(v_yi),
                                        ref_slice.as_ptr().add(idx),
                                        words_ptr,
                                        grid_w,
                                        words_len,
                                        lut,
                                        mask_0f,
                                        ones_u8,
                                        ones_i16,
                                    );
                                    let hi4 = avx2_blend4_u32(
                                        _mm256_extracti128_si256::<1>(v_xi),
                                        _mm256_extracti128_si256::<1>(v_yi),
                                        ref_slice.as_ptr().add(idx + 4),
                                        words_ptr,
                                        grid_w,
                                        words_len,
                                        lut,
                                        mask_0f,
                                        ones_u8,
                                        ones_i16,
                                    );
                                    _mm_storeu_si128(
                                        dist_slice.as_mut_ptr().add(idx).cast(),
                                        _mm_unpacklo_epi64(lo4, hi4),
                                    );
                                }
                                idx += 8;
                                s += 8.0;
                                v_s = _mm256_add_ps(v_s, step8);
                            }
                        }
                        if idx + 4 <= n {
                            let v_ax = _mm_set1_ps(ax);
                            let v_ay = _mm_set1_ps(ay);
                            let v_sx = _mm_set1_ps(sx);
                            let v_sy = _mm_set1_ps(sy);
                            let mut v_s = _mm_add_ps(_mm_set1_ps(s), ramp4);
                            while idx + 4 <= n {
                                let v_xi =
                                    _mm_cvttps_epi32(_mm_add_ps(v_ax, _mm_mul_ps(v_sx, v_s)));
                                let v_yi =
                                    _mm_cvttps_epi32(_mm_add_ps(v_ay, _mm_mul_ps(v_sy, v_s)));
                                // SAFETY: `idx + 4 <= n`, `interior` verified above.
                                unsafe {
                                    let packed = avx2_blend4_u32(
                                        v_xi,
                                        v_yi,
                                        ref_slice.as_ptr().add(idx),
                                        words_ptr,
                                        grid_w,
                                        words_len,
                                        lut,
                                        mask_0f,
                                        ones_u8,
                                        ones_i16,
                                    );
                                    _mm_storel_epi64(
                                        dist_slice.as_mut_ptr().add(idx).cast(),
                                        packed,
                                    );
                                }
                                idx += 4;
                                s += 4.0;
                                v_s = _mm_add_ps(v_s, step4);
                            }
                        }
                        while idx + 2 <= n {
                            let xi0 = (ax + sx * s) as u32;
                            let yi0 = (ay + sy * s) as u32;
                            let xi1 = (ax + sx * (s + 1.0)) as u32;
                            let yi1 = (ay + sy * (s + 1.0)) as u32;
                            let (x0a, fxa) = ((xi0 >> 8) as usize, xi0 & 255);
                            let (y0a, fya) = ((yi0 >> 8) as usize, yi0 & 255);
                            let (x0b, fxb) = ((xi1 >> 8) as usize, xi1 & 255);
                            let (y0b, fyb) = ((yi1 >> 8) as usize, yi1 & 255);
                            let r0a = y0a * grid_w + x0a;
                            let r1a = r0a + grid_w;
                            let r0b = y0b * grid_w + x0b;
                            let r1b = r0b + grid_w;
                            debug_assert!(r1a + 1 < words_len && r1b + 1 < words_len);
                            // SAFETY: `interior` guarantees `x0+1 < grid_w` and `y0+1 < grid_h`.
                            let (qa, qb) = unsafe {
                                let ta = _mm_loadl_epi64(words_ptr.add(r0a).cast::<__m128i>());
                                let ba = _mm_loadl_epi64(words_ptr.add(r1a).cast::<__m128i>());
                                let tb = _mm_loadl_epi64(words_ptr.add(r0b).cast::<__m128i>());
                                let bb = _mm_loadl_epi64(words_ptr.add(r1b).cast::<__m128i>());
                                (_mm_unpacklo_epi64(ta, ba), _mm_unpacklo_epi64(tb, bb))
                            };
                            let quad = _mm256_set_m128i(qb, qa);
                            let rwv = _mm256_set_m128i(
                                _mm_set1_epi32(ref_slice[idx + 1] as i32),
                                _mm_set1_epi32(ref_slice[idx] as i32),
                            );
                            let diff = _mm256_xor_si256(quad, rwv);
                            let lo = _mm256_shuffle_epi8(lut, _mm256_and_si256(diff, mask_0f));
                            let hi = _mm256_shuffle_epi8(
                                lut,
                                _mm256_and_si256(_mm256_srli_epi16(diff, 4), mask_0f),
                            );
                            let cnt8 = _mm256_add_epi8(lo, hi);
                            let cnt16 = _mm256_maddubs_epi16(cnt8, ones_u8);
                            let cnt32 = _mm256_madd_epi16(cnt16, ones_i16);
                            let mut d = [0u32; 8];
                            // SAFETY: `d` holds 8 u32s = 32 bytes.
                            unsafe { _mm256_storeu_si256(d.as_mut_ptr().cast(), cnt32) };
                            let wx0a = 256 - fxa;
                            let topa = d[0] * wx0a + d[1] * fxa;
                            let bota = d[2] * wx0a + d[3] * fxa;
                            dist_slice[idx] =
                                ((topa * (256 - fya) + bota * fya + 2048) >> 12) as u16;
                            let wx0b = 256 - fxb;
                            let topb = d[4] * wx0b + d[5] * fxb;
                            let botb = d[6] * wx0b + d[7] * fxb;
                            dist_slice[idx + 1] =
                                ((topb * (256 - fyb) + botb * fyb + 2048) >> 12) as u16;
                            idx += 2;
                            s += 2.0;
                        }
                        if idx < n {
                            let xi = (ax + sx * s) as u32;
                            let yi = (ay + sy * s) as u32;
                            let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                            let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                            let r0 = y0w * grid_w + x0w;
                            let r1 = r0 + grid_w;
                            let rw = ref_slice[idx];
                            let d00 = (rw ^ words[r0]).count_ones();
                            let d01 = (rw ^ words[r0 + 1]).count_ones();
                            let d10 = (rw ^ words[r1]).count_ones();
                            let d11 = (rw ^ words[r1 + 1]).count_ones();
                            let wx0 = 256 - fx;
                            let top = d00 * wx0 + d01 * fx;
                            let bot = d10 * wx0 + d11 * fx;
                            dist_slice[idx] = ((top * (256 - fy) + bot * fy + 2048) >> 12) as u16;
                        }
                    }
                    continue;
                }
                for x in xa..xb {
                    let s = (x - cell_x0) as f32;
                    let (px, py) = (a[0] + step_xy[0] * s, a[1] + step_xy[1] * s);
                    let at = row_off + x;
                    let allowed = gated_mask.is_none_or(|base| ray_valid[base + at] != 0);
                    let inside = allowed && px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y;
                    w.seen[at] = u8::from(inside);
                    w.distances[at] = if inside {
                        word_cost_u32(
                            ref_words[at],
                            words,
                            (grid_w, grid_h),
                            (px * scale_factor, py * scale_factor),
                            true,
                        )
                    } else {
                        unseen
                    };
                }
            }
        }
    }
}

#[cfg(all(feature = "rayon", feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "neon")]
#[inline]
unsafe fn neon_blend4_u32(
    v_xi: core::arch::aarch64::uint32x4_t,
    v_yi: core::arch::aarch64::uint32x4_t,
    ref_ptr: *const u32,
    words_ptr: *const u32,
    grid_w: usize,
    words_len: usize,
) -> core::arch::aarch64::uint16x4_t {
    use core::arch::aarch64::{
        vaddq_u32, vandq_u32, vcntq_u8, vcombine_u32, vdupq_n_u32, veorq_u32, vld1_u32, vmlaq_u32,
        vmovn_u32, vmulq_u32, vpaddlq_u8, vpaddlq_u16, vreinterpretq_u8_u32, vshrq_n_u32,
        vst1q_u32, vsubq_u32, vuzp1q_u32, vuzp2q_u32,
    };

    let mut xi = [0u32; 4];
    let mut yi = [0u32; 4];
    // SAFETY: `xi`/`yi` hold 4 u32s = 16 bytes each.
    unsafe {
        vst1q_u32(xi.as_mut_ptr(), v_xi);
        vst1q_u32(yi.as_mut_ptr(), v_yi);
    }
    let r0a = (yi[0] >> 8) as usize * grid_w + (xi[0] >> 8) as usize;
    let r0b = (yi[1] >> 8) as usize * grid_w + (xi[1] >> 8) as usize;
    let r0c = (yi[2] >> 8) as usize * grid_w + (xi[2] >> 8) as usize;
    let r0d = (yi[3] >> 8) as usize * grid_w + (xi[3] >> 8) as usize;
    debug_assert!(
        r0a + grid_w + 1 < words_len
            && r0b + grid_w + 1 < words_len
            && r0c + grid_w + 1 < words_len
            && r0d + grid_w + 1 < words_len
    );
    // SAFETY: caller guarantees `interior` bounds (`x0+1 < grid_w`, `y0+1 < grid_h`)
    // and `ref_ptr` has at least 4 readable `u32`s.
    let (ca, cb, cc, cd) = unsafe {
        let qa = vcombine_u32(
            vld1_u32(words_ptr.add(r0a)),
            vld1_u32(words_ptr.add(r0a + grid_w)),
        );
        let qb = vcombine_u32(
            vld1_u32(words_ptr.add(r0b)),
            vld1_u32(words_ptr.add(r0b + grid_w)),
        );
        let qc = vcombine_u32(
            vld1_u32(words_ptr.add(r0c)),
            vld1_u32(words_ptr.add(r0c + grid_w)),
        );
        let qd = vcombine_u32(
            vld1_u32(words_ptr.add(r0d)),
            vld1_u32(words_ptr.add(r0d + grid_w)),
        );
        let da = veorq_u32(vdupq_n_u32(*ref_ptr), qa);
        let db = veorq_u32(vdupq_n_u32(*ref_ptr.add(1)), qb);
        let dc = veorq_u32(vdupq_n_u32(*ref_ptr.add(2)), qc);
        let dd = veorq_u32(vdupq_n_u32(*ref_ptr.add(3)), qd);
        (
            vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(da)))),
            vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(db)))),
            vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(dc)))),
            vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(dd)))),
        )
    };
    // 4x4 u32 transpose from [a00,a01,a10,a11] x4 -> d00/d01/d10/d11 across [a,b,c,d]:
    // Step 1: pair even/odd -> ab_ev=[a00,a10,b00,b10], ab_od=[a01,a11,b01,b11]
    let ab_ev = vuzp1q_u32(ca, cb);
    let ab_od = vuzp2q_u32(ca, cb);
    let cd_ev = vuzp1q_u32(cc, cd);
    let cd_od = vuzp2q_u32(cc, cd);
    let d00 = vuzp1q_u32(ab_ev, cd_ev); // [a00, b00, c00, d00]
    let d10 = vuzp2q_u32(ab_ev, cd_ev); // [a10, b10, c10, d10]
    let d01 = vuzp1q_u32(ab_od, cd_od); // [a01, b01, c01, d01]
    let d11 = vuzp2q_u32(ab_od, cd_od); // [a11, b11, c11, d11]
    let mask_ff = vdupq_n_u32(255);
    let c256 = vdupq_n_u32(256);
    let fx = vandq_u32(v_xi, mask_ff);
    let wx0 = vsubq_u32(c256, fx);
    let fy = vandq_u32(v_yi, mask_ff);
    let wy0 = vsubq_u32(c256, fy);
    let top = vmlaq_u32(vmulq_u32(d00, wx0), d01, fx);
    let bot = vmlaq_u32(vmulq_u32(d10, wx0), d11, fx);
    let sum = vaddq_u32(vmlaq_u32(vmulq_u32(top, wy0), bot, fy), vdupq_n_u32(2048));
    vmovn_u32(vshrq_n_u32::<12>(sum))
}

#[cfg(all(feature = "rayon", feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "neon")]
unsafe fn fill_worker_word_costs_u32_neon(
    w: &mut PlaneWorkerScratch,
    direct_grid: Option<&[[f32; 2]]>,
    width: usize,
    height: usize,
    gw: usize,
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    ref_words: &[u32],
    words: &[u32],
    (grid_w, grid_h): (usize, usize),
    (max_x, max_y): (f32, f32),
    scale_factor: f32,
    unseen: u16,
    gated_mask: Option<usize>,
    ray_valid: &[u8],
) {
    use core::arch::aarch64::{
        vaddq_f32, vcntq_u8, vcombine_u32, vcvtq_u32_f32, vdupq_n_f32, vdupq_n_u32, veorq_u32,
        vld1_u32, vld1q_f32, vmlaq_f32, vpaddlq_u8, vpaddlq_u16, vreinterpretq_u8_u32, vst1_u16,
        vst1q_u32,
    };

    let blended = direct_grid.unwrap_or(&w.blended);
    let ramp4_arr = [0.0f32, 1.0, 2.0, 3.0];
    // SAFETY: `ramp4_arr` has 4 `f32` elements.
    let ramp4 = unsafe { vld1q_f32(ramp4_arr.as_ptr()) };
    let step4 = vdupq_n_f32(4.0);
    let lim_x = ((grid_w - 1) as f32 / scale_factor).min(max_x);
    let lim_y = ((grid_h - 1) as f32 / scale_factor).min(max_y);
    let scale256 = scale_factor * 256.0;
    let words_ptr = words.as_ptr();
    let words_len = words.len();

    for y in 0..height {
        let spans = w.needed.row(y);
        if spans.is_empty() {
            continue;
        }
        let (j, ty) = ys_cell[y];
        let first_cell = xs_cell[spans[0].0].0;
        let last_cell = xs_cell[spans[spans.len() - 1].1 - 1].0 + 1;
        if w.row_nodes.len() < gw {
            w.row_nodes.resize(gw, [0.0; 2]);
        }
        let b0 = &blended[j * gw..];
        let b1 = &blended[(j + 1) * gw..];
        for idx in first_cell..=last_cell {
            let (a, b) = (b0[idx], b1[idx]);
            w.row_nodes[idx] = [a[0] + (b[0] - a[0]) * ty, a[1] + (b[1] - a[1]) * ty];
        }
        let row_off = y * width;
        for &(x0, x1) in spans {
            for i in xs_cell[x0].0..=xs_cell[x1 - 1].0 {
                let (cell_x0, cell_x1) = (xs_nodes[i], xs_nodes[i + 1]);
                let last = if i + 2 == gw { cell_x1 + 1 } else { cell_x1 };
                let (xa, xb) = (x0.max(cell_x0), x1.min(last));
                if xa >= xb {
                    continue;
                }
                let (a, b) = (w.row_nodes[i], w.row_nodes[i + 1]);
                let span_u = (cell_x1 - cell_x0).max(1);
                let step_xy = match span_u {
                    1 => [b[0] - a[0], b[1] - a[1]],
                    2 => [(b[0] - a[0]) * 0.5, (b[1] - a[1]) * 0.5],
                    4 => [(b[0] - a[0]) * 0.25, (b[1] - a[1]) * 0.25],
                    8 => [(b[0] - a[0]) * 0.125, (b[1] - a[1]) * 0.125],
                    _ => {
                        let span = span_u as f32;
                        [(b[0] - a[0]) / span, (b[1] - a[1]) / span]
                    }
                };
                let s0 = (xa - cell_x0) as f32;
                let s1 = (xb - 1 - cell_x0) as f32;
                let (px0, py0) = (a[0] + step_xy[0] * s0, a[1] + step_xy[1] * s0);
                let (px1, py1) = (a[0] + step_xy[0] * s1, a[1] + step_xy[1] * s1);
                let interior = px0 >= 0.0
                    && py0 >= 0.0
                    && px0 < lim_x
                    && py0 < lim_y
                    && px1 >= 0.0
                    && py1 >= 0.0
                    && px1 < lim_x
                    && py1 < lim_y;
                if interior {
                    let (ax, ay) = (a[0] * scale256, a[1] * scale256);
                    let (sx, sy) = (step_xy[0] * scale256, step_xy[1] * scale256);
                    let ref_slice = &ref_words[row_off + xa..row_off + xb];
                    let dist_slice = &mut w.distances[row_off + xa..row_off + xb];
                    let seen_slice = &mut w.seen[row_off + xa..row_off + xb];
                    let n = ref_slice.len();
                    let mut idx = 0usize;
                    let mut s = s0;
                    if let Some(mask_base) = gated_mask {
                        let vs = &ray_valid[mask_base + row_off + xa..mask_base + row_off + xb];
                        seen_slice.copy_from_slice(vs);
                        if n >= 4 {
                            let v_ax = vdupq_n_f32(ax);
                            let v_ay = vdupq_n_f32(ay);
                            let v_sx = vdupq_n_f32(sx);
                            let v_sy = vdupq_n_f32(sy);
                            let mut v_s = vaddq_f32(vdupq_n_f32(s), ramp4);
                            while idx + 4 <= n {
                                let m0 = vs[idx];
                                let m1 = vs[idx + 1];
                                let m2 = vs[idx + 2];
                                let m3 = vs[idx + 3];
                                if (m0 & m1 & m2 & m3) != 0 {
                                    let v_xi = vcvtq_u32_f32(vmlaq_f32(v_ax, v_sx, v_s));
                                    let v_yi = vcvtq_u32_f32(vmlaq_f32(v_ay, v_sy, v_s));
                                    // SAFETY: `idx + 4 <= n`, `interior` verified above.
                                    unsafe {
                                        let out4 = neon_blend4_u32(
                                            v_xi,
                                            v_yi,
                                            ref_slice.as_ptr().add(idx),
                                            words_ptr,
                                            grid_w,
                                            words_len,
                                        );
                                        vst1_u16(dist_slice.as_mut_ptr().add(idx), out4);
                                    }
                                } else if (m0 | m1 | m2 | m3) == 0 {
                                    dist_slice[idx..idx + 4].fill(unseen);
                                } else {
                                    for k in 0..4 {
                                        if vs[idx + k] == 0 {
                                            dist_slice[idx + k] = unseen;
                                        } else {
                                            let xi = (ax + sx * (s + k as f32)) as u32;
                                            let yi = (ay + sy * (s + k as f32)) as u32;
                                            let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                                            let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                                            let r0 = y0w * grid_w + x0w;
                                            let r1 = r0 + grid_w;
                                            debug_assert!(r1 + 1 < words_len);
                                            let mut d = [0u32; 4];
                                            // SAFETY: `interior` guarantees `x0w + 1 < grid_w` and `y0w + 1 < grid_h`.
                                            unsafe {
                                                let quad = vcombine_u32(
                                                    vld1_u32(words_ptr.add(r0)),
                                                    vld1_u32(words_ptr.add(r1)),
                                                );
                                                let diff = veorq_u32(
                                                    vdupq_n_u32(ref_slice[idx + k]),
                                                    quad,
                                                );
                                                let cnt = vpaddlq_u16(vpaddlq_u8(vcntq_u8(
                                                    vreinterpretq_u8_u32(diff),
                                                )));
                                                vst1q_u32(d.as_mut_ptr(), cnt);
                                            }
                                            let wx0 = 256 - fx;
                                            let top = d[0] * wx0 + d[1] * fx;
                                            let bot = d[2] * wx0 + d[3] * fx;
                                            dist_slice[idx + k] =
                                                ((top * (256 - fy) + bot * fy + 2048) >> 12) as u16;
                                        }
                                    }
                                }
                                idx += 4;
                                s += 4.0;
                                v_s = vaddq_f32(v_s, step4);
                            }
                        }
                        while idx < n {
                            if vs[idx] == 0 {
                                dist_slice[idx] = unseen;
                            } else {
                                let xi = (ax + sx * s) as u32;
                                let yi = (ay + sy * s) as u32;
                                let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                                let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                                let r0 = y0w * grid_w + x0w;
                                let r1 = r0 + grid_w;
                                debug_assert!(r1 + 1 < words_len);
                                let mut d = [0u32; 4];
                                // SAFETY: `interior` guarantees `x0w + 1 < grid_w` and `y0w + 1 < grid_h`.
                                unsafe {
                                    let quad = vcombine_u32(
                                        vld1_u32(words_ptr.add(r0)),
                                        vld1_u32(words_ptr.add(r1)),
                                    );
                                    let diff = veorq_u32(vdupq_n_u32(ref_slice[idx]), quad);
                                    let cnt = vpaddlq_u16(vpaddlq_u8(vcntq_u8(
                                        vreinterpretq_u8_u32(diff),
                                    )));
                                    vst1q_u32(d.as_mut_ptr(), cnt);
                                }
                                let wx0 = 256 - fx;
                                let top = d[0] * wx0 + d[1] * fx;
                                let bot = d[2] * wx0 + d[3] * fx;
                                dist_slice[idx] =
                                    ((top * (256 - fy) + bot * fy + 2048) >> 12) as u16;
                            }
                            idx += 1;
                            s += 1.0;
                        }
                    } else {
                        seen_slice.fill(1);
                        if n >= 4 {
                            let v_ax = vdupq_n_f32(ax);
                            let v_ay = vdupq_n_f32(ay);
                            let v_sx = vdupq_n_f32(sx);
                            let v_sy = vdupq_n_f32(sy);
                            let mut v_s = vaddq_f32(vdupq_n_f32(s), ramp4);
                            while idx + 4 <= n {
                                let v_xi = vcvtq_u32_f32(vmlaq_f32(v_ax, v_sx, v_s));
                                let v_yi = vcvtq_u32_f32(vmlaq_f32(v_ay, v_sy, v_s));
                                // SAFETY: `idx + 4 <= n`, `interior` verified above.
                                unsafe {
                                    let out4 = neon_blend4_u32(
                                        v_xi,
                                        v_yi,
                                        ref_slice.as_ptr().add(idx),
                                        words_ptr,
                                        grid_w,
                                        words_len,
                                    );
                                    vst1_u16(dist_slice.as_mut_ptr().add(idx), out4);
                                }
                                idx += 4;
                                s += 4.0;
                                v_s = vaddq_f32(v_s, step4);
                            }
                        }
                        while idx < n {
                            let xi = (ax + sx * s) as u32;
                            let yi = (ay + sy * s) as u32;
                            let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                            let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                            let r0 = y0w * grid_w + x0w;
                            let r1 = r0 + grid_w;
                            debug_assert!(r1 + 1 < words_len);
                            let mut d = [0u32; 4];
                            // SAFETY: `interior` guarantees `x0w + 1 < grid_w` and `y0w + 1 < grid_h`.
                            unsafe {
                                let quad = vcombine_u32(
                                    vld1_u32(words_ptr.add(r0)),
                                    vld1_u32(words_ptr.add(r1)),
                                );
                                let diff = veorq_u32(vdupq_n_u32(ref_slice[idx]), quad);
                                let cnt =
                                    vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(diff))));
                                vst1q_u32(d.as_mut_ptr(), cnt);
                            }
                            let wx0 = 256 - fx;
                            let top = d[0] * wx0 + d[1] * fx;
                            let bot = d[2] * wx0 + d[3] * fx;
                            dist_slice[idx] = ((top * (256 - fy) + bot * fy + 2048) >> 12) as u16;
                            idx += 1;
                            s += 1.0;
                        }
                    }
                    continue;
                }
                for x in xa..xb {
                    let s = (x - cell_x0) as f32;
                    let (px, py) = (a[0] + step_xy[0] * s, a[1] + step_xy[1] * s);
                    let at = row_off + x;
                    let allowed = gated_mask.is_none_or(|base| ray_valid[base + at] != 0);
                    let inside = allowed && px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y;
                    w.seen[at] = u8::from(inside);
                    w.distances[at] = if inside {
                        word_cost_u32(
                            ref_words[at],
                            words,
                            (grid_w, grid_h),
                            (px * scale_factor, py * scale_factor),
                            true,
                        )
                    } else {
                        unseen
                    };
                }
            }
        }
    }
}

#[cfg(all(
    feature = "rayon",
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64")
))]
#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "popcnt")]
unsafe fn fill_worker_word_costs_u32_popcnt(
    w: &mut PlaneWorkerScratch,
    direct_grid: Option<&[[f32; 2]]>,
    width: usize,
    height: usize,
    gw: usize,
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    ref_words: &[u32],
    words: &[u32],
    grid_dims: (usize, usize),
    max_xy: (f32, f32),
    scale_factor: f32,
    blend: bool,
    unseen: u16,
    gated_mask: Option<usize>,
    ray_valid: &[u8],
) {
    fill_worker_word_costs_u32_body(
        w,
        direct_grid,
        width,
        height,
        gw,
        xs_nodes,
        xs_cell,
        ys_cell,
        ref_words,
        words,
        grid_dims,
        max_xy,
        scale_factor,
        blend,
        unseen,
        gated_mask,
        ray_valid,
    );
}

#[cfg(feature = "rayon")]
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn fill_worker_word_costs_u32_body(
    w: &mut PlaneWorkerScratch,
    direct_grid: Option<&[[f32; 2]]>,
    width: usize,
    height: usize,
    gw: usize,
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    ref_words: &[u32],
    words: &[u32],
    (grid_w, grid_h): (usize, usize),
    (max_x, max_y): (f32, f32),
    scale_factor: f32,
    blend: bool,
    unseen: u16,
    gated_mask: Option<usize>,
    ray_valid: &[u8],
) {
    let blended = direct_grid.unwrap_or(&w.blended);
    let lim_x = ((grid_w - 1) as f32 / scale_factor).min(max_x);
    let lim_y = ((grid_h - 1) as f32 / scale_factor).min(max_y);
    let scale256 = scale_factor * 256.0;
    for y in 0..height {
        let spans = w.needed.row(y);
        if spans.is_empty() {
            continue;
        }
        let (j, ty) = ys_cell[y];
        let first_cell = xs_cell[spans[0].0].0;
        let last_cell = xs_cell[spans[spans.len() - 1].1 - 1].0 + 1;
        if w.row_nodes.len() < gw {
            w.row_nodes.resize(gw, [0.0; 2]);
        }
        let b0 = &blended[j * gw..];
        let b1 = &blended[(j + 1) * gw..];
        for idx in first_cell..=last_cell {
            let (a, b) = (b0[idx], b1[idx]);
            w.row_nodes[idx] = [a[0] + (b[0] - a[0]) * ty, a[1] + (b[1] - a[1]) * ty];
        }
        let row_off = y * width;
        for &(x0, x1) in spans {
            for i in xs_cell[x0].0..=xs_cell[x1 - 1].0 {
                let (cell_x0, cell_x1) = (xs_nodes[i], xs_nodes[i + 1]);
                let last = if i + 2 == gw { cell_x1 + 1 } else { cell_x1 };
                let (xa, xb) = (x0.max(cell_x0), x1.min(last));
                if xa >= xb {
                    continue;
                }
                let (a, b) = (w.row_nodes[i], w.row_nodes[i + 1]);
                let span_u = (cell_x1 - cell_x0).max(1);
                let step_xy = match span_u {
                    1 => [b[0] - a[0], b[1] - a[1]],
                    2 => [(b[0] - a[0]) * 0.5, (b[1] - a[1]) * 0.5],
                    4 => [(b[0] - a[0]) * 0.25, (b[1] - a[1]) * 0.25],
                    8 => [(b[0] - a[0]) * 0.125, (b[1] - a[1]) * 0.125],
                    _ => {
                        let span = span_u as f32;
                        [(b[0] - a[0]) / span, (b[1] - a[1]) / span]
                    }
                };
                let s0 = (xa - cell_x0) as f32;
                let s1 = (xb - 1 - cell_x0) as f32;
                let (px0, py0) = (a[0] + step_xy[0] * s0, a[1] + step_xy[1] * s0);
                let (px1, py1) = (a[0] + step_xy[0] * s1, a[1] + step_xy[1] * s1);
                let interior = px0 >= 0.0
                    && py0 >= 0.0
                    && px0 < lim_x
                    && py0 < lim_y
                    && px1 >= 0.0
                    && py1 >= 0.0
                    && px1 < lim_x
                    && py1 < lim_y;
                if interior {
                    let (ax, ay) = (a[0] * scale256, a[1] * scale256);
                    let (sx, sy) = (step_xy[0] * scale256, step_xy[1] * scale256);
                    let ref_slice = &ref_words[row_off + xa..row_off + xb];
                    let dist_slice = &mut w.distances[row_off + xa..row_off + xb];
                    let seen_slice = &mut w.seen[row_off + xa..row_off + xb];
                    if let Some(mask_base) = gated_mask {
                        let vs = &ray_valid[mask_base + row_off + xa..mask_base + row_off + xb];
                        seen_slice.copy_from_slice(vs);
                        let mut s = s0;
                        if blend {
                            for idx in 0..ref_slice.len() {
                                if vs[idx] == 0 {
                                    dist_slice[idx] = unseen;
                                    s += 1.0;
                                    continue;
                                }
                                let xi = (ax + sx * s) as u32;
                                let yi = (ay + sy * s) as u32;
                                let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                                let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                                let r0 = y0w * grid_w + x0w;
                                let r1 = r0 + grid_w;
                                let [d00, d01, d10, d11] = blend_four_popcnt_u32(
                                    ref_slice[idx],
                                    words[r0],
                                    words[r0 + 1],
                                    words[r1],
                                    words[r1 + 1],
                                );
                                let wx0 = 256 - fx;
                                let top = d00 * wx0 + d01 * fx;
                                let bot = d10 * wx0 + d11 * fx;
                                let sum = top * (256 - fy) + bot * fy;
                                dist_slice[idx] = ((sum + 2048) >> 12) as u16;
                                s += 1.0;
                            }
                        } else {
                            for idx in 0..ref_slice.len() {
                                if vs[idx] == 0 {
                                    dist_slice[idx] = unseen;
                                    s += 1.0;
                                    continue;
                                }
                                let xi = (ax + sx * s) as u32;
                                let yi = (ay + sy * s) as u32;
                                let nx = ((xi + 128) >> 8) as usize;
                                let ny = ((yi + 128) >> 8) as usize;
                                dist_slice[idx] = (16
                                    * (ref_slice[idx] ^ words[ny * grid_w + nx]).count_ones())
                                    as u16;
                                s += 1.0;
                            }
                        }
                    } else {
                        seen_slice.fill(1);
                        let mut s = s0;
                        if blend {
                            for (&rw, dst) in ref_slice.iter().zip(dist_slice.iter_mut()) {
                                let xi = (ax + sx * s) as u32;
                                let yi = (ay + sy * s) as u32;
                                let (x0w, fx) = ((xi >> 8) as usize, xi & 255);
                                let (y0w, fy) = ((yi >> 8) as usize, yi & 255);
                                let r0 = y0w * grid_w + x0w;
                                let r1 = r0 + grid_w;
                                let [d00, d01, d10, d11] = blend_four_popcnt_u32(
                                    rw,
                                    words[r0],
                                    words[r0 + 1],
                                    words[r1],
                                    words[r1 + 1],
                                );
                                let wx0 = 256 - fx;
                                let top = d00 * wx0 + d01 * fx;
                                let bot = d10 * wx0 + d11 * fx;
                                let sum = top * (256 - fy) + bot * fy;
                                *dst = ((sum + 2048) >> 12) as u16;
                                s += 1.0;
                            }
                        } else {
                            for (&rw, dst) in ref_slice.iter().zip(dist_slice.iter_mut()) {
                                let xi = (ax + sx * s) as u32;
                                let yi = (ay + sy * s) as u32;
                                let nx = ((xi + 128) >> 8) as usize;
                                let ny = ((yi + 128) >> 8) as usize;
                                *dst = (16 * (rw ^ words[ny * grid_w + nx]).count_ones()) as u16;
                                s += 1.0;
                            }
                        }
                    }
                    continue;
                }
                for x in xa..xb {
                    let s = (x - cell_x0) as f32;
                    let (px, py) = (a[0] + step_xy[0] * s, a[1] + step_xy[1] * s);
                    let at = row_off + x;
                    let allowed = gated_mask.is_none_or(|base| ray_valid[base + at] != 0);
                    let inside = allowed && px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y;
                    w.seen[at] = u8::from(inside);
                    w.distances[at] = if inside {
                        word_cost_u32(
                            ref_words[at],
                            words,
                            (grid_w, grid_h),
                            (px * scale_factor, py * scale_factor),
                            blend,
                        )
                    } else {
                        unseen
                    };
                }
            }
        }
    }
}

/// `image` (tight, `width x height`) bilinearly upsampled twice into `out`
/// (tight, `2 width x 2 height`): sample `(i/2, j/2)` at `(i, j)`.
fn upsample2_into(image: &[u8], width: usize, height: usize, out: &mut Vec<u8>) {
    out.clear();
    for j in 0..2 * height {
        for i in 0..2 * width {
            out.push(sample_raw(
                image,
                width,
                (width, height),
                i as f32 * 0.5,
                j as f32 * 0.5,
            ));
        }
    }
}

/// One list slot of the best-cost merge (see `view_cost`): `best` takes the
/// smaller of itself and `carry`, `carry` keeps the larger.
#[cfg_attr(
    any(feature = "simd", feature = "x86", feature = "neon"),
    allow(dead_code)
)]
fn merge_slot_scalar(carry: &mut [i16], best: &mut [i16]) {
    for (b, c) in best.iter_mut().zip(carry.iter_mut()) {
        let low = (*c).min(*b);
        *c = (*c).max(*b);
        *b = low;
    }
}

/// The merge on the vector kernels when the build has them.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
use crate::vector::merge_slot;
/// The merge (see [`merge_slot_scalar`]).
#[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
use merge_slot_scalar as merge_slot;

/// The census cost of plane family `family`: the fronto-parallel family (0)
/// takes `census_cost`, the others `slanted_cost` (or `census_cost`).
fn family_cost(config: &PlaneSweepConfig, family: usize) -> CensusCost {
    match family {
        0 => config.census_cost,
        _ => config.slanted_cost.unwrap_or(config.census_cost),
    }
}

/// Whether some family takes census words. Then every family's cost is in
/// 1/16 of a census bit, so the warp costs are scaled to match.
/// Test switch: the plain word costs on a Zbb core (an atomic, not a thread
/// local, so sweep workers on other threads see it; the outputs are equal
/// either way, so concurrent tests are unaffected).
#[cfg(all(test, feature = "rvv", target_arch = "riscv64"))]
pub(crate) static ZBB_OFF: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[inline(always)]
fn zbb_off() -> bool {
    #[cfg(test)]
    return ZBB_OFF.load(core::sync::atomic::Ordering::Relaxed);
    #[cfg(not(test))]
    false
}

fn census_words_used(config: &PlaneSweepConfig) -> bool {
    config.census_cost != CensusCost::Warp
        || config.slanted_cost.is_some_and(|m| m != CensusCost::Warp)
}

/// The unit normals of the plane families of a sweep, in the reference
/// camera's frame: fronto-parallel first, then each direction and its
/// opposite. Returns the normals and their count.
fn family_normals(
    config: &PlaneSweepConfig,
    reference_from_camera: Se3Transform,
) -> ([[f64; 3]; FAMILY_SLOTS], usize) {
    let mut out = [[0.0, 0.0, 1.0]; FAMILY_SLOTS];
    let mut count = 1;
    let m = &reference_from_camera.rotation.m;
    for dir in config.directions.iter().flatten() {
        let norm = dir.iter().map(|v| v * v).sum::<f64>().sqrt();
        let world = dir.map(|v| v / norm);
        // The reference frame's direction in the camera frame: `R^T n`.
        let n = [0, 1, 2].map(|i| m[0][i] * world[0] + m[1][i] * world[1] + m[2][i] * world[2]);
        out[count] = n;
        if !config.opposite {
            count += 1;
            continue;
        }
        out[count + 1] = n.map(|v| -v);
        count += 2;
    }
    (out, count)
}

/// The bilinear sample of `image` at `(x, y)` (inside the image) with
/// 8-bit weights, rounded.
#[inline]
pub(super) fn sample_fixed(image: BorrowedLuma<'_>, x: f32, y: f32) -> u8 {
    sample_raw(
        image.data(),
        image.stride(),
        (image.width(), image.height()),
        x,
        y,
    )
}

/// [`sample_fixed`] on the image's raw rows: `data` with `stride` bytes per
/// row, `size` = `(width, height)`.
#[inline(always)]
pub(crate) fn sample_raw(
    data: &[u8],
    stride: usize,
    (width, height): (usize, usize),
    x: f32,
    y: f32,
) -> u8 {
    let (xi, yi) = ((x * 256.0) as u32, (y * 256.0) as u32);
    let (mut x0, mut fx) = ((xi >> 8) as usize, xi & 255);
    let (mut y0, mut fy) = ((yi >> 8) as usize, yi & 255);
    // The last column or row: sample from the one before at weight 1.
    if x0 + 1 >= width {
        x0 = width - 2;
        fx = 256;
    }
    if y0 + 1 >= height {
        y0 = height - 2;
        fy = 256;
    }
    bilinear(data, stride, x0, y0, fx, fy)
}

/// [`sample_raw`] at a position in 1/256 pixel (`x256`, `y256`) at least a
/// pixel inside the last column and row, with no clamp.
#[inline(always)]
pub(crate) fn sample_interior(data: &[u8], stride: usize, x256: f32, y256: f32) -> u8 {
    // Below 2^31, so the signed conversion truncates as the unsigned one.
    let (xi, yi) = (x256 as i32 as u32, y256 as i32 as u32);
    let at = (yi >> 8) as usize * stride + (xi >> 8) as usize;
    let (fx, fy) = ((xi & 255) as i32, (yi & 255) as i32);
    // One bounds check for the four pixels.
    let quad = &data[at..at + stride + 2];
    let (p00, p01) = (i32::from(quad[0]), i32::from(quad[1]));
    let (p10, p11) = (i32::from(quad[stride]), i32::from(quad[stride + 1]));
    // `bilinear`'s sums, rearranged: p0 (256 - f) + p1 f = 256 p0 + f (p1 - p0).
    let top = (p00 << 8) + fx * (p01 - p00);
    let bottom = (p10 << 8) + fx * (p11 - p10);
    (((top << 8) + fy * (bottom - top) + (1 << 15)) >> 16) as u8
}

/// The bilinear sample at `(x0, y0)` plus the 8-bit fractions `fx`, `fy`
/// (256: the far pixel).
#[inline(always)]
fn bilinear(data: &[u8], stride: usize, x0: usize, y0: usize, fx: u32, fy: u32) -> u8 {
    let at = y0 * stride + x0;
    let top = u32::from(data[at]) * (256 - fx) + u32::from(data[at + 1]) * fx;
    let bottom = u32::from(data[at + stride]) * (256 - fx) + u32::from(data[at + stride + 1]) * fx;
    ((top * (256 - fy) + bottom * fy + (1 << 15)) >> 16) as u8
}

/// The image halved `halvings` times (1 or 2), into `out` (`tmp` holds the
/// first halving when there are two). Returns its size.
fn halve(
    image: BorrowedLuma<'_>,
    halvings: usize,
    tmp: &mut Vec<u8>,
    out: &mut Vec<u8>,
) -> EidosResult<(usize, usize)> {
    if !matches!(halvings, 1 | 2) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "coarse-to-fine sweep takes 1 or 2 halvings",
        });
    }
    downsample_halvings(image, halvings, tmp, out)
}

/// `pose * point`.
#[inline]
pub(crate) fn transform_lanes(pose: &Se3Transform, point: Point3) -> Point3 {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let t = &pose.translation;
        crate::rigid_neon::rigid(&pose.rotation.m, [t.x, t.y, t.z], point)
    }
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    {
        transform(pose, point)
    }
}

/// Bitmask of plane indices `lo..=hi` (`lo <= hi < 128`).
#[inline(always)]
fn plane_range_mask(lo: usize, hi: usize) -> u128 {
    let count = hi - lo + 1;
    if count >= 128 {
        !0u128
    } else {
        ((1u128 << count) - 1) << lo
    }
}

/// Fast `f32` rigid transform matching [`transform`] to `f32` precision.
#[derive(Clone, Copy, Debug)]
pub(super) struct PoseF32 {
    r: [[f32; 3]; 3],
    t: [f32; 3],
}

impl PoseF32 {
    pub(super) const IDENTITY: Self = Self {
        r: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        t: [0.0; 3],
    };

    #[inline]
    pub(super) fn from_se3(pose: &Se3Transform) -> Self {
        let m = &pose.rotation.m;
        let t = &pose.translation;
        Self {
            r: [
                [m[0][0] as f32, m[0][1] as f32, m[0][2] as f32],
                [m[1][0] as f32, m[1][1] as f32, m[1][2] as f32],
                [m[2][0] as f32, m[2][1] as f32, m[2][2] as f32],
            ],
            t: [t.x as f32, t.y as f32, t.z as f32],
        }
    }

    #[inline(always)]
    pub(super) fn apply(&self, x: f32, y: f32, z: f32) -> [f32; 3] {
        [
            self.r[0][0] * x + self.r[0][1] * y + self.r[0][2] * z + self.t[0],
            self.r[1][0] * x + self.r[1][1] * y + self.r[1][2] * z + self.t[1],
            self.r[2][0] * x + self.r[2][1] * y + self.r[2][2] * z + self.t[2],
        ]
    }
}

/// Fast `f32` pinhole (Brown-Conrady) / equidistant fisheye (Kannala-Brandt)
/// projection, within `< 0.001 px` of `project_camera_point_checked`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FastProject {
    fisheye: bool,
    has_distortion: bool,
    has_rational: bool,
    fx: f32,
    fy: f32,
    cx: f32,
    cy: f32,
    skew: f32,
    k1: f32,
    k2: f32,
    k3: f32,
    k4: f32,
    k5: f32,
    k6: f32,
    p1: f32,
    p2: f32,
}

impl FastProject {
    #[inline]
    pub(crate) fn new(cal: &CameraCalibration) -> Self {
        let (i, d) = (cal.intrinsics, cal.distortion);
        let has_rational = d.k4 != 0.0 || d.k5 != 0.0 || d.k6 != 0.0;
        let has_distortion =
            has_rational || d.k1 != 0.0 || d.k2 != 0.0 || d.k3 != 0.0 || d.p1 != 0.0 || d.p2 != 0.0;
        Self {
            fisheye: matches!(cal.lens_model, LensModel::Fisheye),
            has_distortion,
            has_rational,
            fx: i.fx as f32,
            fy: i.fy as f32,
            cx: i.cx as f32,
            cy: i.cy as f32,
            skew: i.skew as f32,
            k1: d.k1 as f32,
            k2: d.k2 as f32,
            k3: d.k3 as f32,
            k4: d.k4 as f32,
            k5: d.k5 as f32,
            k6: d.k6 as f32,
            p1: d.p1 as f32,
            p2: d.p2 as f32,
        }
    }

    #[inline(always)]
    pub(crate) fn project_checked(&self, px: f32, py: f32, pz: f32) -> Option<[f32; 2]> {
        if pz <= 1e-9 || !pz.is_finite() {
            return None;
        }
        let uv = self.project(px, py, pz);
        (uv[0].is_finite() && uv[1].is_finite()).then_some(uv)
    }

    #[inline(always)]
    pub(crate) fn project(&self, px: f32, py: f32, pz: f32) -> [f32; 2] {
        let inv_z = 1.0 / pz;
        let x = px * inv_z;
        let y = py * inv_z;
        let (xs, ys) = if self.fisheye {
            let r2 = x * x + y * y;
            let r = r2.sqrt();
            let scale = if r.is_finite() && r > 1e-6 {
                let theta = atan_f32(r);
                let t2 = theta * theta;
                let t4 = t2 * t2;
                let t6 = t4 * t2;
                let t8 = t4 * t4;
                let theta_d =
                    theta * (1.0 + self.k1 * t2 + self.k2 * t4 + self.k3 * t6 + self.k4 * t8);
                theta_d / r
            } else {
                1.0
            };
            (x * scale, y * scale)
        } else if !self.has_distortion {
            (x, y)
        } else {
            let r2 = x * x + y * y;
            let r4 = r2 * r2;
            let r6 = r4 * r2;
            let num = 1.0 + self.k1 * r2 + self.k2 * r4 + self.k3 * r6;
            let radial = if self.has_rational {
                let den = 1.0 + self.k4 * r2 + self.k5 * r4 + self.k6 * r6;
                if den.abs() > 1e-12 { num / den } else { num }
            } else {
                num
            };
            let xy2 = 2.0 * x * y;
            (
                x * radial + self.p1 * xy2 + self.p2 * (r2 + 2.0 * x * x),
                y * radial + self.p1 * (r2 + 2.0 * y * y) + self.p2 * xy2,
            )
        };
        [
            self.fx * xs + self.skew * ys + self.cx,
            self.fy * ys + self.cy,
        ]
    }
}

#[inline(always)]
fn atan_f32(x: f32) -> f32 {
    const TAN_PI_8: f32 = 0.414_213_56;
    const TAN_3PI_8: f32 = 2.414_213_6;
    if x > TAN_3PI_8 {
        core::f32::consts::FRAC_PI_2 - atan_reduced(1.0 / x)
    } else if x > TAN_PI_8 {
        core::f32::consts::FRAC_PI_4 + atan_reduced((x - 1.0) / (x + 1.0))
    } else {
        atan_reduced(x)
    }
}

#[inline(always)]
fn atan_reduced(x: f32) -> f32 {
    let z = x * x;
    let poly = ((8.053_744_5e-2 * z - 1.387_768_6e-1) * z + 1.997_771_1e-1) * z - 3.333_295e-1;
    x + x * z * poly
}

/// `R p + t` for one point.
pub(crate) fn transform(pose: &Se3Transform, point: Point3) -> Point3 {
    let m = &pose.rotation.m;
    let t = &pose.translation;
    Point3 {
        x: m[0][0] * point.x + m[0][1] * point.y + m[0][2] * point.z + t.x,
        y: m[1][0] * point.x + m[1][1] * point.y + m[1][2] * point.z + t.y,
        z: m[2][0] * point.x + m[2][1] * point.y + m[2][2] * point.z + t.z,
    }
}

/// The winning label of one pixel's aggregated costs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Labels {
    /// The label of least cost (the first of equal ones).
    pub(crate) best: usize,
    /// `best` refined by the parabola through it and its neighbours.
    pub(crate) position: f64,
    /// `(S2 - S1) / S2`, `S1` the least cost and `S2` the least cost more
    /// than one label away, both with `offset` added.
    pub(crate) margin: f32,
}

/// The winner of `costs` (offset-form sums; `offset` makes them the plain
/// sums), `None` for fewer than three labels.
pub(crate) fn pick_labels(costs: &[i16], offset: i32) -> Option<Labels> {
    if costs.len() < 3 {
        return None;
    }
    let mut best = 0;
    let mut best_cost = costs[0];
    for (d, &c) in costs.iter().enumerate().skip(1) {
        if c < best_cost {
            best_cost = c;
            best = d;
        }
    }
    let s1 = i32::from(best_cost) + offset;
    let left_end = best.saturating_sub(1);
    let right_start = (best + 2).min(costs.len());
    let mut s2_raw = i16::MAX;
    for &c in &costs[..left_end] {
        s2_raw = s2_raw.min(c);
    }
    for &c in &costs[right_start..] {
        s2_raw = s2_raw.min(c);
    }
    let s2 = if left_end > 0 || right_start < costs.len() {
        i32::from(s2_raw) + offset
    } else {
        s1
    };
    let margin = if s2 > 0 {
        ((s2 - s1).max(0) as f32 / s2 as f32).min(1.0)
    } else {
        0.0
    };
    let mut position = best as f64;
    if best > 0 && best + 1 < costs.len() {
        let (a, b, c) = (
            f64::from(costs[best - 1]),
            f64::from(costs[best]),
            f64::from(costs[best + 1]),
        );
        let denom = a + c - 2.0 * b;
        if denom > 0.0 {
            position += (a - c) / (2.0 * denom);
        }
    }
    Some(Labels {
        best,
        position,
        margin,
    })
}

/// `best` refined by the parabola through the raw costs around it, when
/// they bracket it (neither neighbour lower).
fn refine_raw(raw: &[u8], best: usize) -> Option<f64> {
    if best == 0 || best + 1 >= raw.len() {
        return None;
    }
    let (a, b, c) = (
        f64::from(raw[best - 1]),
        f64::from(raw[best]),
        f64::from(raw[best + 1]),
    );
    let denom = a + c - 2.0 * b;
    (a >= b && c >= b && denom > 0.0).then(|| best as f64 + (a - c) / (2.0 * denom))
}

#[cfg(test)]
mod tests {
    use super::{PlaneSweep, PlaneSweepConfig, sample_interior, sample_raw};
    use crate::depth_map::DepthMap;

    #[test]
    fn speckle_filter_removes_isolated_outlier_islands_and_keeps_surfaces() {
        let mut sweep = PlaneSweep::new(PlaneSweepConfig::default());
        let mut map = DepthMap::new();
        let (w, h) = (16, 16);
        map.reset(w, h);
        // Large 10x10 valid wall at 2.0 m (100 pixels -> kept).
        for y in 0..10 {
            for x in 0..10 {
                let idx = y * w + x;
                map.depth[idx] = 2.0 + 0.01 * x as f32;
                map.confidence[idx] = 0.5;
                map.views[idx] = 2;
            }
        }
        // Small 2x2 outlier speckle at 0.7 m embedded in the wall (4 pixels -> cleared).
        for y in 3..5 {
            for x in 3..5 {
                let idx = y * w + x;
                map.depth[idx] = 0.7;
                map.confidence[idx] = 0.4;
                map.views[idx] = 2;
            }
        }
        // Isolated 3-pixel island in the corner at 3.5 m (cleared).
        for x in 12..15 {
            let idx = 14 * w + x;
            map.depth[idx] = 3.5;
            map.confidence[idx] = 0.6;
            map.views[idx] = 2;
        }
        let removed = sweep.filter_speckles(&mut map, 10, 0.05);
        assert_eq!(removed, 7);
        assert_eq!(map.depth[3 * w + 3], 0.0);
        assert_eq!(map.views[3 * w + 3], 0);
        assert_eq!(map.depth[14 * w + 13], 0.0);
        assert!(map.depth[0] > 1.9);
        assert_eq!(map.valid_count(), 96);
    }

    #[test]
    fn interior_sampling_matches_the_clamped_one() {
        let (width, height, stride) = (23, 17, 29);
        let mut seed = 0x2545_f491_u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let data: Vec<u8> = (0..stride * height).map(|_| next() as u8).collect();
        for _ in 0..20_000 {
            let x = (next() % 1_000_000) as f32 / 1_000_000.0 * (width - 1) as f32;
            let y = (next() % 1_000_000) as f32 / 1_000_000.0 * (height - 1) as f32;
            if x >= (width - 1) as f32 || y >= (height - 1) as f32 {
                continue;
            }
            assert_eq!(
                sample_interior(&data, stride, x * 256.0, y * 256.0),
                sample_raw(&data, stride, (width, height), x, y),
                "at ({x}, {y})"
            );
        }
    }
}

/// The set-up a sweep on another backend (the GPU sweep of `eidos-daedalus`)
/// shares with [`PlaneSweep`], so both search the same planes from the same
/// rays: the pixel rays, the plane families, the coarse pass's settings and
/// images, and the warp grid's nodes.
pub mod plan {
    use super::*;

    /// The undistorted normalized ray (`x/z`, `y/z`) of every pixel of
    /// `calibration` at `width x height`, row-major, `NaN` where the lens has
    /// no inverse (the rays the sweep warps and picks with).
    pub fn rays(calibration: &CameraCalibration, width: usize, height: usize) -> Vec<[f64; 2]> {
        let mut rays = Rays::default();
        rays.update(calibration, width, height);
        rays.rays
    }

    /// The plane families' normals in the reference camera's frame, the
    /// fronto-parallel one first, and their count.
    pub fn family_normals(
        config: &PlaneSweepConfig,
        reference_from_camera: Se3Transform,
    ) -> ([[f64; 3]; FAMILY_SLOTS], usize) {
        super::family_normals(config, reference_from_camera)
    }

    /// The most plane families a sweep has.
    pub const MAX_FAMILIES: usize = FAMILY_SLOTS;

    /// Side of the tiles a coarse-to-fine sweep bands its planes over.
    pub const BAND_TILE: usize = TILE;

    /// The coarse pass of a coarse-to-fine sweep: its settings (the planes
    /// of `coarse`, half the sweep's when 0).
    pub fn coarse_config(config: &PlaneSweepConfig, coarse: CoarseToFine) -> PlaneSweepConfig {
        PlaneSweepConfig {
            planes: if coarse.planes == 0 {
                (config.planes / 2).max(3)
            } else {
                coarse.planes
            },
            speckle_max_size: 0,
            ..*config
        }
    }

    /// `image` halved `halvings` times (1 or 2) into `out` (tight), as the
    /// coarse pass halves its views; returns the size.
    pub fn halve_into(
        image: BorrowedLuma<'_>,
        halvings: usize,
        tmp: &mut Vec<u8>,
        out: &mut Vec<u8>,
    ) -> EidosResult<(usize, usize)> {
        halve(image, halvings, tmp, out)
    }

    /// The warp grid's nodes along an axis of `len` pixels at `step`: every
    /// `step`-th pixel and the last one (at least two nodes).
    pub fn grid_nodes(len: usize, step: usize) -> Vec<usize> {
        let mut axis = Axis::default();
        axis.build(len, step);
        axis.nodes
    }

    /// The scale of the box-summed census distances to the 0..255 cost of a
    /// sweep of `config` with warped census (`Warp` costs): the box sum `s`
    /// costs `(s * 255 + max / 2) / max` when `max` (the largest sum) exceeds
    /// 255, else `s`. Returns `max`.
    pub fn warp_cost_max(config: &PlaneSweepConfig) -> u32 {
        let bits = census_bits(config.census_radius);
        let side = 2 * config.cost_radius as u32 + 1;
        bits * side * side
    }
}

#[cfg(all(test, feature = "rayon"))]
mod rayon_tests {
    use super::*;
    use eidos_calibration::{
        CameraIntrinsics, DistortionCoefficients, LensModel, Translation3, se3_identity,
    };

    #[test]
    fn rayon_plane_sweep_blend_matches_serial_bit_for_bit() {
        let (w, h) = (160usize, 100usize);
        let focal = 140.0;
        let cal = CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: focal,
                fy: focal,
                cx: w as f64 * 0.5,
                cy: h as f64 * 0.5,
                skew: 0.0,
            },
            distortion: DistortionCoefficients::default(),
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        };
        let make_img = |shift: f64| -> Vec<u8> {
            let mut buf = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    let fx = x as f64 + shift;
                    let fy = y as f64;
                    let c = (((fx / 12.0).floor() as i32) ^ ((fy / 12.0).floor() as i32)) & 1;
                    let v = if c == 0 { 190.0 } else { 55.0 }
                        + 30.0 * (fx * 0.21).sin() * (fy * 0.17).cos();
                    buf[y * w + x] = v.clamp(0.0, 255.0) as u8;
                }
            }
            buf
        };
        let z_true = 1.6;
        let dx1 = 0.12;
        let dx2 = -0.10;
        let ref_buf = make_img(0.0);
        let nb1_buf = make_img(focal * dx1 / z_true);
        let nb2_buf = make_img(focal * dx2 / z_true);
        let pose_at = |tx: f64| Se3Transform {
            rotation: se3_identity().rotation,
            translation: Translation3 {
                x: tx,
                y: 0.0,
                z: 0.0,
            },
        };
        let cfg = PlaneSweepConfig {
            min_depth: 0.4,
            max_depth: 6.0,
            planes: 32,
            min_views: 1,
            best_views: 2,
            paths: Some(SgmPaths::Four),
            grid_step: 8,
            plane_step: 4,
            census_cost: CensusCost::Blend,
            ..PlaneSweepConfig::default()
        };

        let run = |threads: usize| {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .expect("pool")
                .install(|| {
                    let mut sweep = PlaneSweep::new(cfg);
                    let mut out = DepthMap::default();
                    let r = SweepView::new(
                        BorrowedLuma::tight_grey(&ref_buf, w, h).unwrap(),
                        pose_at(0.0),
                    );
                    let n1 = SweepView::new(
                        BorrowedLuma::tight_grey(&nb1_buf, w, h).unwrap(),
                        pose_at(dx1),
                    );
                    let n2 = SweepView::new(
                        BorrowedLuma::tight_grey(&nb2_buf, w, h).unwrap(),
                        pose_at(dx2),
                    );
                    let report = sweep.compute(&cal, r, &[n1, n2], &mut out).expect("sweep");
                    assert!(report.valid > 1000);
                    (out.depth, out.confidence)
                })
        };

        let (d1, c1) = run(1);
        let (d4, c4) = run(4);
        assert_eq!(d1.len(), d4.len());
        for i in 0..d1.len() {
            assert_eq!(d1[i].to_bits(), d4[i].to_bits(), "depth mismatch at {i}");
            assert_eq!(
                c1[i].to_bits(),
                c4[i].to_bits(),
                "confidence mismatch at {i}"
            );
        }
    }

    #[test]
    fn rayon_plane_sweep_warp_matches_serial_bit_for_bit() {
        let (w, h) = (96usize, 64usize);
        let focal = 80.0;
        let cal = CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: focal,
                fy: focal,
                cx: w as f64 * 0.5,
                cy: h as f64 * 0.5,
                skew: 0.0,
            },
            distortion: DistortionCoefficients::default(),
            undistort_iters: 1,
            lens_model: LensModel::Pinhole,
        };
        let make_img = |shift: f64| -> Vec<u8> {
            let mut buf = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    let fx = x as f64 - shift;
                    let fy = y as f64;
                    let v = 128.0
                        + 45.0 * (fx * 0.31).sin()
                        + 40.0 * (fy * 0.37).cos()
                        + 30.0 * (fx * 0.21).sin() * (fy * 0.17).cos();
                    buf[y * w + x] = v.clamp(0.0, 255.0) as u8;
                }
            }
            buf
        };
        let z_true = 1.6;
        let dx1 = 0.12;
        let dx2 = -0.10;
        let ref_buf = make_img(0.0);
        let nb1_buf = make_img(focal * dx1 / z_true);
        let nb2_buf = make_img(focal * dx2 / z_true);
        let pose_at = |tx: f64| Se3Transform {
            rotation: se3_identity().rotation,
            translation: Translation3 {
                x: tx,
                y: 0.0,
                z: 0.0,
            },
        };
        let mut dirs = [None; MAX_SWEEP_DIRECTIONS];
        dirs[0] = Some([0.0, 1.0, 0.0]);
        let cfg = PlaneSweepConfig {
            min_depth: 0.4,
            max_depth: 6.0,
            planes: 32,
            min_views: 1,
            best_views: 2,
            paths: Some(SgmPaths::Eight),
            grid_step: 4,
            plane_step: 2,
            census_cost: CensusCost::Warp,
            directions: dirs,
            slanted_min_offset: Some(0.08),
            min_perp_baseline_m: 0.05,
            ..PlaneSweepConfig::default()
        };

        let run = |threads: usize| {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .expect("pool")
                .install(|| {
                    let mut sweep = PlaneSweep::new(cfg);
                    let mut out = DepthMap::default();
                    let r = SweepView::new(
                        BorrowedLuma::tight_grey(&ref_buf, w, h).unwrap(),
                        pose_at(0.0),
                    );
                    let n1 = SweepView::new(
                        BorrowedLuma::tight_grey(&nb1_buf, w, h).unwrap(),
                        pose_at(dx1),
                    );
                    let n2 = SweepView::new(
                        BorrowedLuma::tight_grey(&nb2_buf, w, h).unwrap(),
                        pose_at(dx2),
                    );
                    let report = sweep.compute(&cal, r, &[n1, n2], &mut out).expect("sweep");
                    assert!(report.valid > 500);
                    (out.depth, out.confidence)
                })
        };

        let (d1, c1) = run(1);
        let (d4, c4) = run(4);
        assert_eq!(d1.len(), d4.len());
        for i in 0..d1.len() {
            assert_eq!(d1[i].to_bits(), d4[i].to_bits(), "depth mismatch at {i}");
            assert_eq!(
                c1[i].to_bits(),
                c4[i].to_bits(),
                "confidence mismatch at {i}"
            );
        }
    }
}
