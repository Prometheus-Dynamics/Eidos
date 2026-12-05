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
    FastScale, MAX_CENSUS_RADIUS, PAD_GUARD, box_merge_seen, box_span_sums, census_bits,
    census_bytes, census_distances, census_planes, census_planes_rows, census_words, pad_into,
};
use crate::depth_map::{DepthMap, Rays};
use crate::image::downsample_halvings;
use crate::sgm::{BandRows, Bands, SgmPaths, aggregate_band_rows};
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
}

impl SweepView<'_> {
    #[inline]
    pub fn as_borrowed(&self) -> SweepView<'_> {
        SweepView {
            image: self.image.as_borrowed(),
            reference_from_camera: self.reference_from_camera,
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
            speckle_max_size: 0,
            speckle_rel_diff: 0.05,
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
        Ok(())
    }

    /// The inverse depth of plane `index` (`index` may be fractional):
    /// plane 0 is the farthest.
    pub fn inverse_depth(&self, index: f64) -> f64 {
        let far = 1.0 / self.max_depth;
        let near = 1.0 / self.min_depth;
        far + (near - far) * index / (self.planes - 1) as f64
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
    /// The coarse sweep's size, and the reference's then the neighbours'
    /// poses.
    coarse_size: (usize, usize),
    coarse_poses: Vec<Se3Transform>,
    coarse_begun: bool,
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
    /// The progress of the sweep begun by `begin`.
    run: Run,
    /// The CPU time of each stage of the sweep begun last (see
    /// [`PlaneSweep::stage_ms`]).
    #[cfg(feature = "std")]
    clock: StageClock,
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
        if neighbours
            .iter()
            .any(|n| n.image.width() != width || n.image.height() != height)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep views differ in size",
            });
        }
        let pixels = width * height;
        pixels
            .checked_mul(config.planes)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "plane sweep cost volume overflows",
            })?;

        self.evaluated = 0;
        // The rays are made a few rows a unit (`Stage::Rays`) before any use.
        self.rays.begin(calibration, width, height);
        self.xs.build(width, config.grid_step);
        self.ys.build(height, config.grid_step);
        // Neighbour-from-reference transforms.
        self.relative.clear();
        self.relative.extend(neighbours.iter().map(|n| {
            se3_compose(
                se3_inverse(n.reference_from_camera),
                reference.reference_from_camera,
            )
        }));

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
        if words {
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
        // The warp's reference census is taken when the words are not: its
        // census reads the padded reference, which the words overwrite.
        if warp_planes && words {
            census_planes(&self.padded, width, height, radius, &mut self.ref_planes);
        }
        if words {
            self.nb_words.clear();
            for n in neighbours {
                n.image.copy_tight_into(&mut self.warped);
                if upsampled {
                    upsample2_into(&self.warped, width, height, &mut self.up_grey);
                    pad_into(
                        &self.up_grey,
                        2 * width,
                        2 * height,
                        2 * radius,
                        &mut self.padded,
                    );
                    census_words(
                        &self.padded,
                        2 * width,
                        2 * height,
                        2 * radius,
                        radius,
                        2,
                        &mut self.word_tmp,
                    );
                } else {
                    pad_into(&self.warped, width, height, radius, &mut self.padded);
                    census_words(
                        &self.padded,
                        width,
                        height,
                        radius,
                        radius,
                        1,
                        &mut self.word_tmp,
                    );
                }
                self.nb_words.extend_from_slice(&self.word_tmp);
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
            for (n, grey) in neighbours.iter().zip(&mut self.coarse_grey[1..]) {
                halve(
                    n.image.as_borrowed(),
                    c.halvings,
                    &mut self.coarse_tmp,
                    grey,
                )?;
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
                    units -= 1;
                    // The family's set-up in units of rows: its inverse-depth
                    // dots (phase 0), its plane ranges (1: the coarse band's
                    // tiles, 2: the tiles' ranges, 3: each pixel's window),
                    // the window offsets (4), then the planar buffers (5).
                    let pixels = width * height;
                    let rows_end = (self.run.pro_row + PLANE_ROWS).min(height);
                    let rows = self.run.pro_row..rows_end;
                    let phase = self.run.pro_phase;
                    match phase {
                        0 => {
                            let normal = self.run.families[self.run.family];
                            if rows.start == 0 {
                                self.dots.clear();
                                self.dots.resize(pixels, 0.0);
                            }
                            if self.run.family == 0 {
                                self.dots[rows.start * width..rows.end * width].fill(1.0);
                            } else {
                                for i in rows.start * width..rows.end * width {
                                    let r = self.rays.rays[i];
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
                            self.planar.clear();
                            self.planar.resize(self.band_total, UNSEEN_COST);
                            self.lower.clear();
                            self.lower.resize(self.run.views * grid_len, [f32::NAN; 2]);
                            self.upper.clear();
                            self.upper.resize(self.run.views * grid_len, [f32::NAN; 2]);
                            self.run.lower_plane = 0;
                            self.run.upper_plane = usize::MAX;
                            self.run.plane = 0;
                            self.run.pro_phase = 0;
                            self.run.pro_row = 0;
                            self.run.stage = Stage::Planes;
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
                            let height = image.height();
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
                                self.view_census_rows(image.width(), height, &config, rows);
                                self.run.census_row = end;
                            } else {
                                units -= 1;
                                self.view_merge(image.width(), height, &config, k);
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
                    let y_end = self
                        .run
                        .row
                        .saturating_add(take.saturating_mul(PICK_ROWS))
                        .min(height);
                    for i in self.run.row * width..y_end * width {
                        let dot = self.dots[i];
                        if !(dot > 0.0 && self.rays.rays[i][0].is_finite()) {
                            continue;
                        }
                        let base = self.pix_base[i];
                        let len = usize::from(self.pix_len[i]);
                        let o = self.pix_off[i];
                        let costs = &self.sums[o..o + len];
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
                        let raw = &self.volume[o..o + len];
                        let position = refine_raw(raw, best).unwrap_or(position);
                        let rho = config.inverse_depth(f64::from(base) + position) * dot;
                        if !(rho.is_finite() && rho > 0.0) {
                            continue;
                        }
                        let score = match config.combine {
                            FamilyCombine::Cost => f64::from(costs[best]),
                            FamilyCombine::Margin => -f64::from(margin),
                        };
                        let cand = &mut self.candidates[i];
                        if score < cand.score {
                            *cand = Candidate {
                                score,
                                z: 1.0 / rho,
                                margin,
                            };
                        }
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
                    let y_end = self
                        .run
                        .row
                        .saturating_add(take.saturating_mul(OUTPUT_ROWS))
                        .min(height);
                    let proj = FastProject::new(calibration);
                    let mut rel_f32 = [PoseF32::IDENTITY; MAX_SWEEP_VIEWS];
                    for (dst, pose) in rel_f32.iter_mut().zip(relative.iter()) {
                        *dst = PoseF32::from_se3(pose);
                    }
                    let nviews = relative.len();
                    let max_x = (width - 1) as f32;
                    let max_y = (height - 1) as f32;
                    let min_views = config.min_views.max(1);
                    const BORDER_EPS: f32 = 0.05;
                    for i in self.run.row * width..y_end * width {
                        let cand = self.candidates[i];
                        if cand.score == f64::INFINITY {
                            continue;
                        }
                        let ray = self.rays.rays[i];
                        let z = cand.z;
                        let (px32, py32, pz32) =
                            ((ray[0] * z) as f32, (ray[1] * z) as f32, z as f32);
                        let mut seen = 0usize;
                        for v in 0..nviews {
                            let [cx, cy, cz] = rel_f32[v].apply(px32, py32, pz32);
                            if cz > 1e-4 {
                                let [u, vv] = proj.project(cx, cy, cz);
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
                            if project_camera_point_checked(p, calibration).is_some_and(|px| {
                                px.u >= 0.0
                                    && px.v >= 0.0
                                    && px.u <= (width - 1) as f64
                                    && px.v <= (height - 1) as f64
                            }) {
                                seen += 1;
                            }
                        }
                        if seen < min_views {
                            continue;
                        }
                        out.depth[i] = z as f32;
                        out.confidence[i] = cand.margin;
                        out.views[i] = seen as u8;
                        self.run.valid += 1;
                    }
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
            .map(|(grey, &pose)| {
                Ok(SweepView {
                    image: BorrowedLuma::tight_grey(grey, cw, ch)?,
                    reference_from_camera: pose,
                })
            })
            .collect::<EidosResult<Vec<_>>>()?;
        if !run.coarse_begun {
            let reference = SweepView {
                image: BorrowedLuma::tight_grey(&coarse_grey[0], cw, ch)?,
                reference_from_camera: run.coarse_poses[0],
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
        let inverse_offset = config.inverse_depth(plane as f64);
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
        let proj = FastProject::new(calibration);
        let mut rel_f32 = [PoseF32::IDENTITY; MAX_SWEEP_VIEWS];
        for (dst, pose) in rel_f32.iter_mut().zip(relative.iter()) {
            *dst = PoseF32::from_se3(pose);
        }
        let nviews = relative.len();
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
                            let uv = proj.project(cx, cy, cz);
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
                            project_camera_point_checked(
                                transform(&relative[v], point),
                                calibration,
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
            if self.band.is_some() {
                self.tile_lo.fill(planes);
                self.tile_hi.fill(0);
                if use_mask {
                    self.tile_mask.fill(0);
                }
                self.tile_rays.clear();
                self.tile_rays.resize(tiles, false);
            }
        }
        if let Some(band) = self.band {
            let (cw, ch) = (self.coarse_out.width(), self.coarse_out.height());
            let (far, near) = (1.0 / config.max_depth, 1.0 / config.min_depth);
            let scale = (planes - 1) as f64 / (near - far);
            let last = planes - 1;
            for y in rows {
                let cy = (y * ch / height) * cw;
                let ty = (y / TILE) * tiles_x;
                for x in 0..width {
                    let i = y * width + x;
                    let dot = self.dots[i];
                    if !(dot > 0.0 && self.rays.rays[i][0].is_finite()) {
                        continue;
                    }
                    let t = ty + x / TILE;
                    self.tile_rays[t] = true;
                    let z = f64::from(self.coarse_out.depth[cy + x * cw / width]);
                    if z.is_nan() || z <= 0.0 {
                        continue;
                    }
                    let pos = (1.0 / (z * dot) - far) * scale;
                    if !pos.is_finite() {
                        continue;
                    }
                    let center = pos.round().clamp(0.0, last as f64) as usize;
                    let lo = center.saturating_sub(band);
                    let hi = (center + band).min(last);
                    self.tile_lo[t] = self.tile_lo[t].min(lo);
                    self.tile_hi[t] = self.tile_hi[t].max(hi);
                    if use_mask {
                        self.tile_mask[t] |= plane_range_mask(lo, hi);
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
        let (far, near) = (1.0 / config.max_depth, 1.0 / config.min_depth);
        let scale = (planes - 1) as f64 / (near - far);
        let last = planes - 1;
        for y in rows {
            let cy = if use_mask { (y * ch / height) * cw } else { 0 };
            let ty = (y / TILE) * tiles_x;
            for x in 0..width {
                let i = y * width + x;
                let t = ty + x / TILE;
                let (mut lo, mut hi) = (self.tile_lo[t], self.tile_hi[t]);
                if use_mask && lo <= hi {
                    let m = self.tile_mask[t];
                    // If the tile has mid-air gaps (e.g. foreground + background),
                    // narrow pixels with a valid coarse depth to their own island.
                    if m != plane_range_mask(lo, hi) {
                        let z = f64::from(self.coarse_out.depth[cy + x * cw / width]);
                        let dot = self.dots[i];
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
                self.pix_base[i] = base;
                self.pix_len[i] = len;
            }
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
        let width = image.width();
        let height = image.height();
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
        let (width, height) = (image.width(), image.height());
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
        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
        crate::warp::warp_rows(
            data,
            image_stride,
            width,
            height,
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
            let (max_x, max_y) = ((width - 1) as f32, (height - 1) as f32);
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
                                sample_raw(data, image_stride, (width, height), px, py)
                            } else {
                                0
                            };
                            self.seen[y * width + x] = u8::from(inside);
                        }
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
        let (width, height) = (image.width(), image.height());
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
        let (max_x, max_y) = ((width - 1) as f32, (height - 1) as f32);
        // The view's words grid: the image, or twice it per axis.
        let scale = if mode == CensusCost::Upsampled {
            2.0_f32
        } else {
            1.0
        };
        let (grid_w, grid_h) = (
            (width as f32 * scale) as usize,
            (height as f32 * scale) as usize,
        );
        let blend = mode != CensusCost::Nearest;
        let words = &self.nb_words[v * grid_w * grid_h..(v + 1) * grid_w * grid_h];
        let unseen = u16::try_from(census_bits(config.census_radius) * 16).unwrap_or(u16::MAX);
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
                        // NaN fails every comparison.
                        let inside = px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y;
                        let at = y * width + x;
                        self.seen[at] = u8::from(inside);
                        self.distances[at] = if inside {
                            word_cost(
                                self.ref_words[at],
                                words,
                                (grid_w, grid_h),
                                (px * scale, py * scale),
                                blend,
                            )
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
    let sum = d00 * wx0 * wy0 + d01 * fx * wy0 + d10 * wx0 * fy + d11 * fx * fy;
    ((sum + 2048) >> 12) as u16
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
pub(super) struct FastProject {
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
    pub(super) fn new(cal: &CameraCalibration) -> Self {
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
    pub(super) fn project(&self, px: f32, py: f32, pz: f32) -> [f32; 2] {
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
