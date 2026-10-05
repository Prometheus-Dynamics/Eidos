use crate::{
    ByteMaskCachedEditArgs, ByteMaskCachedEditCachePolicy, ByteMaskCachedEditConfig,
    ByteMaskCachedEditOp, ByteMaskCachedEditScratch, ByteMaskCachedEditor, ByteMaskRoiBounds,
    EidosResult, TraceMaskCachedEditPlan,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceMaskCachedEditPreset {
    SpanFill { max_gap: usize },
    HorizontalGapFill { max_gap: usize },
    CloseHorizontal5,
    CloseHorizontal5OnePass,
    SolidifyRows { min_count: usize },
    SolidifyRowColAnd { min_count: usize },
    Majority3x3Ge5,
    Open3,
    Close3,
    CloseHorizontal5RoiClip,
    CloseHorizontal5SolidifyRows { min_count: usize },
    CloseHorizontal5SolidifyRowColAnd { min_count: usize },
}

#[derive(Debug)]
pub struct TraceMaskCachedEditArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceMaskCachedEditConfig {
    pub op: ByteMaskCachedEditOp,
    pub cache_policy: ByteMaskCachedEditCachePolicy,
    pub ready_override: Option<bool>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCachedEditReport {
    pub mask_pixels: usize,
    pub cache_ready: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCachedEditScratch {
    pub cached_edit: ByteMaskCachedEditScratch,
}

pub struct TraceMaskCachedEditApplier {
    config: TraceMaskCachedEditConfig,
}

#[derive(Debug)]
pub struct TraceMaskCachedEditSequenceArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub steps: &'a [TraceMaskCachedEditConfig],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCachedEditSequenceConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCachedEditSequenceReport {
    pub mask_pixels: usize,
    pub cache_ready: bool,
    pub steps_applied: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCachedEditSequenceScratch {
    pub edit: TraceMaskCachedEditScratch,
}

pub struct TraceMaskCachedEditSequenceApplier {
    config: TraceMaskCachedEditSequenceConfig,
}

#[derive(Debug)]
pub struct TraceMaskCachedEditPresetArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceMaskCachedEditPresetConfig {
    pub preset: TraceMaskCachedEditPreset,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCachedEditPresetReport {
    pub mask_pixels: usize,
    pub cache_ready: bool,
    pub steps_applied: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCachedEditPresetScratch {
    pub edit: TraceMaskCachedEditScratch,
    pub sequence: TraceMaskCachedEditSequenceScratch,
}

pub struct TraceMaskCachedEditPresetApplier {
    config: TraceMaskCachedEditPresetConfig,
}

pub type TraceMaskCachedEditPresetCleanArgs<'a, R> = TraceMaskCachedEditPresetArgs<'a, R>;
pub type TraceMaskCachedEditPresetCleanConfig = TraceMaskCachedEditPresetConfig;
pub type TraceMaskCachedEditPresetCleanReport = TraceMaskCachedEditPresetReport;
pub type TraceMaskCachedEditPresetCleanScratch = TraceMaskCachedEditPresetScratch;

pub struct TraceMaskCachedEditPresetCleaner {
    config: TraceMaskCachedEditPresetCleanConfig,
}

#[derive(Debug)]
pub struct TraceMaskCachedEditPlanApplyArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub plan: TraceMaskCachedEditPlan,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCachedEditPlanApplyConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCachedEditPlanApplyReport {
    pub mask_pixels: usize,
    pub cache_ready: bool,
    pub presets_applied: usize,
    pub preserved_cached_pixels: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCachedEditPlanApplyScratch {
    pub first_preset: TraceMaskCachedEditPresetScratch,
    pub second_preset: TraceMaskCachedEditPresetScratch,
}

pub struct TraceMaskCachedEditPlanApplier {
    config: TraceMaskCachedEditPlanApplyConfig,
}

pub type TraceMaskCachedEditPlanApplyCleanArgs<'a, R> = TraceMaskCachedEditPlanApplyArgs<'a, R>;
pub type TraceMaskCachedEditPlanApplyCleanConfig = TraceMaskCachedEditPlanApplyConfig;
pub type TraceMaskCachedEditPlanApplyCleanReport = TraceMaskCachedEditPlanApplyReport;
pub type TraceMaskCachedEditPlanApplyCleanScratch = TraceMaskCachedEditPlanApplyScratch;

pub struct TraceMaskCachedEditPlanApplyCleaner {
    applier: TraceMaskCachedEditPlanApplier,
}

impl TraceMaskCachedEditApplier {
    pub fn new(config: TraceMaskCachedEditConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceMaskCachedEditConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: TraceMaskCachedEditArgs<'_, R>,
        scratch: &mut TraceMaskCachedEditScratch,
    ) -> EidosResult<TraceMaskCachedEditReport> {
        let previous_ready = *args.cache_ready;
        let previous_pixels = *args.cached_mask_pixels;
        let report = ByteMaskCachedEditor::new(ByteMaskCachedEditConfig {
            op: self.config.op,
            cache_policy: self.config.cache_policy,
        })
        .apply(
            ByteMaskCachedEditArgs {
                mask: args.mask,
                rois: args.rois,
                width: args.width,
                height: args.height,
                cache_ready: previous_ready,
                cached_mask_pixels: previous_pixels,
            },
            &mut scratch.cached_edit,
        )?;

        let cache_ready = self.config.ready_override.unwrap_or(report.cache_ready);
        *args.cache_ready = cache_ready;
        *args.cached_mask_pixels = report.mask_pixels;

        Ok(TraceMaskCachedEditReport {
            mask_pixels: report.mask_pixels,
            cache_ready,
        })
    }
}

impl TraceMaskCachedEditSequenceApplier {
    pub fn new(config: TraceMaskCachedEditSequenceConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceMaskCachedEditSequenceConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: TraceMaskCachedEditSequenceArgs<'_, R>,
        scratch: &mut TraceMaskCachedEditSequenceScratch,
    ) -> EidosResult<TraceMaskCachedEditSequenceReport> {
        let TraceMaskCachedEditSequenceArgs {
            mask,
            rois,
            width,
            height,
            cache_ready,
            cached_mask_pixels,
            steps,
        } = args;

        for step in steps {
            TraceMaskCachedEditApplier::new(*step).apply(
                TraceMaskCachedEditArgs {
                    mask: &mut *mask,
                    rois,
                    width,
                    height,
                    cache_ready,
                    cached_mask_pixels,
                },
                &mut scratch.edit,
            )?;
        }

        Ok(TraceMaskCachedEditSequenceReport {
            mask_pixels: *cached_mask_pixels,
            cache_ready: *cache_ready,
            steps_applied: steps.len(),
        })
    }
}

impl Default for TraceMaskCachedEditSequenceApplier {
    fn default() -> Self {
        Self::new(TraceMaskCachedEditSequenceConfig)
    }
}

impl TraceMaskCachedEditPreset {
    fn single_config(self) -> Option<TraceMaskCachedEditConfig> {
        match self {
            Self::SpanFill { max_gap } => Some(TraceMaskCachedEditConfig {
                op: ByteMaskCachedEditOp::SpanFill { max_gap },
                cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
                ready_override: None,
            }),
            Self::HorizontalGapFill { max_gap } => Some(TraceMaskCachedEditConfig {
                op: ByteMaskCachedEditOp::HorizontalGapFill { max_gap },
                cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
                ready_override: Some(true),
            }),
            Self::CloseHorizontal5 => Some(TraceMaskCachedEditConfig {
                op: ByteMaskCachedEditOp::Morphology {
                    op: crate::ByteMaskMorphologyOp::CloseHorizontal5,
                },
                cache_policy: ByteMaskCachedEditCachePolicy::Invalidate,
                ready_override: None,
            }),
            Self::CloseHorizontal5OnePass => Some(TraceMaskCachedEditConfig {
                op: ByteMaskCachedEditOp::Morphology {
                    op: crate::ByteMaskMorphologyOp::CloseHorizontal5OnePass,
                },
                cache_policy: ByteMaskCachedEditCachePolicy::Invalidate,
                ready_override: None,
            }),
            Self::SolidifyRows { min_count } => Some(TraceMaskCachedEditConfig {
                op: ByteMaskCachedEditOp::RoiCleanup {
                    op: crate::ByteMaskRoiCleanupOp::SolidifyRows,
                    min_count,
                },
                cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
                ready_override: None,
            }),
            Self::SolidifyRowColAnd { min_count } => Some(TraceMaskCachedEditConfig {
                op: ByteMaskCachedEditOp::RoiCleanup {
                    op: crate::ByteMaskRoiCleanupOp::SolidifyRowColAnd,
                    min_count,
                },
                cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
                ready_override: None,
            }),
            Self::Majority3x3Ge5 => Some(TraceMaskCachedEditConfig {
                op: ByteMaskCachedEditOp::Morphology {
                    op: crate::ByteMaskMorphologyOp::Majority3x3Ge5,
                },
                cache_policy: ByteMaskCachedEditCachePolicy::Preserve,
                ready_override: None,
            }),
            Self::Open3
            | Self::Close3
            | Self::CloseHorizontal5RoiClip
            | Self::CloseHorizontal5SolidifyRows { .. }
            | Self::CloseHorizontal5SolidifyRowColAnd { .. } => None,
        }
    }

    fn sequence_configs(self) -> Option<[TraceMaskCachedEditConfig; 2]> {
        match self {
            Self::Open3 => Some([
                TraceMaskCachedEditConfig {
                    op: ByteMaskCachedEditOp::Morphology {
                        op: crate::ByteMaskMorphologyOp::Erode3x3,
                    },
                    cache_policy: ByteMaskCachedEditCachePolicy::Preserve,
                    ready_override: None,
                },
                TraceMaskCachedEditConfig {
                    op: ByteMaskCachedEditOp::Morphology {
                        op: crate::ByteMaskMorphologyOp::Dilate3x3,
                    },
                    cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
                    ready_override: Some(true),
                },
            ]),
            Self::Close3 => Some([
                TraceMaskCachedEditConfig {
                    op: ByteMaskCachedEditOp::Morphology {
                        op: crate::ByteMaskMorphologyOp::Dilate3x3,
                    },
                    cache_policy: ByteMaskCachedEditCachePolicy::Preserve,
                    ready_override: None,
                },
                TraceMaskCachedEditConfig {
                    op: ByteMaskCachedEditOp::Morphology {
                        op: crate::ByteMaskMorphologyOp::Erode3x3,
                    },
                    cache_policy: ByteMaskCachedEditCachePolicy::Preserve,
                    ready_override: None,
                },
            ]),
            Self::CloseHorizontal5RoiClip => Some([
                TraceMaskCachedEditConfig {
                    op: ByteMaskCachedEditOp::Morphology {
                        op: crate::ByteMaskMorphologyOp::CloseHorizontal5,
                    },
                    cache_policy: ByteMaskCachedEditCachePolicy::Invalidate,
                    ready_override: None,
                },
                TraceMaskCachedEditConfig {
                    op: ByteMaskCachedEditOp::RoiCleanup {
                        op: crate::ByteMaskRoiCleanupOp::Clip,
                        min_count: 0,
                    },
                    cache_policy: ByteMaskCachedEditCachePolicy::Invalidate,
                    ready_override: None,
                },
            ]),
            Self::CloseHorizontal5SolidifyRows { min_count } => Some([
                TraceMaskCachedEditConfig {
                    op: ByteMaskCachedEditOp::Morphology {
                        op: crate::ByteMaskMorphologyOp::CloseHorizontal5,
                    },
                    cache_policy: ByteMaskCachedEditCachePolicy::Invalidate,
                    ready_override: None,
                },
                TraceMaskCachedEditConfig {
                    op: ByteMaskCachedEditOp::RoiCleanup {
                        op: crate::ByteMaskRoiCleanupOp::SolidifyRows,
                        min_count,
                    },
                    cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
                    ready_override: None,
                },
            ]),
            Self::CloseHorizontal5SolidifyRowColAnd { min_count } => Some([
                TraceMaskCachedEditConfig {
                    op: ByteMaskCachedEditOp::Morphology {
                        op: crate::ByteMaskMorphologyOp::CloseHorizontal5,
                    },
                    cache_policy: ByteMaskCachedEditCachePolicy::Invalidate,
                    ready_override: None,
                },
                TraceMaskCachedEditConfig {
                    op: ByteMaskCachedEditOp::RoiCleanup {
                        op: crate::ByteMaskRoiCleanupOp::SolidifyRowColAnd,
                        min_count,
                    },
                    cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
                    ready_override: None,
                },
            ]),
            _ => None,
        }
    }
}

impl TraceMaskCachedEditPresetApplier {
    pub fn new(config: TraceMaskCachedEditPresetConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceMaskCachedEditPresetConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: TraceMaskCachedEditPresetArgs<'_, R>,
        scratch: &mut TraceMaskCachedEditPresetScratch,
    ) -> EidosResult<TraceMaskCachedEditPresetReport> {
        let TraceMaskCachedEditPresetArgs {
            mask,
            rois,
            width,
            height,
            cache_ready,
            cached_mask_pixels,
        } = args;
        if let Some(config) = self.config.preset.single_config() {
            let report = TraceMaskCachedEditApplier::new(config).apply(
                TraceMaskCachedEditArgs {
                    mask,
                    rois,
                    width,
                    height,
                    cache_ready,
                    cached_mask_pixels,
                },
                &mut scratch.edit,
            )?;
            return Ok(TraceMaskCachedEditPresetReport {
                mask_pixels: report.mask_pixels,
                cache_ready: report.cache_ready,
                steps_applied: 1,
            });
        }
        let steps = self
            .config
            .preset
            .sequence_configs()
            .expect("trace mask preset should be a single edit or two-step sequence");
        let report = TraceMaskCachedEditSequenceApplier::default().apply(
            TraceMaskCachedEditSequenceArgs {
                mask,
                rois,
                width,
                height,
                cache_ready,
                cached_mask_pixels,
                steps: &steps,
            },
            &mut scratch.sequence,
        )?;
        Ok(TraceMaskCachedEditPresetReport {
            mask_pixels: report.mask_pixels,
            cache_ready: report.cache_ready,
            steps_applied: report.steps_applied,
        })
    }
}

impl TraceMaskCachedEditPresetCleaner {
    pub fn new(config: TraceMaskCachedEditPresetCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceMaskCachedEditPresetCleanConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: TraceMaskCachedEditPresetCleanArgs<'_, R>,
        scratch: &mut TraceMaskCachedEditPresetCleanScratch,
    ) -> EidosResult<TraceMaskCachedEditPresetCleanReport> {
        TraceMaskCachedEditPresetApplier::new(self.config).apply(args, scratch)
    }
}

impl TraceMaskCachedEditPlanApplier {
    pub fn new(config: TraceMaskCachedEditPlanApplyConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceMaskCachedEditPlanApplyConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: TraceMaskCachedEditPlanApplyArgs<'_, R>,
        scratch: &mut TraceMaskCachedEditPlanApplyScratch,
    ) -> EidosResult<TraceMaskCachedEditPlanApplyReport> {
        let _ = self.config;
        let TraceMaskCachedEditPlanApplyArgs {
            mask,
            rois,
            width,
            height,
            cache_ready,
            cached_mask_pixels,
            plan,
        } = args;
        let original_pixels = *cached_mask_pixels;
        let mut presets_applied = 0usize;

        let first_report = TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
            preset: plan.first_preset,
        })
        .apply(
            TraceMaskCachedEditPresetArgs {
                mask: &mut *mask,
                rois,
                width,
                height,
                cache_ready,
                cached_mask_pixels,
            },
            &mut scratch.first_preset,
        )?;
        presets_applied = presets_applied.saturating_add(1);
        let mut mask_pixels = first_report.mask_pixels;

        if let Some(second_preset) = plan.second_preset {
            let second_report =
                TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
                    preset: second_preset,
                })
                .apply(
                    TraceMaskCachedEditPresetArgs {
                        mask,
                        rois,
                        width,
                        height,
                        cache_ready,
                        cached_mask_pixels,
                    },
                    &mut scratch.second_preset,
                )?;
            presets_applied = presets_applied.saturating_add(1);
            mask_pixels = second_report.mask_pixels;
        }

        if plan.preserve_cached_pixels {
            *cache_ready = true;
            *cached_mask_pixels = original_pixels;
            mask_pixels = original_pixels;
        } else {
            *cache_ready = true;
            *cached_mask_pixels = mask_pixels;
        }

        Ok(TraceMaskCachedEditPlanApplyReport {
            mask_pixels,
            cache_ready: *cache_ready,
            presets_applied,
            preserved_cached_pixels: plan.preserve_cached_pixels,
        })
    }
}

impl Default for TraceMaskCachedEditPlanApplier {
    fn default() -> Self {
        Self::new(TraceMaskCachedEditPlanApplyConfig)
    }
}

impl TraceMaskCachedEditPlanApplyCleaner {
    pub fn new(config: TraceMaskCachedEditPlanApplyCleanConfig) -> Self {
        Self {
            applier: TraceMaskCachedEditPlanApplier::new(config),
        }
    }

    pub fn config(&self) -> TraceMaskCachedEditPlanApplyCleanConfig {
        self.applier.config()
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: TraceMaskCachedEditPlanApplyCleanArgs<'_, R>,
        scratch: &mut TraceMaskCachedEditPlanApplyCleanScratch,
    ) -> EidosResult<TraceMaskCachedEditPlanApplyCleanReport> {
        self.applier.apply(args, scratch)
    }
}

impl Default for TraceMaskCachedEditPlanApplyCleaner {
    fn default() -> Self {
        Self::new(TraceMaskCachedEditPlanApplyConfig)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ByteMaskRoi;

    #[test]
    fn applies_edit_and_updates_cache_state() {
        let mut mask = vec![1, 0, 1, 0, 0];
        let mut ready = false;
        let mut pixels = 0;
        let mut scratch = TraceMaskCachedEditScratch::default();

        let report = TraceMaskCachedEditApplier::new(TraceMaskCachedEditConfig {
            op: ByteMaskCachedEditOp::SpanFill { max_gap: 1 },
            cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
            ready_override: None,
        })
        .apply(
            TraceMaskCachedEditArgs {
                mask: &mut mask,
                rois: &[] as &[ByteMaskRoi],
                width: 5,
                height: 1,
                cache_ready: &mut ready,
                cached_mask_pixels: &mut pixels,
            },
            &mut scratch,
        )
        .expect("span fill should apply");

        assert_eq!(mask, vec![1, 255, 1, 0, 0]);
        assert_eq!(report.mask_pixels, 3);
        assert!(report.cache_ready);
        assert!(ready);
        assert_eq!(pixels, 3);
    }

    #[test]
    fn ready_override_controls_published_cache_state() {
        let mut mask = vec![1, 0, 1];
        let mut ready = true;
        let mut pixels = 2;
        let mut scratch = TraceMaskCachedEditScratch::default();

        let report = TraceMaskCachedEditApplier::new(TraceMaskCachedEditConfig {
            op: ByteMaskCachedEditOp::Morphology {
                op: crate::ByteMaskMorphologyOp::Dilate3x3,
            },
            cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
            ready_override: Some(false),
        })
        .apply(
            TraceMaskCachedEditArgs {
                mask: &mut mask,
                rois: &[] as &[ByteMaskRoi],
                width: 3,
                height: 1,
                cache_ready: &mut ready,
                cached_mask_pixels: &mut pixels,
            },
            &mut scratch,
        )
        .expect("dilate should apply");

        assert!(!report.cache_ready);
        assert!(!ready);
        assert_eq!(pixels, report.mask_pixels);
    }

    #[test]
    fn applies_cached_edit_sequence_and_publishes_final_cache_state() {
        let mut mask = vec![
            0, 0, 0, 0, 0, //
            0, 255, 255, 255, 0, //
            0, 255, 255, 255, 0, //
            0, 255, 255, 255, 0, //
            0, 0, 0, 0, 0,
        ];
        let mut ready = true;
        let mut pixels = 9;
        let mut scratch = TraceMaskCachedEditSequenceScratch::default();
        let steps = [
            TraceMaskCachedEditConfig {
                op: ByteMaskCachedEditOp::Morphology {
                    op: crate::ByteMaskMorphologyOp::Erode3x3,
                },
                cache_policy: ByteMaskCachedEditCachePolicy::Preserve,
                ready_override: None,
            },
            TraceMaskCachedEditConfig {
                op: ByteMaskCachedEditOp::Morphology {
                    op: crate::ByteMaskMorphologyOp::Dilate3x3,
                },
                cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
                ready_override: Some(true),
            },
        ];

        let report = TraceMaskCachedEditSequenceApplier::default()
            .apply(
                TraceMaskCachedEditSequenceArgs {
                    mask: &mut mask,
                    rois: &[] as &[ByteMaskRoi],
                    width: 5,
                    height: 5,
                    cache_ready: &mut ready,
                    cached_mask_pixels: &mut pixels,
                    steps: &steps,
                },
                &mut scratch,
            )
            .expect("sequence should apply");

        assert_eq!(report.steps_applied, 2);
        assert!(report.cache_ready);
        assert_eq!(report.mask_pixels, 9);
        assert_eq!(pixels, 9);
        assert!(ready);
    }

    #[test]
    fn preset_span_fill_uses_cached_edit_applier() {
        let mut mask = vec![1, 0, 1, 0, 0];
        let mut ready = false;
        let mut pixels = 0;
        let mut scratch = TraceMaskCachedEditPresetScratch::default();

        let report = TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
            preset: TraceMaskCachedEditPreset::SpanFill { max_gap: 1 },
        })
        .apply(
            TraceMaskCachedEditPresetArgs {
                mask: &mut mask,
                rois: &[] as &[ByteMaskRoi],
                width: 5,
                height: 1,
                cache_ready: &mut ready,
                cached_mask_pixels: &mut pixels,
            },
            &mut scratch,
        )
        .expect("preset span fill should apply");

        assert_eq!(mask, vec![1, 255, 1, 0, 0]);
        assert_eq!(
            report,
            TraceMaskCachedEditPresetReport {
                mask_pixels: 3,
                cache_ready: true,
                steps_applied: 1,
            }
        );
        assert!(ready);
        assert_eq!(pixels, 3);
    }

    #[test]
    fn preset_open3_runs_two_step_sequence() {
        let mut mask = vec![
            0, 0, 0, 0, 0, //
            0, 255, 255, 255, 0, //
            0, 255, 255, 255, 0, //
            0, 255, 255, 255, 0, //
            0, 0, 0, 0, 0,
        ];
        let mut ready = true;
        let mut pixels = 9;
        let mut scratch = TraceMaskCachedEditPresetScratch::default();

        let report = TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
            preset: TraceMaskCachedEditPreset::Open3,
        })
        .apply(
            TraceMaskCachedEditPresetArgs {
                mask: &mut mask,
                rois: &[] as &[ByteMaskRoi],
                width: 5,
                height: 5,
                cache_ready: &mut ready,
                cached_mask_pixels: &mut pixels,
            },
            &mut scratch,
        )
        .expect("preset open3 should apply");

        assert_eq!(
            report,
            TraceMaskCachedEditPresetReport {
                mask_pixels: 9,
                cache_ready: true,
                steps_applied: 2,
            }
        );
        assert!(ready);
        assert_eq!(pixels, 9);
    }

    #[test]
    fn preset_horizontal_gap_fill_overrides_ready_cache() {
        let mut mask = vec![1, 0, 1];
        let mut ready = false;
        let mut pixels = 0;
        let mut scratch = TraceMaskCachedEditPresetScratch::default();

        let report = TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
            preset: TraceMaskCachedEditPreset::HorizontalGapFill { max_gap: 1 },
        })
        .apply(
            TraceMaskCachedEditPresetArgs {
                mask: &mut mask,
                rois: &[] as &[ByteMaskRoi],
                width: 3,
                height: 1,
                cache_ready: &mut ready,
                cached_mask_pixels: &mut pixels,
            },
            &mut scratch,
        )
        .expect("preset horizontal gap fill should apply");

        assert_eq!(mask, vec![1, 255, 1]);
        assert_eq!(
            report,
            TraceMaskCachedEditPresetReport {
                mask_pixels: 3,
                cache_ready: true,
                steps_applied: 1,
            }
        );
        assert!(ready);
        assert_eq!(pixels, 3);
    }

    #[test]
    fn preset_close_horizontal5_roi_clip_runs_two_step_sequence() {
        let mut mask = vec![
            0, 0, 0, 0, 0, //
            0, 255, 0, 255, 0, //
            0, 0, 0, 0, 0,
        ];
        let rois = [ByteMaskRoi {
            x0: 1,
            y0: 1,
            x1: 4,
            y1: 2,
        }];
        let mut ready = true;
        let mut pixels = 2;
        let mut scratch = TraceMaskCachedEditPresetScratch::default();

        let report = TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
            preset: TraceMaskCachedEditPreset::CloseHorizontal5RoiClip,
        })
        .apply(
            TraceMaskCachedEditPresetArgs {
                mask: &mut mask,
                rois: &rois,
                width: 5,
                height: 3,
                cache_ready: &mut ready,
                cached_mask_pixels: &mut pixels,
            },
            &mut scratch,
        )
        .expect("preset close5 roi clip should apply");

        assert_eq!(report.steps_applied, 2);
        assert!(!report.cache_ready);
        assert!(!ready);
    }

    #[test]
    fn cached_edit_plan_applies_second_preset_and_publishes_final_pixels() {
        let mut mask = vec![
            0, 0, 0, 0, 0, //
            0, 255, 255, 255, 0, //
            0, 255, 255, 255, 0, //
            0, 255, 255, 255, 0, //
            0, 0, 0, 0, 0,
        ];
        let mut ready = true;
        let mut pixels = 9;
        let mut scratch = TraceMaskCachedEditPlanApplyScratch::default();

        let report = TraceMaskCachedEditPlanApplier::default()
            .apply(
                TraceMaskCachedEditPlanApplyArgs {
                    mask: &mut mask,
                    rois: &[] as &[ByteMaskRoi],
                    width: 5,
                    height: 5,
                    cache_ready: &mut ready,
                    cached_mask_pixels: &mut pixels,
                    plan: TraceMaskCachedEditPlan {
                        first_preset: TraceMaskCachedEditPreset::Close3,
                        second_preset: Some(TraceMaskCachedEditPreset::Open3),
                        use_roi_boxes: false,
                        preserve_cached_pixels: false,
                    },
                },
                &mut scratch,
            )
            .expect("cached edit plan should apply");

        assert_eq!(
            report,
            TraceMaskCachedEditPlanApplyReport {
                mask_pixels: 9,
                cache_ready: true,
                presets_applied: 2,
                preserved_cached_pixels: false,
            }
        );
        assert!(ready);
        assert_eq!(pixels, 9);
    }

    #[test]
    fn cached_edit_plan_can_preserve_original_cached_pixels() {
        let mut mask = vec![
            0, 255, 0, 255, 0, //
            0, 0, 0, 0, 0,
        ];
        let mut ready = true;
        let mut pixels = 2;
        let mut scratch = TraceMaskCachedEditPlanApplyScratch::default();

        let report = TraceMaskCachedEditPlanApplier::default()
            .apply(
                TraceMaskCachedEditPlanApplyArgs {
                    mask: &mut mask,
                    rois: &[] as &[ByteMaskRoi],
                    width: 5,
                    height: 2,
                    cache_ready: &mut ready,
                    cached_mask_pixels: &mut pixels,
                    plan: TraceMaskCachedEditPlan {
                        first_preset: TraceMaskCachedEditPreset::CloseHorizontal5,
                        second_preset: None,
                        use_roi_boxes: false,
                        preserve_cached_pixels: true,
                    },
                },
                &mut scratch,
            )
            .expect("cached edit plan should apply");

        assert_eq!(
            report,
            TraceMaskCachedEditPlanApplyReport {
                mask_pixels: 2,
                cache_ready: true,
                presets_applied: 1,
                preserved_cached_pixels: true,
            }
        );
        assert!(ready);
        assert_eq!(pixels, 2);
    }
}
