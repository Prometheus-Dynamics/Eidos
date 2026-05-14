use super::*;
use crate::ops::baseline::{collect_roi_pixels, validate_roi};
use crate::types::{ColorHistogramView, JointHistogramView};

impl ColorHistogram {
    pub fn new() -> Self {
        Self
    }

    pub fn calculate(&mut self, args: ColorHistogramArgs<'_>) -> EidosResult<ColorHistogramResult> {
        let mut channels = [[0u32; 256]; 4];
        let channel_count = {
            let view = self.calculate_into(args, &mut channels)?;
            view.channel_count
        };
        Ok(ColorHistogramResult {
            channel_count,
            channels,
        })
    }

    pub fn calculate_into<'a>(
        &mut self,
        args: ColorHistogramArgs<'_>,
        channels_out: &'a mut [[u32; 256]; 4],
    ) -> EidosResult<ColorHistogramView<'a>> {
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
        channels_out.fill([0; 256]);
        histogram_rows(channels, width, src_rows, channels_out)?;
        Ok(ColorHistogramView {
            channel_count: channels.bytes_per_pixel(),
            channels: channels_out,
        })
    }

    pub fn calculate_roi(
        &mut self,
        args: ColorHistogramRoiArgs<'_>,
    ) -> EidosResult<ColorHistogramResult> {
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
        let mut result = ColorHistogramResult {
            channel_count: channels.bytes_per_pixel(),
            channels: [[0; 256]; 4],
        };
        let pixels = collect_roi_pixels(args.src, channels, args.roi)?;
        for rgba in pixels {
            for (channel, value) in [rgba.r, rgba.g, rgba.b, rgba.a]
                .iter()
                .enumerate()
                .take(result.channel_count)
            {
                result.channels[channel][*value as usize] += 1;
            }
        }
        Ok(result)
    }
}

impl JointHistogram {
    pub const BIN_COUNT: usize = 256 * 256;

    pub fn new() -> Self {
        Self
    }

    pub fn calculate(&mut self, args: JointHistogramArgs<'_>) -> EidosResult<JointHistogramResult> {
        let mut bins = vec![0u32; Self::BIN_COUNT];
        let (first_channel, second_channel) = {
            let view = self.calculate_into(args, &mut bins)?;
            (view.first_channel, view.second_channel)
        };
        Ok(JointHistogramResult {
            first_channel,
            second_channel,
            bins,
        })
    }

    pub fn calculate_quantized(
        &mut self,
        args: JointHistogramArgs<'_>,
        bins_per_channel: usize,
    ) -> EidosResult<JointHistogramResult> {
        if !(1..=256).contains(&bins_per_channel) {
            return Err(EidosError::OperationFailed {
                context: "eidos-color::JointHistogram::calculate_quantized".to_owned(),
                reason: "joint histogram bin count must be in 1..=256".to_owned(),
            });
        }
        let expected_len =
            bins_per_channel
                .checked_mul(bins_per_channel)
                .ok_or(EidosError::OperationFailed {
                    context: "eidos-color::JointHistogram::calculate_quantized".to_owned(),
                    reason: "joint histogram bin count overflowed".to_owned(),
                })?;
        let mut bins = vec![0u32; expected_len];
        let (first_channel, second_channel) = {
            let view = self.calculate_quantized_into(args, bins_per_channel, &mut bins)?;
            (view.first_channel, view.second_channel)
        };
        Ok(JointHistogramResult {
            first_channel,
            second_channel,
            bins,
        })
    }

    pub fn calculate_into<'a>(
        &mut self,
        args: JointHistogramArgs<'_>,
        bins: &'a mut [u32],
    ) -> EidosResult<JointHistogramView<'a>> {
        if bins.len() != Self::BIN_COUNT {
            return Err(EidosError::OperationFailed {
                context: "eidos-color::JointHistogram::calculate_into".to_owned(),
                reason: "joint histogram requires 256x256 bins".to_owned(),
            });
        }
        let src = validate_readable(args.src)?;
        let channels = match src.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.src.descriptor().fourcc,
                });
            }
        };
        bins.fill(0);
        let width = args.src.plane_shape(0)?.width;
        let src_rows = args.src.visible_rows(0)?;
        joint_histogram_rows(channels, width, src_rows, bins)?;
        Ok(JointHistogramView {
            first_channel: 0,
            second_channel: 1,
            bins,
        })
    }

    pub fn calculate_quantized_into<'a>(
        &mut self,
        args: JointHistogramArgs<'_>,
        bins_per_channel: usize,
        bins: &'a mut [u32],
    ) -> EidosResult<JointHistogramView<'a>> {
        if !(1..=256).contains(&bins_per_channel) {
            return Err(EidosError::OperationFailed {
                context: "eidos-color::JointHistogram::calculate_quantized_into".to_owned(),
                reason: "joint histogram bin count must be in 1..=256".to_owned(),
            });
        }
        let expected_len =
            bins_per_channel
                .checked_mul(bins_per_channel)
                .ok_or(EidosError::OperationFailed {
                    context: "eidos-color::JointHistogram::calculate_quantized_into".to_owned(),
                    reason: "joint histogram bin count overflowed".to_owned(),
                })?;
        if bins.len() != expected_len {
            return Err(EidosError::OperationFailed {
                context: "eidos-color::JointHistogram::calculate_quantized_into".to_owned(),
                reason: "joint histogram bin storage does not match requested bin count".to_owned(),
            });
        }
        if bins_per_channel == 256 {
            return self.calculate_into(args, bins);
        }
        let src = validate_readable(args.src)?;
        let channels = match src.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.src.descriptor().fourcc,
                });
            }
        };
        bins.fill(0);
        let width = args.src.plane_shape(0)?.width;
        let src_rows = args.src.visible_rows(0)?;
        joint_histogram_quantized_rows(channels, width, src_rows, bins_per_channel, bins)?;
        Ok(JointHistogramView {
            first_channel: 0,
            second_channel: 1,
            bins,
        })
    }
}
