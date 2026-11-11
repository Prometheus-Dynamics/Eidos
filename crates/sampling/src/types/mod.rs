use eidos_core::catalog::{ParamEnum, ParamField, ParamKind, ParamValue, ParamVariant};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, EidosResult, FourCc, PixelValue};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderMode {
    Clamp,
    Mirror,
    Repeat,
    Reflect101,
    Constant(u8),
    Transparent,
    Skip,
}

/// As an operation parameter (`eidos_core::catalog`), a border mode is one
/// of the four extension rules every filter supports; `Constant`,
/// `Transparent` and `Skip` are not parameter values.
const BORDER_PARAM_VARIANTS: &[ParamVariant] = &[
    ParamVariant {
        name: "clamp",
        summary: "Repeat the edge pixel (`aaa|abcd|ddd`).",
    },
    ParamVariant {
        name: "mirror",
        summary: "Mirror including the edge pixel (`cba|abcd|dcb`).",
    },
    ParamVariant {
        name: "repeat",
        summary: "Wrap around (`bcd|abcd|abc`).",
    },
    ParamVariant {
        name: "reflect101",
        summary: "Mirror without the edge pixel (`dcb|abcd|cba`), OpenCV's default.",
    },
];

impl BorderMode {
    /// Index of this mode among the parameter values; the modes that are not
    /// parameter values map to `clamp`'s.
    pub const fn param_index(self) -> u16 {
        match self {
            Self::Mirror => 1,
            Self::Repeat => 2,
            Self::Reflect101 => 3,
            Self::Clamp | Self::Constant(_) | Self::Transparent | Self::Skip => 0,
        }
    }
}

impl ParamEnum for BorderMode {
    const VARIANTS: &'static [ParamVariant] = BORDER_PARAM_VARIANTS;

    fn from_index(index: u16) -> Option<Self> {
        match index {
            0 => Some(Self::Clamp),
            1 => Some(Self::Mirror),
            2 => Some(Self::Repeat),
            3 => Some(Self::Reflect101),
            _ => None,
        }
    }
}

impl ParamField for BorderMode {
    const KIND: ParamKind = ParamKind::Enum(BORDER_PARAM_VARIANTS);

    fn from_param(value: ParamValue) -> Option<Self> {
        eidos_core::catalog::params::enum_from_param(value)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SamplePoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SampleSize {
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchOrigin {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubpixelPatch {
    pub origin: SamplePoint,
    pub step_x: f32,
    pub step_y: f32,
    pub size: SampleSize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleQuad {
    pub corners: [SamplePoint; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpolationKernel {
    Nearest,
    Bilinear,
    Bicubic { a_milli: i16 },
    Lanczos { lobes: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedPointCoefficients {
    pub scale_bits: u8,
    pub weights: [i16; 4],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoefficientTable {
    pub kernel: InterpolationKernel,
    pub scale_bits: u8,
    pub phases: Vec<FixedPointCoefficients>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellSamplerMode {
    Mean,
    Majority { threshold: u8 },
    Min,
    Max,
    AdaptiveThreshold { offset: i16 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridSampler {
    pub origin: SamplePoint,
    pub step_x: f32,
    pub step_y: f32,
    pub cells_x: usize,
    pub cells_y: usize,
}

/// `repr(C)`: `x` then `y`, so vector rows load points as interleaved pairs.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct RemapPoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DenseRemapMap {
    pub width: usize,
    pub height: usize,
    pub points: Vec<RemapPoint>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchOutputPolicy {
    Owned,
    Borrowed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplingFormatSupport {
    Luma8,
    PackedColor8,
    SubsampledLumaOnly,
    HighBitDepthCoordinatesOnly,
    UnsupportedCompressed,
    UnsupportedFormat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SamplingFormatPolicy {
    pub fourcc: FourCc,
    pub support: SamplingFormatSupport,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LumaPatch {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl LumaPatch {
    pub fn value(&self, x: usize, y: usize) -> EidosResult<u8> {
        if x >= self.width || y >= self.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "patch coordinate is outside patch bounds",
            });
        }
        Ok(self.pixels[y * self.width + x])
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorPatch {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<PixelValue>,
}

impl ColorPatch {
    pub fn value(&self, x: usize, y: usize) -> EidosResult<PixelValue> {
        if x >= self.width || y >= self.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "color patch coordinate is outside patch bounds",
            });
        }
        Ok(self.pixels[y * self.width + x])
    }
}
