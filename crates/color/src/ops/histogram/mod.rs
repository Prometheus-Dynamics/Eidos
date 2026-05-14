use super::*;
use crate::ops::baseline::{collect_roi_pixels, validate_roi};
use crate::types::JointHistogramView;

impl ColorHistogram {
    pub fn new() -> Self {
        Self
    }

    pub fn calculate(&mut self, args: ColorHistogramArgs<'_>) -> EidosResult<ColorHistogramResult> {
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
        let mut result = ColorHistogramResult {
            channel_count: channels.bytes_per_pixel(),
            channels: [[0; 256]; 4],
        };
        histogram_rows(channels, width, src_rows, &mut result.channels)?;
        Ok(result)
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
}
