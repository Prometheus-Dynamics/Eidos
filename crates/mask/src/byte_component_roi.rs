use crate::{
    ByteMaskMorphology, ByteMaskMorphologyArgs, ByteMaskMorphologyConfig, ByteMaskMorphologyOp,
    ByteMaskMorphologyScratch, ByteMaskRoi, ByteMaskRunComponents, ByteMaskRunComponentsArgs,
    ByteMaskRunComponentsConfig, ByteMaskRunComponentsScratch, EidosResult,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct ByteMaskComponentRoiArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteMaskComponentRoiConfig {
    pub foreground_is_nonzero: bool,
    pub min_pixels: usize,
    pub min_width: usize,
    pub min_height: usize,
    pub max_aspect_num: usize,
    pub pad: usize,
    pub max_frame_area_num: usize,
    pub max_frame_area_den: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskComponentRoiReport {
    pub component_count: usize,
    pub kept_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskComponentRoiScratch {
    pub components: ByteMaskRunComponentsScratch,
}

pub struct ByteMaskComponentRoiExtractor {
    config: ByteMaskComponentRoiConfig,
}

#[derive(Debug)]
pub struct ByteMaskMorphologyComponentRoiArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteMaskMorphologyComponentRoiConfig {
    pub foreground_is_nonzero: bool,
    pub dilate_iterations: usize,
    pub erode_iterations: usize,
    pub final_dilate_iterations: usize,
    pub component_roi: ByteMaskComponentRoiConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskMorphologyComponentRoiReport {
    pub morphology_mask_pixels: usize,
    pub component_count: usize,
    pub kept_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskMorphologyComponentRoiScratch {
    pub morphology_mask: Vec<u8>,
    pub morphology: ByteMaskMorphologyScratch,
    pub component_roi: ByteMaskComponentRoiScratch,
}

pub struct ByteMaskMorphologyComponentRoiExtractor {
    config: ByteMaskMorphologyComponentRoiConfig,
}

impl ByteMaskComponentRoiExtractor {
    pub fn new(config: ByteMaskComponentRoiConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskComponentRoiConfig {
        self.config
    }

    pub fn extract_into(
        &self,
        args: ByteMaskComponentRoiArgs<'_>,
        scratch: &mut ByteMaskComponentRoiScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> EidosResult<ByteMaskComponentRoiReport> {
        dst.clear();
        let report = ByteMaskRunComponents::new(ByteMaskRunComponentsConfig {
            foreground_is_nonzero: self.config.foreground_is_nonzero,
        })
        .apply(
            ByteMaskRunComponentsArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
            },
            &mut scratch.components,
        )?;

        let frame_area = args.width.saturating_mul(args.height);
        for root in 0..report.label_count {
            let pixels = scratch.components.pixels[root];
            if pixels < self.config.min_pixels {
                continue;
            }
            let x0 = scratch.components.x0[root];
            let y0 = scratch.components.y0[root];
            let x1 = scratch.components.x1[root];
            let y1 = scratch.components.y1[root];
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            let component_w = x1 - x0;
            let component_h = y1 - y0;
            if component_w < self.config.min_width || component_h < self.config.min_height {
                continue;
            }
            if self.config.max_aspect_num > 0
                && (component_w > component_h.saturating_mul(self.config.max_aspect_num)
                    || component_h > component_w.saturating_mul(self.config.max_aspect_num))
            {
                continue;
            }
            let box_x0 = x0.saturating_sub(self.config.pad);
            let box_y0 = y0.saturating_sub(self.config.pad);
            let box_x1 = x1.saturating_add(self.config.pad).min(args.width);
            let box_y1 = y1.saturating_add(self.config.pad).min(args.height);
            let box_area = box_x1
                .saturating_sub(box_x0)
                .saturating_mul(box_y1.saturating_sub(box_y0));
            if self.config.max_frame_area_den > 0
                && box_area.saturating_mul(self.config.max_frame_area_den)
                    > frame_area.saturating_mul(self.config.max_frame_area_num)
            {
                continue;
            }
            dst.push(ByteMaskRoi {
                x0: box_x0,
                y0: box_y0,
                x1: box_x1,
                y1: box_y1,
            });
        }

        Ok(ByteMaskComponentRoiReport {
            component_count: report.label_count,
            kept_count: dst.len(),
        })
    }
}

impl Default for ByteMaskComponentRoiExtractor {
    fn default() -> Self {
        Self::new(ByteMaskComponentRoiConfig {
            foreground_is_nonzero: true,
            min_pixels: 1,
            min_width: 0,
            min_height: 0,
            max_aspect_num: 0,
            pad: 0,
            max_frame_area_num: 1,
            max_frame_area_den: 0,
        })
    }
}

impl ByteMaskMorphologyComponentRoiExtractor {
    pub fn new(config: ByteMaskMorphologyComponentRoiConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskMorphologyComponentRoiConfig {
        self.config
    }

    pub fn extract_into(
        &self,
        args: ByteMaskMorphologyComponentRoiArgs<'_>,
        scratch: &mut ByteMaskMorphologyComponentRoiScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> EidosResult<ByteMaskMorphologyComponentRoiReport> {
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(eidos_core::EidosError::InvalidFrameDescriptor {
                reason: "byte mask morphology component ROI source is smaller than dimensions",
            });
        }

        scratch.morphology_mask.resize(pixels, 0);
        for (dst, src) in scratch
            .morphology_mask
            .iter_mut()
            .zip(args.mask.iter())
            .take(pixels)
        {
            let foreground = if self.config.foreground_is_nonzero {
                *src != 0
            } else {
                *src == 0
            };
            *dst = if foreground { 255 } else { 0 };
        }

        let mut morphology_mask_pixels = 0usize;
        for _ in 0..self.config.dilate_iterations {
            morphology_mask_pixels = ByteMaskMorphology::new(ByteMaskMorphologyConfig {
                op: ByteMaskMorphologyOp::Dilate3x3,
            })
            .apply(
                ByteMaskMorphologyArgs {
                    mask: &mut scratch.morphology_mask,
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.morphology,
            )?
            .mask_pixels;
        }
        for _ in 0..self.config.erode_iterations {
            morphology_mask_pixels = ByteMaskMorphology::new(ByteMaskMorphologyConfig {
                op: ByteMaskMorphologyOp::Erode3x3,
            })
            .apply(
                ByteMaskMorphologyArgs {
                    mask: &mut scratch.morphology_mask,
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.morphology,
            )?
            .mask_pixels;
        }
        for _ in 0..self.config.final_dilate_iterations {
            morphology_mask_pixels = ByteMaskMorphology::new(ByteMaskMorphologyConfig {
                op: ByteMaskMorphologyOp::Dilate3x3,
            })
            .apply(
                ByteMaskMorphologyArgs {
                    mask: &mut scratch.morphology_mask,
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.morphology,
            )?
            .mask_pixels;
        }

        if self.config.dilate_iterations == 0
            && self.config.erode_iterations == 0
            && self.config.final_dilate_iterations == 0
        {
            morphology_mask_pixels = scratch
                .morphology_mask
                .iter()
                .take(pixels)
                .filter(|&&value| value != 0)
                .count();
        }

        let component_report = ByteMaskComponentRoiExtractor::new(ByteMaskComponentRoiConfig {
            foreground_is_nonzero: true,
            ..self.config.component_roi
        })
        .extract_into(
            ByteMaskComponentRoiArgs {
                mask: &scratch.morphology_mask,
                width: args.width,
                height: args.height,
            },
            &mut scratch.component_roi,
            dst,
        )?;

        Ok(ByteMaskMorphologyComponentRoiReport {
            morphology_mask_pixels,
            component_count: component_report.component_count,
            kept_count: component_report.kept_count,
        })
    }
}

impl Default for ByteMaskMorphologyComponentRoiExtractor {
    fn default() -> Self {
        Self::new(ByteMaskMorphologyComponentRoiConfig {
            foreground_is_nonzero: true,
            dilate_iterations: 0,
            erode_iterations: 0,
            final_dilate_iterations: 0,
            component_roi: ByteMaskComponentRoiExtractor::default().config(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_padded_rois_from_byte_mask_components() {
        let mask = vec![255, 255, 0, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut scratch = ByteMaskComponentRoiScratch::default();
        let mut rois = Vec::new();

        let report = ByteMaskComponentRoiExtractor::new(ByteMaskComponentRoiConfig {
            foreground_is_nonzero: true,
            min_pixels: 2,
            min_width: 0,
            min_height: 0,
            max_aspect_num: 4,
            pad: 1,
            max_frame_area_num: 1,
            max_frame_area_den: 1,
        })
        .extract_into(
            ByteMaskComponentRoiArgs {
                mask: &mask,
                width: 4,
                height: 4,
            },
            &mut scratch,
            &mut rois,
        )
        .unwrap();

        assert_eq!(report.kept_count, 1);
        assert_eq!(
            rois,
            vec![ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 3,
                y1: 3,
            }]
        );
    }

    #[test]
    fn filters_component_rois_by_min_dimensions() {
        let mask = vec![
            255, 255, 255, 0, //
            0, 0, 0, 0, //
            255, 255, 255, 0, //
            255, 255, 255, 0,
        ];
        let mut scratch = ByteMaskComponentRoiScratch::default();
        let mut rois = Vec::new();

        ByteMaskComponentRoiExtractor::new(ByteMaskComponentRoiConfig {
            foreground_is_nonzero: true,
            min_pixels: 1,
            min_width: 3,
            min_height: 2,
            max_aspect_num: 0,
            pad: 0,
            max_frame_area_num: 1,
            max_frame_area_den: 1,
        })
        .extract_into(
            ByteMaskComponentRoiArgs {
                mask: &mask,
                width: 4,
                height: 4,
            },
            &mut scratch,
            &mut rois,
        )
        .unwrap();

        assert_eq!(
            rois,
            vec![ByteMaskRoi {
                x0: 0,
                y0: 2,
                x1: 3,
                y1: 4,
            }]
        );
    }

    #[test]
    fn extracts_component_rois_after_morphology() {
        let mut mask = vec![0u8; 36];
        mask[2 * 6 + 2] = 255;
        let mut scratch = ByteMaskMorphologyComponentRoiScratch::default();
        let mut rois = Vec::new();

        let report =
            ByteMaskMorphologyComponentRoiExtractor::new(ByteMaskMorphologyComponentRoiConfig {
                foreground_is_nonzero: true,
                dilate_iterations: 1,
                erode_iterations: 0,
                final_dilate_iterations: 0,
                component_roi: ByteMaskComponentRoiConfig {
                    foreground_is_nonzero: true,
                    min_pixels: 1,
                    min_width: 0,
                    min_height: 0,
                    max_aspect_num: 0,
                    pad: 0,
                    max_frame_area_num: 1,
                    max_frame_area_den: 0,
                },
            })
            .extract_into(
                ByteMaskMorphologyComponentRoiArgs {
                    mask: &mask,
                    width: 6,
                    height: 6,
                },
                &mut scratch,
                &mut rois,
            )
            .unwrap();

        assert_eq!(report.morphology_mask_pixels, 9);
        assert_eq!(report.kept_count, 1);
        assert_eq!(
            rois,
            vec![ByteMaskRoi {
                x0: 1,
                y0: 1,
                x1: 4,
                y1: 4,
            }]
        );
    }
}
