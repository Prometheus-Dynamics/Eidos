use eidos_core::MaskFrame;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::FrameRoi;

pub struct ConnectedComponentsArgs<'a> {
    pub mask: &'a MaskFrame,
}

pub struct ConnectedComponentsRoiArgs<'a> {
    pub mask: &'a MaskFrame,
    pub roi: FrameRoi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum Connectivity {
    /// Edge neighbours.
    Four,
    /// Edge and corner neighbours.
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
    /// Backend of the most recent RunLength row run-scan.
    pub(crate) scan_backend: eidos_core::CvBackendKind,
    pub(crate) metrics: eidos_core::CvMetricsState,
}

/// Reusable connected-component labeling workspace.
///
/// `ConnectedComponents` owns the run buffers, union-find labels, optional
/// label image, queues, and component output storage needed across CCL passes.
pub type CclWorkspace = ConnectedComponents;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryRepresentation {
    Mask,
    Runs,
    MaskAndRuns,
}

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
    pub identical_row_count: usize,
    pub identical_row_run_count: usize,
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
