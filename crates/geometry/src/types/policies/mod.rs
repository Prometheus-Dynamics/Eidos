use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    Nearest,
    /// Bilinear interpolation. Resize operations use half-pixel coordinates,
    /// matching OpenCV's `INTER_LINEAR` convention for u8 images.
    Linear,
    Area,
    Cubic,
    Lanczos3,
}

impl Interpolation {
    pub fn sampling_kernel(self) -> InterpolationKernel {
        match self {
            Self::Nearest => InterpolationKernel::Nearest,
            Self::Linear | Self::Area => InterpolationKernel::Bilinear,
            Self::Cubic => InterpolationKernel::Bicubic { a_milli: -500 },
            Self::Lanczos3 => InterpolationKernel::Lanczos { lobes: 3 },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryFormatSupport {
    SinglePlane8,
    PackedColor8,
    MultiPlaneReadOnly,
    UnsupportedHighBitDepth,
    UnsupportedCompressed,
    UnsupportedFormat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeometryFormatPolicy {
    pub fourcc: FourCc,
    pub support: GeometryFormatSupport,
}

impl GeometryFormatPolicy {
    pub fn for_fourcc(fourcc: FourCc) -> Self {
        let support = match FrameFormatClass::from_fourcc(fourcc) {
            FrameFormatClass::Luma8 => GeometryFormatSupport::SinglePlane8,
            FrameFormatClass::PackedColor(_) => GeometryFormatSupport::PackedColor8,
            FrameFormatClass::Nv12 | FrameFormatClass::Yuyv => {
                GeometryFormatSupport::MultiPlaneReadOnly
            }
            FrameFormatClass::HighBitDepth(_) | FrameFormatClass::Bayer(_) => {
                GeometryFormatSupport::UnsupportedHighBitDepth
            }
            FrameFormatClass::Compressed => GeometryFormatSupport::UnsupportedCompressed,
            FrameFormatClass::Unsupported => GeometryFormatSupport::UnsupportedFormat,
        };
        Self { fourcc, support }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InPlaceTransformPolicy {
    SameSizeAllowed,
    SquareOnlyForRightAngleRotation,
    RequiresSeparateDestination,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MultiPlaneWritePolicy {
    ReadOnlyUntilPlaneWritersExist,
}
