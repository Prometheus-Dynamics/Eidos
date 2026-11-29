#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvMetricsState, FrameLease, FrameRef, HeatMapFrame, MaskFrame, MotionMask};
use eidos_frame::{FrameRoi, LumaPolicy};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameDifferenceConfig {
    pub threshold: u8,
    pub luma_policy: LumaPolicy,
    pub mode: DifferenceMode,
    pub cleanup: Option<MotionCleanupConfig>,
}

impl Default for FrameDifferenceConfig {
    fn default() -> Self {
        Self {
            threshold: 0,
            luma_policy: LumaPolicy::PreferNative,
            mode: DifferenceMode::Absolute,
            cleanup: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum DifferenceMode {
    /// Any change larger than the threshold.
    Absolute,
    /// The pixel got brighter.
    CurrentBrighter,
    /// The pixel got darker.
    CurrentDarker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionCleanupConfig {
    pub min_neighbors: u8,
}

pub struct FrameDifferenceArgs<'a> {
    pub prev: &'a FrameLease,
    pub current: &'a FrameLease,
    pub dst: &'a mut MotionMask,
}

pub struct FrameDifferenceRoiArgs<'a> {
    pub prev: &'a FrameLease,
    pub current: &'a FrameLease,
    pub dst: &'a mut MotionMask,
    pub roi: FrameRoi,
}

pub struct FrameDifference {
    pub(crate) config: FrameDifferenceConfig,
    pub(crate) metrics: CvMetricsState,
    /// The cleanup pass's copy of the mask, reused across frames.
    pub(crate) cleanup_scratch: Vec<u8>,
}

pub struct AbsoluteDifferenceArgs<'a> {
    pub prev: &'a FrameLease,
    pub current: &'a FrameLease,
    pub dst: &'a mut HeatMapFrame,
}

pub struct AbsoluteDifferenceRoiArgs<'a> {
    pub prev: &'a FrameLease,
    pub current: &'a FrameLease,
    pub dst: &'a mut HeatMapFrame,
    pub roi: FrameRoi,
}

pub struct AbsoluteDifference {
    pub(crate) luma_policy: LumaPolicy,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ThresholdDifferenceConfig {
    /// Change that extends motion.
    #[param(default = 16)]
    pub low: u8,
    /// Change that starts motion.
    #[param(default = 32)]
    pub high: u8,
    #[param(skip = LumaPolicy::PreferNative)]
    pub luma_policy: LumaPolicy,
}

impl Default for ThresholdDifferenceConfig {
    fn default() -> Self {
        Self {
            low: 16,
            high: 32,
            luma_policy: LumaPolicy::PreferNative,
        }
    }
}

pub struct ThresholdDifference {
    pub(crate) config: ThresholdDifferenceConfig,
    pub(crate) state_ring: Vec<u8>,
    pub(crate) state_tags: Vec<usize>,
    pub(crate) state_pool:
        eidos_frame::worker_scratch::WorkerScratchPool<crate::difference::StateRing>,
    pub(crate) metrics: CvMetricsState,
}

pub struct MotionTrailArgs<'a> {
    pub mask: &'a MotionMask,
    pub heatmap: &'a mut HeatMapFrame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct MotionTrailConfig {
    /// Added to the heat of a moving pixel.
    #[param(default = 32)]
    pub active_increment: u8,
    /// Subtracted from the heat of a still pixel.
    #[param(default = 4)]
    pub inactive_decay: u8,
}

impl Default for MotionTrailConfig {
    fn default() -> Self {
        Self {
            active_increment: 32,
            inactive_decay: 4,
        }
    }
}

pub struct MotionTrail {
    pub(crate) config: MotionTrailConfig,
    pub(crate) metrics: CvMetricsState,
}

pub struct HeatMapFadeArgs<'a> {
    pub heatmap: &'a mut HeatMapFrame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct HeatMapFadeConfig {
    /// Subtracted from every heat value.
    #[param(default = 8)]
    pub decay: u8,
}

impl Default for HeatMapFadeConfig {
    fn default() -> Self {
        Self { decay: 8 }
    }
}

pub struct HeatMapFade {
    pub(crate) config: HeatMapFadeConfig,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HighlightColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl HighlightColor {
    pub const RED: Self = Self { r: 255, g: 0, b: 0 };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HighlightMotionConfig {
    pub color: HighlightColor,
}

impl Default for HighlightMotionConfig {
    fn default() -> Self {
        Self {
            color: HighlightColor::RED,
        }
    }
}

pub struct HighlightMotionArgs<'a> {
    pub frame: &'a mut FrameLease,
    pub mask: &'a MaskFrame,
}

pub struct MotionHighlighter {
    pub(crate) config: HighlightMotionConfig,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum MotionHighlightBlendMode {
    #[default]
    Replace,
    SourceOver,
    Additive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionDrawBlendAlignment {
    pub replace: MotionHighlightBlendMode,
    pub source_over: MotionHighlightBlendMode,
    pub additive: MotionHighlightBlendMode,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct RunningAverageBackgroundConfig {
    /// Learning rate of the background mean.
    #[param(default = 0.05, range(0.0, 1.0))]
    pub alpha: f32,
    /// Foreground where the difference from the background exceeds this.
    #[param(default = 0)]
    pub threshold: u8,
    #[param(skip = LumaPolicy::PreferNative)]
    pub luma_policy: LumaPolicy,
    /// Which pixels update the model.
    #[param(default = BackgroundUpdatePolicy::AdaptAlways)]
    pub update_policy: BackgroundUpdatePolicy,
    /// Shadow handling.
    #[param(default = BackgroundShadowPolicy::Disabled)]
    pub shadow_policy: BackgroundShadowPolicy,
}

impl Default for RunningAverageBackgroundConfig {
    fn default() -> Self {
        Self {
            alpha: 0.05,
            threshold: 0,
            luma_policy: LumaPolicy::PreferNative,
            update_policy: BackgroundUpdatePolicy::AdaptAlways,
            shadow_policy: BackgroundShadowPolicy::Disabled,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum BackgroundUpdatePolicy {
    #[default]
    /// Every pixel updates the model.
    AdaptAlways,
    /// The model stays as it is.
    Freeze,
    /// Only background pixels update the model.
    AdaptUnchangedOnly,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum BackgroundShadowPolicy {
    #[default]
    Disabled,
    /// Slightly darker pixels count as shadow, not foreground.
    ConservativeDarker,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackgroundConfidence {
    pub value: f32,
}

pub struct RunningAverageBackgroundArgs<'a> {
    pub frame: &'a FrameLease,
    pub dst: &'a mut MotionMask,
}

pub struct RunningAverageBackground {
    pub(crate) config: RunningAverageBackgroundConfig,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) frames: u64,
    pub(crate) model: Vec<f32>,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct RunningVarianceBackgroundConfig {
    /// Learning rate of the background mean.
    #[param(default = 0.05, range(0.0, 1.0))]
    pub alpha: f32,
    /// Learning rate of the background variance.
    #[param(default = 0.05, range(0.0, 1.0))]
    pub variance_alpha: f32,
    /// Foreground where the difference from the background exceeds this and `sigma_threshold` deviations.
    #[param(default = 0)]
    pub threshold: u8,
    /// Foreground beyond this many standard deviations.
    #[param(default = 3.0, range(0.0, 100.0))]
    pub sigma_threshold: f32,
    /// Variance of a new model.
    #[param(default = 16.0, range(0.0, 65025.0))]
    pub initial_variance: f32,
    #[param(skip = LumaPolicy::PreferNative)]
    pub luma_policy: LumaPolicy,
    /// Which pixels update the model.
    #[param(default = BackgroundUpdatePolicy::AdaptAlways)]
    pub update_policy: BackgroundUpdatePolicy,
    /// Shadow handling.
    #[param(default = BackgroundShadowPolicy::Disabled)]
    pub shadow_policy: BackgroundShadowPolicy,
}

impl Default for RunningVarianceBackgroundConfig {
    fn default() -> Self {
        Self {
            alpha: 0.05,
            variance_alpha: 0.05,
            threshold: 0,
            sigma_threshold: 3.0,
            initial_variance: 16.0,
            luma_policy: LumaPolicy::PreferNative,
            update_policy: BackgroundUpdatePolicy::AdaptAlways,
            shadow_policy: BackgroundShadowPolicy::Disabled,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackgroundModelBoundary {
    RunningAverage,
    RunningVariance,
    MedianDeferred,
    MixtureDeferred,
}

pub struct RunningVarianceBackgroundArgs<'a> {
    pub frame: &'a FrameLease,
    pub dst: &'a mut MotionMask,
}

pub struct RunningVarianceBackground {
    pub(crate) config: RunningVarianceBackgroundConfig,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) frames: u64,
    pub(crate) mean: Vec<f32>,
    pub(crate) variance: Vec<f32>,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionBounds {
    pub min_x: usize,
    pub min_y: usize,
    pub max_x: usize,
    pub max_y: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionEnergySummary {
    pub width: usize,
    pub height: usize,
    pub total_pixels: usize,
    pub active_pixels: usize,
    pub energy_sum: u64,
    pub active_fraction: f32,
    pub mean_energy: f32,
    pub centroid: Option<(f32, f32)>,
    pub bounds: Option<MotionBounds>,
}

#[derive(Clone, Copy)]
pub(crate) struct MotionRun {
    pub(crate) y: usize,
    pub(crate) start_x: usize,
    pub(crate) end_x: usize,
    pub(crate) label: usize,
}

#[derive(Default)]
pub struct MotionRegionWorkspace {
    pub(crate) runs: Vec<MotionRun>,
    pub(crate) prev_row: Vec<MotionRun>,
    pub(crate) current_row: Vec<MotionRun>,
    pub(crate) parents: Vec<usize>,
    pub(crate) root_to_component: Vec<usize>,
}

/// Extracts connected motion regions from a motion mask, reusing its
/// workspace between calls.
pub struct MotionRegionExtractor {
    pub(crate) workspace: MotionRegionWorkspace,
    pub(crate) metrics: CvMetricsState,
}

impl MotionRegionWorkspace {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.runs.clear();
        self.prev_row.clear();
        self.current_row.clear();
        self.parents.clear();
        self.root_to_component.clear();
    }

    pub fn capacities(&self) -> MotionRegionWorkspaceCapacities {
        MotionRegionWorkspaceCapacities {
            runs: self.runs.capacity(),
            prev_row: self.prev_row.capacity(),
            current_row: self.current_row.capacity(),
            parents: self.parents.capacity(),
            root_to_component: self.root_to_component.capacity(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MotionRegionWorkspaceCapacities {
    pub runs: usize,
    pub prev_row: usize,
    pub current_row: usize,
    pub parents: usize,
    pub root_to_component: usize,
}

#[derive(Default)]
pub struct MotionRegionLifecycleWorkspace {
    pub(crate) used_components: Vec<bool>,
}

impl MotionRegionLifecycleWorkspace {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.used_components.clear();
    }

    pub fn capacity(&self) -> usize {
        self.used_components.capacity()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct SceneChangeConfig {
    /// Smallest luma change of a changed pixel.
    #[param(default = 32)]
    pub threshold: u8,
    #[param(skip = LumaPolicy::PreferNative)]
    pub luma_policy: LumaPolicy,
    /// How much of the score to compute.
    #[param(default = SceneChangeMode::FullReport)]
    pub mode: SceneChangeMode,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum SceneChangeMode {
    /// Only compute the absolute luma delta sum and derived mean/normalized
    /// score. This is the closest mode to OpenCV's `absdiff + sum` primitive.
    SumOnly,
    ScoreOnly,
    #[default]
    FullReport,
}

impl Default for SceneChangeConfig {
    fn default() -> Self {
        Self {
            threshold: 32,
            luma_policy: LumaPolicy::PreferNative,
            mode: SceneChangeMode::FullReport,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneChangeScore {
    pub width: usize,
    pub height: usize,
    pub total_pixels: usize,
    pub changed_pixels: usize,
    pub changed_fraction: f32,
    pub mean_abs_delta: f32,
    pub normalized_score: f32,
    pub max_delta: u8,
    pub high_delta_pixels: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneChangeReport {
    pub score: SceneChangeScore,
    pub histogram: [usize; 16],
}

/// Scores the luma change between two frames and records which kernel ran.
pub struct SceneChangeScorer {
    pub(crate) config: SceneChangeConfig,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionPoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlowVector {
    pub start: MotionPoint,
    pub end: MotionPoint,
    pub dx: f32,
    pub dy: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowMagnitudeOrientation {
    pub magnitude: f32,
    pub orientation_radians: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SparseFlowStatus {
    Pending,
    Tracked,
    OutOfBounds,
    LowTexture,
    NotConverged,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SparseFlowObservation {
    pub flow: FlowVector,
    pub status: SparseFlowStatus,
    pub error: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SparseLucasKanadeConfig {
    pub window_radius: u32,
    pub pyramid_levels: u8,
    pub max_iterations: u16,
    pub epsilon: f32,
    pub min_eigenvalue: f32,
    pub luma_policy: LumaPolicy,
}

impl Default for SparseLucasKanadeConfig {
    fn default() -> Self {
        Self {
            window_radius: 7,
            pyramid_levels: 3,
            max_iterations: 10,
            epsilon: 0.01,
            min_eigenvalue: 1e-4,
            luma_policy: LumaPolicy::PreferNative,
        }
    }
}

pub struct SparseLucasKanadeArgs<'a> {
    pub prev: &'a FrameLease,
    pub current: &'a FrameLease,
    pub points: &'a [MotionPoint],
}

/// [`SparseLucasKanadeArgs`] over borrowed frame views: frames of any pool,
/// or of no Eidos pool at all (a frame read through its entry and bytes).
#[derive(Clone, Copy)]
pub struct SparseLucasKanadeFrames<'a> {
    pub prev: FrameRef<'a>,
    pub current: FrameRef<'a>,
    pub points: &'a [MotionPoint],
}

impl<'a> From<SparseLucasKanadeArgs<'a>> for SparseLucasKanadeFrames<'a> {
    fn from(args: SparseLucasKanadeArgs<'a>) -> Self {
        Self {
            prev: args.prev.into(),
            current: args.current.into(),
            points: args.points,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SparseLucasKanadeStep {
    ValidateInputs,
    BuildImagePyramids,
    TrackCoarseToFine,
    RejectWeakOrDivergedTracks,
    EmitFlowVectors,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SparseLucasKanadePlan {
    pub width: usize,
    pub height: usize,
    pub point_count: usize,
    pub config: SparseLucasKanadeConfig,
    pub steps: Vec<SparseLucasKanadeStep>,
}

/// Plans sparse Lucas-Kanade tracking for a frame pair.
pub struct SparseLucasKanadePlanner {
    pub(crate) config: SparseLucasKanadeConfig,
    pub(crate) metrics: CvMetricsState,
}

/// Tracks sparse points between two frames with pyramidal Lucas-Kanade
/// (OpenCV `calcOpticalFlowPyrLK` semantics), keeping its pyramids and
/// derivative buffers between calls.
pub struct SparseLucasKanade {
    pub(crate) config: SparseLucasKanadeConfig,
    pub(crate) metrics: CvMetricsState,
    pub(crate) workspace: crate::flow::LucasKanadeWorkspace,
}

/// The caller's name for a frame's pixels, for
/// [`SparseLucasKanade::track_chained_into`]: give the same generation to
/// the same pixels every time they are passed, and a different one to any
/// other pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameGeneration(pub u64);

/// Where a [`SparseLucasKanade`] tracker's work and time went, summed over its
/// calls since [`SparseLucasKanade::reset_stage_stats`]. The counts are always
/// kept; the nanoseconds need the `stage-timing` feature and are zero without
/// it. Pyramid level `0` is the full-size level; deeper levels past the
/// sixteenth share the last slot.
///
/// `build_ns` is the pyramid build of each call; `prep_ns` the previous
/// window's sampling and gradient matrix per point and level; `iterate_ns`
/// the Newton iterations; `error_ns` the final error of each point.
/// `full_iterations` counts the point-levels that used every iteration of
/// the limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SparseLucasKanadeStages {
    pub calls: u64,
    pub points: u64,
    pub build_ns: u64,
    pub prep_ns: u64,
    pub iterate_ns: u64,
    pub error_ns: u64,
    pub point_levels: [u64; 16],
    pub iterations: [u64; 16],
    pub full_iterations: [u64; 16],
}

/// The largest [`DenseBlockMatchingConfig::block_radius`]: past it a
/// block's sum of absolute differences (the `u32` cost) could overflow.
pub const DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS: u32 = 2047;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DenseBlockMatchingConfig {
    /// Blocks are `2 * block_radius + 1` pixels square; 1 to
    /// [`DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS`], larger radii are refused.
    pub block_radius: u32,
    pub search_radius: u32,
    pub stride: u32,
    pub luma_policy: LumaPolicy,
}

impl Default for DenseBlockMatchingConfig {
    fn default() -> Self {
        Self {
            block_radius: 4,
            search_radius: 8,
            stride: 4,
            luma_policy: LumaPolicy::PreferNative,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenseBlockMatchingStep {
    ValidateInputs,
    BuildSearchGrid,
    CompareCandidateBlocks,
    EmitDenseFlowField,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DenseBlockMatchingPlan {
    pub width: usize,
    pub height: usize,
    pub grid_width: usize,
    pub grid_height: usize,
    pub config: DenseBlockMatchingConfig,
    pub steps: Vec<DenseBlockMatchingStep>,
}

/// Plans dense block matching for a frame pair.
pub struct DenseBlockMatchingPlanner {
    pub(crate) config: DenseBlockMatchingConfig,
    pub(crate) metrics: CvMetricsState,
}

/// Block-matches a frame pair on a grid, keeping its packed luma between
/// calls.
pub struct DenseBlockMatcher {
    pub(crate) config: DenseBlockMatchingConfig,
    pub(crate) metrics: CvMetricsState,
    pub(crate) prev: Vec<u8>,
    pub(crate) current: Vec<u8>,
}

/// A block-matching flow field: one vector per grid point, row-major, the
/// grid point at `(gx * stride, gy * stride)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenseFlowField {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub grid_width: usize,
    pub grid_height: usize,
    pub vectors: Vec<FlowVector>,
    /// The best match's sum of absolute differences, per vector.
    pub costs: Vec<u32>,
}

impl DenseFlowField {
    /// The vector of grid point `(gx, gy)`.
    pub fn vector(&self, gx: usize, gy: usize) -> Option<FlowVector> {
        (gx < self.grid_width && gy < self.grid_height)
            .then(|| self.vectors.get(gy * self.grid_width + gx).copied())
            .flatten()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PyramidalFlowBoundary {
    ComposeSparseAndDensePlans,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionRegionLifecycleConfig {
    pub max_missing_frames: u32,
    pub merge_distance: u32,
}

impl Default for MotionRegionLifecycleConfig {
    fn default() -> Self {
        Self {
            max_missing_frames: 3,
            merge_distance: 8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionRegionTrack {
    pub id: u32,
    pub bounds: MotionBounds,
    pub age_frames: u32,
    pub missing_frames: u32,
    pub active: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MotionRegionTracks {
    pub items: Vec<MotionRegionTrack>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MotionRegionLifecycleReport {
    pub matched: usize,
    pub created: usize,
    pub removed: usize,
}
