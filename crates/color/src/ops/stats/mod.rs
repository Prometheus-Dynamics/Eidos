use super::*;
use crate::ops::baseline::{
    collect_masked_pixels, collect_roi_pixels, stats_from_rgba, validate_roi,
};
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
        stats_from_rgba(
            channels.bytes_per_pixel(),
            &collect_roi_pixels(args.src, channels, args.roi)?,
        )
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
        let pixels = collect_masked_pixels(args.src, channels, args.mask)?;
        stats_from_rgba(channels.bytes_per_pixel(), &pixels)
    }

    pub fn calculate_weighted(
        &mut self,
        samples: &[WeightedColorSample],
    ) -> EidosResult<ColorStatsResult> {
        let mut expanded = Vec::new();
        for sample in samples {
            for _ in 0..sample.weight {
                expanded.push(Rgba8 {
                    r: sample.rgb.r,
                    g: sample.rgb.g,
                    b: sample.rgb.b,
                    a: 255,
                });
            }
        }
        stats_from_rgba(3, &expanded)
    }
}

impl ColorPercentileStats {
    pub fn new() -> Self {
        Self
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
        percentile_rows(channels, width, src_rows)
    }
}
