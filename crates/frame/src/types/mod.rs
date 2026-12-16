use crate::{
    BitDepth, ColorSpace, FormatInfo, FourCc, FrameLease, FrameLeaseDescriptor, FrameMutability,
    FrameRef, FrameResidency, PackedChannelOrder, RasterRole, Storage,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use smallvec::SmallVec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessMode {
    Read,
    Write,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackedChannels {
    Rgb,
    Bgr,
    Rgba,
    Bgra,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackedColorChannel {
    Red,
    Green,
    Blue,
    Alpha,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackedOverlayBlendMode {
    Replace,
    SourceOver,
    Additive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlphaPolicy {
    None,
    Opaque,
    Straight,
    Preserve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlphaInfo {
    pub has_alpha: bool,
    pub policy: AlphaPolicy,
    pub default_alpha: u8,
}

impl PackedChannels {
    pub fn alpha_info(self) -> AlphaInfo {
        match self {
            Self::Rgb | Self::Bgr => AlphaInfo {
                has_alpha: false,
                policy: AlphaPolicy::Opaque,
                default_alpha: 255,
            },
            Self::Rgba | Self::Bgra => AlphaInfo {
                has_alpha: true,
                policy: AlphaPolicy::Straight,
                default_alpha: 255,
            },
        }
    }
}

impl PackedChannels {
    pub fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Rgb | Self::Bgr => 3,
            Self::Rgba | Self::Bgra => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HighBitDepthKind {
    Luma16,
    DepthF32,
    Rgb16,
    Bgr16,
}

impl HighBitDepthKind {
    pub fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Luma16 => 2,
            Self::DepthF32 => 4,
            Self::Rgb16 | Self::Bgr16 => 6,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BayerPattern {
    Rggb,
    Bggr,
    Gbrg,
    Grbg,
}

impl BayerPattern {
    pub fn from_fourcc(fourcc: FourCc) -> Option<Self> {
        match fourcc {
            FourCc::RGGB => Some(Self::Rggb),
            FourCc::BGGR | FourCc::BA81 => Some(Self::Bggr),
            FourCc::GBRG => Some(Self::Gbrg),
            FourCc::GRBG => Some(Self::Grbg),
            _ => None,
        }
    }

    pub fn sample_color(self, x: usize, y: usize) -> BayerSampleColor {
        match (self, x & 1, y & 1) {
            (Self::Rggb, 0, 0) | (Self::Grbg, 1, 0) | (Self::Gbrg, 0, 1) | (Self::Bggr, 1, 1) => {
                BayerSampleColor::Red
            }
            (Self::Bggr, 0, 0) | (Self::Gbrg, 1, 0) | (Self::Grbg, 0, 1) | (Self::Rggb, 1, 1) => {
                BayerSampleColor::Blue
            }
            _ => BayerSampleColor::Green,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BayerSampleColor {
    Red,
    Green,
    Blue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BayerInfo {
    pub pattern: BayerPattern,
    pub bytes_per_sample: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameFormatClass {
    Luma8,
    PackedColor(PackedChannels),
    Nv12,
    /// NV12 with the chroma plane interleaved V before U.
    Nv21,
    /// Planar 4:2:0: Y, then a U plane, then a V plane (`I420`, `YU12`).
    I420,
    /// Planar 4:2:0 with the V plane before the U plane.
    Yv12,
    Yuyv,
    /// YUYV with the luma in the odd bytes: `U Y0 V Y1` per macropixel.
    Uyvy,
    Compressed,
    Bayer(BayerPattern),
    HighBitDepth(HighBitDepthKind),
    Unsupported,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameBandwidthEstimate {
    pub read_bytes: usize,
    pub written_bytes: usize,
}

impl FrameBandwidthEstimate {
    pub fn total_bytes(self) -> usize {
        self.read_bytes.saturating_add(self.written_bytes)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameOutputAliasPolicy {
    Disallow,
    Allow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameOutputAliasState {
    Separate,
    Aliased,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChromaSiting {
    None,
    CositedEven,
    InterleavedMacropixel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChromaPolicy {
    pub horizontal_factor: u32,
    pub vertical_factor: u32,
    pub siting: ChromaSiting,
}

impl ChromaPolicy {
    pub const NONE: Self = Self {
        horizontal_factor: 1,
        vertical_factor: 1,
        siting: ChromaSiting::None,
    };

    pub const NV12_420: Self = Self {
        horizontal_factor: 2,
        vertical_factor: 2,
        siting: ChromaSiting::CositedEven,
    };

    pub const YUYV_422: Self = Self {
        horizontal_factor: 2,
        vertical_factor: 1,
        siting: ChromaSiting::InterleavedMacropixel,
    };

    pub fn requires_roi_alignment(self) -> bool {
        self.horizontal_factor > 1 || self.vertical_factor > 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatPolicy {
    pub format_class: FrameFormatClass,
    pub color_space: ColorSpace,
    pub chroma: ChromaPolicy,
    pub alpha: AlphaInfo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaneRoi {
    pub plane_index: usize,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultiPlaneRoi {
    pub roi: FrameRoi,
    /// One entry per plane; the formats that exist have at most three
    /// (I420 and YV12), which are held inline.
    pub planes: SmallVec<[PlaneRoi; 3]>,
}

impl FrameFormatClass {
    pub fn from_fourcc(fourcc: FourCc) -> Self {
        match fourcc.info() {
            Some(info) => Self::from_format_info(*info),
            None => Self::Unsupported,
        }
    }

    pub fn from_format_info(info: FormatInfo) -> Self {
        match info.storage {
            Storage::Compressed => Self::Compressed,
            Storage::RawBayer => BayerPattern::from_fourcc(info.fourcc)
                .map(Self::Bayer)
                .unwrap_or(Self::Unsupported),
            Storage::SemiPlanar if info.fourcc == FourCc::NV12 => Self::Nv12,
            Storage::SemiPlanar if info.fourcc == FourCc::NV21 => Self::Nv21,
            Storage::Planar if matches!(info.fourcc, FourCc::I420 | FourCc::YU12) => Self::I420,
            Storage::Planar if info.fourcc == FourCc::YV12 => Self::Yv12,
            Storage::Packed => match info.packed.map(|packed| packed.order) {
                Some(PackedChannelOrder::Luma) if info.bit_depth == BitDepth::U8 => Self::Luma8,
                Some(PackedChannelOrder::Rgb) if info.bit_depth == BitDepth::U8x3 => {
                    Self::PackedColor(PackedChannels::Rgb)
                }
                Some(PackedChannelOrder::Bgr) if info.bit_depth == BitDepth::U8x3 => {
                    Self::PackedColor(PackedChannels::Bgr)
                }
                Some(PackedChannelOrder::Rgba) if info.bit_depth == BitDepth::U8x4 => {
                    Self::PackedColor(PackedChannels::Rgba)
                }
                Some(PackedChannelOrder::Bgra) if info.bit_depth == BitDepth::U8x4 => {
                    Self::PackedColor(PackedChannels::Bgra)
                }
                Some(PackedChannelOrder::Yuyv) => Self::Yuyv,
                Some(PackedChannelOrder::Uyvy) => Self::Uyvy,
                Some(PackedChannelOrder::Luma) if info.bit_depth == BitDepth::U16 => {
                    Self::HighBitDepth(HighBitDepthKind::Luma16)
                }
                Some(PackedChannelOrder::Depth) if info.bit_depth == BitDepth::F32 => {
                    Self::HighBitDepth(HighBitDepthKind::DepthF32)
                }
                Some(PackedChannelOrder::Rgb) if info.bit_depth == BitDepth::U16x3 => {
                    Self::HighBitDepth(HighBitDepthKind::Rgb16)
                }
                Some(PackedChannelOrder::Bgr) if info.bit_depth == BitDepth::U16x3 => {
                    Self::HighBitDepth(HighBitDepthKind::Bgr16)
                }
                _ => Self::Unsupported,
            },
            _ => Self::Unsupported,
        }
    }

    pub fn is_supported_first_cut(self) -> bool {
        matches!(
            self,
            Self::Luma8
                | Self::PackedColor(_)
                | Self::Nv12
                | Self::Nv21
                | Self::I420
                | Self::Yv12
                | Self::Yuyv
                | Self::Uyvy
        )
    }

    /// A YUV 4:2:0 format whose plane 0 is the full-resolution Y plane.
    pub fn is_yuv420(self) -> bool {
        matches!(self, Self::Nv12 | Self::Nv21 | Self::I420 | Self::Yv12)
    }
}

#[derive(Clone)]
pub struct FrameDescription<'a> {
    pub frame: &'a FrameLease,
    pub descriptor: FrameLeaseDescriptor,
    pub format_class: FrameFormatClass,
    pub residency: FrameResidency,
    pub mutability: FrameMutability,
    pub role: RasterRole,
}

#[derive(Clone, Copy)]
pub struct ReadableFrame<'a> {
    pub(crate) frame: &'a FrameLease,
    pub(crate) format_class: FrameFormatClass,
}

impl<'a> ReadableFrame<'a> {
    pub fn frame(self) -> &'a FrameLease {
        self.frame
    }

    pub fn format_class(self) -> FrameFormatClass {
        self.format_class
    }
}

pub struct WritableFrame<'a> {
    pub(crate) frame: &'a mut FrameLease,
    pub(crate) format_class: FrameFormatClass,
}

impl<'a> WritableFrame<'a> {
    pub fn frame(self) -> &'a mut FrameLease {
        self.frame
    }

    pub fn format_class(&self) -> FrameFormatClass {
        self.format_class
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LumaPolicy {
    #[default]
    PreferNative,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LumaSourceKind {
    Native,
    PackedColor(PackedChannels),
    /// The Y plane (plane 0) of any YUV 4:2:0 frame: NV12, NV21, I420 or
    /// YV12. Its rows read as a native luma frame's do.
    Nv12,
    /// Luma in the even bytes of `Y0 U Y1 V` macropixels.
    Yuyv,
    /// Luma in the odd bytes of `U Y0 V Y1` macropixels.
    Uyvy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YuvChroma {
    pub u: u8,
    pub v: u8,
}

#[derive(Clone, Copy)]
pub struct LumaSource<'a> {
    pub(crate) frame: FrameRef<'a>,
    pub(crate) kind: LumaSourceKind,
}

#[derive(Clone, Copy)]
pub struct PackedColorSource<'a> {
    pub(crate) frame: FrameRef<'a>,
    pub(crate) channels: PackedChannels,
}

#[derive(Clone, Copy)]
pub struct BayerSource<'a> {
    pub(crate) frame: &'a FrameLease,
    pub(crate) info: BayerInfo,
}

pub struct PackedColorSink<'a> {
    pub(crate) frame: &'a mut FrameLease,
    pub(crate) channels: PackedChannels,
}

pub struct PackedColorRows<'a> {
    pub(crate) visible: eidos_core::VisibleRows<'a>,
    pub(crate) width: usize,
    pub(crate) channels: PackedChannels,
}

#[derive(Clone, Copy)]
pub struct PackedColorRow<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) width: usize,
    pub(crate) channels: PackedChannels,
}

pub struct BayerRows<'a> {
    pub(crate) visible: eidos_core::VisibleRows<'a>,
    pub(crate) width: usize,
    pub(crate) info: BayerInfo,
}

#[derive(Clone, Copy)]
pub struct BayerRow<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) y: usize,
    pub(crate) width: usize,
    pub(crate) info: BayerInfo,
}

pub struct PlaneRows<'a> {
    pub(crate) visible: eidos_core::VisibleRows<'a>,
    pub(crate) plane_index: usize,
    pub(crate) width_bytes: usize,
}

#[derive(Clone, Copy)]
pub struct PlaneRow<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) plane_index: usize,
    pub(crate) width_bytes: usize,
}

pub struct PackedColorRowsMut<'a> {
    pub(crate) visible: eidos_core::VisibleRowsMut<'a>,
    pub(crate) width: usize,
    pub(crate) channels: PackedChannels,
}

pub struct PackedColorRowMut<'a> {
    pub(crate) data: &'a mut [u8],
    pub(crate) width: usize,
    pub(crate) channels: PackedChannels,
}

pub struct PlaneRowsMut<'a> {
    pub(crate) visible: eidos_core::VisibleRowsMut<'a>,
    pub(crate) plane_index: usize,
    pub(crate) width_bytes: usize,
}

pub struct PlaneRowMut<'a> {
    pub(crate) data: &'a mut [u8],
    pub(crate) plane_index: usize,
    pub(crate) width_bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameRoi {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy)]
pub struct FrameRoiView<'a> {
    pub(crate) frame: FrameRef<'a>,
    pub(crate) roi: FrameRoi,
    pub(crate) format_class: FrameFormatClass,
}

pub struct RoiLumaRows<'a> {
    pub(crate) rows: LumaRows<'a>,
    pub(crate) roi: FrameRoi,
}

#[derive(Clone, Copy)]
pub struct RoiLumaRow<'a> {
    pub(crate) row: LumaRow<'a>,
    pub(crate) x: usize,
    pub(crate) width: usize,
}

pub struct RoiPackedColorRows<'a> {
    pub(crate) rows: PackedColorRows<'a>,
    pub(crate) roi: FrameRoi,
}

#[derive(Clone, Copy)]
pub struct RoiPackedColorRow<'a> {
    pub(crate) row: PackedColorRow<'a>,
    pub(crate) x: usize,
    pub(crate) width: usize,
}

pub struct LumaRows<'a> {
    pub(crate) frame: FrameRef<'a>,
    pub(crate) visible: eidos_core::VisibleRows<'a>,
    pub(crate) width: usize,
    pub(crate) kind: LumaSourceKind,
    /// Window of the visible rows these rows expose ([`LumaRows::window`]):
    /// first row, row count and first column. The whole plane is
    /// `0, visible.len(), 0`.
    pub(crate) row_start: usize,
    pub(crate) rows: usize,
    pub(crate) col_start: usize,
}

#[derive(Clone, Copy)]
pub struct LumaRow<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) width: usize,
    pub(crate) kind: LumaSourceKind,
}

/// Luma rows over one strided plane ([`LumaRows::plane_rows`]).
#[derive(Clone, Copy, Debug)]
pub struct LumaPlaneRows<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) stride: usize,
    pub(crate) row_bytes: usize,
    pub(crate) rows: usize,
    pub(crate) width: usize,
    pub(crate) kind: LumaSourceKind,
}
