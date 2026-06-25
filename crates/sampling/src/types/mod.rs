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

#[derive(Clone, Copy, Debug, PartialEq)]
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
