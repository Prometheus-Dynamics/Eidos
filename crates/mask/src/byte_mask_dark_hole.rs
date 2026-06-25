use eidos_geometry::HalfOpenBoxU;

use crate::{
    ComponentRowRunRecord, ComponentRunRecord, EidosResult, TraceByteMaskRingSupportCleanArgs,
    TraceByteMaskRingSupportCleanScratch, TraceByteMaskRingSupportCleaner,
    TraceByteMaskRunComponentsCleanArgs, TraceByteMaskRunComponentsCleanConfig,
    TraceByteMaskRunComponentsCleanScratch, TraceByteMaskRunComponentsCleaner,
};

#[derive(Debug)]
pub struct TraceByteMaskDarkHoleBoxesArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub frame_width: usize,
    pub frame_height: usize,
    pub rois: &'a [HalfOpenBoxU],
    pub boxes: &'a mut Vec<HalfOpenBoxU>,
}

pub type TraceByteMaskDarkHoleBoxesCleanArgs<'a> = TraceByteMaskDarkHoleBoxesArgs<'a>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskDarkHoleBoxesConfig {
    pub foreground_is_nonzero: bool,
    pub min_side: usize,
    pub max_side: usize,
    pub max_aspect_x100: usize,
    pub min_area: usize,
    pub min_density_x1000: usize,
    pub min_ring_sides: usize,
    pub min_ring_pixels: usize,
    pub max_boxes: usize,
}

pub type TraceByteMaskDarkHoleBoxesCleanConfig = TraceByteMaskDarkHoleBoxesConfig;

impl Default for TraceByteMaskDarkHoleBoxesConfig {
    fn default() -> Self {
        Self {
            foreground_is_nonzero: false,
            min_side: 0,
            max_side: 0,
            max_aspect_x100: 0,
            min_area: 0,
            min_density_x1000: 0,
            min_ring_sides: 0,
            min_ring_pixels: 0,
            max_boxes: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskDarkHoleBoxesReport {
    pub label_count: usize,
    pub candidate_box_count: usize,
    pub appended_box_count: usize,
    pub skipped_box_count: usize,
}

pub type TraceByteMaskDarkHoleBoxesCleanReport = TraceByteMaskDarkHoleBoxesReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskDarkHoleBoxesScratch {
    pub parent: Vec<usize>,
    pub runs: Vec<ComponentRunRecord>,
    pub row_offsets: Vec<usize>,
    pub x0: Vec<usize>,
    pub y0: Vec<usize>,
    pub x1: Vec<usize>,
    pub y1: Vec<usize>,
    pub pixels: Vec<usize>,
    pub previous_runs: Vec<ComponentRowRunRecord>,
    pub current_runs: Vec<ComponentRowRunRecord>,
    pub components: TraceByteMaskRunComponentsCleanScratch<ComponentRunRecord>,
    pub ring_support: TraceByteMaskRingSupportCleanScratch,
}

pub type TraceByteMaskDarkHoleBoxesCleanScratch = TraceByteMaskDarkHoleBoxesScratch;

impl Default for TraceByteMaskDarkHoleBoxesScratch {
    fn default() -> Self {
        Self {
            parent: Vec::new(),
            runs: Vec::new(),
            row_offsets: Vec::new(),
            x0: Vec::new(),
            y0: Vec::new(),
            x1: Vec::new(),
            y1: Vec::new(),
            pixels: Vec::new(),
            previous_runs: Vec::new(),
            current_runs: Vec::new(),
            components: TraceByteMaskRunComponentsCleanScratch::default(),
            ring_support: TraceByteMaskRingSupportCleanScratch::default(),
        }
    }
}

pub struct TraceByteMaskDarkHoleBoxesFinder {
    config: TraceByteMaskDarkHoleBoxesConfig,
}

pub struct TraceByteMaskDarkHoleBoxesCleaner {
    finder: TraceByteMaskDarkHoleBoxesFinder,
}

impl TraceByteMaskDarkHoleBoxesFinder {
    pub fn new(config: TraceByteMaskDarkHoleBoxesConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskDarkHoleBoxesConfig {
        self.config
    }

    pub fn find_into(
        &self,
        args: TraceByteMaskDarkHoleBoxesArgs<'_>,
        scratch: &mut TraceByteMaskDarkHoleBoxesScratch,
    ) -> EidosResult<TraceByteMaskDarkHoleBoxesReport> {
        if args.frame_width == 0 || args.frame_height == 0 || args.rois.is_empty() {
            return Ok(TraceByteMaskDarkHoleBoxesReport::default());
        }

        let labels =
            TraceByteMaskRunComponentsCleaner::new(TraceByteMaskRunComponentsCleanConfig {
                foreground_is_nonzero: self.config.foreground_is_nonzero,
            })
            .apply(
                TraceByteMaskRunComponentsCleanArgs {
                    mask: args.mask,
                    width: args.frame_width,
                    height: args.frame_height,
                    parent: &mut scratch.parent,
                    runs: &mut scratch.runs,
                    row_offsets: &mut scratch.row_offsets,
                    x0: &mut scratch.x0,
                    y0: &mut scratch.y0,
                    x1: &mut scratch.x1,
                    y1: &mut scratch.y1,
                    pixels: &mut scratch.pixels,
                    previous_runs: &mut scratch.previous_runs,
                    current_runs: &mut scratch.current_runs,
                },
                &mut scratch.components,
            )?
            .label_count;

        let before = args.boxes.len();
        let max_len = if self.config.max_boxes == 0 {
            usize::MAX
        } else {
            before.saturating_add(self.config.max_boxes)
        };
        let mut candidate_box_count = 0usize;
        let mut skipped_box_count = 0usize;

        for root in 0..labels {
            if args.boxes.len() >= max_len {
                break;
            }
            let x0 = scratch.x0[root].min(args.frame_width);
            let y0 = scratch.y0[root].min(args.frame_height);
            let x1 = scratch.x1[root].min(args.frame_width);
            let y1 = scratch.y1[root].min(args.frame_height);
            if x0 >= x1 || y0 >= y1 {
                skipped_box_count = skipped_box_count.saturating_add(1);
                continue;
            }

            if x0 == 0 || y0 == 0 || x1 >= args.frame_width || y1 >= args.frame_height {
                skipped_box_count = skipped_box_count.saturating_add(1);
                continue;
            }

            let width = x1 - x0;
            let height = y1 - y0;
            let min_side = width.min(height);
            let max_side = width.max(height);
            if min_side < self.config.min_side {
                skipped_box_count = skipped_box_count.saturating_add(1);
                continue;
            }
            if self.config.max_side > 0 && max_side > self.config.max_side {
                skipped_box_count = skipped_box_count.saturating_add(1);
                continue;
            }
            if self.config.max_aspect_x100 > 0
                && max_side.saturating_mul(100)
                    > min_side.max(1).saturating_mul(self.config.max_aspect_x100)
            {
                skipped_box_count = skipped_box_count.saturating_add(1);
                continue;
            }

            let area = scratch.pixels[root];
            let bbox_area = width.saturating_mul(height).max(1);
            if area < self.config.min_area {
                skipped_box_count = skipped_box_count.saturating_add(1);
                continue;
            }
            if self.config.min_density_x1000 > 0
                && area.saturating_mul(1000)
                    < bbox_area.saturating_mul(self.config.min_density_x1000)
            {
                skipped_box_count = skipped_box_count.saturating_add(1);
                continue;
            }

            let bbox = HalfOpenBoxU { x0, y0, x1, y1 };
            if !args
                .rois
                .iter()
                .copied()
                .any(|roi| roi.intersection_area(bbox) > 0)
            {
                skipped_box_count = skipped_box_count.saturating_add(1);
                continue;
            }

            let ring_support = TraceByteMaskRingSupportCleaner::default()
                .count(
                    TraceByteMaskRingSupportCleanArgs {
                        mask: args.mask.as_slice(),
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                        bbox,
                    },
                    &mut scratch.ring_support,
                )
                .unwrap_or_default();
            if ring_support.supported_sides < self.config.min_ring_sides
                || ring_support.mask_pixels < self.config.min_ring_pixels
            {
                skipped_box_count = skipped_box_count.saturating_add(1);
                continue;
            }

            candidate_box_count = candidate_box_count.saturating_add(1);
            args.boxes.push(bbox);
        }

        Ok(TraceByteMaskDarkHoleBoxesReport {
            label_count: labels,
            candidate_box_count,
            appended_box_count: args.boxes.len().saturating_sub(before),
            skipped_box_count,
        })
    }
}

impl Default for TraceByteMaskDarkHoleBoxesFinder {
    fn default() -> Self {
        Self::new(TraceByteMaskDarkHoleBoxesConfig::default())
    }
}

impl TraceByteMaskDarkHoleBoxesCleaner {
    pub fn new(config: TraceByteMaskDarkHoleBoxesCleanConfig) -> Self {
        Self {
            finder: TraceByteMaskDarkHoleBoxesFinder::new(config),
        }
    }

    pub fn config(&self) -> TraceByteMaskDarkHoleBoxesCleanConfig {
        self.finder.config()
    }

    pub fn find_into(
        &self,
        args: TraceByteMaskDarkHoleBoxesCleanArgs<'_>,
        scratch: &mut TraceByteMaskDarkHoleBoxesCleanScratch,
    ) -> EidosResult<TraceByteMaskDarkHoleBoxesCleanReport> {
        self.finder.find_into(args, scratch)
    }
}

impl Default for TraceByteMaskDarkHoleBoxesCleaner {
    fn default() -> Self {
        Self::new(TraceByteMaskDarkHoleBoxesConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_hole_boxes_filters_components_and_appends_bboxes() {
        let width = 12usize;
        let height = 12usize;
        let mut mask = vec![255u8; width * height];
        for y in 4..8 {
            for x in 4..8 {
                mask[y * width + x] = 0;
            }
        }
        for x in 2..10 {
            mask[2 * width + x] = 0;
            mask[9 * width + x] = 0;
        }
        for y in 4..8 {
            mask[y * width + 2] = 0;
            mask[y * width + 9] = 0;
        }

        let rois = [HalfOpenBoxU {
            x0: 2,
            y0: 2,
            x1: 10,
            y1: 10,
        }];
        let mut boxes = Vec::new();
        let mut scratch = TraceByteMaskDarkHoleBoxesScratch::default();

        let report = TraceByteMaskDarkHoleBoxesFinder::new(TraceByteMaskDarkHoleBoxesConfig {
            min_side: 4,
            min_area: 16,
            min_density_x1000: 900,
            min_ring_sides: 4,
            min_ring_pixels: 16,
            ..TraceByteMaskDarkHoleBoxesConfig::default()
        })
        .find_into(
            TraceByteMaskDarkHoleBoxesArgs {
                mask: &mut mask,
                frame_width: width,
                frame_height: height,
                rois: &rois,
                boxes: &mut boxes,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.appended_box_count, 1);
        assert_eq!(
            boxes,
            vec![HalfOpenBoxU {
                x0: 4,
                y0: 4,
                x1: 8,
                y1: 8,
            }]
        );
    }
}
