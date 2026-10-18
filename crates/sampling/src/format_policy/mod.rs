use super::*;
impl SamplingFormatPolicy {
    pub fn for_fourcc(fourcc: FourCc) -> Self {
        let support = match FrameFormatClass::from_fourcc(fourcc) {
            FrameFormatClass::Luma8 => SamplingFormatSupport::Luma8,
            FrameFormatClass::PackedColor(_) => SamplingFormatSupport::PackedColor8,
            FrameFormatClass::Nv12
            | FrameFormatClass::Nv21
            | FrameFormatClass::I420
            | FrameFormatClass::Yv12
            | FrameFormatClass::Yuyv
            | FrameFormatClass::Uyvy => SamplingFormatSupport::SubsampledLumaOnly,
            FrameFormatClass::HighBitDepth(_) | FrameFormatClass::Bayer(_) => {
                SamplingFormatSupport::HighBitDepthCoordinatesOnly
            }
            FrameFormatClass::Compressed => SamplingFormatSupport::UnsupportedCompressed,
            FrameFormatClass::Unsupported => SamplingFormatSupport::UnsupportedFormat,
        };
        Self { fourcc, support }
    }
}
