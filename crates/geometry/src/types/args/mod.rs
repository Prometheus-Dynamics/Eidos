use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum Rotation {
    /// A quarter turn clockwise.
    Rotate90,
    Rotate180,
    /// Three quarter turns clockwise.
    Rotate270,
}

impl Rotation {
    /// Output `(width, height)` for a `width` x `height` input: quarter turns
    /// swap the sides and a half turn keeps them.
    pub fn output_size(self, width: u32, height: u32) -> (u32, u32) {
        match self {
            Self::Rotate90 | Self::Rotate270 => (height, width),
            Self::Rotate180 => (width, height),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum FlipAxis {
    /// Left-right.
    Horizontal,
    /// Top-bottom.
    Vertical,
    /// Both (a half turn).
    Both,
}

pub struct ResizeArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub interpolation: Interpolation,
}

pub struct ResizeRoiArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub src_roi: RectI,
    pub interpolation: Interpolation,
}

/// Coordinate map for future remap/undistort kernels.
///
/// Floating coordinates use pixel-center semantics: integer `(0.0, 0.0)` is
/// the center of the top-left source pixel. Interpolation samples around those
/// centers instead of treating coordinates as pixel corners.
pub struct RemapArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub map: &'a [PointF],
    pub interpolation: Interpolation,
    pub border: BorderMode,
}

pub struct RemapWindowArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub dst_window: RectI,
    pub map: &'a [PointF],
    pub interpolation: Interpolation,
    pub border: BorderMode,
}

pub struct FixedPointRemapArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub map: &'a FixedPointRemapGrid,
    pub interpolation: Interpolation,
    pub border: BorderMode,
}

pub struct FixedPointRemapWindowArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub dst_window: RectI,
    pub map: &'a FixedPointRemapGrid,
    pub interpolation: Interpolation,
    pub border: BorderMode,
}

pub struct PreparedRemapArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub plan: &'a PreparedRemapPlan,
    pub interpolation: Interpolation,
    pub border: BorderMode,
}

pub struct PreparedRemapWindowArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub dst_window: RectI,
    pub plan: &'a PreparedRemapPlan,
    pub interpolation: Interpolation,
    pub border: BorderMode,
}

pub struct WarpAffineArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub dst_to_src: AffineTransform,
    pub interpolation: Interpolation,
    pub border: BorderMode,
}

pub struct WarpAffineWindowArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub dst_window: RectI,
    pub dst_to_src: AffineTransform,
    pub interpolation: Interpolation,
    pub border: BorderMode,
}

pub struct WarpPerspectiveArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub dst_to_src: PerspectiveTransform,
    pub interpolation: Interpolation,
    pub border: BorderMode,
}

pub struct WarpPerspectiveWindowArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub dst_window: RectI,
    pub dst_to_src: PerspectiveTransform,
    pub interpolation: Interpolation,
    pub border: BorderMode,
}

/// Destination-required undistort contract consumed by calibration outputs.
///
/// The actual calibration model lives in `eidos-calibration`; geometry only
/// owns the frame-to-frame contract and interpolation policy.
pub struct UndistortArgs<'a, C> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub calibration: &'a C,
    pub interpolation: Interpolation,
}

pub struct RotateArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub rotation: Rotation,
}

pub struct FlipArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub axis: FlipAxis,
}

pub struct CropArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut FrameLease,
    pub rect: RectI,
}

pub struct NearestResizer {
    pub(crate) metrics: CvMetricsState,
    pub(crate) linear_x: Vec<ResizeLinearIndex>,
    pub(crate) linear_y: Vec<ResizeLinearIndex>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ResizeLinearIndex {
    pub(crate) first: u32,
    pub(crate) weight: u32,
}

impl ResizeLinearIndex {
    #[inline(always)]
    pub(crate) fn first_index(self) -> usize {
        self.first as usize
    }

    #[inline(always)]
    pub(crate) fn second_index(self) -> usize {
        let first = self.first_index();
        if self.weight == 0 { first } else { first + 1 }
    }
}

pub struct FrameRotator {
    pub(crate) metrics: CvMetricsState,
}

pub struct FrameFlipper {
    pub(crate) metrics: CvMetricsState,
}

pub struct FrameCropper {
    pub(crate) metrics: CvMetricsState,
}

pub struct Remapper {
    pub(crate) metrics: CvMetricsState,
}

pub struct FrameWarper {
    pub(crate) metrics: CvMetricsState,
}
