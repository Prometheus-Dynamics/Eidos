use eidos_core::{CvMetricsState, FourCc, FrameLease, MaskFrame};
use eidos_frame::FrameRoi;
use eidos_scratch::Scratch;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MorphologyOp {
    Erode,
    Dilate,
    Open,
    Close,
    Gradient,
    TopHat,
    BlackHat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThresholdConfig {
    pub level: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdaptiveThresholdConfig {
    pub radius: usize,
    pub offset: i16,
}

impl AdaptiveThresholdConfig {
    pub fn from_opencv_block_size(block_size: usize, offset: i16) -> Option<Self> {
        if block_size < 3 || block_size % 2 == 0 {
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThresholdPolarity {
    #[default]
    Binary,
    BinaryInv,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BradleyRothThresholdConfig {
    pub radius: usize,
    pub sensitivity_milli: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoxLocalHighPassThresholdConfig {
    pub radius: usize,
    pub dark_contrast: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeanSauvolaCascadeThresholdConfig {
    pub radius: usize,
    pub mean_offset: i16,
    pub sauvola_k_milli: i16,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalThresholdConfig {
    pub radius: usize,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrayscaleArithmeticOp {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HysteresisThresholdConfig {
    pub low: u8,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskCombineOp {
    And,
    Or,
    Xor,
    Subtract,
    Replace,
}

pub struct MaskCombineArgs<'a> {
    pub lhs: &'a MaskFrame,
    pub rhs: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
}

pub struct MaskCombine {
    pub(crate) op: MaskCombineOp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MorphologyConfig {
    pub op: MorphologyOp,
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
    pub(crate) temp_a: Option<MaskFrame>,
    pub(crate) temp_b: Option<MaskFrame>,
    pub(crate) row_ring: Vec<u8>,
    pub(crate) kernel_offsets: Vec<(isize, isize)>,
    pub(crate) kernel_offsets_source: Option<MorphologyKernel>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitOrMissValue {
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
}

pub struct ConnectedComponentsArgs<'a> {
    pub mask: &'a MaskFrame,
}

pub struct ConnectedComponentsRoiArgs<'a> {
    pub mask: &'a MaskFrame,
    pub roi: FrameRoi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connectivity {
    Four,
    Eight,
}

pub struct ComponentFilterArgs<'a> {
    pub mask: &'a mut MaskFrame,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentFilterConfig {
    pub min_area: Option<u32>,
    pub max_area: Option<u32>,
    pub min_width: Option<u32>,
    pub max_width: Option<u32>,
    pub min_height: Option<u32>,
    pub max_height: Option<u32>,
    pub min_extent_percent: Option<u32>,
    pub max_extent_percent: Option<u32>,
    pub min_aspect_x100: Option<u32>,
    pub max_aspect_x100: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Components {
    pub items: Vec<Component>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Component {
    pub label: u32,
    pub area: u32,
    pub min_x: u32,
    pub min_y: u32,
    pub max_x: u32,
    pub max_y: u32,
}

impl Component {
    pub fn width(self) -> u32 {
        self.max_x.saturating_sub(self.min_x).saturating_add(1)
    }

    pub fn height(self) -> u32 {
        self.max_y.saturating_sub(self.min_y).saturating_add(1)
    }
}

pub struct ConnectedComponents {
    pub(crate) labels: Vec<u32>,
    pub(crate) queue: Vec<usize>,
    pub(crate) runs: Vec<ComponentRun>,
    pub(crate) previous_runs: Vec<ComponentRun>,
    pub(crate) current_runs: Vec<ComponentRun>,
    pub(crate) compact_previous_runs: Vec<CompactComponentRun>,
    pub(crate) compact_current_runs: Vec<CompactComponentRun>,
    pub(crate) parent_labels: Vec<u32>,
    pub(crate) compact_parent_labels: Vec<u16>,
    pub(crate) final_labels: Vec<u32>,
    pub(crate) filter_label_marks: Vec<u32>,
    pub(crate) top_component_scratch: Vec<Component>,
    pub(crate) provisional_components: Vec<ProvisionalComponent>,
    pub(crate) filter_generation: u32,
    pub(crate) components: Components,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) origin_x: u32,
    pub(crate) origin_y: u32,
    pub(crate) connectivity: Connectivity,
    pub(crate) algorithm: ConnectedComponentsAlgorithm,
    pub(crate) diagnostics: ConnectedComponentsDiagnostics,
}

/// Reusable local-stat threshold workspace.
///
/// This is intentionally an alias over the shared scratch arena so callers can
/// name and retain local threshold working memory without coupling to a specific
/// local-stat algorithm variant.
pub type LocalStatsWorkspace = Scratch;

/// Reusable connected-component labeling workspace.
///
/// `ConnectedComponents` owns the run buffers, union-find labels, optional
/// label image, queues, and component output storage needed across CCL passes.
pub type CclWorkspace = ConnectedComponents;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunSpan {
    pub y: u32,
    pub start_x: u32,
    pub end_x: u32,
    pub label: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CclBandRange {
    pub index: usize,
    pub start_y: u32,
    pub end_y: u32,
}

impl CclBandRange {
    pub fn height(self) -> u32 {
        self.end_y.saturating_sub(self.start_y)
    }

    pub fn is_empty(self) -> bool {
        self.start_y >= self.end_y
    }

    pub fn contains_y(self, y: u32) -> bool {
        y >= self.start_y && y < self.end_y
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CclBandPlan {
    pub width: u32,
    pub height: u32,
    pub bands: Vec<CclBandRange>,
}

impl CclBandPlan {
    pub fn new(width: u32, height: u32, requested_bands: usize) -> Self {
        if width == 0 || height == 0 || requested_bands == 0 {
            return Self {
                width,
                height,
                bands: Vec::new(),
            };
        }
        let bands = requested_bands.min(height as usize);
        let band_height = (height as usize).div_ceil(bands);
        let mut ranges = Vec::with_capacity(bands);
        let mut start_y = 0usize;
        while start_y < height as usize {
            let end_y = start_y.saturating_add(band_height).min(height as usize);
            ranges.push(CclBandRange {
                index: ranges.len(),
                start_y: start_y as u32,
                end_y: end_y as u32,
            });
            start_y = end_y;
        }
        Self {
            width,
            height,
            bands: ranges,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.bands.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CclBandComponent {
    pub band_index: usize,
    pub local_label: u32,
    pub component: Component,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CclBandBoundaryRun {
    pub band_index: usize,
    pub local_label: u32,
    pub y: u32,
    pub start_x: u32,
    pub end_x: u32,
}

impl CclBandBoundaryRun {
    pub fn overlaps_or_touches(self, other: Self, connectivity: Connectivity) -> bool {
        let self_start = match connectivity {
            Connectivity::Four => self.start_x,
            Connectivity::Eight => self.start_x.saturating_sub(1),
        };
        let self_end = match connectivity {
            Connectivity::Four => self.end_x,
            Connectivity::Eight => self.end_x.saturating_add(1),
        };
        self_start <= other.end_x && other.start_x <= self_end
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CclBoundaryMerge {
    pub upper_band: usize,
    pub upper_local_label: u32,
    pub lower_band: usize,
    pub lower_local_label: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConnectedComponentsDiagnostics {
    pub component_count: usize,
    pub run_count: usize,
    pub zero_overlap_run_count: usize,
    pub single_overlap_run_count: usize,
    pub multi_overlap_run_count: usize,
    pub union_count: usize,
    pub previous_index_advance_count: usize,
    pub overlap_scan_iteration_count: usize,
    pub root_find_count: usize,
    pub root_canonical_hit_count: usize,
    pub root_full_walk_count: usize,
    pub union_attempt_count: usize,
    pub parent_rewrite_count: usize,
    pub queue_high_water: usize,
    pub label_width_bits: u8,
    pub label_bytes: usize,
    pub scan_ns: u128,
    pub finalize_ns: u128,
    pub row_scan_ns: u128,
    pub run_emit_ns: u128,
    pub overlap_resolve_ns: u128,
    pub component_stat_update_ns: u128,
    pub filter_ns: u128,
    pub final_compact_ns: u128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ComponentRun {
    pub(crate) y: u16,
    pub(crate) start_x: u16,
    pub(crate) end_x: u16,
    pub(crate) label: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CompactComponentRun {
    pub(crate) start_x: u16,
    pub(crate) end_x: u16,
    pub(crate) label: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ProvisionalComponent {
    pub(crate) area: u32,
    pub(crate) min_x: u16,
    pub(crate) min_y: u16,
    pub(crate) max_x: u16,
    pub(crate) max_y: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectedComponentsAlgorithm {
    RunLength,
    Block2x2RunLength,
    BlockDecisionTree,
    FloodFill,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LabelImage {
    pub width: u32,
    pub height: u32,
    pub labels: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LabelImageFormat {
    pub storage: LabelStorage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelStorage {
    U32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComponentFeature {
    pub label: u32,
    pub area: u32,
    pub bounds: (u32, u32, u32, u32),
    pub centroid: (f32, f32),
    pub raw_moments: ComponentMoments,
    pub normalized_moments: ComponentNormalizedMoments,
    pub extent: f32,
    pub aspect_ratio: f32,
}

#[derive(Default)]
pub struct ComponentFeatures {
    pub(crate) features: Vec<ComponentFeature>,
    pub(crate) moments: Vec<ComponentMoments>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentMoments {
    pub m00: u64,
    pub m10: u64,
    pub m01: u64,
    pub m20: u64,
    pub m02: u64,
    pub m11: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComponentNormalizedMoments {
    pub mu20: f32,
    pub mu02: f32,
    pub mu11: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaskDownscaleConfig {
    pub factor: u32,
}

pub struct MaskDownscaleArgs<'a> {
    pub src: &'a MaskFrame,
    pub dst: &'a mut MaskFrame,
}

pub struct MaskDownscale {
    pub(crate) config: MaskDownscaleConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NeighborhoodConfig {
    pub radius: u32,
    pub threshold: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AreaCleanupConfig {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeededFloodFillConfig {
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
            | eidos_frame::FrameFormatClass::Yuyv => Self::SupportedLumaAccess,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistanceMetric {
    L1,
    Chessboard,
    L2,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WatershedPrepConfig {
    pub min_seed_distance: u8,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatershedPrepAlgorithm {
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
}

pub struct SeededFloodFill {
    pub(crate) config: SeededFloodFillConfig,
    pub(crate) scratch: Scratch,
    pub(crate) diagnostics: FloodFillDiagnostics,
}

pub struct ToleranceLumaFloodFill {
    pub(crate) config: LumaFloodFillConfig,
    pub(crate) scratch: Scratch,
    pub(crate) diagnostics: FloodFillDiagnostics,
}

pub struct DistanceTransform {
    pub(crate) scratch: Scratch,
    pub(crate) signed_inverted: Option<MaskFrame>,
    pub(crate) signed_inside: Option<MaskFrame>,
}

pub struct RemoveSmallNoise {
    pub(crate) config: AreaCleanupConfig,
    pub(crate) components: ConnectedComponents,
    pub(crate) selected_labels: Vec<u32>,
}

pub struct RemoveSmallHoles {
    pub(crate) config: AreaCleanupConfig,
    pub(crate) scratch: Scratch,
    pub(crate) border_state: BorderClearState,
    pub(crate) background: Option<MaskFrame>,
    pub(crate) components: ConnectedComponents,
    pub(crate) selected_labels: Vec<u32>,
}

pub struct WatershedPrep {
    pub(crate) config: WatershedPrepConfig,
    pub(crate) distance: DistanceTransform,
}

pub struct MajorityFilter {
    pub(crate) config: NeighborhoodConfig,
    pub(crate) integral: Vec<u32>,
    pub(crate) output: Vec<u8>,
}

pub struct SparsePruner {
    pub(crate) config: NeighborhoodConfig,
    pub(crate) integral: Vec<u32>,
    pub(crate) output: Vec<u8>,
}

pub struct Skeletonize {
    pub(crate) config: SkeletonizeConfig,
    pub(crate) metrics: CvMetricsState,
    pub(crate) eroded: Option<MaskFrame>,
    pub(crate) next: Option<MaskFrame>,
    pub(crate) zhang_suen_current: Vec<u8>,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkeletonizeConfig {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkeletonizeAlgorithm {
    IterativeMorphology,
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

pub struct GradientGateConfig {
    pub radius: usize,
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
}

pub struct ThresholdLuma {
    pub(crate) config: ThresholdConfig,
    pub(crate) metrics: CvMetricsState,
}

pub struct AdaptiveMeanThreshold {
    pub(crate) config: AdaptiveThresholdConfig,
    pub(crate) scratch: Scratch,
    pub(crate) roi_column_sums: Vec<u32>,
    pub(crate) luma_row_ring: Vec<u8>,
    pub(crate) luma_row_tags: Vec<usize>,
    pub(crate) diagnostics: AdaptiveMeanThresholdDiagnostics,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AdaptiveMeanThresholdDiagnostics {
    pub column_init_ns: u128,
    pub column_update_ns: u128,
    pub threshold_rows_ns: u128,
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
}

pub struct BradleyRothThreshold {
    pub(crate) config: BradleyRothThresholdConfig,
    pub(crate) integral: Vec<u32>,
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
}

pub struct HysteresisThreshold {
    pub(crate) config: HysteresisThresholdConfig,
    pub(crate) scratch: Scratch,
    pub(crate) diagnostics: HysteresisThresholdDiagnostics,
}

pub struct TriangleThreshold {
    pub(crate) histogram: [u32; 256],
}

pub struct SauvolaThreshold {
    pub(crate) config: LocalThresholdConfig,
    pub(crate) scratch: Scratch,
}

pub struct NiblackThreshold {
    pub(crate) config: LocalThresholdConfig,
    pub(crate) scratch: Scratch,
}

pub struct IntegralSauvolaThreshold {
    pub(crate) config: LocalThresholdConfig,
    pub(crate) integral: Vec<u32>,
    pub(crate) squared_integral: Vec<u64>,
}

pub struct IntegralNiblackThreshold {
    pub(crate) config: LocalThresholdConfig,
    pub(crate) integral: Vec<u32>,
    pub(crate) squared_integral: Vec<u64>,
}

#[derive(Default)]
pub struct MaskCopy;

#[derive(Default)]
pub struct MaskFill;

#[derive(Default)]
pub struct MaskSparseApply;
