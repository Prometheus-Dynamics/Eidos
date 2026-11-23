#[allow(unused_imports)]
use crate::prelude::*;
use crate::{
    AcquireError, FourCc, FrameLease, FrameMutability, FrameResidency, LayoutError, PoolError,
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Canonical high-bit-depth scalar values shared by image crates.
///
/// Algorithm crates should use this type at API boundaries when a method can
/// accept more than 8-bit luma/color data but does not need to expose the
/// backing frame layout directly.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum HighBitDepthValue {
    Luma16(u16),
    DepthF32(f32),
    Rgb16 { r: u16, g: u16, b: u16 },
    Bgr16 { b: u16, g: u16, r: u16 },
}

impl HighBitDepthValue {
    pub fn channels(self) -> usize {
        match self {
            Self::Luma16(_) | Self::DepthF32(_) => 1,
            Self::Rgb16 { .. } | Self::Bgr16 { .. } => 3,
        }
    }
}

/// Canonical normalized scalar value used for interpolation, color conversion,
/// masks with soft confidence, and report-friendly scalar outputs.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NormalizedValue(pub f32);

impl NormalizedValue {
    pub const MIN: Self = Self(0.0);
    pub const MAX: Self = Self(1.0);

    pub fn new(value: f32) -> Option<Self> {
        value.is_finite().then_some(Self(value.clamp(0.0, 1.0)))
    }

    pub fn get(self) -> f32 {
        self.0
    }
}

/// Lightweight operation label attached to diagnostics and error conversion.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct OperationContext {
    pub crate_name: String,
    pub operation: String,
    pub stage: Option<String>,
}

impl OperationContext {
    pub fn new(crate_name: impl Into<String>, operation: impl Into<String>) -> Self {
        Self {
            crate_name: crate_name.into(),
            operation: operation.into(),
            stage: None,
        }
    }

    pub fn with_stage(mut self, stage: impl Into<String>) -> Self {
        self.stage = Some(stage.into());
        self
    }

    pub fn label(&self) -> String {
        match &self.stage {
            Some(stage) => format!("{}::{}::{stage}", self.crate_name, self.operation),
            None => format!("{}::{}", self.crate_name, self.operation),
        }
    }
}

/// Describes a temporary allocation request that failed or exceeded policy.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AllocationRequest {
    pub owner: String,
    pub name: String,
    pub element_type: String,
    pub elements: usize,
    pub bytes: usize,
}

impl AllocationRequest {
    pub fn new(
        owner: impl Into<String>,
        name: impl Into<String>,
        element_type: impl Into<String>,
        elements: usize,
        bytes_per_element: usize,
    ) -> Result<Self, EidosError> {
        let bytes =
            elements
                .checked_mul(bytes_per_element)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "allocation byte count overflowed",
                })?;
        Ok(Self {
            owner: owner.into(),
            name: name.into(),
            element_type: element_type.into(),
            elements,
            bytes,
        })
    }
}

macro_rules! raster_wrapper {
    ($name:ident, $role:expr, [$($format:pat),+ $(,)?]) => {
        #[repr(transparent)]
        pub struct $name {
            frame: FrameLease,
        }

        impl $name {
            /// Wraps a frame without validating that its descriptor matches this semantic role.
            ///
            /// The workspace forbids Rust `unsafe` code, so callers must treat this as the
            /// unchecked invariant boundary and prefer `try_from_frame` whenever the frame did
            /// not just come from a role-specific allocator.
            pub fn from_frame_unchecked(frame: FrameLease) -> Self {
                Self { frame }
            }

            pub fn try_from_frame(frame: FrameLease) -> Result<Self, EidosError> {
                let fourcc = frame.format().code;
                if matches!(fourcc, $($format)|+) {
                    Ok(Self { frame })
                } else {
                    Err(EidosError::InvalidRasterRole {
                        role: $role,
                        fourcc,
                    })
                }
            }

            pub fn role(&self) -> RasterRole {
                $role
            }

            pub fn as_frame(&self) -> &FrameLease {
                &self.frame
            }

            pub fn as_frame_mut(&mut self) -> &mut FrameLease {
                &mut self.frame
            }

            pub fn into_frame(self) -> FrameLease {
                self.frame
            }
        }

        impl From<FrameLease> for $name {
            fn from(frame: FrameLease) -> Self {
                Self::from_frame_unchecked(frame)
            }
        }

        impl From<$name> for FrameLease {
            fn from(value: $name) -> Self {
                value.into_frame()
            }
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum RasterRole {
    Frame,
    Mask,
    Luma,
    Edge,
    Motion,
    HeatMap,
    Overlay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum EdgeEncoding {
    Magnitude,
    Binary,
    GradientX,
    GradientY,
}

raster_wrapper!(MaskFrame, RasterRole::Mask, [FourCc::R8, FourCc::GREY]);
raster_wrapper!(LumaFrame, RasterRole::Luma, [FourCc::R8, FourCc::GREY]);
raster_wrapper!(EdgeFrame, RasterRole::Edge, [FourCc::R8, FourCc::GREY]);
raster_wrapper!(MotionMask, RasterRole::Motion, [FourCc::R8, FourCc::GREY]);
raster_wrapper!(
    HeatMapFrame,
    RasterRole::HeatMap,
    [FourCc::R8, FourCc::GREY, FourCc::RGBA, FourCc::BGRA]
);
raster_wrapper!(
    OverlayFrame,
    RasterRole::Overlay,
    [
        FourCc::RG24,
        FourCc::RGB3,
        FourCc::BGR3,
        FourCc::BG24,
        FourCc::RGBA,
        FourCc::BGRA
    ]
);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct EidosId(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rgb8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const RED: Self = Self {
        r: 255,
        g: 0,
        b: 0,
        a: 255,
    };

    pub const GREEN: Self = Self {
        r: 0,
        g: 255,
        b: 0,
        a: 255,
    };

    pub const BLUE: Self = Self {
        r: 0,
        g: 0,
        b: 255,
        a: 255,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PixelValue {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: Option<u8>,
}

impl PixelValue {
    pub const fn luma(value: u8) -> Self {
        Self {
            r: value,
            g: value,
            b: value,
            a: None,
        }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: None }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r,
            g,
            b,
            a: Some(a),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum EidosError {
    #[error("invalid Eidos id")]
    InvalidId,
    #[error("unsupported frame format: {fourcc}")]
    UnsupportedFormat { fourcc: FourCc },
    #[error("frame is not host-readable: residency is {residency:?}")]
    FrameNotReadable { residency: FrameResidency },
    #[error("frame is not writable: mutability is {mutability:?}")]
    FrameNotWritable { mutability: FrameMutability },
    #[error("source and destination frames are incompatible: {reason}")]
    IncompatibleFrames { reason: &'static str },
    #[error("invalid raster role {role:?} for format {fourcc}")]
    InvalidRasterRole { role: RasterRole, fourcc: FourCc },
    #[error("invalid frame descriptor: {reason}")]
    InvalidFrameDescriptor { reason: &'static str },
    #[error("invalid frame layout: {reason}")]
    InvalidFrameLayout { reason: String },
    #[error("operation port: {reason}")]
    InvalidOperationPort { reason: &'static str },
    #[error("operation {context} failed: {reason}")]
    OperationFailed { context: String, reason: String },
    #[error(
        "allocation request {owner}::{name} for {elements} {element_type} elements ({bytes} bytes) failed"
    )]
    AllocationFailed {
        owner: String,
        name: String,
        element_type: String,
        elements: usize,
        bytes: usize,
    },
    /// An I/O error (`std` only).
    #[cfg(feature = "std")]
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<AllocationRequest> for EidosError {
    fn from(value: AllocationRequest) -> Self {
        Self::AllocationFailed {
            owner: value.owner,
            name: value.name,
            element_type: value.element_type,
            elements: value.elements,
            bytes: value.bytes,
        }
    }
}

impl From<LayoutError> for EidosError {
    fn from(value: LayoutError) -> Self {
        Self::InvalidFrameLayout {
            reason: value.to_string(),
        }
    }
}

impl From<PoolError> for EidosError {
    fn from(value: PoolError) -> Self {
        Self::InvalidFrameLayout {
            reason: value.to_string(),
        }
    }
}

impl From<AcquireError> for EidosError {
    fn from(value: AcquireError) -> Self {
        Self::InvalidFrameLayout {
            reason: value.to_string(),
        }
    }
}
