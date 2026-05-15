use super::*;
use crate::ops::baseline::{stats_from_weighted_samples, stats_masked, stats_roi, validate_roi};
impl ColorStats {
    pub fn new() -> Self {
        Self
    }

    pub fn calculate(&mut self, args: ColorStatsArgs<'_>) -> EidosResult<ColorStatsResult> {
        let src = validate_readable(args.src)?;
        let channels = match src.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.src.descriptor().fourcc,
                });
            }
        };
        let width = args.src.plane_shape(0)?.width;
        let src_rows = args.src.visible_rows(0)?;
        stats_rows(channels, width, src_rows)
    }

    pub fn calculate_roi(&mut self, args: ColorStatsRoiArgs<'_>) -> EidosResult<ColorStatsResult> {
        let src = validate_readable(args.src)?;
        let channels = match src.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.src.descriptor().fourcc,
                });
            }
        };
        validate_roi(args.src, args.roi)?;
        stats_roi(args.src, channels, args.roi)
    }

    pub fn calculate_masked(
        &mut self,
        args: ColorStatsMaskedArgs<'_>,
    ) -> EidosResult<ColorStatsResult> {
        let src = validate_readable(args.src)?;
        let channels = match src.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.src.descriptor().fourcc,
                });
            }
        };
        validate_same_dimensions(args.src, args.mask.as_frame())?;
        validate_mask_dst(args.mask)?;
        stats_masked(args.src, channels, args.mask)
    }

    pub fn calculate_weighted(
        &mut self,
        samples: &[WeightedColorSample],
    ) -> EidosResult<ColorStatsResult> {
        stats_from_weighted_samples(samples)
    }
}

impl ColorPercentileStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        std::mem::size_of_val(&self.histograms)
    }

    pub fn calculate(&mut self, args: ColorStatsArgs<'_>) -> EidosResult<ColorPercentiles> {
        let src = validate_readable(args.src)?;
        let channels = match src.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.src.descriptor().fourcc,
                });
            }
        };
        let width = args.src.plane_shape(0)?.width;
        let src_rows = args.src.visible_rows(0)?;
        percentile_rows(channels, width, src_rows, &mut self.histograms)
    }
}
