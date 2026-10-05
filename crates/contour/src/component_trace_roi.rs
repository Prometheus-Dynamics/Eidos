use crate::{
    HullDpUnionBboxGateCleanArgs, HullDpUnionBboxGateCleanScratch, HullDpUnionBboxGateCleaner,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_geometry::{
    HalfOpenBoxPrepareCleanArgs, HalfOpenBoxPrepareCleanConfig, HalfOpenBoxPrepareCleanScratch,
    HalfOpenBoxPrepareCleaner, HalfOpenBoxU,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ComponentTraceRoiHullCandidateConfig {
    pub enabled: bool,
    pub min_area: usize,
    pub max_area: usize,
    pub min_aspect_x100: usize,
    pub max_density_x1000: usize,
    pub min_density_x1000: usize,
}

pub type ComponentTraceRoiHullCandidateCleanConfig = ComponentTraceRoiHullCandidateConfig;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ComponentTraceRoiPrepareConfig {
    pub component_min_area: usize,
    pub component_max_area: usize,
    pub component_min_pixels: usize,
    pub component_min_density_x1000: usize,
    pub component_max_density_x1000: usize,
    pub component_min_overlap_area: usize,
    pub component_min_overlap_x1000: usize,
    pub clip_to_source_roi: bool,
    pub pad: usize,
    pub prepare: HalfOpenBoxPrepareCleanConfig,
    pub hull_candidate: ComponentTraceRoiHullCandidateConfig,
}

#[derive(Debug)]
pub struct ComponentTraceRoiPrepareArgs<'a> {
    pub parent: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
    pub touched_roots: &'a [usize],
    pub source_rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ComponentTraceRoiPrepareReport {
    pub visited_roots: usize,
    pub output_count: usize,
    pub candidate_root_count: usize,
}

#[derive(Debug, Default)]
pub struct ComponentTraceRoiPrepareScratch {
    prepared_roi: Vec<HalfOpenBoxU>,
    prepare: HalfOpenBoxPrepareCleanScratch,
    hull_gate: HullDpUnionBboxGateCleanScratch,
}

pub struct ComponentTraceRoiPreparer {
    config: ComponentTraceRoiPrepareConfig,
}

pub type ComponentTraceRoiPrepareCleanArgs<'a> = ComponentTraceRoiPrepareArgs<'a>;
pub type ComponentTraceRoiPrepareCleanConfig = ComponentTraceRoiPrepareConfig;
pub type ComponentTraceRoiPrepareCleanReport = ComponentTraceRoiPrepareReport;
pub type ComponentTraceRoiPrepareCleanScratch = ComponentTraceRoiPrepareScratch;

pub struct ComponentTraceRoiPrepareCleaner {
    preparer: ComponentTraceRoiPreparer,
}

impl ComponentTraceRoiPreparer {
    pub fn new(config: ComponentTraceRoiPrepareConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentTraceRoiPrepareConfig {
        self.config
    }

    pub fn prepare_into(
        &self,
        args: ComponentTraceRoiPrepareArgs<'_>,
        scratch: &mut ComponentTraceRoiPrepareScratch,
        dst: &mut Vec<HalfOpenBoxU>,
        candidate_roots: &mut Vec<usize>,
    ) -> ComponentTraceRoiPrepareReport {
        dst.clear();
        if self.config.hull_candidate.enabled {
            candidate_roots.clear();
        }

        let labels = args.parent.len();
        if labels == 0
            || args.x0.len() < labels
            || args.y0.len() < labels
            || args.x1.len() < labels
            || args.y1.len() < labels
            || args.pixels.len() < labels
        {
            return ComponentTraceRoiPrepareReport::default();
        }

        let mut visited_roots = 0usize;
        let root_count = if args.touched_roots.is_empty() {
            labels
        } else {
            args.touched_roots.len()
        };

        for root_index in 0..root_count {
            let root = if args.touched_roots.is_empty() {
                root_index
            } else {
                args.touched_roots[root_index]
            };
            if root >= labels || args.parent[root] != root {
                continue;
            }
            visited_roots = visited_roots.saturating_add(1);

            let pixels = args.pixels[root];
            if pixels == 0 || pixels < self.config.component_min_pixels {
                continue;
            }
            let bbox = HalfOpenBoxU {
                x0: args.x0[root].min(args.frame_width),
                y0: args.y0[root].min(args.frame_height),
                x1: args.x1[root].min(args.frame_width),
                y1: args.y1[root].min(args.frame_height),
            };
            let width = bbox.x1.saturating_sub(bbox.x0);
            let height = bbox.y1.saturating_sub(bbox.y0);
            let area = width.saturating_mul(height);
            if width == 0 || height == 0 {
                continue;
            }

            let density_x1000 = pixels.saturating_mul(1000).checked_div(area).unwrap_or(0);
            self.maybe_push_hull_candidate(
                root,
                bbox,
                area,
                density_x1000,
                args.frame_width,
                args.frame_height,
                scratch,
                candidate_roots,
            );

            if area < self.config.component_min_area
                || (self.config.component_max_area > 0 && area > self.config.component_max_area)
            {
                continue;
            }
            if self.config.component_min_density_x1000 > 0
                && density_x1000 < self.config.component_min_density_x1000
            {
                continue;
            }
            if self.config.component_max_density_x1000 > 0
                && density_x1000 > self.config.component_max_density_x1000
            {
                continue;
            }
            let Some(roi_bbox) = accepted_source_overlap(
                bbox,
                args.source_rois,
                self.config.component_min_overlap_area,
                self.config.component_min_overlap_x1000,
                self.config.clip_to_source_roi,
            ) else {
                continue;
            };
            let trace_bbox = if self.config.clip_to_source_roi {
                roi_bbox
            } else {
                bbox
            };

            let padded = HalfOpenBoxU {
                x0: trace_bbox.x0.saturating_sub(self.config.pad),
                y0: trace_bbox.y0.saturating_sub(self.config.pad),
                x1: trace_bbox
                    .x1
                    .saturating_add(self.config.pad)
                    .min(args.frame_width),
                y1: trace_bbox
                    .y1
                    .saturating_add(self.config.pad)
                    .min(args.frame_height),
            };
            let prepared_width = padded.x1.saturating_sub(padded.x0);
            let prepared_height = padded.y1.saturating_sub(padded.y0);
            let prepared_area = prepared_width.saturating_mul(prepared_height);
            if self.config.prepare.split_size == 0 {
                if prepared_width != 0
                    && prepared_height != 0
                    && prepared_area >= self.config.prepare.min_area
                    && (self.config.prepare.max_area == 0
                        || prepared_area <= self.config.prepare.max_area)
                {
                    dst.push(padded);
                }
                continue;
            }
            scratch.prepared_roi.clear();
            HalfOpenBoxPrepareCleaner::new(self.config.prepare).prepare_into(
                HalfOpenBoxPrepareCleanArgs {
                    boxes: &[padded],
                    width: args.frame_width,
                    height: args.frame_height,
                },
                &mut scratch.prepare,
                &mut scratch.prepared_roi,
            );
            dst.extend(scratch.prepared_roi.iter().copied());
        }

        ComponentTraceRoiPrepareReport {
            visited_roots,
            output_count: dst.len(),
            candidate_root_count: candidate_roots.len(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn maybe_push_hull_candidate(
        &self,
        root: usize,
        bbox: HalfOpenBoxU,
        bbox_area: usize,
        density_x1000: usize,
        frame_width: usize,
        frame_height: usize,
        scratch: &mut ComponentTraceRoiPrepareScratch,
        candidate_roots: &mut Vec<usize>,
    ) {
        let config = self.config.hull_candidate;
        if !config.enabled {
            return;
        }
        let width = bbox.x1.saturating_sub(bbox.x0);
        let height = bbox.y1.saturating_sub(bbox.y0);
        let min_side = width.min(height).max(1);
        let aspect_x100 = width.max(height).saturating_mul(100) / min_side;
        let hull_gate_passes = (config.min_area == 0 || bbox_area >= config.min_area)
            && (config.max_area == 0 || bbox_area <= config.max_area)
            && (config.min_aspect_x100 == 0 || aspect_x100 >= config.min_aspect_x100)
            && (config.max_density_x1000 == 0 || density_x1000 <= config.max_density_x1000)
            && (config.min_density_x1000 == 0 || density_x1000 >= config.min_density_x1000);
        if hull_gate_passes
            && HullDpUnionBboxGateCleaner::default()
                .evaluate(
                    HullDpUnionBboxGateCleanArgs {
                        bbox,
                        bbox_area,
                        frame_width,
                        frame_height,
                    },
                    &mut scratch.hull_gate,
                )
                .passes
        {
            candidate_roots.push(root);
        }
    }
}

fn accepted_source_overlap(
    bbox: HalfOpenBoxU,
    source_rois: &[HalfOpenBoxU],
    min_overlap_area: usize,
    min_overlap_x1000: usize,
    clip_to_source_roi: bool,
) -> Option<HalfOpenBoxU> {
    if source_rois.is_empty() {
        return Some(bbox);
    }
    let bbox_area = bbox.area();
    if bbox_area == 0 {
        return None;
    }

    let mut overlap_area_sum = 0usize;
    let mut union = None::<HalfOpenBoxU>;
    for roi in source_rois.iter().copied() {
        let x0 = bbox.x0.max(roi.x0);
        let y0 = bbox.y0.max(roi.y0);
        let x1 = bbox.x1.min(roi.x1);
        let y1 = bbox.y1.min(roi.y1);
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        let clipped = HalfOpenBoxU { x0, y0, x1, y1 };
        overlap_area_sum = overlap_area_sum.saturating_add(clipped.area());
        union = Some(match union {
            Some(existing) => HalfOpenBoxU {
                x0: existing.x0.min(clipped.x0),
                y0: existing.y0.min(clipped.y0),
                x1: existing.x1.max(clipped.x1),
                y1: existing.y1.max(clipped.y1),
            },
            None => clipped,
        });
    }

    let union = union?;
    if overlap_area_sum < min_overlap_area {
        return None;
    }
    if min_overlap_x1000 > 0
        && overlap_area_sum.saturating_mul(1000) / bbox_area < min_overlap_x1000
    {
        return None;
    }
    Some(if clip_to_source_roi { union } else { bbox })
}

impl ComponentTraceRoiPrepareCleaner {
    pub fn new(config: ComponentTraceRoiPrepareCleanConfig) -> Self {
        Self {
            preparer: ComponentTraceRoiPreparer::new(config),
        }
    }

    pub fn config(&self) -> ComponentTraceRoiPrepareCleanConfig {
        self.preparer.config()
    }

    pub fn prepare_into(
        &self,
        args: ComponentTraceRoiPrepareCleanArgs<'_>,
        scratch: &mut ComponentTraceRoiPrepareCleanScratch,
        dst: &mut Vec<HalfOpenBoxU>,
        candidate_roots: &mut Vec<usize>,
    ) -> ComponentTraceRoiPrepareCleanReport {
        self.preparer
            .prepare_into(args, scratch, dst, candidate_roots)
    }
}

impl Default for ComponentTraceRoiPrepareCleaner {
    fn default() -> Self {
        Self::new(ComponentTraceRoiPrepareCleanConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roi(x0: usize, y0: usize, x1: usize, y1: usize) -> HalfOpenBoxU {
        HalfOpenBoxU { x0, y0, x1, y1 }
    }

    #[test]
    fn prepares_component_rois_and_hull_candidates() {
        let parent = [0, 1];
        let x0 = [10, 90];
        let y0 = [10, 90];
        let x1 = [34, 112];
        let y1 = [34, 112];
        let pixels = [400, 100];
        let source_rois = [roi(0, 0, 80, 80)];
        let mut scratch = ComponentTraceRoiPrepareScratch::default();
        let mut dst = Vec::new();
        let mut candidate_roots = Vec::new();

        let report = ComponentTraceRoiPreparer::new(ComponentTraceRoiPrepareConfig {
            component_min_area: 100,
            component_min_pixels: 64,
            pad: 2,
            prepare: HalfOpenBoxPrepareCleanConfig {
                min_area: 64,
                max_area: 0,
                split_size: 0,
                split_pad: 0,
            },
            hull_candidate: ComponentTraceRoiHullCandidateConfig {
                enabled: true,
                min_area: 100,
                ..ComponentTraceRoiHullCandidateConfig::default()
            },
            ..ComponentTraceRoiPrepareConfig::default()
        })
        .prepare_into(
            ComponentTraceRoiPrepareArgs {
                parent: &parent,
                x0: &x0,
                y0: &y0,
                x1: &x1,
                y1: &y1,
                pixels: &pixels,
                touched_roots: &[],
                source_rois: &source_rois,
                frame_width: 128,
                frame_height: 128,
            },
            &mut scratch,
            &mut dst,
            &mut candidate_roots,
        );

        assert_eq!(report.output_count, 1);
        assert_eq!(dst, [roi(8, 8, 36, 36)]);
        assert_eq!(candidate_roots, [0]);
    }
}
