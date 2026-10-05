use crate::EidosResult;
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub trait ByteMaskRoiBounds {
    fn x0(&self) -> usize;
    fn y0(&self) -> usize;
    fn x1(&self) -> usize;
    fn y1(&self) -> usize;
}

pub type ByteMaskRoi = eidos_geometry::HalfOpenBoxU;

impl ByteMaskRoiBounds for eidos_geometry::HalfOpenBoxU {
    fn x0(&self) -> usize {
        self.x0
    }

    fn y0(&self) -> usize {
        self.y0
    }

    fn x1(&self) -> usize {
        self.x1
    }

    fn y1(&self) -> usize {
        self.y1
    }
}

#[derive(Debug)]
pub struct ByteMaskRoiCleanupArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteMaskRoiCleanupOp {
    Clip,
    SolidifyRows,
    SolidifyRowColAnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteMaskRoiCleanupConfig {
    pub op: ByteMaskRoiCleanupOp,
    pub min_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiCleanupReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiCleanupScratch {
    pub temp: Vec<u8>,
    pub temp_b: Vec<u8>,
}

pub struct ByteMaskRoiCleanup {
    config: ByteMaskRoiCleanupConfig,
}

impl ByteMaskRoiCleanup {
    pub fn new(config: ByteMaskRoiCleanupConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskRoiCleanupConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskRoiCleanupArgs<'_, R>,
        scratch: &mut ByteMaskRoiCleanupScratch,
    ) -> EidosResult<ByteMaskRoiCleanupReport> {
        validate_args(&args)?;
        match self.config.op {
            ByteMaskRoiCleanupOp::Clip => clip_to_rois(args, scratch),
            ByteMaskRoiCleanupOp::SolidifyRows => {
                solidify_roi_rows(args, self.config.min_count, scratch)
            }
            ByteMaskRoiCleanupOp::SolidifyRowColAnd => {
                solidify_roi_rowcol_and(args, self.config.min_count, scratch)
            }
        }
    }
}

fn validate_args<R>(args: &ByteMaskRoiCleanupArgs<'_, R>) -> EidosResult<()> {
    let pixels = args.width.saturating_mul(args.height);
    if args.mask.len() < pixels {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "byte mask ROI cleanup source is smaller than dimensions",
        });
    }
    Ok(())
}

fn clip_to_rois<R: ByteMaskRoiBounds>(
    args: ByteMaskRoiCleanupArgs<'_, R>,
    scratch: &mut ByteMaskRoiCleanupScratch,
) -> EidosResult<ByteMaskRoiCleanupReport> {
    let pixels = args.width.saturating_mul(args.height);
    scratch.temp.resize(pixels, 0);
    scratch.temp.fill(0);
    if pixels == 0 || args.width == 0 || args.height == 0 {
        args.mask.clear();
        return Ok(ByteMaskRoiCleanupReport { mask_pixels: 0 });
    }

    let mut mask_pixels = 0usize;
    for roi in args.rois {
        let x0 = roi.x0().min(args.width);
        let y0 = roi.y0().min(args.height);
        let x1 = roi.x1().min(args.width);
        let y1 = roi.y1().min(args.height);
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        for y in y0..y1 {
            let start = y * args.width + x0;
            let end = y * args.width + x1;
            scratch.temp[start..end].copy_from_slice(&args.mask[start..end]);
            mask_pixels += args.mask[start..end]
                .iter()
                .filter(|value| **value != 0)
                .count();
        }
    }

    args.mask.resize(pixels, 0);
    args.mask.copy_from_slice(&scratch.temp);
    Ok(ByteMaskRoiCleanupReport { mask_pixels })
}

fn solidify_roi_rows<R: ByteMaskRoiBounds>(
    args: ByteMaskRoiCleanupArgs<'_, R>,
    min_count: usize,
    scratch: &mut ByteMaskRoiCleanupScratch,
) -> EidosResult<ByteMaskRoiCleanupReport> {
    let pixels = args.width.saturating_mul(args.height);
    scratch.temp.resize(pixels, 0);
    scratch.temp.fill(0);
    if pixels == 0 || args.width == 0 || args.height == 0 {
        args.mask.clear();
        return Ok(ByteMaskRoiCleanupReport { mask_pixels: 0 });
    }

    let mut mask_pixels = 0usize;
    for roi in args.rois {
        let x0 = roi.x0().min(args.width);
        let y0 = roi.y0().min(args.height);
        let x1 = roi.x1().min(args.width);
        let y1 = roi.y1().min(args.height);
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        for y in y0..y1 {
            let row = y * args.width;
            let mut first = x1;
            let mut last = x0;
            let mut count = 0usize;
            for x in x0..x1 {
                if args.mask[row + x] != 0 {
                    if first == x1 {
                        first = x;
                    }
                    last = x;
                    count += 1;
                }
            }
            if count < min_count || first > last {
                continue;
            }
            for index in row + first..=row + last {
                if scratch.temp[index] == 0 {
                    scratch.temp[index] = 255;
                    mask_pixels += 1;
                }
            }
        }
    }

    args.mask.resize(pixels, 0);
    args.mask.copy_from_slice(&scratch.temp);
    Ok(ByteMaskRoiCleanupReport { mask_pixels })
}

fn solidify_roi_rowcol_and<R: ByteMaskRoiBounds>(
    args: ByteMaskRoiCleanupArgs<'_, R>,
    min_count: usize,
    scratch: &mut ByteMaskRoiCleanupScratch,
) -> EidosResult<ByteMaskRoiCleanupReport> {
    let pixels = args.width.saturating_mul(args.height);
    scratch.temp.resize(pixels, 0);
    scratch.temp_b.resize(pixels, 0);
    scratch.temp.fill(0);
    scratch.temp_b.fill(0);
    if pixels == 0 || args.width == 0 || args.height == 0 {
        args.mask.clear();
        return Ok(ByteMaskRoiCleanupReport { mask_pixels: 0 });
    }

    for roi in args.rois {
        let x0 = roi.x0().min(args.width);
        let y0 = roi.y0().min(args.height);
        let x1 = roi.x1().min(args.width);
        let y1 = roi.y1().min(args.height);
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        for y in y0..y1 {
            let row = y * args.width;
            let mut first = x1;
            let mut last = x0;
            let mut count = 0usize;
            for x in x0..x1 {
                if args.mask[row + x] != 0 {
                    if first == x1 {
                        first = x;
                    }
                    last = x;
                    count += 1;
                }
            }
            if count >= min_count && first <= last {
                scratch.temp[row + first..=row + last].fill(255);
            }
        }
    }

    let mut mask_pixels = 0usize;
    for roi in args.rois {
        let x0 = roi.x0().min(args.width);
        let y0 = roi.y0().min(args.height);
        let x1 = roi.x1().min(args.width);
        let y1 = roi.y1().min(args.height);
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        for x in x0..x1 {
            let mut first = y1;
            let mut last = y0;
            let mut count = 0usize;
            for y in y0..y1 {
                if args.mask[y * args.width + x] != 0 {
                    if first == y1 {
                        first = y;
                    }
                    last = y;
                    count += 1;
                }
            }
            if count < min_count || first > last {
                continue;
            }
            for y in first..=last {
                let index = y * args.width + x;
                if scratch.temp[index] != 0 && scratch.temp_b[index] == 0 {
                    scratch.temp_b[index] = 255;
                    mask_pixels += 1;
                }
            }
        }
    }

    args.mask.resize(pixels, 0);
    args.mask.copy_from_slice(&scratch.temp_b);
    Ok(ByteMaskRoiCleanupReport { mask_pixels })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_mask_to_rois() {
        let mut mask = vec![255u8; 4 * 3];
        let rois = [ByteMaskRoi {
            x0: 1,
            y0: 1,
            x1: 3,
            y1: 3,
        }];
        let mut scratch = ByteMaskRoiCleanupScratch::default();
        let report = ByteMaskRoiCleanup::new(ByteMaskRoiCleanupConfig {
            op: ByteMaskRoiCleanupOp::Clip,
            min_count: 0,
        })
        .apply(
            ByteMaskRoiCleanupArgs {
                mask: &mut mask,
                rois: &rois,
                width: 4,
                height: 3,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 4);
        assert_eq!(mask, vec![0, 0, 0, 0, 0, 255, 255, 0, 0, 255, 255, 0]);
    }

    #[test]
    fn solidifies_roi_rows_with_enough_support() {
        let mut mask = vec![0u8; 5 * 3];
        mask[5 + 1] = 255;
        mask[5 + 3] = 255;
        let rois = [ByteMaskRoi {
            x0: 0,
            y0: 1,
            x1: 5,
            y1: 2,
        }];
        let mut scratch = ByteMaskRoiCleanupScratch::default();
        let report = ByteMaskRoiCleanup::new(ByteMaskRoiCleanupConfig {
            op: ByteMaskRoiCleanupOp::SolidifyRows,
            min_count: 2,
        })
        .apply(
            ByteMaskRoiCleanupArgs {
                mask: &mut mask,
                rois: &rois,
                width: 5,
                height: 3,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 3);
        assert_eq!(&mask[5..10], &[0, 255, 255, 255, 0]);
    }

    #[test]
    fn solidifies_rowcol_intersection() {
        let mut mask = vec![0u8; 4 * 4];
        mask[5] = 255;
        mask[6] = 255;
        mask[9] = 255;
        mask[10] = 255;
        let rois = [ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 4,
            y1: 4,
        }];
        let mut scratch = ByteMaskRoiCleanupScratch::default();
        let report = ByteMaskRoiCleanup::new(ByteMaskRoiCleanupConfig {
            op: ByteMaskRoiCleanupOp::SolidifyRowColAnd,
            min_count: 2,
        })
        .apply(
            ByteMaskRoiCleanupArgs {
                mask: &mut mask,
                rois: &rois,
                width: 4,
                height: 4,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 4);
        assert_eq!(mask[5], 255);
        assert_eq!(mask[6], 255);
        assert_eq!(mask[9], 255);
        assert_eq!(mask[10], 255);
    }

    #[test]
    fn clips_mask_to_geometry_half_open_boxes() {
        let mut mask = vec![255u8; 4 * 3];
        let rois = [eidos_geometry::HalfOpenBoxU {
            x0: 1,
            y0: 1,
            x1: 3,
            y1: 3,
        }];
        let mut scratch = ByteMaskRoiCleanupScratch::default();
        let report = ByteMaskRoiCleanup::new(ByteMaskRoiCleanupConfig {
            op: ByteMaskRoiCleanupOp::Clip,
            min_count: 0,
        })
        .apply(
            ByteMaskRoiCleanupArgs {
                mask: &mut mask,
                rois: &rois,
                width: 4,
                height: 3,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 4);
        assert_eq!(mask, vec![0, 0, 0, 0, 0, 255, 255, 0, 0, 255, 255, 0]);
    }
}
