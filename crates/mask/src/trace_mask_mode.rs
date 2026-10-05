#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceMaskMode {
    FullFastedge,
    FullFastedgeRange10,
    FullFastedgeRange14,
    FullFastedgeThr5Range10,
    FullFastedgeThr5Range12,
    FullFastedgeThr5Range14,
    FullFastedgeCompact,
    FullFastedgeFusedCompact,
    FullFastedgeRange14FusedCompact,
    FullFastedgeThr5Range10FusedCompact,
    FullFastedgeThr5Range12FusedCompact,
    FullFastedgeThr5Range14FusedCompact,
    FullFastedgeThr5Range10CellGridFusedCompact,
    FullFastedgeThr5Range10CellGridMaskOnlyFusedCompact,
    FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact,
    FullFastedgeThr5Range10CellGridRunsFusedCompact,
    FullFastedgeThr5Range10FusedRunsCompact,
    FullFastedgeThr5Range10FusedRoiMaskCompact,
    FullFastedgeThr5Range10RoiRunsCompact,
    TreeCountGe1,
    TreeCountGe8,
    TreeCountGe24,
    TreeCountGe1Compact,
    TreeCountGe8Compact,
    TreeCountGe24Compact,
}

impl TraceMaskMode {
    pub fn parse(value: &str) -> Result<Self, Box<dyn core::error::Error>> {
        match value {
            "full-fastedge" | "full_fastedge" => Ok(Self::FullFastedge),
            "full-fastedge-range10" | "full_fastedge_range10" => Ok(Self::FullFastedgeRange10),
            "full-fastedge-range14" | "full_fastedge_range14" => Ok(Self::FullFastedgeRange14),
            "full-fastedge-thr5-range10" | "full_fastedge_thr5_range10" => {
                Ok(Self::FullFastedgeThr5Range10)
            }
            "full-fastedge-thr5-range12" | "full_fastedge_thr5_range12" => {
                Ok(Self::FullFastedgeThr5Range12)
            }
            "full-fastedge-thr5-range14" | "full_fastedge_thr5_range14" => {
                Ok(Self::FullFastedgeThr5Range14)
            }
            "full-fastedge-compact" | "full_fastedge_compact" => Ok(Self::FullFastedgeCompact),
            "full-fastedge-fused-compact" | "full_fastedge_fused_compact" => {
                Ok(Self::FullFastedgeFusedCompact)
            }
            "full-fastedge-range14-fused-compact"
            | "full_fastedge_range14_fused_compact" => Ok(Self::FullFastedgeRange14FusedCompact),
            "full-fastedge-thr5-range10-fused-compact"
            | "full_fastedge_thr5_range10_fused_compact" => {
                Ok(Self::FullFastedgeThr5Range10FusedCompact)
            }
            "full-fastedge-thr5-range12-fused-compact"
            | "full_fastedge_thr5_range12_fused_compact" => {
                Ok(Self::FullFastedgeThr5Range12FusedCompact)
            }
            "full-fastedge-thr5-range14-fused-compact"
            | "full_fastedge_thr5_range14_fused_compact" => {
                Ok(Self::FullFastedgeThr5Range14FusedCompact)
            }
            "full-fastedge-thr5-range10-cellgrid-fused-compact"
            | "full_fastedge_thr5_range10_cellgrid_fused_compact" => {
                Ok(Self::FullFastedgeThr5Range10CellGridFusedCompact)
            }
            "full-fastedge-thr5-range10-cellgrid-maskonly-fused-compact"
            | "full_fastedge_thr5_range10_cellgrid_maskonly_fused_compact" => {
                Ok(Self::FullFastedgeThr5Range10CellGridMaskOnlyFusedCompact)
            }
            "full-fastedge-thr5-range10-cellgrid-maskonly-single-fused-compact"
            | "full_fastedge_thr5_range10_cellgrid_maskonly_single_fused_compact" => {
                Ok(Self::FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact)
            }
            "full-fastedge-thr5-range10-cellgrid-runs-fused-compact"
            | "full_fastedge_thr5_range10_cellgrid_runs_fused_compact" => {
                Ok(Self::FullFastedgeThr5Range10CellGridRunsFusedCompact)
            }
            "full-fastedge-thr5-range10-fused-runs-compact"
            | "full_fastedge_thr5_range10_fused_runs_compact" => {
                Ok(Self::FullFastedgeThr5Range10FusedRunsCompact)
            }
            "full-fastedge-thr5-range10-fused-roimask-compact"
            | "full_fastedge_thr5_range10_fused_roimask_compact" => {
                Ok(Self::FullFastedgeThr5Range10FusedRoiMaskCompact)
            }
            "full-fastedge-thr5-range10-roiruns-compact"
            | "full_fastedge_thr5_range10_roiruns_compact" => {
                Ok(Self::FullFastedgeThr5Range10RoiRunsCompact)
            }
            "tree-count-ge1" | "tree_count_ge1" => Ok(Self::TreeCountGe1),
            "tree-count-ge8" | "tree_count_ge8" => Ok(Self::TreeCountGe8),
            "tree-count-ge24" | "tree_count_ge24" => Ok(Self::TreeCountGe24),
            "tree-count-ge1-compact" | "tree_count_ge1_compact" => Ok(Self::TreeCountGe1Compact),
            "tree-count-ge8-compact" | "tree_count_ge8_compact" => Ok(Self::TreeCountGe8Compact),
            "tree-count-ge24-compact" | "tree_count_ge24_compact" => {
                Ok(Self::TreeCountGe24Compact)
            }
            _ => Err(
                "--trace-mask-mode must be full-fastedge, full-fastedge-range10, full-fastedge-range14, full-fastedge-thr5-range10, full-fastedge-thr5-range12, full-fastedge-thr5-range14, full-fastedge-compact, full-fastedge-fused-compact, full-fastedge-range14-fused-compact, full-fastedge-thr5-range10-fused-compact, full-fastedge-thr5-range12-fused-compact, full-fastedge-thr5-range14-fused-compact, full-fastedge-thr5-range10-cellgrid-fused-compact, full-fastedge-thr5-range10-cellgrid-maskonly-fused-compact, full-fastedge-thr5-range10-cellgrid-maskonly-single-fused-compact, full-fastedge-thr5-range10-cellgrid-runs-fused-compact, full-fastedge-thr5-range10-fused-runs-compact, full-fastedge-thr5-range10-fused-roimask-compact, full-fastedge-thr5-range10-roiruns-compact, tree-count-ge1, tree-count-ge8, tree-count-ge24, tree-count-ge1-compact, tree-count-ge8-compact, or tree-count-ge24-compact"
                    .into(),
            ),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::FullFastedge => "trace_mask_full_fastedge",
            Self::FullFastedgeRange10 => "trace_mask_full_fastedge_range10",
            Self::FullFastedgeRange14 => "trace_mask_full_fastedge_range14",
            Self::FullFastedgeThr5Range10 => "trace_mask_full_fastedge_thr5_range10",
            Self::FullFastedgeThr5Range12 => "trace_mask_full_fastedge_thr5_range12",
            Self::FullFastedgeThr5Range14 => "trace_mask_full_fastedge_thr5_range14",
            Self::FullFastedgeCompact => "trace_runs_full_fastedge_compact",
            Self::FullFastedgeFusedCompact => "trace_runs_full_fastedge_fused_compact",
            Self::FullFastedgeRange14FusedCompact => {
                "trace_runs_full_fastedge_range14_fused_compact"
            }
            Self::FullFastedgeThr5Range10FusedCompact => {
                "trace_runs_full_fastedge_thr5_range10_fused_compact"
            }
            Self::FullFastedgeThr5Range12FusedCompact => {
                "trace_runs_full_fastedge_thr5_range12_fused_compact"
            }
            Self::FullFastedgeThr5Range14FusedCompact => {
                "trace_runs_full_fastedge_thr5_range14_fused_compact"
            }
            Self::FullFastedgeThr5Range10CellGridFusedCompact => {
                "trace_runs_full_fastedge_thr5_range10_cellgrid_fused_compact"
            }
            Self::FullFastedgeThr5Range10CellGridMaskOnlyFusedCompact => {
                "trace_runs_full_fastedge_thr5_range10_cellgrid_maskonly_fused_compact"
            }
            Self::FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact => {
                "trace_runs_full_fastedge_thr5_range10_cellgrid_maskonly_single_fused_compact"
            }
            Self::FullFastedgeThr5Range10CellGridRunsFusedCompact => {
                "trace_runs_full_fastedge_thr5_range10_cellgrid_runs_fused_compact"
            }
            Self::FullFastedgeThr5Range10FusedRunsCompact => {
                "trace_runs_full_fastedge_thr5_range10_fused_runs_compact"
            }
            Self::FullFastedgeThr5Range10FusedRoiMaskCompact => {
                "trace_runs_full_fastedge_thr5_range10_fused_roimask_compact"
            }
            Self::FullFastedgeThr5Range10RoiRunsCompact => {
                "trace_runs_full_fastedge_thr5_range10_roiruns_compact"
            }
            Self::TreeCountGe1 => "trace_mask_tree_count_ge1",
            Self::TreeCountGe8 => "trace_mask_tree_count_ge8",
            Self::TreeCountGe24 => "trace_mask_tree_count_ge24",
            Self::TreeCountGe1Compact => "trace_runs_tree_count_ge1_compact",
            Self::TreeCountGe8Compact => "trace_runs_tree_count_ge8_compact",
            Self::TreeCountGe24Compact => "trace_runs_tree_count_ge24_compact",
        }
    }

    pub fn count_threshold(self) -> Option<u8> {
        match self {
            Self::FullFastedge
            | Self::FullFastedgeRange10
            | Self::FullFastedgeRange14
            | Self::FullFastedgeThr5Range10
            | Self::FullFastedgeThr5Range12
            | Self::FullFastedgeThr5Range14
            | Self::FullFastedgeCompact
            | Self::FullFastedgeFusedCompact
            | Self::FullFastedgeRange14FusedCompact
            | Self::FullFastedgeThr5Range10FusedCompact
            | Self::FullFastedgeThr5Range12FusedCompact
            | Self::FullFastedgeThr5Range14FusedCompact
            | Self::FullFastedgeThr5Range10CellGridFusedCompact
            | Self::FullFastedgeThr5Range10CellGridMaskOnlyFusedCompact
            | Self::FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact
            | Self::FullFastedgeThr5Range10CellGridRunsFusedCompact
            | Self::FullFastedgeThr5Range10FusedRunsCompact
            | Self::FullFastedgeThr5Range10FusedRoiMaskCompact
            | Self::FullFastedgeThr5Range10RoiRunsCompact => None,
            Self::TreeCountGe1 | Self::TreeCountGe1Compact => Some(1),
            Self::TreeCountGe8 | Self::TreeCountGe8Compact => Some(8),
            Self::TreeCountGe24 | Self::TreeCountGe24Compact => Some(24),
        }
    }

    pub fn fastedge_params(self) -> Option<(u8, u8)> {
        match self {
            Self::FullFastedge => Some((6, 12)),
            Self::FullFastedgeRange10 => Some((6, 10)),
            Self::FullFastedgeRange14 => Some((6, 14)),
            Self::FullFastedgeThr5Range10 => Some((5, 10)),
            Self::FullFastedgeThr5Range12 => Some((5, 12)),
            Self::FullFastedgeThr5Range14 => Some((5, 14)),
            Self::FullFastedgeCompact | Self::FullFastedgeFusedCompact => Some((6, 12)),
            Self::FullFastedgeRange14FusedCompact => Some((6, 14)),
            Self::FullFastedgeThr5Range10FusedCompact => Some((5, 10)),
            Self::FullFastedgeThr5Range12FusedCompact => Some((5, 12)),
            Self::FullFastedgeThr5Range14FusedCompact => Some((5, 14)),
            Self::FullFastedgeThr5Range10CellGridFusedCompact
            | Self::FullFastedgeThr5Range10CellGridMaskOnlyFusedCompact
            | Self::FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact
            | Self::FullFastedgeThr5Range10CellGridRunsFusedCompact => Some((5, 10)),
            Self::FullFastedgeThr5Range10FusedRunsCompact => Some((5, 10)),
            Self::FullFastedgeThr5Range10FusedRoiMaskCompact => Some((5, 10)),
            Self::FullFastedgeThr5Range10RoiRunsCompact => Some((5, 10)),
            _ => None,
        }
    }

    pub fn is_fastedge_fused_compact(self) -> bool {
        matches!(
            self,
            Self::FullFastedgeFusedCompact
                | Self::FullFastedgeRange14FusedCompact
                | Self::FullFastedgeThr5Range10FusedCompact
                | Self::FullFastedgeThr5Range12FusedCompact
                | Self::FullFastedgeThr5Range14FusedCompact
                | Self::FullFastedgeThr5Range10CellGridFusedCompact
                | Self::FullFastedgeThr5Range10CellGridMaskOnlyFusedCompact
                | Self::FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact
                | Self::FullFastedgeThr5Range10CellGridRunsFusedCompact
        )
    }

    pub fn is_fastedge_roi_runs_compact(self) -> bool {
        matches!(self, Self::FullFastedgeThr5Range10RoiRunsCompact)
    }

    pub fn is_fastedge_fused_runs_compact(self) -> bool {
        matches!(self, Self::FullFastedgeThr5Range10FusedRunsCompact)
    }

    pub fn is_fastedge_cellgrid_fused_compact(self) -> bool {
        matches!(
            self,
            Self::FullFastedgeThr5Range10CellGridFusedCompact
                | Self::FullFastedgeThr5Range10CellGridMaskOnlyFusedCompact
                | Self::FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact
                | Self::FullFastedgeThr5Range10CellGridRunsFusedCompact
        )
    }

    pub fn is_fastedge_cellgrid_mask_only(self) -> bool {
        matches!(
            self,
            Self::FullFastedgeThr5Range10CellGridMaskOnlyFusedCompact
                | Self::FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact
        )
    }

    pub fn is_fastedge_cellgrid_single_grid(self) -> bool {
        matches!(
            self,
            Self::FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact
        )
    }

    pub fn is_fastedge_cellgrid_runs_compact(self) -> bool {
        matches!(self, Self::FullFastedgeThr5Range10CellGridRunsFusedCompact)
    }

    pub fn is_fastedge_fused_roimask_compact(self) -> bool {
        matches!(self, Self::FullFastedgeThr5Range10FusedRoiMaskCompact)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceInitialMaskCountsPlanConfig {
    pub fallback_threshold: u8,
    pub fallback_min_range: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceInitialMaskCountsPlanArgs {
    pub mode: TraceMaskMode,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TraceInitialMaskCountsAction {
    FastCellBuildPublish,
    SingleDualGridMask,
    CellGridPrepare,
    CellGridBuildEmit,
    #[default]
    None,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TraceInitialMaskCountsPlanReport {
    pub action: TraceInitialMaskCountsAction,
    pub threshold: u8,
    pub min_range: u8,
    pub emit_binary_runs: bool,
    pub update_cached_mask_pixels: bool,
    pub mask_only: bool,
    pub single_grid: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TraceInitialMaskCountsPlanScratch;

pub struct TraceInitialMaskCountsPlanCleaner {
    config: TraceInitialMaskCountsPlanConfig,
}

pub type TraceInitialMaskCountsPlanCleanArgs = TraceInitialMaskCountsPlanArgs;
pub type TraceInitialMaskCountsPlanCleanConfig = TraceInitialMaskCountsPlanConfig;
pub type TraceInitialMaskCountsPlanCleanReport = TraceInitialMaskCountsPlanReport;
pub type TraceInitialMaskCountsPlanCleanScratch = TraceInitialMaskCountsPlanScratch;

impl Default for TraceInitialMaskCountsPlanConfig {
    fn default() -> Self {
        Self {
            fallback_threshold: 6,
            fallback_min_range: 12,
        }
    }
}

impl TraceInitialMaskCountsPlanCleaner {
    pub fn new(config: TraceInitialMaskCountsPlanCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceInitialMaskCountsPlanCleanConfig {
        self.config
    }

    pub fn plan(
        &self,
        args: TraceInitialMaskCountsPlanCleanArgs,
        _scratch: &mut TraceInitialMaskCountsPlanCleanScratch,
    ) -> TraceInitialMaskCountsPlanCleanReport {
        if args.mode.is_fastedge_roi_runs_compact() {
            let (threshold, min_range) = args
                .mode
                .fastedge_params()
                .expect("roi-runs fastedge mode must have params");
            return TraceInitialMaskCountsPlanCleanReport {
                action: TraceInitialMaskCountsAction::FastCellBuildPublish,
                threshold,
                min_range,
                emit_binary_runs: false,
                update_cached_mask_pixels: false,
                ..TraceInitialMaskCountsPlanCleanReport::default()
            };
        }
        if args.mode.is_fastedge_fused_runs_compact() {
            let (threshold, min_range) = args
                .mode
                .fastedge_params()
                .expect("fused-runs fastedge mode must have params");
            return TraceInitialMaskCountsPlanCleanReport {
                action: TraceInitialMaskCountsAction::FastCellBuildPublish,
                threshold,
                min_range,
                emit_binary_runs: true,
                update_cached_mask_pixels: true,
                ..TraceInitialMaskCountsPlanCleanReport::default()
            };
        }
        if args.mode.is_fastedge_fused_roimask_compact() {
            let (threshold, min_range) = args
                .mode
                .fastedge_params()
                .expect("fused-roimask fastedge mode must have params");
            return TraceInitialMaskCountsPlanCleanReport {
                action: TraceInitialMaskCountsAction::SingleDualGridMask,
                threshold,
                min_range,
                ..TraceInitialMaskCountsPlanCleanReport::default()
            };
        }
        if args.mode.is_fastedge_cellgrid_runs_compact() {
            return TraceInitialMaskCountsPlanCleanReport {
                action: TraceInitialMaskCountsAction::CellGridPrepare,
                ..TraceInitialMaskCountsPlanCleanReport::default()
            };
        }
        if args.mode.is_fastedge_cellgrid_fused_compact() {
            let (threshold, min_range) = args
                .mode
                .fastedge_params()
                .expect("cellgrid fused fastedge mode must have params");
            return TraceInitialMaskCountsPlanCleanReport {
                action: TraceInitialMaskCountsAction::CellGridBuildEmit,
                threshold,
                min_range,
                mask_only: args.mode.is_fastedge_cellgrid_mask_only(),
                single_grid: args.mode.is_fastedge_cellgrid_single_grid(),
                ..TraceInitialMaskCountsPlanCleanReport::default()
            };
        }
        if args.mode.is_fastedge_fused_compact() {
            let (threshold, min_range) = args
                .mode
                .fastedge_params()
                .expect("fused fastedge mode must have params");
            TraceInitialMaskCountsPlanCleanReport {
                action: TraceInitialMaskCountsAction::SingleDualGridMask,
                threshold,
                min_range,
                ..TraceInitialMaskCountsPlanCleanReport::default()
            }
        } else {
            TraceInitialMaskCountsPlanCleanReport {
                action: TraceInitialMaskCountsAction::SingleDualGridMask,
                threshold: self.config.fallback_threshold,
                min_range: self.config.fallback_min_range,
                ..TraceInitialMaskCountsPlanCleanReport::default()
            }
        }
    }
}

impl Default for TraceInitialMaskCountsPlanCleaner {
    fn default() -> Self {
        Self::new(TraceInitialMaskCountsPlanConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        TraceInitialMaskCountsAction, TraceInitialMaskCountsPlanArgs,
        TraceInitialMaskCountsPlanCleaner, TraceInitialMaskCountsPlanScratch, TraceMaskMode,
    };

    #[test]
    fn trace_mask_mode_parses_fastedge_variants() {
        assert_eq!(
            TraceMaskMode::parse("full-fastedge-thr5-range10-cellgrid-runs-fused-compact").unwrap(),
            TraceMaskMode::FullFastedgeThr5Range10CellGridRunsFusedCompact
        );
        assert_eq!(
            TraceMaskMode::parse("tree_count_ge24_compact").unwrap(),
            TraceMaskMode::TreeCountGe24Compact
        );
        assert!(TraceMaskMode::parse("unknown-mode").is_err());
    }

    #[test]
    fn trace_mask_mode_reports_thresholds_and_fastedge_params() {
        assert_eq!(TraceMaskMode::TreeCountGe8.count_threshold(), Some(8));
        assert_eq!(
            TraceMaskMode::FullFastedgeThr5Range14.fastedge_params(),
            Some((5, 14))
        );
        assert_eq!(TraceMaskMode::TreeCountGe1.fastedge_params(), None);
    }

    #[test]
    fn trace_mask_mode_classifies_compact_run_modes() {
        assert!(
            TraceMaskMode::FullFastedgeThr5Range10FusedRunsCompact.is_fastedge_fused_runs_compact()
        );
        assert!(
            TraceMaskMode::FullFastedgeThr5Range10RoiRunsCompact.is_fastedge_roi_runs_compact()
        );
        assert!(
            TraceMaskMode::FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact
                .is_fastedge_cellgrid_single_grid()
        );
        assert!(
            TraceMaskMode::FullFastedgeThr5Range10FusedRoiMaskCompact
                .is_fastedge_fused_roimask_compact()
        );
    }

    #[test]
    fn initial_mask_counts_planner_selects_fastedge_pipeline_action() {
        let mut scratch = TraceInitialMaskCountsPlanScratch;

        let fused_runs = TraceInitialMaskCountsPlanCleaner::default().plan(
            TraceInitialMaskCountsPlanArgs {
                mode: TraceMaskMode::FullFastedgeThr5Range10FusedRunsCompact,
            },
            &mut scratch,
        );
        assert_eq!(
            fused_runs.action,
            TraceInitialMaskCountsAction::FastCellBuildPublish
        );
        assert_eq!((fused_runs.threshold, fused_runs.min_range), (5, 10));
        assert!(fused_runs.emit_binary_runs);
        assert!(fused_runs.update_cached_mask_pixels);

        let cell_mask_only = TraceInitialMaskCountsPlanCleaner::default().plan(
            TraceInitialMaskCountsPlanArgs {
                mode: TraceMaskMode::FullFastedgeThr5Range10CellGridMaskOnlySingleFusedCompact,
            },
            &mut scratch,
        );
        assert_eq!(
            cell_mask_only.action,
            TraceInitialMaskCountsAction::CellGridBuildEmit
        );
        assert!(cell_mask_only.mask_only);
        assert!(cell_mask_only.single_grid);

        let fallback = TraceInitialMaskCountsPlanCleaner::default().plan(
            TraceInitialMaskCountsPlanArgs {
                mode: TraceMaskMode::TreeCountGe24,
            },
            &mut scratch,
        );
        assert_eq!(
            fallback.action,
            TraceInitialMaskCountsAction::SingleDualGridMask
        );
        assert_eq!((fallback.threshold, fallback.min_range), (6, 12));
    }
}
