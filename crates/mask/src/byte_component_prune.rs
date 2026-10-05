use crate::EidosResult;
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct ByteMaskComponentPruneArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteMaskComponentPruneOp {
    MinArea {
        min_area: usize,
    },
    LowDensityOrSkinny {
        min_low_density_area: usize,
        max_density_x1000: usize,
        max_aspect_x100: usize,
        aspect_min_area: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteMaskComponentPruneConfig {
    pub op: ByteMaskComponentPruneOp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskComponentPruneReport {
    pub mask_pixels: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskComponentPruneScratch {
    pub seen: Vec<u8>,
    pub stack: Vec<usize>,
    pub component_indices: Vec<usize>,
}

pub struct ByteMaskComponentPruner {
    config: ByteMaskComponentPruneConfig,
}

impl ByteMaskComponentPruner {
    pub fn new(config: ByteMaskComponentPruneConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskComponentPruneConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ByteMaskComponentPruneArgs<'_>,
        scratch: &mut ByteMaskComponentPruneScratch,
    ) -> EidosResult<ByteMaskComponentPruneReport> {
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask component prune source is smaller than dimensions",
            });
        }

        args.mask.resize(pixels, 0);
        if pixels == 0 || args.width == 0 || args.height == 0 {
            scratch.seen.clear();
            scratch.stack.clear();
            scratch.component_indices.clear();
            return Ok(ByteMaskComponentPruneReport::default());
        }

        scratch.seen.resize(pixels, 0);
        scratch.seen.fill(0);
        scratch.stack.clear();
        scratch.component_indices.clear();

        let mut report = ByteMaskComponentPruneReport::default();
        for start in 0..pixels {
            if args.mask[start] == 0 || scratch.seen[start] != 0 {
                continue;
            }

            let component = collect_component(start, args.width, args.height, args.mask, scratch);
            if self.keep_component(component) {
                report.mask_pixels += component.area;
                report.kept_components += 1;
            } else {
                for index in scratch.component_indices.iter().copied() {
                    args.mask[index] = 0;
                }
                report.pruned_components += 1;
            }
        }

        Ok(report)
    }

    fn keep_component(&self, component: ByteMaskComponentStats) -> bool {
        match self.config.op {
            ByteMaskComponentPruneOp::MinArea { min_area } => component.area >= min_area,
            ByteMaskComponentPruneOp::LowDensityOrSkinny {
                min_low_density_area,
                max_density_x1000,
                max_aspect_x100,
                aspect_min_area,
            } => {
                let box_width = component.x1.saturating_sub(component.x0).max(1);
                let box_height = component.y1.saturating_sub(component.y0).max(1);
                let box_area = box_width.saturating_mul(box_height).max(1);
                let max_side = box_width.max(box_height);
                let min_side = box_width.min(box_height).max(1);
                let low_density = component.area >= min_low_density_area
                    && component.area.saturating_mul(1000)
                        < box_area.saturating_mul(max_density_x1000);
                let too_skinny = component.area >= aspect_min_area
                    && max_side.saturating_mul(100) > min_side.saturating_mul(max_aspect_x100);
                !(low_density || too_skinny)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ByteMaskComponentStats {
    area: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

fn collect_component(
    start: usize,
    width: usize,
    height: usize,
    mask: &[u8],
    scratch: &mut ByteMaskComponentPruneScratch,
) -> ByteMaskComponentStats {
    scratch.component_indices.clear();
    scratch.seen[start] = 1;
    scratch.stack.push(start);

    let mut stats = ByteMaskComponentStats {
        area: 0,
        x0: width,
        y0: height,
        x1: 0,
        y1: 0,
    };

    while let Some(index) = scratch.stack.pop() {
        stats.area += 1;
        scratch.component_indices.push(index);
        let x = index % width;
        let y = index / width;
        stats.x0 = stats.x0.min(x);
        stats.y0 = stats.y0.min(y);
        stats.x1 = stats.x1.max(x + 1);
        stats.y1 = stats.y1.max(y + 1);

        let y0 = y.saturating_sub(1);
        let y1 = (y + 1).min(height - 1);
        let x0 = x.saturating_sub(1);
        let x1 = (x + 1).min(width - 1);
        for yy in y0..=y1 {
            let row = yy * width;
            for xx in x0..=x1 {
                let next = row + xx;
                if mask[next] != 0 && scratch.seen[next] == 0 {
                    scratch.seen[next] = 1;
                    scratch.stack.push(next);
                }
            }
        }
    }

    stats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prunes_components_smaller_than_min_area() {
        let mut mask = vec![255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 0];
        let mut scratch = ByteMaskComponentPruneScratch::default();

        let report = ByteMaskComponentPruner::new(ByteMaskComponentPruneConfig {
            op: ByteMaskComponentPruneOp::MinArea { min_area: 2 },
        })
        .apply(
            ByteMaskComponentPruneArgs {
                mask: &mut mask,
                width: 5,
                height: 3,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 2);
        assert_eq!(report.kept_components, 1);
        assert_eq!(report.pruned_components, 1);
        assert_eq!(mask[0], 0);
        assert_eq!(mask[12], 255);
        assert_eq!(mask[13], 255);
    }

    #[test]
    fn prunes_low_density_large_component() {
        let mut mask = vec![
            255, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 255,
        ];
        let mut scratch = ByteMaskComponentPruneScratch::default();

        let report = ByteMaskComponentPruner::new(ByteMaskComponentPruneConfig {
            op: ByteMaskComponentPruneOp::LowDensityOrSkinny {
                min_low_density_area: 4,
                max_density_x1000: 500,
                max_aspect_x100: 1_000,
                aspect_min_area: 100,
            },
        })
        .apply(
            ByteMaskComponentPruneArgs {
                mask: &mut mask,
                width: 5,
                height: 5,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 0);
        assert_eq!(report.pruned_components, 1);
        assert!(mask.iter().all(|value| *value == 0));
    }
}
