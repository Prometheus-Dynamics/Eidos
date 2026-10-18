use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum Interpolation {
    Nearest,
    /// Bilinear interpolation. Resize operations use half-pixel coordinates,
    /// matching OpenCV's `INTER_LINEAR` convention for u8 images. Warps and
    /// remaps weight the four taps by the source point's exact `f32`
    /// fraction, round half away from zero and clamp.
    Linear,
    /// Opt-in OpenCV-style fixed-point bilinear for warps and remaps: the
    /// source point (the one [`Interpolation::Linear`] samples) is quantized
    /// to 1/32 pixel, rounding half to even (`INTER_BITS = 5`), and the taps
    /// are weighted from OpenCV's 15-bit table (`INTER_REMAP_COEF_BITS =
    /// 15`) with its `(sum + 2^14) >> 15` rounding. Outputs match
    /// [`Interpolation::Linear`] wherever both fractions are multiples of
    /// 1/32 and otherwise may differ by a few levels where neighbouring taps
    /// differ strongly; the integer arithmetic is cheaper. Resize treats it
    /// as [`Interpolation::Linear`], whose resize kernels already use
    /// OpenCV's fixed-point resize arithmetic.
    LinearFixedPoint,
    /// Box average; integer downscale ratios.
    Area,
    Cubic,
    Lanczos3,
}

impl Interpolation {
    pub fn sampling_kernel(self) -> InterpolationKernel {
        match self {
            Self::Nearest => InterpolationKernel::Nearest,
            Self::Linear | Self::LinearFixedPoint | Self::Area => InterpolationKernel::Bilinear,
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
            FrameFormatClass::Nv12
            | FrameFormatClass::Nv21
            | FrameFormatClass::I420
            | FrameFormatClass::Yv12
            | FrameFormatClass::Yuyv
            | FrameFormatClass::Uyvy => GeometryFormatSupport::MultiPlaneReadOnly,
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
