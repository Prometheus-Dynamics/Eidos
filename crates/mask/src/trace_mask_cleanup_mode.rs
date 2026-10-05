use crate::{
    ByteMaskComponentPruneOp, ComponentRunFilterCleanConfig, ComponentRunMinAreaFilterCleanConfig,
    ComponentRunNoiseFilterCleanConfig, ComponentShapeKeepCleanConfig, TraceMaskCachedEditPreset,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceMaskCleanupMode {
    None,
    Holefill,
    HolefillRun,
    MajorityHolefillPrune16,
    Open3,
    Open3Run,
    Close3Open3,
    Open3NoiseB,
    Open3NoiseBRun,
    Open3RunNoiseBRun,
    FillOpen3,
    FillRunOpen3,
    FillOpen3NoiseB,
    FillRunOpen3NoiseBRun,
    FillRunOpen3NoiseBRunNoSmall,
    FillRunNoiseBRun,
    FillRunNoiseBMin16Run,
    FillRunNoiseBMin64Run,
    FillRunNoiseBMin128Run,
    FillRunNoiseBMin128Loose1Run,
    FillRunNoiseBMin128Loose2Run,
    FillRunNoiseBMin128Loose3Run,
    FillRunNoiseBMin128Mid1Run,
    FillRunNoiseBMin128Mid2Run,
    FillRunNoiseBMin128Mid3Run,
    FillRunNoiseBMin128ShapeRun,
    FillRunNoiseBMin128Shape2Run,
    FillUnionDirectNoiseBMin128Shape2Run,
    FillUnionDirectNoiseBMin128Shape3Run,
    HClose5Only,
    HClose5FillOnly,
    HClose5FloodFillOnly,
    HClose5RoiClipFillOnly,
    RoiRowC8,
    RoiRowColAndC8,
    HClose5RoiRowC8,
    HClose5RoiRowColAndC8,
    FillUnionDirectHClose5NoiseBMin512Shape3Run,
    FillUnionDirectHClose5NoiseBMin512ShapeWideRun,
    FillUnionFloodHClose5NoiseBMin512Shape3Run,
    FillUnionDirectHClose5RoiClipNoiseBMin512Shape3Run,
    FillUnionDirectHClose5OnePassNoiseBMin512Shape3Run,
    FillUnionRunHClose5NoiseBMin512Shape3Run,
    FillUnionRunHClose5RoiClip8NoiseBMin512Shape3Run,
    FillUnionRunHClose5RoiClip16NoiseBMin512Shape3Run,
    FillUnionDirectHGap4NoiseBMin512Shape3Run,
    FillRunPrune16NoiseBRun,
    FillRunPrune64NoiseBRun,
    FillRunPrune128NoiseBRun,
    Open3FillRunNoiseBRun,
    Span64Open3NoiseBRun,
    Span96Open3NoiseBRun,
    Span128Open3NoiseBRun,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceMaskPresetFillKind {
    Background,
    BorderBackground,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceMaskPresetFillPlan {
    pub kind: TraceMaskPresetFillKind,
    pub preset: TraceMaskCachedEditPreset,
    pub filter: Option<ComponentRunFilterCleanConfig>,
    pub use_roi_boxes: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceMaskPresetRunFilterPlan {
    pub first_preset: TraceMaskCachedEditPreset,
    pub second_preset: Option<TraceMaskCachedEditPreset>,
    pub filter: ComponentRunFilterCleanConfig,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceMaskCachedEditPlan {
    pub first_preset: TraceMaskCachedEditPreset,
    pub second_preset: Option<TraceMaskCachedEditPreset>,
    pub use_roi_boxes: bool,
    pub preserve_cached_pixels: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceMaskGapFillPlan {
    pub max_gap: usize,
    pub roi_pad: Option<usize>,
    pub foreground_is_nonzero: bool,
    pub filter: Option<ComponentRunFilterCleanConfig>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceMaskOpen3RunFilterKind {
    PresetRunFilter,
    RunOpen3Filter,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceMaskOpen3RunFilterPlan {
    pub kind: TraceMaskOpen3RunFilterKind,
    pub filter: ComponentRunFilterCleanConfig,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceMaskFillRunOpen3FilterPlan {
    pub min_area: usize,
    pub filter: ComponentRunFilterCleanConfig,
}

struct TraceMaskCleanupModeParseEntry {
    raw: &'static str,
    mode: TraceMaskCleanupMode,
}

const TRACE_MASK_CLEANUP_PARSE_ENTRIES: &[TraceMaskCleanupModeParseEntry] = &[
    TraceMaskCleanupModeParseEntry {
        raw: "none",
        mode: TraceMaskCleanupMode::None,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "holefill",
        mode: TraceMaskCleanupMode::Holefill,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hole-fill",
        mode: TraceMaskCleanupMode::Holefill,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "holefill-run",
        mode: TraceMaskCleanupMode::HolefillRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hole_fill_run",
        mode: TraceMaskCleanupMode::HolefillRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "majority-holefill-prune16",
        mode: TraceMaskCleanupMode::MajorityHolefillPrune16,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "majority_holefill_prune16",
        mode: TraceMaskCleanupMode::MajorityHolefillPrune16,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3",
        mode: TraceMaskCleanupMode::Open3,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3-run",
        mode: TraceMaskCleanupMode::Open3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3_run",
        mode: TraceMaskCleanupMode::Open3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "close3-open3",
        mode: TraceMaskCleanupMode::Close3Open3,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "close3_open3",
        mode: TraceMaskCleanupMode::Close3Open3,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3-noise-b",
        mode: TraceMaskCleanupMode::Open3NoiseB,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3_noise_b",
        mode: TraceMaskCleanupMode::Open3NoiseB,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3-noise-b-run",
        mode: TraceMaskCleanupMode::Open3NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3_noise_b_run",
        mode: TraceMaskCleanupMode::Open3NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3-run-noise-b-run",
        mode: TraceMaskCleanupMode::Open3RunNoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3_run_noise_b_run",
        mode: TraceMaskCleanupMode::Open3RunNoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill-open3",
        mode: TraceMaskCleanupMode::FillOpen3,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_open3",
        mode: TraceMaskCleanupMode::FillOpen3,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-open3",
        mode: TraceMaskCleanupMode::FillRunOpen3,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_open3",
        mode: TraceMaskCleanupMode::FillRunOpen3,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill-open3-noise-b",
        mode: TraceMaskCleanupMode::FillOpen3NoiseB,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_open3_noise_b",
        mode: TraceMaskCleanupMode::FillOpen3NoiseB,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-open3-noise-b-run",
        mode: TraceMaskCleanupMode::FillRunOpen3NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_open3_noise_b_run",
        mode: TraceMaskCleanupMode::FillRunOpen3NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-open3-noise-b-run-nosmall",
        mode: TraceMaskCleanupMode::FillRunOpen3NoiseBRunNoSmall,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_open3_noise_b_run_nosmall",
        mode: TraceMaskCleanupMode::FillRunOpen3NoiseBRunNoSmall,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min16-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin16Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min16_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin16Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min64-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin64Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min64_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin64Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min128-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min128_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min128-loose1-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Loose1Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min128_loose1_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Loose1Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min128-loose2-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Loose2Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min128_loose2_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Loose2Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min128-loose3-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Loose3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min128_loose3_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Loose3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min128-mid1-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Mid1Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min128_mid1_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Mid1Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min128-mid2-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Mid2Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min128_mid2_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Mid2Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min128-mid3-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Mid3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min128_mid3_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Mid3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min128-shape-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128ShapeRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min128_shape_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128ShapeRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-noise-b-min128-shape2-run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Shape2Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_noise_b_min128_shape2_run",
        mode: TraceMaskCleanupMode::FillRunNoiseBMin128Shape2Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-direct-noise-b-min128-shape2-run",
        mode: TraceMaskCleanupMode::FillUnionDirectNoiseBMin128Shape2Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_direct_noise_b_min128_shape2_run",
        mode: TraceMaskCleanupMode::FillUnionDirectNoiseBMin128Shape2Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-direct-noise-b-min128-shape3-run",
        mode: TraceMaskCleanupMode::FillUnionDirectNoiseBMin128Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_direct_noise_b_min128_shape3_run",
        mode: TraceMaskCleanupMode::FillUnionDirectNoiseBMin128Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5-only",
        mode: TraceMaskCleanupMode::HClose5Only,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5_only",
        mode: TraceMaskCleanupMode::HClose5Only,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5-fillonly",
        mode: TraceMaskCleanupMode::HClose5FillOnly,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5_fillonly",
        mode: TraceMaskCleanupMode::HClose5FillOnly,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5-flood-fillonly",
        mode: TraceMaskCleanupMode::HClose5FloodFillOnly,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5_flood_fillonly",
        mode: TraceMaskCleanupMode::HClose5FloodFillOnly,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5-roiclip-fillonly",
        mode: TraceMaskCleanupMode::HClose5RoiClipFillOnly,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5_roi_clip_fillonly",
        mode: TraceMaskCleanupMode::HClose5RoiClipFillOnly,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "roi-row-c8",
        mode: TraceMaskCleanupMode::RoiRowC8,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "roi_row_c8",
        mode: TraceMaskCleanupMode::RoiRowC8,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "roi-rowcol-and-c8",
        mode: TraceMaskCleanupMode::RoiRowColAndC8,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "roi_rowcol_and_c8",
        mode: TraceMaskCleanupMode::RoiRowColAndC8,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5-roi-row-c8",
        mode: TraceMaskCleanupMode::HClose5RoiRowC8,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5_roi_row_c8",
        mode: TraceMaskCleanupMode::HClose5RoiRowC8,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5-roi-rowcol-and-c8",
        mode: TraceMaskCleanupMode::HClose5RoiRowColAndC8,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "hclose5_roi_rowcol_and_c8",
        mode: TraceMaskCleanupMode::HClose5RoiRowColAndC8,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-direct-hclose5-noise-b-min512-shape3-run",
        mode: TraceMaskCleanupMode::FillUnionDirectHClose5NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_direct_hclose5_noise_b_min512_shape3_run",
        mode: TraceMaskCleanupMode::FillUnionDirectHClose5NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-direct-hclose5-noise-b-min512-shape-wide-run",
        mode: TraceMaskCleanupMode::FillUnionDirectHClose5NoiseBMin512ShapeWideRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_direct_hclose5_noise_b_min512_shape_wide_run",
        mode: TraceMaskCleanupMode::FillUnionDirectHClose5NoiseBMin512ShapeWideRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-flood-hclose5-noise-b-min512-shape3-run",
        mode: TraceMaskCleanupMode::FillUnionFloodHClose5NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_flood_hclose5_noise_b_min512_shape3_run",
        mode: TraceMaskCleanupMode::FillUnionFloodHClose5NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-direct-hclose5-roiclip-noise-b-min512-shape3-run",
        mode: TraceMaskCleanupMode::FillUnionDirectHClose5RoiClipNoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_direct_hclose5_roi_clip_noise_b_min512_shape3_run",
        mode: TraceMaskCleanupMode::FillUnionDirectHClose5RoiClipNoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-direct-hclose5-onepass-noise-b-min512-shape3-run",
        mode: TraceMaskCleanupMode::FillUnionDirectHClose5OnePassNoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_direct_hclose5_onepass_noise_b_min512_shape3_run",
        mode: TraceMaskCleanupMode::FillUnionDirectHClose5OnePassNoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-run-hclose5-noise-b-min512-shape3-run",
        mode: TraceMaskCleanupMode::FillUnionRunHClose5NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_run_hclose5_noise_b_min512_shape3_run",
        mode: TraceMaskCleanupMode::FillUnionRunHClose5NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-run-hclose5-roiclip8-noise-b-min512-shape3-run",
        mode: TraceMaskCleanupMode::FillUnionRunHClose5RoiClip8NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_run_hclose5_roiclip8_noise_b_min512_shape3_run",
        mode: TraceMaskCleanupMode::FillUnionRunHClose5RoiClip8NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-run-hclose5-roiclip16-noise-b-min512-shape3-run",
        mode: TraceMaskCleanupMode::FillUnionRunHClose5RoiClip16NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_run_hclose5_roiclip16_noise_b_min512_shape3_run",
        mode: TraceMaskCleanupMode::FillUnionRunHClose5RoiClip16NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillunion-direct-hgap4-noise-b-min512-shape3-run",
        mode: TraceMaskCleanupMode::FillUnionDirectHGap4NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_union_direct_hgap4_noise_b_min512_shape3_run",
        mode: TraceMaskCleanupMode::FillUnionDirectHGap4NoiseBMin512Shape3Run,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-prune16-noise-b-run",
        mode: TraceMaskCleanupMode::FillRunPrune16NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_prune16_noise_b_run",
        mode: TraceMaskCleanupMode::FillRunPrune16NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-prune64-noise-b-run",
        mode: TraceMaskCleanupMode::FillRunPrune64NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_prune64_noise_b_run",
        mode: TraceMaskCleanupMode::FillRunPrune64NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fillrun-prune128-noise-b-run",
        mode: TraceMaskCleanupMode::FillRunPrune128NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "fill_run_prune128_noise_b_run",
        mode: TraceMaskCleanupMode::FillRunPrune128NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3-fillrun-noise-b-run",
        mode: TraceMaskCleanupMode::Open3FillRunNoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "open3_fill_run_noise_b_run",
        mode: TraceMaskCleanupMode::Open3FillRunNoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "span64-open3-noise-b-run",
        mode: TraceMaskCleanupMode::Span64Open3NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "span64_open3_noise_b_run",
        mode: TraceMaskCleanupMode::Span64Open3NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "span96-open3-noise-b-run",
        mode: TraceMaskCleanupMode::Span96Open3NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "span96_open3_noise_b_run",
        mode: TraceMaskCleanupMode::Span96Open3NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "span128-open3-noise-b-run",
        mode: TraceMaskCleanupMode::Span128Open3NoiseBRun,
    },
    TraceMaskCleanupModeParseEntry {
        raw: "span128_open3_noise_b_run",
        mode: TraceMaskCleanupMode::Span128Open3NoiseBRun,
    },
];

impl TraceMaskCleanupMode {
    pub fn parse(raw: &str) -> Result<Self, Box<dyn core::error::Error>> {
        TRACE_MASK_CLEANUP_PARSE_ENTRIES
            .iter()
            .find_map(|entry| (entry.raw == raw).then_some(entry.mode))
            .ok_or_else(|| TRACE_MASK_CLEANUP_ERROR.into())
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "trace_mask_cleanup_none",
            Self::Holefill => "trace_mask_cleanup_holefill",
            Self::HolefillRun => "trace_mask_cleanup_holefill_run",
            Self::MajorityHolefillPrune16 => "trace_mask_cleanup_majority_holefill_prune16",
            Self::Open3 => "trace_mask_cleanup_open3",
            Self::Open3Run => "trace_mask_cleanup_open3_run",
            Self::Close3Open3 => "trace_mask_cleanup_close3_open3",
            Self::Open3NoiseB => "trace_mask_cleanup_open3_noise_b",
            Self::Open3NoiseBRun => "trace_mask_cleanup_open3_noise_b_run",
            Self::Open3RunNoiseBRun => "trace_mask_cleanup_open3_run_noise_b_run",
            Self::FillOpen3 => "trace_mask_cleanup_fill_open3",
            Self::FillRunOpen3 => "trace_mask_cleanup_fillrun_open3",
            Self::FillOpen3NoiseB => "trace_mask_cleanup_fill_open3_noise_b",
            Self::FillRunOpen3NoiseBRun => "trace_mask_cleanup_fillrun_open3_noise_b_run",
            Self::FillRunOpen3NoiseBRunNoSmall => {
                "trace_mask_cleanup_fillrun_open3_noise_b_run_nosmall"
            }
            Self::FillRunNoiseBRun => "trace_mask_cleanup_fillrun_noise_b_run",
            Self::FillRunNoiseBMin16Run => "trace_mask_cleanup_fillrun_noise_b_min16_run",
            Self::FillRunNoiseBMin64Run => "trace_mask_cleanup_fillrun_noise_b_min64_run",
            Self::FillRunNoiseBMin128Run => "trace_mask_cleanup_fillrun_noise_b_min128_run",
            Self::FillRunNoiseBMin128Loose1Run => {
                "trace_mask_cleanup_fillrun_noise_b_min128_loose1_run"
            }
            Self::FillRunNoiseBMin128Loose2Run => {
                "trace_mask_cleanup_fillrun_noise_b_min128_loose2_run"
            }
            Self::FillRunNoiseBMin128Loose3Run => {
                "trace_mask_cleanup_fillrun_noise_b_min128_loose3_run"
            }
            Self::FillRunNoiseBMin128Mid1Run => {
                "trace_mask_cleanup_fillrun_noise_b_min128_mid1_run"
            }
            Self::FillRunNoiseBMin128Mid2Run => {
                "trace_mask_cleanup_fillrun_noise_b_min128_mid2_run"
            }
            Self::FillRunNoiseBMin128Mid3Run => {
                "trace_mask_cleanup_fillrun_noise_b_min128_mid3_run"
            }
            Self::FillRunNoiseBMin128ShapeRun => {
                "trace_mask_cleanup_fillrun_noise_b_min128_shape_run"
            }
            Self::FillRunNoiseBMin128Shape2Run => {
                "trace_mask_cleanup_fillrun_noise_b_min128_shape2_run"
            }
            Self::FillUnionDirectNoiseBMin128Shape2Run => {
                "trace_mask_cleanup_fillunion_direct_noise_b_min128_shape2_run"
            }
            Self::FillUnionDirectNoiseBMin128Shape3Run => {
                "trace_mask_cleanup_fillunion_direct_noise_b_min128_shape3_run"
            }
            Self::HClose5Only => "trace_mask_cleanup_hclose5_only",
            Self::HClose5FillOnly => "trace_mask_cleanup_hclose5_fillonly",
            Self::HClose5FloodFillOnly => "trace_mask_cleanup_hclose5_flood_fillonly",
            Self::HClose5RoiClipFillOnly => "trace_mask_cleanup_hclose5_roiclip_fillonly",
            Self::RoiRowC8 => "trace_mask_cleanup_roi_row_c8",
            Self::RoiRowColAndC8 => "trace_mask_cleanup_roi_rowcol_and_c8",
            Self::HClose5RoiRowC8 => "trace_mask_cleanup_hclose5_roi_row_c8",
            Self::HClose5RoiRowColAndC8 => "trace_mask_cleanup_hclose5_roi_rowcol_and_c8",
            Self::FillUnionDirectHClose5NoiseBMin512Shape3Run => {
                "trace_mask_cleanup_fillunion_direct_hclose5_noise_b_min512_shape3_run"
            }
            Self::FillUnionDirectHClose5NoiseBMin512ShapeWideRun => {
                "trace_mask_cleanup_fillunion_direct_hclose5_noise_b_min512_shape_wide_run"
            }
            Self::FillUnionFloodHClose5NoiseBMin512Shape3Run => {
                "trace_mask_cleanup_fillunion_flood_hclose5_noise_b_min512_shape3_run"
            }
            Self::FillUnionDirectHClose5RoiClipNoiseBMin512Shape3Run => {
                "trace_mask_cleanup_fillunion_direct_hclose5_roiclip_noise_b_min512_shape3_run"
            }
            Self::FillUnionDirectHClose5OnePassNoiseBMin512Shape3Run => {
                "trace_mask_cleanup_fillunion_direct_hclose5_onepass_noise_b_min512_shape3_run"
            }
            Self::FillUnionRunHClose5NoiseBMin512Shape3Run => {
                "trace_mask_cleanup_fillunion_run_hclose5_noise_b_min512_shape3_run"
            }
            Self::FillUnionRunHClose5RoiClip8NoiseBMin512Shape3Run => {
                "trace_mask_cleanup_fillunion_run_hclose5_roiclip8_noise_b_min512_shape3_run"
            }
            Self::FillUnionRunHClose5RoiClip16NoiseBMin512Shape3Run => {
                "trace_mask_cleanup_fillunion_run_hclose5_roiclip16_noise_b_min512_shape3_run"
            }
            Self::FillUnionDirectHGap4NoiseBMin512Shape3Run => {
                "trace_mask_cleanup_fillunion_direct_hgap4_noise_b_min512_shape3_run"
            }
            Self::FillRunPrune16NoiseBRun => "trace_mask_cleanup_fillrun_prune16_noise_b_run",
            Self::FillRunPrune64NoiseBRun => "trace_mask_cleanup_fillrun_prune64_noise_b_run",
            Self::FillRunPrune128NoiseBRun => "trace_mask_cleanup_fillrun_prune128_noise_b_run",
            Self::Open3FillRunNoiseBRun => "trace_mask_cleanup_open3_fillrun_noise_b_run",
            Self::Span64Open3NoiseBRun => "trace_mask_cleanup_span64_open3_noise_b_run",
            Self::Span96Open3NoiseBRun => "trace_mask_cleanup_span96_open3_noise_b_run",
            Self::Span128Open3NoiseBRun => "trace_mask_cleanup_span128_open3_noise_b_run",
        }
    }

    pub fn enabled(self) -> bool {
        self != Self::None
    }

    pub fn roi_clip_pad(self) -> usize {
        match self {
            Self::FillUnionRunHClose5RoiClip8NoiseBMin512Shape3Run => 8,
            Self::FillUnionRunHClose5RoiClip16NoiseBMin512Shape3Run => 16,
            _ => 0,
        }
    }

    pub fn leaves_filtered_foreground_runs(self) -> bool {
        matches!(
            self,
            Self::FillUnionDirectNoiseBMin128Shape2Run
                | Self::FillUnionDirectNoiseBMin128Shape3Run
                | Self::FillUnionDirectHClose5NoiseBMin512Shape3Run
                | Self::FillUnionDirectHClose5NoiseBMin512ShapeWideRun
                | Self::FillUnionFloodHClose5NoiseBMin512Shape3Run
                | Self::FillUnionDirectHClose5RoiClipNoiseBMin512Shape3Run
                | Self::FillUnionDirectHClose5OnePassNoiseBMin512Shape3Run
                | Self::FillUnionRunHClose5NoiseBMin512Shape3Run
                | Self::FillUnionRunHClose5RoiClip8NoiseBMin512Shape3Run
                | Self::FillUnionRunHClose5RoiClip16NoiseBMin512Shape3Run
                | Self::FillUnionDirectHGap4NoiseBMin512Shape3Run
        )
    }

    pub fn fillrun_filter_config(self) -> Option<ComponentRunFilterCleanConfig> {
        match self {
            Self::FillRunNoiseBRun => Some(noise_filter(0, 4096, 350, 700, 1024)),
            Self::FillRunNoiseBMin16Run => Some(noise_filter(16, 4096, 350, 700, 1024)),
            Self::FillRunNoiseBMin64Run => Some(noise_filter(64, 4096, 350, 700, 1024)),
            Self::FillRunNoiseBMin128Run => Some(noise_filter(128, 4096, 350, 700, 1024)),
            Self::FillRunNoiseBMin128Loose1Run => Some(noise_filter(128, 4096, 250, 900, 1024)),
            Self::FillRunNoiseBMin128Loose2Run => Some(noise_filter(128, 4096, 250, 1200, 1024)),
            Self::FillRunNoiseBMin128Loose3Run => Some(noise_filter(128, 4096, 300, 900, 1024)),
            Self::FillRunNoiseBMin128Mid1Run => Some(noise_filter(128, 4096, 300, 700, 1024)),
            Self::FillRunNoiseBMin128Mid2Run => Some(noise_filter(128, 4096, 325, 900, 1024)),
            Self::FillRunNoiseBMin128Mid3Run => Some(noise_filter(128, 4096, 325, 800, 1024)),
            Self::FillRunNoiseBMin128ShapeRun => {
                Some(shape_filter(128, 350, 300, 220, 38_000, 100))
            }
            Self::FillRunNoiseBMin128Shape2Run => {
                Some(shape_filter(128, 380, 300, 220, 38_000, 90))
            }
            _ => None,
        }
    }

    pub fn fillrun_double_filter_config(
        self,
    ) -> Option<(ComponentRunFilterCleanConfig, ComponentRunFilterCleanConfig)> {
        let min_area = match self {
            Self::FillRunPrune16NoiseBRun => 16,
            Self::FillRunPrune64NoiseBRun => 64,
            Self::FillRunPrune128NoiseBRun => 128,
            _ => return None,
        };
        Some((
            ComponentRunFilterCleanConfig::MinArea(ComponentRunMinAreaFilterCleanConfig {
                min_area,
            }),
            noise_filter(0, 4096, 350, 700, 1024),
        ))
    }

    pub fn border_background_filter_config(self) -> Option<ComponentRunFilterCleanConfig> {
        match self {
            Self::FillUnionDirectNoiseBMin128Shape2Run => {
                Some(shape_filter(128, 380, 300, 220, 38_000, 90))
            }
            Self::FillUnionDirectNoiseBMin128Shape3Run => {
                Some(shape_filter(128, 440, 300, 220, 38_000, 90))
            }
            Self::FillUnionDirectHGap4NoiseBMin512Shape3Run => {
                Some(shape_filter(512, 440, 300, 220, 38_000, 90))
            }
            _ => None,
        }
    }

    pub fn preset_fill_plan(self) -> Option<TraceMaskPresetFillPlan> {
        match self {
            Self::HClose5FillOnly | Self::HClose5FloodFillOnly => Some(TraceMaskPresetFillPlan {
                kind: TraceMaskPresetFillKind::Background,
                preset: TraceMaskCachedEditPreset::CloseHorizontal5,
                filter: None,
                use_roi_boxes: false,
            }),
            Self::HClose5RoiClipFillOnly => Some(TraceMaskPresetFillPlan {
                kind: TraceMaskPresetFillKind::Background,
                preset: TraceMaskCachedEditPreset::CloseHorizontal5RoiClip,
                filter: None,
                use_roi_boxes: true,
            }),
            Self::FillUnionDirectHClose5NoiseBMin512Shape3Run => Some(TraceMaskPresetFillPlan {
                kind: TraceMaskPresetFillKind::BorderBackground,
                preset: TraceMaskCachedEditPreset::CloseHorizontal5,
                filter: Some(shape_filter(512, 440, 300, 220, 38_000, 90)),
                use_roi_boxes: false,
            }),
            Self::FillUnionDirectHClose5NoiseBMin512ShapeWideRun => Some(TraceMaskPresetFillPlan {
                kind: TraceMaskPresetFillKind::BorderBackground,
                preset: TraceMaskCachedEditPreset::CloseHorizontal5,
                filter: Some(shape_filter(512, 460, 280, 260, 65_000, 90)),
                use_roi_boxes: false,
            }),
            Self::FillUnionFloodHClose5NoiseBMin512Shape3Run => Some(TraceMaskPresetFillPlan {
                kind: TraceMaskPresetFillKind::Background,
                preset: TraceMaskCachedEditPreset::CloseHorizontal5,
                filter: Some(shape_filter(512, 440, 300, 220, 38_000, 90)),
                use_roi_boxes: false,
            }),
            Self::FillUnionDirectHClose5RoiClipNoiseBMin512Shape3Run => {
                Some(TraceMaskPresetFillPlan {
                    kind: TraceMaskPresetFillKind::BorderBackground,
                    preset: TraceMaskCachedEditPreset::CloseHorizontal5RoiClip,
                    filter: Some(shape_filter(512, 440, 300, 220, 38_000, 90)),
                    use_roi_boxes: true,
                })
            }
            Self::FillUnionDirectHClose5OnePassNoiseBMin512Shape3Run => {
                Some(TraceMaskPresetFillPlan {
                    kind: TraceMaskPresetFillKind::BorderBackground,
                    preset: TraceMaskCachedEditPreset::CloseHorizontal5OnePass,
                    filter: Some(shape_filter(512, 440, 300, 220, 38_000, 90)),
                    use_roi_boxes: false,
                })
            }
            _ => None,
        }
    }

    pub fn preset_run_filter_plan(self) -> Option<TraceMaskPresetRunFilterPlan> {
        match self {
            Self::Open3FillRunNoiseBRun => Some(TraceMaskPresetRunFilterPlan {
                first_preset: TraceMaskCachedEditPreset::Open3,
                second_preset: None,
                filter: noise_filter(0, 4096, 350, 700, 1024),
            }),
            Self::Span64Open3NoiseBRun => Some(span_open3_noise_filter_plan(64)),
            Self::Span96Open3NoiseBRun => Some(span_open3_noise_filter_plan(96)),
            Self::Span128Open3NoiseBRun => Some(span_open3_noise_filter_plan(128)),
            _ => None,
        }
    }

    pub fn cached_edit_plan(self) -> Option<TraceMaskCachedEditPlan> {
        match self {
            Self::Open3 => Some(TraceMaskCachedEditPlan {
                first_preset: TraceMaskCachedEditPreset::Open3,
                second_preset: None,
                use_roi_boxes: false,
                preserve_cached_pixels: false,
            }),
            Self::Close3Open3 => Some(TraceMaskCachedEditPlan {
                first_preset: TraceMaskCachedEditPreset::Close3,
                second_preset: Some(TraceMaskCachedEditPreset::Open3),
                use_roi_boxes: false,
                preserve_cached_pixels: false,
            }),
            Self::HClose5Only => Some(TraceMaskCachedEditPlan {
                first_preset: TraceMaskCachedEditPreset::CloseHorizontal5,
                second_preset: None,
                use_roi_boxes: false,
                preserve_cached_pixels: true,
            }),
            Self::RoiRowC8 => Some(TraceMaskCachedEditPlan {
                first_preset: TraceMaskCachedEditPreset::SolidifyRows { min_count: 8 },
                second_preset: None,
                use_roi_boxes: true,
                preserve_cached_pixels: false,
            }),
            Self::RoiRowColAndC8 => Some(TraceMaskCachedEditPlan {
                first_preset: TraceMaskCachedEditPreset::SolidifyRowColAnd { min_count: 8 },
                second_preset: None,
                use_roi_boxes: true,
                preserve_cached_pixels: false,
            }),
            Self::HClose5RoiRowC8 => Some(TraceMaskCachedEditPlan {
                first_preset: TraceMaskCachedEditPreset::CloseHorizontal5SolidifyRows {
                    min_count: 8,
                },
                second_preset: None,
                use_roi_boxes: true,
                preserve_cached_pixels: false,
            }),
            Self::HClose5RoiRowColAndC8 => Some(TraceMaskCachedEditPlan {
                first_preset: TraceMaskCachedEditPreset::CloseHorizontal5SolidifyRowColAnd {
                    min_count: 8,
                },
                second_preset: None,
                use_roi_boxes: true,
                preserve_cached_pixels: false,
            }),
            _ => None,
        }
    }

    pub fn gap_fill_plan(self) -> Option<TraceMaskGapFillPlan> {
        match self {
            Self::FillUnionRunHClose5NoiseBMin512Shape3Run => Some(TraceMaskGapFillPlan {
                max_gap: 4,
                roi_pad: None,
                foreground_is_nonzero: true,
                filter: Some(shape_filter(512, 440, 300, 220, 38_000, 90)),
            }),
            Self::FillUnionRunHClose5RoiClip8NoiseBMin512Shape3Run => Some(TraceMaskGapFillPlan {
                max_gap: 4,
                roi_pad: Some(8),
                foreground_is_nonzero: true,
                filter: Some(shape_filter(512, 440, 300, 220, 38_000, 90)),
            }),
            Self::FillUnionRunHClose5RoiClip16NoiseBMin512Shape3Run => Some(TraceMaskGapFillPlan {
                max_gap: 4,
                roi_pad: Some(16),
                foreground_is_nonzero: true,
                filter: Some(shape_filter(512, 440, 300, 220, 38_000, 90)),
            }),
            _ => None,
        }
    }

    pub fn open3_prune_op(self) -> Option<ByteMaskComponentPruneOp> {
        match self {
            Self::Open3NoiseB | Self::FillOpen3NoiseB => {
                Some(ByteMaskComponentPruneOp::LowDensityOrSkinny {
                    min_low_density_area: 4096,
                    max_density_x1000: 350,
                    max_aspect_x100: 700,
                    aspect_min_area: 1024,
                })
            }
            _ => None,
        }
    }

    pub fn open3_run_filter_plan(self) -> Option<TraceMaskOpen3RunFilterPlan> {
        match self {
            Self::Open3NoiseBRun => Some(TraceMaskOpen3RunFilterPlan {
                kind: TraceMaskOpen3RunFilterKind::PresetRunFilter,
                filter: noise_filter(0, 4096, 350, 700, 1024),
            }),
            Self::Open3RunNoiseBRun => Some(TraceMaskOpen3RunFilterPlan {
                kind: TraceMaskOpen3RunFilterKind::RunOpen3Filter,
                filter: noise_filter(0, 4096, 350, 700, 1024),
            }),
            _ => None,
        }
    }

    pub fn fillrun_open3_filter_plan(self) -> Option<TraceMaskFillRunOpen3FilterPlan> {
        match self {
            Self::FillRunOpen3NoiseBRun => Some(TraceMaskFillRunOpen3FilterPlan {
                min_area: 16,
                filter: noise_filter(0, 4096, 350, 700, 1024),
            }),
            Self::FillRunOpen3NoiseBRunNoSmall => Some(TraceMaskFillRunOpen3FilterPlan {
                min_area: 0,
                filter: noise_filter(0, 4096, 350, 700, 1024),
            }),
            _ => None,
        }
    }
}

fn noise_filter(
    min_keep_area: usize,
    min_low_density_area: usize,
    max_density_x1000: usize,
    max_aspect_x100: usize,
    aspect_min_area: usize,
) -> ComponentRunFilterCleanConfig {
    ComponentRunFilterCleanConfig::Noise(ComponentRunNoiseFilterCleanConfig {
        min_keep_area,
        min_low_density_area,
        max_density_x1000,
        max_aspect_x100,
        aspect_min_area,
    })
}

fn shape_filter(
    min_keep_area: usize,
    strict_density_x1000: usize,
    shape_density_x1000: usize,
    shape_aspect_x100: usize,
    shape_max_box_area: usize,
    shape_min_side: usize,
) -> ComponentRunFilterCleanConfig {
    ComponentRunFilterCleanConfig::Shape(ComponentShapeKeepCleanConfig {
        min_keep_area,
        low_density_area: 4096,
        strict_density_x1000,
        skinny_aspect_x100: 700,
        aspect_min_area: 1024,
        shape_density_x1000,
        shape_aspect_x100,
        shape_max_box_area,
        shape_min_side,
        shape_min_max_side: 120,
    })
}

fn span_open3_noise_filter_plan(max_gap: usize) -> TraceMaskPresetRunFilterPlan {
    TraceMaskPresetRunFilterPlan {
        first_preset: TraceMaskCachedEditPreset::SpanFill { max_gap },
        second_preset: Some(TraceMaskCachedEditPreset::Open3),
        filter: noise_filter(0, 4096, 350, 700, 1024),
    }
}

const TRACE_MASK_CLEANUP_ERROR: &str = "--trace-mask-cleanup-mode must be none, holefill, holefill-run, majority-holefill-prune16, open3, open3-run, close3-open3, open3-noise-b, open3-noise-b-run, open3-run-noise-b-run, fill-open3, fillrun-open3, fill-open3-noise-b, fillrun-open3-noise-b-run, fillrun-open3-noise-b-run-nosmall, fillrun-noise-b-run, fillrun-noise-b-min16-run, fillrun-noise-b-min64-run, fillrun-noise-b-min128-run, fillrun-noise-b-min128-loose1-run, fillrun-noise-b-min128-loose2-run, fillrun-noise-b-min128-loose3-run, fillrun-noise-b-min128-mid1-run, fillrun-noise-b-min128-mid2-run, fillrun-noise-b-min128-mid3-run, fillrun-noise-b-min128-shape-run, fillrun-noise-b-min128-shape2-run, fillunion-direct-noise-b-min128-shape2-run, fillunion-direct-noise-b-min128-shape3-run, hclose5-only, hclose5-fillonly, hclose5-flood-fillonly, hclose5-roiclip-fillonly, roi-row-c8, roi-rowcol-and-c8, hclose5-roi-row-c8, hclose5-roi-rowcol-and-c8, fillunion-direct-hclose5-noise-b-min512-shape3-run, fillunion-direct-hclose5-noise-b-min512-shape-wide-run, fillunion-flood-hclose5-noise-b-min512-shape3-run, fillunion-direct-hclose5-roiclip-noise-b-min512-shape3-run, fillunion-direct-hclose5-onepass-noise-b-min512-shape3-run, fillunion-run-hclose5-noise-b-min512-shape3-run, fillunion-run-hclose5-roiclip8-noise-b-min512-shape3-run, fillunion-run-hclose5-roiclip16-noise-b-min512-shape3-run, fillunion-direct-hgap4-noise-b-min512-shape3-run, fillrun-prune16-noise-b-run, fillrun-prune64-noise-b-run, fillrun-prune128-noise-b-run, open3-fillrun-noise-b-run, span64-open3-noise-b-run, span96-open3-noise-b-run, or span128-open3-noise-b-run";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dash_and_underscore_aliases() {
        assert_eq!(
            TraceMaskCleanupMode::parse("fillunion-run-hclose5-roiclip8-noise-b-min512-shape3-run")
                .unwrap(),
            TraceMaskCleanupMode::FillUnionRunHClose5RoiClip8NoiseBMin512Shape3Run
        );
        assert_eq!(
            TraceMaskCleanupMode::parse(
                "fill_union_run_hclose5_roiclip8_noise_b_min512_shape3_run"
            )
            .unwrap(),
            TraceMaskCleanupMode::FillUnionRunHClose5RoiClip8NoiseBMin512Shape3Run
        );
    }

    #[test]
    fn labels_match_profile_names() {
        assert_eq!(
            TraceMaskCleanupMode::Span128Open3NoiseBRun.label(),
            "trace_mask_cleanup_span128_open3_noise_b_run"
        );
    }

    #[test]
    fn reports_modes_that_leave_filtered_foreground_runs() {
        assert!(
            TraceMaskCleanupMode::FillUnionDirectHGap4NoiseBMin512Shape3Run
                .leaves_filtered_foreground_runs()
        );
        assert!(!TraceMaskCleanupMode::Open3Run.leaves_filtered_foreground_runs());
    }

    #[test]
    fn reports_roi_clip_padding_for_roi_clip_modes() {
        assert_eq!(
            TraceMaskCleanupMode::FillUnionRunHClose5RoiClip8NoiseBMin512Shape3Run.roi_clip_pad(),
            8
        );
        assert_eq!(
            TraceMaskCleanupMode::FillUnionRunHClose5RoiClip16NoiseBMin512Shape3Run.roi_clip_pad(),
            16
        );
        assert_eq!(
            TraceMaskCleanupMode::FillUnionRunHClose5NoiseBMin512Shape3Run.roi_clip_pad(),
            0
        );
        assert_eq!(TraceMaskCleanupMode::None.roi_clip_pad(), 0);
    }

    #[test]
    fn exposes_fillrun_filter_policy_for_noise_modes() {
        assert!(matches!(
            TraceMaskCleanupMode::FillRunNoiseBMin128Loose2Run
                .fillrun_filter_config()
                .unwrap(),
            ComponentRunFilterCleanConfig::Noise(ComponentRunNoiseFilterCleanConfig {
                min_keep_area: 128,
                max_aspect_x100: 1200,
                ..
            })
        ));
        assert!(matches!(
            TraceMaskCleanupMode::FillRunNoiseBMin128Shape2Run
                .fillrun_filter_config()
                .unwrap(),
            ComponentRunFilterCleanConfig::Shape(ComponentShapeKeepCleanConfig {
                strict_density_x1000: 380,
                shape_min_side: 90,
                ..
            })
        ));
    }

    #[test]
    fn exposes_preset_fill_and_preset_run_filter_plans() {
        let fill = TraceMaskCleanupMode::FillUnionDirectHClose5RoiClipNoiseBMin512Shape3Run
            .preset_fill_plan()
            .unwrap();
        assert_eq!(fill.kind, TraceMaskPresetFillKind::BorderBackground);
        assert_eq!(
            fill.preset,
            TraceMaskCachedEditPreset::CloseHorizontal5RoiClip
        );
        assert!(fill.use_roi_boxes);
        assert!(fill.filter.is_some());

        let run = TraceMaskCleanupMode::Span96Open3NoiseBRun
            .preset_run_filter_plan()
            .unwrap();
        assert_eq!(
            run.first_preset,
            TraceMaskCachedEditPreset::SpanFill { max_gap: 96 }
        );
        assert_eq!(run.second_preset, Some(TraceMaskCachedEditPreset::Open3));
    }

    #[test]
    fn exposes_cached_edit_plans_for_simple_modes() {
        let open = TraceMaskCleanupMode::Close3Open3
            .cached_edit_plan()
            .unwrap();
        assert_eq!(open.first_preset, TraceMaskCachedEditPreset::Close3);
        assert_eq!(open.second_preset, Some(TraceMaskCachedEditPreset::Open3));
        assert!(!open.use_roi_boxes);
        assert!(!open.preserve_cached_pixels);

        let hclose = TraceMaskCleanupMode::HClose5Only
            .cached_edit_plan()
            .unwrap();
        assert_eq!(
            hclose.first_preset,
            TraceMaskCachedEditPreset::CloseHorizontal5
        );
        assert!(hclose.preserve_cached_pixels);

        let roi = TraceMaskCleanupMode::HClose5RoiRowColAndC8
            .cached_edit_plan()
            .unwrap();
        assert!(roi.use_roi_boxes);
        assert_eq!(
            roi.first_preset,
            TraceMaskCachedEditPreset::CloseHorizontal5SolidifyRowColAnd { min_count: 8 }
        );
    }

    #[test]
    fn exposes_gap_fill_plans_for_run_hclose_modes() {
        let full = TraceMaskCleanupMode::FillUnionRunHClose5NoiseBMin512Shape3Run
            .gap_fill_plan()
            .unwrap();
        assert_eq!(full.max_gap, 4);
        assert_eq!(full.roi_pad, None);
        assert!(full.foreground_is_nonzero);
        assert!(full.filter.is_some());

        let roi = TraceMaskCleanupMode::FillUnionRunHClose5RoiClip16NoiseBMin512Shape3Run
            .gap_fill_plan()
            .unwrap();
        assert_eq!(roi.roi_pad, Some(16));
        assert_eq!(roi.max_gap, 4);
    }

    #[test]
    fn exposes_open3_noise_cleanup_policy() {
        assert!(matches!(
            TraceMaskCleanupMode::Open3NoiseB.open3_prune_op().unwrap(),
            ByteMaskComponentPruneOp::LowDensityOrSkinny {
                min_low_density_area: 4096,
                max_density_x1000: 350,
                ..
            }
        ));

        let run = TraceMaskCleanupMode::Open3RunNoiseBRun
            .open3_run_filter_plan()
            .unwrap();
        assert_eq!(run.kind, TraceMaskOpen3RunFilterKind::RunOpen3Filter);
        assert!(matches!(
            run.filter,
            ComponentRunFilterCleanConfig::Noise(ComponentRunNoiseFilterCleanConfig {
                max_aspect_x100: 700,
                ..
            })
        ));

        let fillrun = TraceMaskCleanupMode::FillRunOpen3NoiseBRunNoSmall
            .fillrun_open3_filter_plan()
            .unwrap();
        assert_eq!(fillrun.min_area, 0);
        assert!(matches!(
            fillrun.filter,
            ComponentRunFilterCleanConfig::Noise(ComponentRunNoiseFilterCleanConfig {
                min_keep_area: 0,
                ..
            })
        ));
    }
}
