//! Feature points and feature tracks: `features.detect_points` and
//! `features.track`.
//!
//! `features.detect_points` takes the corners of a frame (Shi-Tomasi or
//! Harris through `GoodFeatures`, or FAST through `FastDetector`), keeps the
//! strongest ones at least `min_distance` apart, and spreads them over a grid
//! of `cell_size` pixel cells: at most `max_per_cell` in a cell, and the
//! cells without a point are filled first. The points come out as
//! `eidos:image_points`. A `mask` (a frame-size `eidos:mask`) keeps only the
//! corners on its foreground, which is how a region of interest is given.
//!
//! `features.track` keeps tracks across frames. Each tick it follows the
//! previous tick's points into this frame with the pyramidal Lucas-Kanade
//! tracker (`FeatureLkConfig`), drops the points that failed, left the frame or came out non-finite, and, when
//! fewer than `max_points` are left, detects corners and adds them: first in
//! grid cells with no track, then in cells below `max_per_cell`, and always
//! at least `min_distance` from every live track. A track keeps its id for
//! its whole life; ids count up and are never reused. The output is
//! `eidos:feature_tracks`.
//!
//! Both nodes keep their detector, tracker and buffers in their state, and
//! reuse their output values, so a steady stream allocates nothing per tick.
//! `features.track` is stateful and not `shareable`: its tracks outlive the
//! frame, as the tracked detector's do.

use eidos_frame::BorrowedLuma;
use std::sync::Arc;
use std::time::Instant;

use daedalus::prelude::{NodeConfig, WireForm, node};
use daedalus_cpu_author::Fault;
use daedalus_types::{
    Code, Error as TypeError, FromLiteral, Literal, TypeExpr, TypeKey, Typed, Variant,
};
use eidos_core::{EidosResult, FrameLease, FrameRef};
use eidos_features::{
    FastConfig, FastDetector, FastType, GoodFeatures, GoodFeaturesConfig, KeyPoint,
};
use eidos_frame::LumaPolicy;
use eidos_motion::{
    FlowVector, FrameGeneration, MotionPoint, SparseFlowObservation, SparseFlowStatus,
    SparseLucasKanade, SparseLucasKanadeConfig, SparseLucasKanadeFrames,
};
use serde::{Deserialize, Serialize};

use crate::frames::{FrameRead, IntoFrameRef, StyxFrame, read_frame};
use crate::support::{
    CachedStage, OutputPool, SizedFramePool, copy_luma_to_rgb24, draw_rgb24_cross, draw_rgb24_line,
    frame_size, node_error,
};
use crate::types::{
    FeatureTrack, FeatureTrackStatus, FeatureTrackSummary, FeatureTracks, FrameStamp, ImagePoint,
    ImagePoints, ImageSize, Mask,
};
use eidos_core::FourCc;

/// The corner measure of the feature detector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, WireForm, Serialize, Deserialize)]
pub enum FeatureDetector {
    /// Shi-Tomasi: the smaller eigenvalue of the gradient matrix. The default.
    #[serde(rename = "shi_tomasi")]
    ShiTomasi,
    /// The Harris measure (`k` = 0.04).
    #[serde(rename = "harris")]
    Harris,
    /// FAST 9/16 with non-maximum suppression, ranked by its score.
    #[serde(rename = "fast")]
    Fast,
}

impl FeatureDetector {
    /// Ordered list of supported feature detectors (`one_of:...`) for `PortRule::policy`.
    pub const CHOICES_POLICY: &'static str = "one_of:shi_tomasi,harris,fast";
}

impl Typed for FeatureDetector {
    const KEY: TypeKey = TypeKey::new("eidos:feature_detector");
    const EXPR: TypeExpr = TypeExpr::Enum(&[
        Variant {
            name: "shi_tomasi",
            payload: None,
        },
        Variant {
            name: "harris",
            payload: None,
        },
        Variant {
            name: "fast",
            payload: None,
        },
    ]);
}

impl FromLiteral for FeatureDetector {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"shi_tomasi\", \"harris\", or \"fast\"",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "shi_tomasi" | "shitomasi" => Ok(Self::ShiTomasi),
            "harris" => Ok(Self::Harris),
            "fast" => Ok(Self::Fast),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown FeatureDetector variant",
            )),
        }
    }
}

/// Detection and spread of `features.detect_points` and `features.track`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FeaturePointsConfig {
    /// Corner measure: Shi-Tomasi, Harris or FAST.
    pub detector: FeatureDetector,
    /// Most points kept (the target count of features.track).
    pub max_points: u32,
    /// Points are at least this far apart, in pixels.
    pub min_distance: f64,
    /// Shi-Tomasi and Harris: corners weaker than this fraction of the strongest are dropped.
    pub quality_level: f64,
    /// Shi-Tomasi and Harris: side of the gradient-sum window.
    pub block_size: u32,
    /// FAST: brightness difference a circle pixel needs.
    pub fast_threshold: u8,
    /// Side of the grid cells the points are spread over, in pixels.
    pub cell_size: u32,
    /// Most points in one grid cell; cells without a point are filled first.
    pub max_per_cell: u32,
}

impl Default for FeaturePointsConfig {
    fn default() -> Self {
        Self {
            detector: FeatureDetector::ShiTomasi,
            max_points: 200,
            min_distance: 8.0,
            quality_level: 0.01,
            block_size: 3,
            fast_threshold: 20,
            cell_size: 32,
            max_per_cell: 2,
        }
    }
}

/// When `features.track` replenishes its tracks: when fewer than
/// `replenish_below` of `max_points` are alive, and every `replenish_every`
/// ticks at least (0 for never periodically).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReplenishConfig {
    /// Replenish when fewer than this fraction of max_points are alive.
    pub replenish_below: f64,
    /// Also replenish every this many ticks (0 for never).
    pub replenish_every: u32,
    /// Most empty grid cells a tick detects in; the cells are taken round-robin, so the cost per tick is bounded.
    pub detect_cells: u32,
}

impl Default for ReplenishConfig {
    fn default() -> Self {
        Self {
            replenish_below: 0.8,
            replenish_every: 5,
            detect_cells: 48,
        }
    }
}

/// The LK tracker of `features.track`: a 7-pixel window radius, 4 pyramid
/// levels and 10 iterations (OpenCV's `calcOpticalFlowPyrLK` terms), with a
/// `min_eigenvalue` of 1e-3. At 1e-4 the tracker
/// follows windows of sensor noise and drifts on them (the synthetic room's
/// lag-1 error); a stricter threshold loses more tracks, which replenishment
/// makes up for.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct FeatureLkConfig {
    #[port(
        default = 7,
        min = 1,
        max = 63,
        description = "The tracking window is 2 * window_radius + 1 pixels square."
    )]
    pub window_radius: u32,
    #[port(
        default = 4,
        min = 1,
        max = 8,
        description = "Pyramid levels including the full-size one."
    )]
    pub pyramid_levels: u8,
    #[port(
        default = 10,
        min = 1,
        max = 1000,
        description = "Newton steps per pyramid level at most."
    )]
    pub max_iterations: u16,
    #[port(
        default = 0.01,
        min = 0.000001,
        max = 10.0,
        description = "A step at most this long, in pixels, ends a level."
    )]
    pub epsilon: f64,
    #[port(
        default = 0.001,
        min = 0.0,
        max = 1.0,
        description = "Windows with a weaker smallest gradient eigenvalue than this are low texture."
    )]
    pub min_eigenvalue: f64,
    #[port(
        default = 15,
        min = 3,
        max = 127,
        step = 2,
        description = "Tracking window side length in pixels (2 * window_radius + 1 when window_radius is left at its default)."
    )]
    pub window_size: u32,
    #[port(
        default = 30.0,
        min = 0.0,
        max = 255.0,
        step = 1.0,
        description = "Maximum mean absolute patch intensity error allowed for a tracked point (0 disables the error gate)."
    )]
    pub max_error: f64,
    #[port(
        default = 40,
        min = 0,
        max = 100000,
        description = "Trigger replenishment whenever surviving tracks drop below this count."
    )]
    pub min_tracks: u32,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 20.0,
        step = 0.25,
        unit = "px",
        description = "Maximum forward-backward KLT round-trip consistency error in pixels (0 disables backward pass; e.g. 1.5 px rejects drifting/occluded tracks with zero pyramid rebuild)."
    )]
    pub max_fb_error_px: f64,
    #[port(
        default = false,
        description = "Emit an annotated RGB24 preview frame with optical-flow motion vectors drawn (disabled by default for zero overhead)."
    )]
    pub preview: bool,
}

impl Default for FeatureLkConfig {
    fn default() -> Self {
        Self {
            window_radius: 7,
            pyramid_levels: 4,
            max_iterations: 10,
            epsilon: 0.01,
            min_eigenvalue: 0.001,
            window_size: 15,
            max_error: 30.0,
            min_tracks: 40,
            max_fb_error_px: 0.0,
            preview: false,
        }
    }
}

impl FeatureLkConfig {
    /// Effective tracking window radius in pixels.
    fn effective_window_radius(&self) -> u32 {
        if self.window_radius != 7 {
            self.window_radius
        } else {
            (self.window_size / 2).clamp(1, 63)
        }
    }

    /// The tracker's configuration.
    fn tracker(&self) -> SparseLucasKanade {
        SparseLucasKanade::new(SparseLucasKanadeConfig {
            window_radius: self.effective_window_radius(),
            pyramid_levels: self.pyramid_levels,
            max_iterations: self.max_iterations,
            epsilon: self.epsilon as f32,
            min_eigenvalue: self.min_eigenvalue as f32,
            luma_policy: LumaPolicy::PreferNative,
        })
    }
}

/// The Harris `k` of `FeatureDetector::Harris`.
const HARRIS_K: f32 = 0.04;

/// A corner detector built from a [`FeaturePointsConfig`].
enum Detector {
    // Boxed: a detector is built once per configuration, not per tick.
    Corners(Box<GoodFeatures>),
    Fast(Box<FastDetector>),
}

impl Detector {
    fn new(config: &FeaturePointsConfig) -> Self {
        match config.detector {
            FeatureDetector::Fast => Self::Fast(Box::new(FastDetector::new(FastConfig {
                threshold: config.fast_threshold,
                nonmax_suppression: true,
                kind: FastType::Type9_16,
            }))),
            detector => Self::Corners(Box::new(GoodFeatures::new(GoodFeaturesConfig {
                // Every corner: the spread below picks from all of them.
                max_corners: 0,
                quality_level: config.quality_level,
                min_distance: config.min_distance,
                block_size: config.block_size,
                use_harris: detector == FeatureDetector::Harris,
                harris_k: HARRIS_K,
            }))),
        }
    }

    fn detect(&mut self, image: BorrowedLuma<'_>, out: &mut Vec<KeyPoint>) -> EidosResult<()> {
        match self {
            Self::Corners(detector) => detector.detect(image, out),
            Self::Fast(detector) => detector.detect(image, out),
        }
    }
}

/// A rectangle of pixels, `x0..x1` by `y0..y1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Region {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

/// The corners of `frame` inside `regions`, strongest first, into
/// `candidates`. Each region is detected as its own image, so its corners
/// are relative to its own strongest one, and positions are frame positions.
fn corners(
    stage: &mut CachedStage<FeaturePointsConfig, Detector>,
    config: FeaturePointsConfig,
    frame: FrameRef<'_>,
    regions: &[Region],
    local: &mut Vec<KeyPoint>,
    candidates: &mut Vec<KeyPoint>,
) -> Result<(), Fault> {
    let detector = stage.get(config, Detector::new);
    let image = BorrowedLuma::from_frame_ref(frame).map_err(node_error)?;
    let (data, stride) = (image.data(), image.stride());
    candidates.clear();
    for region in regions {
        let (w, h) = (region.x1 - region.x0, region.y1 - region.y0);
        let sub = BorrowedLuma::grey(&data[region.y0 * stride + region.x0..], w, h, stride)
            .map_err(node_error)?;
        detector.detect(sub, local).map_err(node_error)?;
        candidates.extend(local.iter().map(|keypoint| {
            let mut keypoint = *keypoint;
            keypoint.x += region.x0 as f32;
            keypoint.y += region.y0 as f32;
            keypoint
        }));
    }
    // Unstable: the stable sort allocates a scratch buffer. Equal responses
    // come out in a fixed order all the same.
    candidates.sort_unstable_by(|a, b| b.response.total_cmp(&a.response));
    Ok(())
}

/// `mask` as a grey image of the frame's size; a mask of another size is an
/// error.
fn mask_image(
    mask: Option<&Mask>,
    width: u32,
    height: u32,
) -> Result<Option<BorrowedLuma<'_>>, Fault> {
    let Some(mask) = mask else {
        return Ok(None);
    };
    if frame_size(mask.mask.as_frame()) != (width, height) {
        return Err(Fault {
            code: 1,
            reason: "the feature mask must cover the frame at full size",
        });
    }
    BorrowedLuma::from_frame(mask.mask.as_frame())
        .map(Some)
        .map_err(node_error)
}

/// Pixels a region is widened by on each side, so the detector sees the
/// neighbourhood of its cells (a gradient window and FAST's circle).
fn detect_margin(config: &FeaturePointsConfig) -> usize {
    (config.block_size / 2) as usize + 4
}

const NO_LINK: u32 = u32::MAX;

/// What is already taken in a frame, and the grid selection over it: a
/// distance grid for the minimum distance and a spread grid counting the
/// points per cell.
#[derive(Default)]
pub struct Selection {
    min_distance_sq: f32,
    distance_cell: usize,
    distance_width: usize,
    distance_height: usize,
    /// Per distance cell, the last point taken into it; then a link per point.
    heads: Vec<u32>,
    links: Vec<u32>,
    points: Vec<(f32, f32)>,
    spread_cell: usize,
    spread_width: usize,
    spread_height: usize,
    spread: Vec<u32>,
    /// Which candidates the current fill took.
    accepted: Vec<bool>,
}

impl Selection {
    /// Empties the selection for a `width` x `height` frame.
    fn begin(&mut self, width: u32, height: u32, min_distance: f64, spread_cell: u32) {
        // Cells of at least the minimum distance, so a point that is too near
        // lies in one of the 3x3 cells around.
        self.distance_cell = min_distance.ceil().max(1.0) as usize;
        self.min_distance_sq = (min_distance * min_distance) as f32;
        self.distance_width = (width as usize).div_ceil(self.distance_cell);
        self.distance_height = (height as usize).div_ceil(self.distance_cell);
        self.heads.clear();
        self.heads
            .resize(self.distance_width * self.distance_height, NO_LINK);
        self.links.clear();
        self.points.clear();
        self.spread_cell = spread_cell as usize;
        self.spread_width = (width as usize).div_ceil(self.spread_cell);
        self.spread_height = (height as usize).div_ceil(self.spread_cell);
        self.spread.clear();
        self.spread
            .resize(self.spread_width * self.spread_height, 0);
    }

    fn distance_cell_of(&self, x: f32, y: f32) -> (usize, usize) {
        let cell = self.distance_cell as f32;
        (
            ((x / cell) as usize).min(self.distance_width - 1),
            ((y / cell) as usize).min(self.distance_height - 1),
        )
    }

    fn spread_index(&self, x: f32, y: f32) -> usize {
        let cell = self.spread_cell as f32;
        let sx = ((x / cell) as usize).min(self.spread_width - 1);
        let sy = ((y / cell) as usize).min(self.spread_height - 1);
        sy * self.spread_width + sx
    }

    /// Whether no taken point lies closer than the minimum distance to (x, y).
    fn clear_of(&self, x: f32, y: f32) -> bool {
        let (cx, cy) = self.distance_cell_of(x, y);
        for gy in cy.saturating_sub(1)..=(cy + 1).min(self.distance_height - 1) {
            for gx in cx.saturating_sub(1)..=(cx + 1).min(self.distance_width - 1) {
                let mut link = self.heads[gy * self.distance_width + gx];
                while link != NO_LINK {
                    let (px, py) = self.points[link as usize];
                    let (dx, dy) = (x - px, y - py);
                    if dx * dx + dy * dy < self.min_distance_sq {
                        return false;
                    }
                    link = self.links[link as usize];
                }
            }
        }
        true
    }

    /// Takes the point (x, y) as occupied.
    fn occupy(&mut self, x: f32, y: f32) {
        let (cx, cy) = self.distance_cell_of(x, y);
        let cell = cy * self.distance_width + cx;
        let index = self.points.len() as u32;
        self.links.push(self.heads[cell]);
        self.heads[cell] = index;
        self.points.push((x, y));
        let spread = self.spread_index(x, y);
        self.spread[spread] += 1;
    }

    /// The empty spread cells to detect in this tick, as regions: at most
    /// `budget` empty cells, taken round-robin from `cursor` (which moves past
    /// the last cell scanned), so each tick's detection cost is bounded and
    /// every empty cell comes up in turn. Runs of chosen cells in a row form
    /// one region, widened by `margin` pixels (clipped to the frame). With no
    /// point at all and a budget that covers the grid, the region is the
    /// whole frame.
    fn empty_regions(
        &self,
        width: u32,
        height: u32,
        margin: usize,
        budget: usize,
        cursor: &mut usize,
        out: &mut Vec<Region>,
    ) {
        out.clear();
        let (width, height) = (width as usize, height as usize);
        let cells = self.spread_width * self.spread_height;
        if self.points.is_empty() && budget >= cells {
            out.push(Region {
                x0: 0,
                y0: 0,
                x1: width,
                y1: height,
            });
            return;
        }
        let cell = self.spread_cell;
        let region = |row: usize, first: usize, last: usize| Region {
            x0: (first * cell).saturating_sub(margin),
            y0: (row * cell).saturating_sub(margin),
            x1: ((last + 1) * cell + margin).min(width),
            y1: ((row + 1) * cell + margin).min(height),
        };
        // The current run: a row and its first and last empty column.
        let mut run: Option<(usize, usize, usize)> = None;
        let mut taken = 0;
        let mut scanned = 0;
        let mut index = *cursor % cells;
        while scanned < cells && taken < budget {
            if self.spread[index] == 0 {
                taken += 1;
                let (row, column) = (index / self.spread_width, index % self.spread_width);
                run = match run {
                    Some((r, first, last)) if r == row && last + 1 == column => {
                        Some((r, first, column))
                    }
                    other => {
                        if let Some((r, first, last)) = other {
                            out.push(region(r, first, last));
                        }
                        Some((row, column, column))
                    }
                };
            }
            index = (index + 1) % cells;
            scanned += 1;
        }
        if let Some((r, first, last)) = run {
            out.push(region(r, first, last));
        }
        *cursor = index;
    }

    /// Takes candidates in order, up to `budget` of them and at most
    /// `max_per_cell` per spread cell: a first pass takes the candidates whose
    /// cell has no point yet, a second the ones whose cell is below
    /// `max_per_cell`. Candidates off the `mask` foreground, or within the
    /// minimum distance of a taken point, are skipped. The taken positions
    /// go to `chosen`.
    fn fill(
        &mut self,
        candidates: &[KeyPoint],
        mask: Option<&BorrowedLuma<'_>>,
        budget: usize,
        max_per_cell: u32,
        chosen: &mut Vec<(f32, f32)>,
    ) {
        chosen.clear();
        self.accepted.clear();
        self.accepted.resize(candidates.len(), false);
        for pass in 0..2 {
            for (i, candidate) in candidates.iter().enumerate() {
                if chosen.len() >= budget {
                    return;
                }
                if self.accepted[i] {
                    continue;
                }
                let (x, y) = (candidate.x, candidate.y);
                if mask.is_some_and(|mask| mask.at(x as usize, y as usize) == 0) {
                    continue;
                }
                let spread = self.spread[self.spread_index(x, y)];
                let room = if pass == 0 {
                    spread == 0
                } else {
                    spread < max_per_cell
                };
                if !room || !self.clear_of(x, y) {
                    continue;
                }
                self.occupy(x, y);
                self.accepted[i] = true;
                chosen.push((x, y));
            }
        }
    }
}

/// `features.detect_points`: the state of the detector and the selection.
#[derive(Default)]
pub struct DetectPointsState {
    detector: CachedStage<FeaturePointsConfig, Detector>,
    candidates: Vec<KeyPoint>,
    local: Vec<KeyPoint>,
    regions: Vec<Region>,
    selection: Selection,
    chosen: Vec<(f32, f32)>,
    outputs: OutputPool<ImagePoints>,
}

/// Grid-spread corners of the frame as image points (`eidos:image_points`):
/// the points are in the order they were taken, strongest first within each
/// of the two passes that spread them over the grid. `mask` keeps only the
/// corners on its foreground.
#[node(
    id = "eidos:features.detect_points",
    summary = "Grid-spread corners of the frame (Shi-Tomasi, Harris or FAST) as image points, at least a minimum distance apart",
    inputs("frame", "mask"),
    outputs("points"),
    state(DetectPointsState),
    shareable
)]
pub fn features_detect_points_node(
    frame: &StyxFrame,
    mask: Option<&Mask>,
    state: &mut DetectPointsState,
) -> Result<Arc<ImagePoints>, Fault> {
    let frame = read_frame(frame).map_err(node_error)?;
    features_detect_points_impl(
        frame.frame_ref(),
        mask,
        FeaturePointsConfig::default(),
        state,
    )
}

/// The grid-spread corners of `features.detect_points` with the settings
/// given (the node runs them with the defaults). `frame` is a borrowed view
/// of any frame (an Eidos lease converts).
pub fn features_detect_points_impl<'a>(
    frame: impl IntoFrameRef<'a>,
    mask: Option<&Mask>,
    config: FeaturePointsConfig,
    state: &mut DetectPointsState,
) -> Result<Arc<ImagePoints>, Fault> {
    let frame = frame.into_frame_ref();
    let stamp = FrameStamp::of_ref(&frame);
    let (width, height) = frame_size(&frame);
    let mask = mask_image(mask, width, height)?;
    let DetectPointsState {
        detector,
        candidates,
        local,
        regions,
        selection,
        chosen,
        outputs,
    } = state;
    selection.begin(width, height, config.min_distance, config.cell_size);
    selection.empty_regions(
        width,
        height,
        detect_margin(&config),
        usize::MAX,
        &mut 0,
        regions,
    );
    corners(detector, config, frame, regions, local, candidates)?;
    selection.fill(
        candidates,
        mask.as_ref(),
        config.max_points as usize,
        config.max_per_cell,
        chosen,
    );
    outputs.fill(
        || Ok::<_, Fault>(ImagePoints::default()),
        |out| {
            out.stamp = stamp;
            out.image = Some(ImageSize { width, height });
            out.points.clear();
            out.points.extend(chosen.iter().map(|&(x, y)| ImagePoint {
                x: f64::from(x),
                y: f64::from(y),
            }));
            Ok::<(), Fault>(())
        },
    )
}

/// A live track as the node keeps it between ticks.
#[derive(Clone, Copy, Debug)]
struct TrackRecord {
    id: u64,
    x: f32,
    y: f32,
    /// Ticks since it was detected; 0 in the tick it was.
    age: u32,
}

/// Where one tick of `features.track` spent its time, and what it did
/// (`FeatureTracksState::stages`). The times are nanoseconds of this tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeatureTrackStages {
    /// Following the live tracks: the LK pyramid build and the iterations.
    pub follow_ns: u64,
    /// Sorting out the followed points: finite, inside the frame, tracked.
    pub survive_ns: u64,
    /// Corner detection, on the ticks that replenish.
    pub detect_ns: u64,
    /// Occupying the live points in the grid and choosing the new ones.
    pub spread_ns: u64,
    /// Building the output tracks.
    pub output_ns: u64,
    /// Live tracks in this tick's output.
    pub alive: u32,
    /// Tracks detected this tick.
    pub born: u32,
    /// Previous tracks that did not follow.
    pub lost: u32,
}

impl FeatureTracksState {
    /// The LK tracker's work so far (the build and iteration times need the
    /// `stage-timing` feature of eidos-motion). Zero before the first tick.
    pub fn follow_stats(&self) -> eidos_motion::SparseLucasKanadeStages {
        self.tracker
            .peek()
            .map(|lk| lk.stage_stats())
            .unwrap_or_default()
    }
}

/// `features.track`: the detector, the LK tracker and the live tracks.
/// The frame a `features.track` tick reads: an Eidos lease (a host or a bench
/// driving [`features_track_impl`]) or the node's `styx:frame` value, of this
/// build or another.
#[derive(Clone, Copy)]
pub enum FeatureFrame<'a> {
    Lease(&'a FrameLease),
    Styx(&'a StyxFrame),
}

impl<'a> From<&'a FrameLease> for FeatureFrame<'a> {
    fn from(lease: &'a FrameLease) -> Self {
        Self::Lease(lease)
    }
}

impl<'a> From<&'a Arc<FrameLease>> for FeatureFrame<'a> {
    fn from(lease: &'a Arc<FrameLease>) -> Self {
        Self::Lease(lease)
    }
}

impl<'a> From<&'a StyxFrame> for FeatureFrame<'a> {
    fn from(frame: &'a StyxFrame) -> Self {
        Self::Styx(frame)
    }
}

impl<'a> FeatureFrame<'a> {
    fn read(self) -> EidosResult<FrameRead<'a>> {
        match self {
            Self::Lease(lease) => Ok(FrameRead::from(lease.share())),
            Self::Styx(frame) => read_frame(frame),
        }
    }

    /// One more share of the frame, for the next tick.
    fn hold(self) -> HeldFrame {
        match self {
            Self::Lease(lease) => HeldFrame::Lease(lease.share()),
            Self::Styx(frame) => HeldFrame::Styx(frame.clone()),
        }
    }
}

/// The previous tick's frame, held (its buffer, not a copy).
enum HeldFrame {
    Lease(FrameLease),
    Styx(StyxFrame),
}

impl HeldFrame {
    fn read(&self) -> EidosResult<FrameRead<'_>> {
        match self {
            Self::Lease(lease) => Ok(FrameRead::from(lease.share())),
            Self::Styx(frame) => read_frame(frame),
        }
    }
}

#[derive(Default)]
pub struct FeatureTracksState {
    /// The last tick's stage times and counts.
    pub stages: FeatureTrackStages,
    /// Ticks since the last detection.
    since_detect: u32,
    /// Where the round-robin over the empty cells resumes.
    cursor: usize,
    regions: Vec<Region>,
    local: Vec<KeyPoint>,
    detector: CachedStage<FeaturePointsConfig, Detector>,
    tracker: CachedStage<(u32, u8, u16, u64, u64), SparseLucasKanade>,
    /// The previous frame itself: the LK tracker keeps its pyramid packed
    /// for the chain, so the frame is only read when that pyramid is not
    /// reusable. Holding it keeps its buffer, not a copy.
    previous: Option<HeldFrame>,
    /// The generation of the frame `previous` holds.
    previous_generation: Option<u64>,
    /// The last generation handed out; each call takes the next.
    generation: u64,
    next_id: u64,
    tracks: Vec<TrackRecord>,
    survivors: Vec<TrackRecord>,
    motion_points: Vec<MotionPoint>,
    observations: Vec<SparseFlowObservation>,
    back_points: Vec<MotionPoint>,
    back_indices: Vec<usize>,
    back_observations: Vec<SparseFlowObservation>,
    candidates: Vec<KeyPoint>,
    selection: Selection,
    chosen: Vec<(f32, f32)>,
    outputs: OutputPool<FeatureTracks>,
    preview_pool: SizedFramePool,
}

/// `features.track`: the tracks of the frame. Each tick follows the previous
/// tick's tracks with `follow` (the LK tracker), keeps the ones that
/// followed into the frame, and when fewer than `max_points` are left,
/// replenishes from wired `keypoints` (if provided) or detects corners with
/// `detect` and adds them in empty grid cells first. Outputs the live tracks,
/// the count of tracked inliers, and an optional optical-flow preview frame.
#[node(
    id = "eidos:features.track",
    summary = "Feature tracks: LK-tracked corners with stable ids, optional keypoint seeding, inlier count, and motion-vector preview",
    inputs("frame", "mask", "keypoints", config = FeatureLkConfig),
    outputs("tracks", "inlier_count", "preview"),
    state(FeatureTracksState)
)]
pub fn features_track_node(
    frame: &StyxFrame,
    mask: Option<&Mask>,
    keypoints: Option<&ImagePoints>,
    follow: FeatureLkConfig,
    state: &mut FeatureTracksState,
) -> Result<(Arc<FeatureTracks>, u32, Option<StyxFrame>), Fault> {
    features_track_with_keypoints_impl(
        frame,
        mask,
        keypoints,
        FeaturePointsConfig::default(),
        follow,
        ReplenishConfig::default(),
        state,
    )
}

/// The feature tracks of `features.track` with the detection and replenishment
/// settings given (the node runs them with the defaults). `frame` is an Eidos
/// lease or a `styx:frame` value ([`FeatureFrame`]); the next tick's tracking
/// holds it (one more share, no copy).
pub fn features_track_impl<'a>(
    frame: impl Into<FeatureFrame<'a>>,
    mask: Option<&Mask>,
    detect: FeaturePointsConfig,
    follow: FeatureLkConfig,
    replenish: ReplenishConfig,
    state: &mut FeatureTracksState,
) -> Result<Arc<FeatureTracks>, Fault> {
    let (tracks, _, _) =
        features_track_with_keypoints_impl(frame, mask, None, detect, follow, replenish, state)?;
    Ok(tracks)
}

fn features_track_with_keypoints_impl<'a>(
    frame: impl Into<FeatureFrame<'a>>,
    mask: Option<&Mask>,
    keypoints: Option<&ImagePoints>,
    detect: FeaturePointsConfig,
    follow: FeatureLkConfig,
    replenish: ReplenishConfig,
    state: &mut FeatureTracksState,
) -> Result<(Arc<FeatureTracks>, u32, Option<StyxFrame>), Fault> {
    let input = frame.into();
    let read = input.read().map_err(node_error)?;
    let frame = read.frame_ref();
    let stamp = FrameStamp::of_ref(&frame);
    let (width, height) = frame_size(&frame);
    let mask = mask_image(mask, width, height)?;
    let started = Instant::now();
    let FeatureTracksState {
        stages,
        since_detect,
        cursor,
        regions,
        local,
        detector,
        tracker,
        previous,
        previous_generation,
        generation,
        next_id,
        tracks,
        survivors,
        motion_points,
        observations,
        back_points,
        back_indices,
        back_observations,
        candidates,
        selection,
        chosen,
        outputs,
        preview_pool,
    } = state;

    // Follow the live tracks into this frame, reusing the previous frame's
    // pyramid.
    let lk_key = (
        follow.effective_window_radius(),
        follow.pyramid_levels,
        follow.max_iterations,
        follow.epsilon.to_bits(),
        follow.min_eigenvalue.to_bits(),
    );
    let lk = tracker.get(lk_key, |_| follow.tracker());
    motion_points.clear();
    motion_points.extend(tracks.iter().map(|track| MotionPoint {
        x: track.x,
        y: track.y,
    }));
    *generation += 1;
    let current = *generation;
    observations.clear();
    let previous_read = match previous.as_ref() {
        Some(held) if !motion_points.is_empty() => Some(held.read().map_err(node_error)?),
        _ => None,
    };
    let previous_frame = previous_read
        .as_ref()
        .map(FrameRead::frame_ref)
        .filter(|prev| frame_size(prev) == (width, height));
    let mut ran_forward = false;
    match (previous_frame, *previous_generation) {
        (Some(prev), Some(prev_generation)) if !motion_points.is_empty() => {
            lk.track_chained_pyramid_frames_into(
                SparseLucasKanadeFrames {
                    prev,
                    current: frame,
                    points: motion_points.as_slice(),
                },
                None,
                None,
                FrameGeneration(prev_generation),
                FrameGeneration(current),
                observations,
            )
            .map_err(node_error)?;
            ran_forward = true;
        }
        _ => observations.extend(motion_points.iter().map(|&start| SparseFlowObservation {
            flow: FlowVector {
                start,
                end: start,
                dx: 0.0,
                dy: 0.0,
            },
            status: SparseFlowStatus::Pending,
            error: 0.0,
        })),
    }

    // Optional forward-backward KLT consistency check reusing the already-built
    // chained pyramids (zero pyramid rebuilds, zero steady-state allocations).
    let max_fb_sq = if follow.max_fb_error_px.is_finite() && follow.max_fb_error_px > 0.0 {
        let e = follow.max_fb_error_px as f32;
        Some(e * e)
    } else {
        None
    };
    let (frame_w, frame_h) = (width as f32, height as f32);
    let max_error = if follow.max_error > 0.0 {
        follow.max_error as f32
    } else {
        f32::INFINITY
    };
    if ran_forward
        && let Some(fb_sq) = max_fb_sq
        && let Some(prev) = previous_frame
    {
        back_points.clear();
        back_indices.clear();
        for (idx, obs) in observations.iter().enumerate() {
            let (x, y) = (obs.flow.end.x, obs.flow.end.y);
            if matches!(obs.status, SparseFlowStatus::Tracked)
                && x.is_finite()
                && y.is_finite()
                && (0.0..frame_w).contains(&x)
                && (0.0..frame_h).contains(&y)
                && obs.error <= max_error
            {
                back_points.push(obs.flow.end);
                back_indices.push(idx);
            }
        }
        if !back_points.is_empty() {
            back_observations.clear();
            lk.track_reversed_chained_frames_into(
                SparseLucasKanadeFrames {
                    prev: frame,
                    current: prev,
                    points: back_points.as_slice(),
                },
                FrameGeneration(current),
                back_observations,
            )
            .map_err(node_error)?;
            for (&orig_idx, back_obs) in back_indices.iter().zip(back_observations.iter()) {
                let start = motion_points[orig_idx];
                let ok = matches!(back_obs.status, SparseFlowStatus::Tracked)
                    && back_obs.flow.end.x.is_finite()
                    && back_obs.flow.end.y.is_finite()
                    && {
                        let dx = back_obs.flow.end.x - start.x;
                        let dy = back_obs.flow.end.y - start.y;
                        dx * dx + dy * dy <= fb_sq
                    };
                if !ok {
                    observations[orig_idx].status = SparseFlowStatus::NotConverged;
                }
            }
        }
    }

    drop(previous_read);
    *previous = Some(input.hold());
    *previous_generation = Some(current);
    let after_follow = Instant::now();
    if observations.len() != tracks.len() {
        return Err(Fault {
            code: 1,
            reason: "point tracker returned a different number of points than it was given",
        });
    }

    // Keep the tracks that followed to a finite position inside the frame
    // and within max_error (when enabled).
    survivors.clear();
    for (track, observation) in tracks.iter().zip(observations.iter()) {
        let (x, y) = (observation.flow.end.x, observation.flow.end.y);
        let followed = matches!(observation.status, SparseFlowStatus::Tracked)
            && x.is_finite()
            && y.is_finite()
            && (0.0..frame_w).contains(&x)
            && (0.0..frame_h).contains(&y)
            && observation.error <= max_error;
        if followed {
            survivors.push(TrackRecord {
                id: track.id,
                x,
                y,
                age: track.age + 1,
            });
        }
    }
    let tracked = survivors.len() as u32;
    let lost = tracks.len() as u32 - tracked;
    let after_survive = Instant::now();

    // Replenish: corners in the empty cells, then in the cells with room,
    // each at least the minimum distance from every live track.
    selection.begin(width, height, detect.min_distance, detect.cell_size);
    for track in survivors.iter() {
        selection.occupy(track.x, track.y);
    }
    let target = detect.max_points as usize;
    let budget = target.saturating_sub(survivors.len());
    let replenish_enabled = replenish.replenish_below > 0.0 || replenish.replenish_every > 0;
    let below_min = replenish_enabled && survivors.len() < (follow.min_tracks as usize).min(target);
    let short = (survivors.len() as f64) < replenish.replenish_below * target as f64;
    let periodic = replenish.replenish_every > 0 && *since_detect >= replenish.replenish_every;
    let mut new = 0u32;
    let mut detect_ns = 0;
    if budget > 0 && (below_min || short || periodic) {
        *since_detect = 0;
        let detecting = Instant::now();
        if let Some(ext_kps) = keypoints
            && !ext_kps.points.is_empty()
        {
            candidates.clear();
            let total = ext_kps.points.len() as f32;
            candidates.extend(ext_kps.points.iter().enumerate().map(|(idx, pt)| KeyPoint {
                x: pt.x as f32,
                y: pt.y as f32,
                size: 7.0,
                response: total - idx as f32,
                angle: -1.0,
                octave: 0,
                class_id: -1,
            }));
        } else {
            selection.empty_regions(
                width,
                height,
                detect_margin(&detect),
                replenish.detect_cells as usize,
                cursor,
                regions,
            );
            corners(detector, detect, frame, regions, local, candidates)?;
        }
        detect_ns = detecting.elapsed().as_nanos() as u64;
        selection.fill(
            candidates,
            mask.as_ref(),
            budget,
            detect.max_per_cell,
            chosen,
        );
        for &(x, y) in chosen.iter() {
            survivors.push(TrackRecord {
                id: *next_id,
                x,
                y,
                age: 0,
            });
            *next_id += 1;
            new += 1;
        }
    }
    *since_detect = since_detect.saturating_add(1);
    std::mem::swap(tracks, survivors);
    let after_spread = Instant::now();

    let output = outputs.fill(
        || Ok::<_, Fault>(FeatureTracks::default()),
        |out| {
            out.stamp = stamp;
            out.tracks.clear();
            out.tracks.extend(tracks.iter().map(|track| FeatureTrack {
                id: track.id,
                x: f64::from(track.x),
                y: f64::from(track.y),
                age: track.age,
                status: if track.age == 0 {
                    FeatureTrackStatus::New
                } else {
                    FeatureTrackStatus::Tracked
                },
            }));
            out.image = ImageSize { width, height };
            out.summary = FeatureTrackSummary {
                count: out.tracks.len() as u32,
                tracked,
                new,
                lost,
            };
            Ok::<(), Fault>(())
        },
    )?;

    let preview = if follow.preview {
        let mut lease = preview_pool
            .acquire(FourCc::RG24, width, height, stamp)
            .map_err(node_error)?;
        {
            let mut planes = lease.write().ok_or(Fault {
                code: 1,
                reason: "features.track preview frame is not writable",
            })?;
            let plane = planes.plane(0).ok_or(Fault {
                code: 1,
                reason: "features.track preview missing plane 0",
            })?;
            let stride = plane.stride;
            let (w, h) = (width as usize, height as usize);
            let luma = BorrowedLuma::from_frame_ref(frame).map_err(node_error)?;
            copy_luma_to_rgb24(&luma, plane.data, stride);
            // Draw optical-flow motion vectors for surviving tracked points.
            for obs in observations.iter() {
                if matches!(obs.status, SparseFlowStatus::Tracked)
                    && obs.flow.end.x.is_finite()
                    && obs.flow.end.y.is_finite()
                    && obs.error <= max_error
                {
                    let (x0, y0) = (
                        obs.flow.start.x.round() as i32,
                        obs.flow.start.y.round() as i32,
                    );
                    let (x1, y1) = (obs.flow.end.x.round() as i32, obs.flow.end.y.round() as i32);
                    draw_rgb24_line(plane.data, stride, w, h, x0, y0, x1, y1, [40, 220, 255]);
                    draw_rgb24_cross(plane.data, stride, w, h, x1, y1, 2, [40, 235, 90]);
                }
            }
            // Highlight newly seeded tracks in yellow.
            for track in tracks.iter() {
                if track.age == 0 {
                    draw_rgb24_cross(
                        plane.data,
                        stride,
                        w,
                        h,
                        track.x.round() as i32,
                        track.y.round() as i32,
                        2,
                        [255, 220, 40],
                    );
                }
            }
        }
        Some(SizedFramePool::wrap_styx(lease)?)
    } else {
        None
    };

    let done = Instant::now();
    *stages = FeatureTrackStages {
        follow_ns: (after_follow - started).as_nanos() as u64,
        survive_ns: (after_survive - after_follow).as_nanos() as u64,
        detect_ns,
        spread_ns: (after_spread - after_survive).as_nanos() as u64 - detect_ns,
        output_ns: (done - after_spread).as_nanos() as u64,
        alive: output.tracks.len() as u32,
        born: new,
        lost,
    };
    Ok((output, tracked, preview))
}
