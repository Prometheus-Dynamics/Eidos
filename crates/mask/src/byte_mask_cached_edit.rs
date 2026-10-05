use crate::{
    ByteMaskHorizontalGapFill, ByteMaskHorizontalGapFillArgs, ByteMaskHorizontalGapFillConfig,
    ByteMaskHorizontalGapFillScratch, ByteMaskMorphology, ByteMaskMorphologyArgs,
    ByteMaskMorphologyConfig, ByteMaskMorphologyOp, ByteMaskMorphologyScratch, ByteMaskRoiBounds,
    ByteMaskRoiCleanup, ByteMaskRoiCleanupArgs, ByteMaskRoiCleanupConfig, ByteMaskRoiCleanupOp,
    ByteMaskRoiCleanupScratch, ByteMaskSpanFill, ByteMaskSpanFillArgs, ByteMaskSpanFillConfig,
    ByteMaskSpanFillScratch, EidosResult,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteMaskCachedEditOp {
    SpanFill {
        max_gap: usize,
    },
    HorizontalGapFill {
        max_gap: usize,
    },
    Morphology {
        op: ByteMaskMorphologyOp,
    },
    RoiCleanup {
        op: ByteMaskRoiCleanupOp,
        min_count: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteMaskCachedEditCachePolicy {
    UseReport,
    Invalidate,
    Preserve,
}

#[derive(Debug)]
pub struct ByteMaskCachedEditArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub cache_ready: bool,
    pub cached_mask_pixels: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteMaskCachedEditConfig {
    pub op: ByteMaskCachedEditOp,
    pub cache_policy: ByteMaskCachedEditCachePolicy,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskCachedEditReport {
    pub mask_pixels: usize,
    pub cache_ready: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskCachedEditScratch {
    pub span_fill: ByteMaskSpanFillScratch,
    pub horizontal_gap_fill: ByteMaskHorizontalGapFillScratch,
    pub morphology: ByteMaskMorphologyScratch,
    pub roi_cleanup: ByteMaskRoiCleanupScratch,
}

pub struct ByteMaskCachedEditor {
    config: ByteMaskCachedEditConfig,
}

impl ByteMaskCachedEditor {
    pub fn new(config: ByteMaskCachedEditConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskCachedEditConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskCachedEditArgs<'_, R>,
        scratch: &mut ByteMaskCachedEditScratch,
    ) -> EidosResult<ByteMaskCachedEditReport> {
        match self.config.op {
            ByteMaskCachedEditOp::SpanFill { max_gap } => {
                self.apply_span_fill(args, max_gap, scratch)
            }
            ByteMaskCachedEditOp::HorizontalGapFill { max_gap } => {
                self.apply_horizontal_gap_fill(args, max_gap, scratch)
            }
            ByteMaskCachedEditOp::Morphology { op } => self.apply_morphology(args, op, scratch),
            ByteMaskCachedEditOp::RoiCleanup { op, min_count } => {
                self.apply_roi_cleanup(args, op, min_count, scratch)
            }
        }
    }

    fn apply_span_fill<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskCachedEditArgs<'_, R>,
        max_gap: usize,
        scratch: &mut ByteMaskCachedEditScratch,
    ) -> EidosResult<ByteMaskCachedEditReport> {
        let pixels = args.width.saturating_mul(args.height);
        if pixels == 0 || max_gap == 0 {
            return Ok(ByteMaskCachedEditReport {
                mask_pixels: args.cached_mask_pixels,
                cache_ready: args.cache_ready,
            });
        }
        args.mask.resize(pixels, 0);
        let report = ByteMaskSpanFill::new(ByteMaskSpanFillConfig { max_gap }).apply(
            ByteMaskSpanFillArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
                cached_mask_pixels: args.cache_ready.then_some(args.cached_mask_pixels),
            },
            &mut scratch.span_fill,
        )?;
        args.mask.truncate(pixels);
        Ok(apply_cache_policy(
            self.config.cache_policy,
            args.cache_ready,
            args.cached_mask_pixels,
            report.mask_pixels,
        ))
    }

    fn apply_horizontal_gap_fill<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskCachedEditArgs<'_, R>,
        max_gap: usize,
        scratch: &mut ByteMaskCachedEditScratch,
    ) -> EidosResult<ByteMaskCachedEditReport> {
        let pixels = args.width.saturating_mul(args.height);
        if pixels == 0 || max_gap == 0 {
            return Ok(ByteMaskCachedEditReport {
                mask_pixels: args.cached_mask_pixels,
                cache_ready: args.cache_ready,
            });
        }
        args.mask.resize(pixels, 0);
        let report = ByteMaskHorizontalGapFill::new(ByteMaskHorizontalGapFillConfig { max_gap })
            .apply(
                ByteMaskHorizontalGapFillArgs {
                    mask: args.mask,
                    width: args.width,
                    height: args.height,
                    cached_mask_pixels: args.cache_ready.then_some(args.cached_mask_pixels),
                },
                &mut scratch.horizontal_gap_fill,
            )?;
        args.mask.truncate(pixels);
        Ok(apply_cache_policy(
            self.config.cache_policy,
            args.cache_ready,
            args.cached_mask_pixels,
            report.mask_pixels,
        ))
    }

    fn apply_morphology<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskCachedEditArgs<'_, R>,
        op: ByteMaskMorphologyOp,
        scratch: &mut ByteMaskCachedEditScratch,
    ) -> EidosResult<ByteMaskCachedEditReport> {
        let pixels = args.width.saturating_mul(args.height);
        if pixels == 0 || args.width == 0 || args.height == 0 {
            args.mask.clear();
            return Ok(apply_cache_policy(
                self.config.cache_policy,
                args.cache_ready,
                args.cached_mask_pixels,
                0,
            ));
        }
        args.mask.resize(pixels, 0);
        let report = ByteMaskMorphology::new(ByteMaskMorphologyConfig { op }).apply(
            ByteMaskMorphologyArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
            },
            &mut scratch.morphology,
        )?;
        args.mask.truncate(pixels);
        Ok(apply_cache_policy(
            self.config.cache_policy,
            args.cache_ready,
            args.cached_mask_pixels,
            report.mask_pixels,
        ))
    }

    fn apply_roi_cleanup<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskCachedEditArgs<'_, R>,
        op: ByteMaskRoiCleanupOp,
        min_count: usize,
        scratch: &mut ByteMaskCachedEditScratch,
    ) -> EidosResult<ByteMaskCachedEditReport> {
        let pixels = args.width.saturating_mul(args.height);
        if pixels == 0 || args.width == 0 || args.height == 0 {
            args.mask.clear();
            return Ok(apply_cache_policy(
                self.config.cache_policy,
                args.cache_ready,
                args.cached_mask_pixels,
                0,
            ));
        }
        args.mask.resize(pixels, 0);
        let report = ByteMaskRoiCleanup::new(ByteMaskRoiCleanupConfig { op, min_count }).apply(
            ByteMaskRoiCleanupArgs {
                mask: args.mask,
                rois: args.rois,
                width: args.width,
                height: args.height,
            },
            &mut scratch.roi_cleanup,
        )?;
        args.mask.truncate(pixels);
        Ok(apply_cache_policy(
            self.config.cache_policy,
            args.cache_ready,
            args.cached_mask_pixels,
            report.mask_pixels,
        ))
    }
}

fn apply_cache_policy(
    policy: ByteMaskCachedEditCachePolicy,
    previous_ready: bool,
    previous_pixels: usize,
    report_pixels: usize,
) -> ByteMaskCachedEditReport {
    match policy {
        ByteMaskCachedEditCachePolicy::UseReport => ByteMaskCachedEditReport {
            mask_pixels: report_pixels,
            cache_ready: true,
        },
        ByteMaskCachedEditCachePolicy::Invalidate => ByteMaskCachedEditReport {
            mask_pixels: 0,
            cache_ready: false,
        },
        ByteMaskCachedEditCachePolicy::Preserve => ByteMaskCachedEditReport {
            mask_pixels: previous_pixels,
            cache_ready: previous_ready,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ByteMaskRoi, ByteMaskRoiCleanupOp};

    #[test]
    fn span_fill_uses_cached_count_and_updates_ready_cache() {
        let mut mask = vec![255, 0, 255, 0, 0, 0, 0, 0, 0];
        let mut scratch = ByteMaskCachedEditScratch::default();

        let report = ByteMaskCachedEditor::new(ByteMaskCachedEditConfig {
            op: ByteMaskCachedEditOp::SpanFill { max_gap: 1 },
            cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
        })
        .apply(
            ByteMaskCachedEditArgs {
                mask: &mut mask,
                rois: &[] as &[ByteMaskRoi],
                width: 3,
                height: 3,
                cache_ready: true,
                cached_mask_pixels: 2,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            ByteMaskCachedEditReport {
                mask_pixels: 3,
                cache_ready: true,
            }
        );
        assert_eq!(&mask[..3], &[255, 255, 255]);
    }

    #[test]
    fn roi_cleanup_can_invalidate_cached_count() {
        let mut mask = vec![255; 9];
        let rois = [ByteMaskRoi {
            x0: 1,
            y0: 1,
            x1: 3,
            y1: 3,
        }];
        let mut scratch = ByteMaskCachedEditScratch::default();

        let report = ByteMaskCachedEditor::new(ByteMaskCachedEditConfig {
            op: ByteMaskCachedEditOp::RoiCleanup {
                op: ByteMaskRoiCleanupOp::Clip,
                min_count: 0,
            },
            cache_policy: ByteMaskCachedEditCachePolicy::Invalidate,
        })
        .apply(
            ByteMaskCachedEditArgs {
                mask: &mut mask,
                rois: &rois,
                width: 3,
                height: 3,
                cache_ready: true,
                cached_mask_pixels: 9,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            ByteMaskCachedEditReport {
                mask_pixels: 0,
                cache_ready: false,
            }
        );
        assert_eq!(mask, vec![0, 0, 0, 0, 255, 255, 0, 255, 255]);
    }

    #[test]
    fn horizontal_gap_fill_uses_cached_count_and_updates_ready_cache() {
        let mut mask = vec![255, 0, 255, 0, 0, 0, 0, 0, 0];
        let mut scratch = ByteMaskCachedEditScratch::default();

        let report = ByteMaskCachedEditor::new(ByteMaskCachedEditConfig {
            op: ByteMaskCachedEditOp::HorizontalGapFill { max_gap: 1 },
            cache_policy: ByteMaskCachedEditCachePolicy::UseReport,
        })
        .apply(
            ByteMaskCachedEditArgs {
                mask: &mut mask,
                rois: &[] as &[ByteMaskRoi],
                width: 3,
                height: 3,
                cache_ready: true,
                cached_mask_pixels: 2,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            ByteMaskCachedEditReport {
                mask_pixels: 3,
                cache_ready: true,
            }
        );
        assert_eq!(&mask[..3], &[255, 255, 255]);
    }
}
