#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvMetricsState, FourCc, FrameLease, MaskFrame};
use eidos_frame::FrameRoi;
use eidos_scratch::Scratch;

mod bitmask;
mod components;
mod run_records;
mod runs;

pub use bitmask::BitMaskImage;
pub use components::{
    BinaryRepresentation, CclBandBoundaryRun, CclBandComponent, CclBandPlan, CclBandRange,
    CclBoundaryMerge, CclWorkspace, Component, ComponentFeature, ComponentFeatures,
    ComponentFilterArgs, ComponentFilterConfig, ComponentMoments, ComponentNormalizedMoments,
    ComponentRunSpan, Components, ConnectedComponents, ConnectedComponentsAlgorithm,
    ConnectedComponentsArgs, ConnectedComponentsDiagnostics, ConnectedComponentsRoiArgs,
    Connectivity, LabelImage, LabelImageFormat, LabelStorage,
};
pub(crate) use components::{CompactComponentRun, ComponentRun, ProvisionalComponent};
pub use run_records::{
    BinaryTraceRun, ComponentRowRunRecord, ComponentRunRecord, PackedComponentRun,
};
pub(crate) use runs::append_bit_runs;
pub(crate) use runs::append_mask_row_compact_runs;
pub use runs::{BinaryRun, CompactRunImage, RowRun, RunImage};

/// Reusable local-stat threshold workspace.
///
/// This is intentionally an alias over the shared scratch arena so callers can
/// name and retain local threshold working memory without coupling to a specific
/// local-stat algorithm variant.
pub type LocalStatsWorkspace = Scratch;

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum MorphologyOp {
    Erode,
    Dilate,
    /// Erode then dilate: removes small foreground specks.
    Open,
    /// Dilate then erode: fills small holes.
    Close,
    /// Dilation minus erosion: the outline.
    Gradient,
    /// Mask minus its opening.
    TopHat,
    /// Closing minus the mask.
    BlackHat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ThresholdConfig {
    /// Smallest foreground luma.
    #[param(default = 128)]
    pub level: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct AdaptiveThresholdConfig {
    /// Window radius in pixels; the window is `2 * radius + 1` wide.
    #[param(default = 3, range(1, 63))]
    pub radius: usize,
    /// Subtracted from the local mean.
    #[param(default = 7, range(-255, 255))]
    pub offset: i16,
}

impl AdaptiveThresholdConfig {
    pub fn from_opencv_block_size(block_size: usize, offset: i16) -> Option<Self> {
        if block_size < 3 || block_size.is_multiple_of(2) {
            return None;
        }
        Some(Self {
            radius: block_size / 2,
            offset,
        })
    }

    pub fn opencv_block_size(self) -> usize {
        self.radius.saturating_mul(2).saturating_add(1)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum ThresholdPolarity {
    #[default]
    /// Foreground where the test holds.
    Binary,
    /// Foreground where it does not.
    BinaryInv,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct BradleyRothThresholdConfig {
    /// Window radius in pixels.
    #[param(default = 7, range(1, 255))]
    pub radius: usize,
    /// Foreground when brighter than the local mean less this fraction, in thousandths.
    #[param(default = 150, range(0, 1000))]
    pub sensitivity_milli: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoxLocalHighPassThresholdConfig {
    pub radius: usize,
    pub dark_contrast: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct MeanSauvolaCascadeThresholdConfig {
    /// Window radius in pixels.
    #[param(default = 7, range(1, 255))]
    pub radius: usize,
    /// Added to each pixel before it is compared with the local mean.
    #[param(default = 7, range(-255, 255))]
    pub mean_offset: i16,
    /// Sauvola `k` of the second stage, in thousandths.
    #[param(default = 340, range(-2000, 2000))]
    pub sauvola_k_milli: i16,
    /// Pixels within this luma margin of the local mean go to the Sauvola stage; the others are decided by the mean.
    #[param(default = 8)]
    pub confidence_margin: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaskSpec {
    pub timestamp: u64,
    pub stride_alignment: Option<usize>,
    pub plane_alignment: Option<usize>,
}

pub struct ThresholdArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
}

pub enum MaskOutput<'a> {
    Borrowed(&'a mut MaskFrame),
    Alloc(MaskSpec),
}

pub struct ThresholdOutputArgs<'a> {
    pub src: &'a FrameLease,
    pub output: MaskOutput<'a>,
}

#[allow(clippy::large_enum_variant)]
pub enum MaskOutputResult<'a> {
    Borrowed(&'a mut MaskFrame),
    Allocated(MaskFrame),
}

pub struct InvertMaskArgs<'a> {
    pub mask: &'a mut MaskFrame,
}

pub struct OtsuThresholdArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
}

pub struct RoiThresholdArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
    pub roi: FrameRoi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct LocalThresholdConfig {
    /// Window radius in pixels.
    #[param(default = 7, range(1, 255))]
    pub radius: usize,
    /// `k`, in thousandths.
    #[param(default = 340, range(-2000, 2000))]
    pub k_milli: i16,
}

pub struct MaskCopyArgs<'a> {
    pub src: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
    pub roi: Option<FrameRoi>,
}

pub struct MaskFillArgs<'a> {
    pub mask: &'a mut MaskFrame,
    pub value: u8,
    pub roi: Option<FrameRoi>,
}

pub struct MaskSparseApplyArgs<'a> {
    pub src: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
    pub value: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum GrayscaleArithmeticOp {
    /// `|lhs - rhs|`.
    AbsDiff,
    SaturatingAdd,
    SaturatingSubtract,
    Min,
    Max,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrayscaleArithmeticConfig {
    pub op: GrayscaleArithmeticOp,
    pub threshold: Option<u8>,
}

pub struct GrayscaleArithmeticArgs<'a> {
    pub lhs: &'a FrameLease,
    pub rhs: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
}

pub struct GrayscaleArithmetic {
    pub(crate) config: GrayscaleArithmeticConfig,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct HysteresisThresholdConfig {
    /// Weak foreground: at least this, connected to strong foreground.
    #[param(default = 64)]
    pub low: u8,
    /// Strong foreground.
    #[param(default = 128)]
    pub high: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HysteresisThresholdDiagnostics {
    pub classified_pixels: usize,
    pub initial_strong_pixels: usize,
    pub initial_weak_pixels: usize,
    pub promoted_weak_pixels: usize,
    pub queue_high_water: usize,
    pub classify_time_ns: u128,
    pub propagation_time_ns: u128,
    pub finalize_time_ns: u128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum MaskCombineOp {
    And,
    Or,
    Xor,
    /// `lhs` and not `rhs`.
    Subtract,
    /// `rhs`.
    Replace,
}

pub struct MaskCombineArgs<'a> {
    pub lhs: &'a MaskFrame,
    pub rhs: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
}

pub struct MaskCombine {
    pub(crate) op: MaskCombineOp,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct MorphologyConfig {
    /// Operation.
    #[param(default = MorphologyOp::Open, name = "operation")]
    pub op: MorphologyOp,
    /// Structuring element radius; the square is `2 * radius + 1` wide.
    #[param(default = 1, range(0, 63))]
    pub radius: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MorphologyKernel {
    Rect {
        radius: usize,
    },
    Cross {
        radius: usize,
    },
    Ellipse {
        radius: usize,
    },
    Binary {
        width: usize,
        height: usize,
        anchor_x: usize,
        anchor_y: usize,
        values: Vec<u8>,
    },
}

impl MorphologyKernel {
    pub fn rect(radius: usize) -> Self {
        Self::Rect { radius }
    }

    pub fn cross(radius: usize) -> Self {
        Self::Cross { radius }
    }

    pub fn ellipse(radius: usize) -> Self {
        Self::Ellipse { radius }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MorphologyKernelConfig {
    pub op: MorphologyOp,
    pub kernel: MorphologyKernel,
}

pub struct MorphologyArgs<'a> {
    pub src: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
}

pub struct Morphology {
    pub(crate) config: MorphologyConfig,
    pub(crate) metrics: CvMetricsState,
    pub(crate) temp_a: Option<MaskFrame>,
    pub(crate) temp_b: Option<MaskFrame>,
    pub(crate) packed_src: BitMaskImage,
    pub(crate) packed_a: BitMaskImage,
    pub(crate) packed_b: BitMaskImage,
    pub(crate) row_ring: Vec<u8>,
    pub(crate) kernel_offsets: Vec<(isize, isize)>,
    pub(crate) kernel_offsets_source: Option<MorphologyKernel>,
    pub(crate) separable_rows: crate::ops::RectScratchPool,
}

/// Fixed 3x3 grayscale morphology operation.
///
/// Unlike [`Morphology`], this operation preserves grayscale extrema instead
/// of treating every non-zero sample as binary foreground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum GrayscaleMorphology3x3Op {
    /// Window minimum.
    Erode,
    /// Window maximum.
    Dilate,
    /// Window maximum minus minimum.
    Gradient,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct GrayscaleMorphology3x3Config {
    /// Operation over the 3x3 window.
    #[param(default = GrayscaleMorphology3x3Op::Dilate, name = "operation")]
    pub op: GrayscaleMorphology3x3Op,
}

pub struct GrayscaleMorphology3x3Args<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
}

pub struct GrayscaleMorphology3x3 {
    pub(crate) config: GrayscaleMorphology3x3Config,
    pub(crate) metrics: CvMetricsState,
    pub(crate) rows: crate::ops::RectScratchPool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum HitOrMissValue {
    /// Either.
    Any,
    Foreground,
    Background,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HitOrMissKernel {
    pub width: usize,
    pub height: usize,
    pub anchor_x: usize,
    pub anchor_y: usize,
    pub values: Vec<HitOrMissValue>,
}

pub struct HitOrMissArgs<'a> {
    pub src: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
}

pub struct HitOrMiss {
    pub(crate) kernel: HitOrMissKernel,
    pub(crate) offsets: Vec<HitOrMissOffset>,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

#[derive(Clone, Copy)]
pub(crate) struct HitOrMissOffset {
    pub(crate) dx: isize,
    pub(crate) dy: isize,
    pub(crate) expected: HitOrMissValue,
}

pub struct MorphologicalReconstructionArgs<'a> {
    pub marker: &'a MaskFrame,
    pub mask: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
}

pub struct MorphologicalReconstruction {
    pub(crate) connectivity: Connectivity,
    pub(crate) current: Vec<u8>,
    pub(crate) queue: Vec<u32>,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct MaskDownscaleConfig {
    /// Downscale factor; a destination pixel is foreground when any source pixel of its block is.
    #[param(default = 2, range(1, 64))]
    pub factor: u32,
}

pub struct MaskDownscaleArgs<'a> {
    pub src: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
}

pub struct MaskDownscale {
    pub(crate) config: MaskDownscaleConfig,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct NeighborhoodConfig {
    /// Window radius; the window is `2 * radius + 1` wide.
    #[param(default = 1, range(0, 31))]
    pub radius: u32,
    /// Neighbour count of the decision; 0 picks the op default (majority: half the window plus one).
    #[param(default = 0, range(0, 16129))]
    pub threshold: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct AreaCleanupConfig {
    /// Largest area affected, in pixels.
    #[param(default = 16, range(0, 100000000))]
    pub max_area: u32,
}

pub struct MaskInPlaceArgs<'a> {
    pub mask: &'a mut MaskFrame,
}

pub struct SeededFloodFillArgs<'a> {
    pub mask: &'a mut MaskFrame,
    pub seed_x: u32,
    pub seed_y: u32,
}

pub struct SeededFloodFillRoiArgs<'a> {
    pub mask: &'a mut MaskFrame,
    pub seed_x: u32,
    pub seed_y: u32,
    pub roi: FrameRoi,
}

pub struct FloodFillOutputArgs<'a> {
    pub src: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
    pub seed_x: u32,
    pub seed_y: u32,
}

pub struct LumaFloodFillArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
    pub seed_x: u32,
    pub seed_y: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct SeededFloodFillConfig {
    /// Value written into the filled region.
    #[param(default = 255)]
    pub fill: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloodFillOutputMode {
    Fill { value: u8 },
    Copy,
    Mask,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LumaFloodFillConfig {
    pub tolerance: u8,
    pub output: FloodFillOutputMode,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloodFillDiagnostics {
    pub filled_pixels: u32,
    pub queue_high_water: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskLumaFormatPolicy {
    SupportedLumaAccess,
    UnsupportedBayer,
    UnsupportedHighBitDepth,
    UnsupportedFormat,
}

impl MaskLumaFormatPolicy {
    pub fn for_fourcc(fourcc: FourCc) -> Self {
        match eidos_frame::FrameFormatClass::from_fourcc(fourcc) {
            eidos_frame::FrameFormatClass::Luma8
            | eidos_frame::FrameFormatClass::PackedColor(_)
            | eidos_frame::FrameFormatClass::Nv12
            | eidos_frame::FrameFormatClass::Nv21
            | eidos_frame::FrameFormatClass::I420
            | eidos_frame::FrameFormatClass::Yv12
            | eidos_frame::FrameFormatClass::Yuyv
            | eidos_frame::FrameFormatClass::Uyvy => Self::SupportedLumaAccess,
            eidos_frame::FrameFormatClass::Bayer(_) => Self::UnsupportedBayer,
            eidos_frame::FrameFormatClass::HighBitDepth(_) => Self::UnsupportedHighBitDepth,
            _ => Self::UnsupportedFormat,
        }
    }
}

pub struct DistanceTransformArgs<'a> {
    pub src: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum DistanceMetric {
    /// City-block distance.
    L1,
    Chessboard,
    /// Euclidean distance.
    L2,
    /// Signed Euclidean distance around 128: inside above, outside below.
    #[param(name = "signed_l2_bias128")]
    SignedL2Bias128,
}

impl DistanceMetric {
    pub fn algorithm_name(self) -> &'static str {
        match self {
            Self::L1 => "two-pass city-block L1 distance transform",
            Self::Chessboard => "two-pass chessboard/L-infinity distance transform",
            Self::L2 => {
                "Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap"
            }
            Self::SignedL2Bias128 => {
                "signed Felzenszwalb-Huttenlocher Euclidean distance transform, bias-128 u8 encoding"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistanceLabelPolicy {
    NotProduced,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct WatershedPrepConfig {
    /// Smallest distance to the background of a seed pixel.
    #[param(default = 2)]
    pub min_seed_distance: u8,
    /// Distance transform.
    #[param(default = WatershedPrepAlgorithm::ExactL2FelzenszwalbHuttenlocherThreshold)]
    pub algorithm: WatershedPrepAlgorithm,
}

impl WatershedPrepConfig {
    pub fn exact_l2(min_seed_distance: u8) -> Self {
        Self {
            min_seed_distance,
            algorithm: WatershedPrepAlgorithm::ExactL2FelzenszwalbHuttenlocherThreshold,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum WatershedPrepAlgorithm {
    /// Exact Euclidean distance (Felzenszwalb-Huttenlocher), thresholded.
    #[param(name = "exact_l2")]
    ExactL2FelzenszwalbHuttenlocherThreshold,
}

impl WatershedPrepAlgorithm {
    pub fn name(self) -> &'static str {
        match self {
            Self::ExactL2FelzenszwalbHuttenlocherThreshold => {
                "Felzenszwalb-Huttenlocher squared Euclidean distance transform with exact seed threshold"
            }
        }
    }
}

pub struct HoleFill {
    pub(crate) scratch: Scratch,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Default)]
pub(crate) struct BorderClearState;

impl BorderClearState {
    pub(crate) fn scratch_capacity_bytes(&self) -> usize {
        0
    }
}

pub struct BorderClear {
    pub(crate) scratch: Scratch,
    pub(crate) state: BorderClearState,
    pub(crate) metrics: CvMetricsState,
}

pub struct SeededFloodFill {
    pub(crate) config: SeededFloodFillConfig,
    pub(crate) scratch: Scratch,
    pub(crate) diagnostics: FloodFillDiagnostics,
    pub(crate) metrics: CvMetricsState,
}

pub struct ToleranceLumaFloodFill {
    pub(crate) config: LumaFloodFillConfig,
    pub(crate) scratch: Scratch,
    pub(crate) diagnostics: FloodFillDiagnostics,
    pub(crate) metrics: CvMetricsState,
}

pub struct DistanceTransform {
    pub(crate) scratch: Scratch,
    pub(crate) signed_inverted: Option<MaskFrame>,
    pub(crate) signed_inside: Option<MaskFrame>,
    pub(crate) l2: crate::filters::baseline::L2Columns,
    pub(crate) metrics: CvMetricsState,
}

pub struct RemoveSmallNoise {
    pub(crate) config: AreaCleanupConfig,
    pub(crate) components: ConnectedComponents,
    pub(crate) selected_labels: Vec<u32>,
    pub(crate) metrics: CvMetricsState,
}

pub struct RemoveSmallHoles {
    pub(crate) config: AreaCleanupConfig,
    pub(crate) scratch: Scratch,
    pub(crate) border_state: BorderClearState,
    pub(crate) background: Option<MaskFrame>,
    pub(crate) components: ConnectedComponents,
    pub(crate) selected_labels: Vec<u32>,
    pub(crate) metrics: CvMetricsState,
}

pub struct WatershedPrep {
    pub(crate) config: WatershedPrepConfig,
    pub(crate) distance: DistanceTransform,
    pub(crate) metrics: CvMetricsState,
}

pub struct MajorityFilter {
    pub(crate) config: NeighborhoodConfig,
    pub(crate) integral: Vec<u32>,
    pub(crate) output: Vec<u8>,
    pub(crate) copy: eidos_frame::derived_luma::DerivedLumaPlane,
    pub(crate) metrics: CvMetricsState,
}

pub struct SparsePruner {
    pub(crate) config: NeighborhoodConfig,
    pub(crate) integral: Vec<u32>,
    pub(crate) output: Vec<u8>,
    pub(crate) copy: eidos_frame::derived_luma::DerivedLumaPlane,
    pub(crate) metrics: CvMetricsState,
}

pub struct Skeletonize {
    pub(crate) config: SkeletonizeConfig,
    pub(crate) metrics: CvMetricsState,
    pub(crate) eroded: Option<MaskFrame>,
    pub(crate) next: Option<MaskFrame>,
    pub(crate) zhang_suen_current: Vec<u8>,
    pub(crate) zhang_suen_deletes: Vec<u8>,
    pub(crate) zhang_suen_plane: Vec<u8>,
    pub(crate) zhang_suen_row_marks: Vec<[u32; 3]>,
    pub(crate) zhang_suen_scan_c: Vec<ZhangSuenRowRange>,
    pub(crate) zhang_suen_active_c: Vec<u32>,
    pub(crate) zhang_suen_marks_u16: Vec<u16>,
    pub(crate) zhang_suen_marks_u32: Vec<u32>,
    pub(crate) zhang_suen_scan_a: Vec<ZhangSuenRowRange>,
    pub(crate) zhang_suen_scan_b: Vec<ZhangSuenRowRange>,
    pub(crate) zhang_suen_active_a: Vec<u32>,
    pub(crate) zhang_suen_active_b: Vec<u32>,
}

#[derive(Clone, Copy)]
pub(crate) struct ZhangSuenRowRange {
    pub(crate) min_x: u32,
    pub(crate) max_x: u32,
}

impl ZhangSuenRowRange {
    pub(crate) fn empty() -> Self {
        Self {
            min_x: u32::MAX,
            max_x: 0,
        }
    }

    pub(crate) fn is_empty(self) -> bool {
        self.min_x == u32::MAX
    }

    pub(crate) fn include(&mut self, min_x: usize, max_x: usize) {
        self.min_x = self.min_x.min(min_x as u32);
        self.max_x = self.max_x.max(max_x as u32);
    }

    pub(crate) fn width(self) -> usize {
        if self.is_empty() {
            return 0;
        }
        self.max_x.saturating_sub(self.min_x).saturating_add(1) as usize
    }

    pub(crate) fn min_x(self) -> usize {
        self.min_x as usize
    }

    pub(crate) fn max_x(self) -> usize {
        self.max_x as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct SkeletonizeConfig {
    /// Thinning algorithm.
    #[param(default = SkeletonizeAlgorithm::IterativeMorphology)]
    pub algorithm: SkeletonizeAlgorithm,
}

impl SkeletonizeConfig {
    pub fn iterative_morphology() -> Self {
        Self {
            algorithm: SkeletonizeAlgorithm::IterativeMorphology,
        }
    }

    pub fn zhang_suen() -> Self {
        Self {
            algorithm: SkeletonizeAlgorithm::ZhangSuenThinning,
        }
    }
}

impl Default for SkeletonizeConfig {
    fn default() -> Self {
        Self::iterative_morphology()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum SkeletonizeAlgorithm {
    /// Repeated erosion and opening.
    IterativeMorphology,
    /// Zhang-Suen thinning.
    #[param(name = "zhang_suen")]
    ZhangSuenThinning,
}

impl SkeletonizeAlgorithm {
    pub fn name(self) -> &'static str {
        match self {
            Self::IterativeMorphology => "iterative binary morphology skeletonization",
            Self::ZhangSuenThinning => "Zhang-Suen binary thinning",
        }
    }
}

#[derive(eidos_core::OpParams)]
pub struct GradientGateConfig {
    /// Gradient window radius; 0 turns the gate off.
    #[param(default = 1, range(0, 15))]
    pub radius: usize,
    /// Weakest luma gradient that keeps a foreground pixel; 0 turns the gate off.
    #[param(default = 16)]
    pub min_gradient: u8,
}

pub struct GradientGateArgs<'a> {
    pub mask: &'a mut MaskFrame,
    pub gray: &'a FrameLease,
}

pub struct GradientGate {
    pub(crate) config: GradientGateConfig,
    pub(crate) gray_mask: Option<MaskFrame>,
    pub(crate) gradient: Option<MaskFrame>,
    pub(crate) morphology: Morphology,
    pub(crate) metrics: CvMetricsState,
}

pub struct ThresholdLuma {
    pub(crate) config: ThresholdConfig,
    pub(crate) metrics: CvMetricsState,
}

/// A compact-runs threshold pass over a frame whose rows arrive top to
/// bottom, from [`AdaptiveMeanThreshold::begin_compact_runs_slices`]: the
/// route chosen for the frame, where it stands, and the buffers it carries
/// between slices. It owns those buffers, so the threshold can run other
/// calls between slices.
#[derive(Clone, Debug)]
pub struct CompactRunSlices {
    pub(crate) route: crate::threshold::SlicedRunsRoute,
    pub(crate) polarity: crate::ThresholdPolarity,
    pub(crate) window: Vec<u8>,
    pub(crate) column_sums: Vec<u16>,
    pub(crate) height: usize,
    pub(crate) rows_done: usize,
}

impl Default for CompactRunSlices {
    fn default() -> Self {
        Self {
            route: crate::threshold::SlicedRunsRoute::Whole { done: true },
            polarity: crate::ThresholdPolarity::Binary,
            window: Vec::new(),
            column_sums: Vec::new(),
            height: 0,
            rows_done: 0,
        }
    }
}

impl CompactRunSlices {
    /// Destination rows finished: their runs are final and readable.
    pub fn rows_done(&self) -> usize {
        self.rows_done
    }

    /// Every row is finished.
    pub fn is_finished(&self) -> bool {
        self.rows_done >= self.height
    }
}

pub struct AdaptiveMeanThreshold {
    pub(crate) config: AdaptiveThresholdConfig,
    pub(crate) scratch: Scratch,
    pub(crate) roi_column_sums: Vec<u32>,
    pub(crate) luma_row_ring: Vec<u8>,
    pub(crate) luma_row_tags: Vec<usize>,
    pub(crate) diagnostics: AdaptiveMeanThresholdDiagnostics,
    pub(crate) parallel: crate::threshold::ParallelWindow,
    pub(crate) metrics: CvMetricsState,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AdaptiveMeanThresholdDiagnostics {
    /// Box filter, vertical part: column sums of the first window rows.
    pub column_init_ns: u128,
    /// Box filter, vertical part: sliding the column sums down a row.
    pub column_update_ns: u128,
    /// Horizontal box sums and the threshold of each row; with
    /// `threshold_runs_fused` also the run building, which the row kernel
    /// does in the same pass.
    pub threshold_rows_ns: u128,
    /// Run building from a thresholded row, where it is a pass of its own
    /// (the vector window route of the compact-run entry); zero when fused.
    pub runs_ns: u128,
    /// The row kernel emits the runs while it thresholds (`threshold_rows_ns`
    /// holds both).
    pub threshold_runs_fused: bool,
    pub rows_processed: usize,
}

pub struct AdaptiveGaussianThreshold {
    pub(crate) config: AdaptiveThresholdConfig,
    pub(crate) scratch: Scratch,
    pub(crate) column_sums: Vec<u64>,
    pub(crate) radius3_column_sums: Vec<u16>,
    pub(crate) radius3_packed_column_sums: Vec<u16>,
    pub(crate) luma_row_ring: Vec<u8>,
    pub(crate) luma_row_tags: Vec<usize>,
    pub(crate) parallel: crate::threshold::ParallelWindow,
    pub(crate) metrics: CvMetricsState,
}

pub struct BradleyRothThreshold {
    pub(crate) config: BradleyRothThresholdConfig,
    pub(crate) integral: Vec<u32>,
    pub(crate) column_planes: Vec<u8>,
    pub(crate) parallel: crate::threshold::ParallelWindow,
    pub(crate) metrics: CvMetricsState,
}

pub struct BoxLocalHighPassThreshold {
    pub(crate) config: BoxLocalHighPassThresholdConfig,
    pub(crate) threshold: AdaptiveMeanThreshold,
}

pub struct MeanSauvolaCascadeThreshold {
    pub(crate) config: MeanSauvolaCascadeThresholdConfig,
    pub(crate) scratch: Scratch,
    pub(crate) column_sums: Vec<u32>,
    pub(crate) column_squared_sums: Vec<u64>,
    pub(crate) window: eidos_frame::window_stats::WindowStatsBuffers,
    pub(crate) parallel: crate::threshold::ParallelWindow,
    pub(crate) metrics: CvMetricsState,
}

pub struct HysteresisThreshold {
    pub(crate) config: HysteresisThresholdConfig,
    pub(crate) scratch: Scratch,
    pub(crate) diagnostics: HysteresisThresholdDiagnostics,
    pub(crate) metrics: CvMetricsState,
}

pub struct TriangleThreshold {
    pub(crate) histogram: [u32; 256],
    pub(crate) metrics: CvMetricsState,
}

pub struct SauvolaThreshold {
    pub(crate) config: LocalThresholdConfig,
    pub(crate) scratch: Scratch,
    pub(crate) window: eidos_frame::window_stats::WindowStatsBuffers,
    pub(crate) parallel: crate::threshold::ParallelWindow,
    pub(crate) metrics: CvMetricsState,
}

pub struct NiblackThreshold {
    pub(crate) config: LocalThresholdConfig,
    pub(crate) scratch: Scratch,
    pub(crate) window: eidos_frame::window_stats::WindowStatsBuffers,
    pub(crate) parallel: crate::threshold::ParallelWindow,
    pub(crate) metrics: CvMetricsState,
}

pub struct IntegralSauvolaThreshold {
    pub(crate) config: LocalThresholdConfig,
    pub(crate) integral: Vec<u32>,
    pub(crate) squared_integral: Vec<u64>,
    pub(crate) window: eidos_frame::window_stats::WindowStatsBuffers,
    pub(crate) parallel: crate::threshold::ParallelWindow,
    pub(crate) metrics: CvMetricsState,
}

pub struct IntegralNiblackThreshold {
    pub(crate) config: LocalThresholdConfig,
    pub(crate) integral: Vec<u32>,
    pub(crate) squared_integral: Vec<u64>,
    pub(crate) window: eidos_frame::window_stats::WindowStatsBuffers,
    pub(crate) parallel: crate::threshold::ParallelWindow,
    pub(crate) metrics: CvMetricsState,
}

pub struct MaskCopy {
    pub(crate) metrics: CvMetricsState,
}

pub struct MaskFill {
    pub(crate) metrics: CvMetricsState,
}

pub struct MaskSparseApply {
    pub(crate) metrics: CvMetricsState,
}
