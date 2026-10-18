#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{FourCc, FrameLease, FrameMutability};
use eidos_frame::FrameRoi;
use eidos_geometry::{LineSegment, PointF, PointI, Quad, RectI};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixtureSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixtureFormat {
    R8,
    Grey,
    R16,
    DepthF32,
    Rgb48,
    Bgr48,
    Rgb3,
    Rgb3FourCc,
    Bgr3,
    Bg24,
    Rgba,
    Bgra,
    Yuyv,
    /// `UYVY`: 4:2:2 like [`FixtureFormat::Yuyv`] with chroma first.
    Uyvy,
    Nv12,
    /// `NV21`: [`FixtureFormat::Nv12`] with V before U.
    Nv21,
    BayerRggb,
    BayerBggr,
    BayerGbrg,
    BayerGrbg,
    Mjpg,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FixturePattern {
    Zero,
    Solid(u8),
    HorizontalGradient,
    SubpixelGradient {
        origin: u8,
        x_step: u8,
        y_step: u8,
    },
    Checkerboard {
        tile: u32,
        low: u8,
        high: u8,
    },
    LowContrastCheckerboard {
        tile: u32,
        base: u8,
        delta: u8,
    },
    DeterministicNoise {
        seed: u32,
        low: u8,
        high: u8,
    },
    SingleRect {
        rect: RectI,
        value: u8,
        background: u8,
    },
    Line {
        start: PointI,
        end: PointI,
        thickness: u32,
        value: u8,
        background: u8,
    },
    Circle {
        center: PointI,
        radius: u32,
        value: u8,
        background: u8,
    },
    Polygon {
        points: &'static [PointI],
        value: u8,
        background: u8,
    },
    BlurSpot {
        center: PointF,
        radius: f32,
        high: u8,
        low: u8,
    },
    CalibrationGrid {
        rows: u32,
        cols: u32,
        spacing: u32,
        dot_radius: u32,
        foreground: u8,
        background: u8,
    },
    HoughLines {
        value: u8,
        background: u8,
    },
    MaskWithHole {
        outer: RectI,
        inner: RectI,
    },
    KnownMarker(KnownMarkerSpec),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownMarkerDictionary {
    Aruco4x4_50,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnownMarkerSpec {
    pub dictionary: KnownMarkerDictionary,
    pub id: u32,
    pub rotation: u8,
    pub black: u8,
    pub white: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameFixture {
    pub(crate) size: FixtureSize,
    pub(crate) format: FixtureFormat,
    pub(crate) stride_padding: usize,
    pub(crate) pattern: FixturePattern,
    pub(crate) mutability: FrameMutability,
}

pub struct FrameRoiFixture {
    pub frame: FrameLease,
    pub roi: FrameRoi,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixturePointF {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixtureQuad {
    pub top_left: FixturePointF,
    pub top_right: FixturePointF,
    pub bottom_right: FixturePointF,
    pub bottom_left: FixturePointF,
}

pub struct QuadFrameFixture {
    pub frame: FrameLease,
    pub quad: FixtureQuad,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeometryFixture {
    pub lines: Vec<LineSegment>,
    pub circles: Vec<(PointF, f32)>,
    pub polygons: Vec<Vec<PointF>>,
    pub quads: Vec<Quad>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CalibrationBoardFixture {
    pub frame_points: Vec<PointF>,
    pub board_points: Vec<PointF>,
    pub rows: u32,
    pub cols: u32,
    pub spacing: f32,
}

pub struct MotionPairFixture {
    pub previous: FrameLease,
    pub current: FrameLease,
    pub displacement: PointI,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlowFixture {
    pub width: u32,
    pub height: u32,
    pub vectors: Vec<PointF>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeypointFixture {
    pub points: Vec<PointF>,
}

pub struct TemplateFixture {
    pub source: FrameLease,
    pub template: FrameLease,
    pub top_left: PointI,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchmarkFixtureLabel {
    pub name: String,
    pub format: FixtureFormat,
    pub pattern: &'static str,
    pub width: u32,
    pub height: u32,
}

impl FixtureFormat {
    pub fn fourcc(self) -> FourCc {
        match self {
            Self::R8 => FourCc::R8,
            Self::Grey => FourCc::GREY,
            Self::R16 => FourCc::R16,
            Self::DepthF32 => FourCc::D32F,
            Self::Rgb48 => FourCc::RG48,
            Self::Bgr48 => FourCc::BG48,
            Self::Rgb3 => FourCc::RG24,
            Self::Rgb3FourCc => FourCc::RGB3,
            Self::Bgr3 => FourCc::BGR3,
            Self::Bg24 => FourCc::BG24,
            Self::Rgba => FourCc::RGBA,
            Self::Bgra => FourCc::BGRA,
            Self::Yuyv => FourCc::YUYV,
            Self::Uyvy => FourCc::UYVY,
            Self::Nv12 => FourCc::NV12,
            Self::Nv21 => FourCc::NV21,
            Self::BayerRggb => FourCc::RGGB,
            Self::BayerBggr => FourCc::BGGR,
            Self::BayerGbrg => FourCc::GBRG,
            Self::BayerGrbg => FourCc::GRBG,
            Self::Mjpg => FourCc::MJPG,
        }
    }
}

impl FixturePattern {
    pub fn label(self) -> &'static str {
        match self {
            Self::Zero => "zero",
            Self::Solid(_) => "solid",
            Self::HorizontalGradient => "horizontal_gradient",
            Self::SubpixelGradient { .. } => "subpixel_gradient",
            Self::Checkerboard { .. } => "checkerboard",
            Self::LowContrastCheckerboard { .. } => "low_contrast_checkerboard",
            Self::DeterministicNoise { .. } => "deterministic_noise",
            Self::SingleRect { .. } => "single_rect",
            Self::Line { .. } => "line",
            Self::Circle { .. } => "circle",
            Self::Polygon { .. } => "polygon",
            Self::BlurSpot { .. } => "blur_spot",
            Self::CalibrationGrid { .. } => "calibration_grid",
            Self::HoughLines { .. } => "hough_lines",
            Self::MaskWithHole { .. } => "mask_with_hole",
            Self::KnownMarker(_) => "known_marker",
        }
    }
}

impl FrameFixture {
    pub fn benchmark_label(&self, name: impl Into<String>) -> BenchmarkFixtureLabel {
        BenchmarkFixtureLabel {
            name: name.into(),
            format: self.format,
            pattern: self.pattern.label(),
            width: self.size.width,
            height: self.size.height,
        }
    }
}
