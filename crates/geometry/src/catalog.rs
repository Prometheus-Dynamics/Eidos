//! The geometry operations as catalog entries (`eidos_core::catalog`).
//!
//! Outputs keep the source frame's format (R8, GREY or packed RGB); their
//! size comes from the parameters (resize, crop, warp), the rotation, or the
//! remap grid.

use eidos_core::catalog::{
    CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvOperationId, EidosError, FrameLease};
use eidos_frame::catalog::{ensure_resized_like, frame_size, stamp};
use eidos_sampling::{BorderMode, DenseRemapMap};

use crate::{
    AffineTransform, CropArgs, FlipArgs, FlipAxis, FrameCropper, FrameFlipper, FrameRotator,
    FrameWarper, Interpolation, NearestResizer, PerspectiveTransform, PointF, RectI, RemapArgs,
    Remapper, ResizeArgs, RotateArgs, Rotation, WarpAffineArgs, WarpPerspectiveArgs,
};

type EidosResult<T> = Result<T, EidosError>;

const FRAME_IN: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];
const FRAME_OUT: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];

/// Parameters of `geometry.resize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ResizeParams {
    /// Output width in pixels.
    #[param(default = 640, range(1, 16384), unit = "px")]
    pub width: u32,
    /// Output height in pixels.
    #[param(default = 480, range(1, 16384), unit = "px")]
    pub height: u32,
    /// Interpolation.
    #[param(default = Interpolation::Linear)]
    pub interpolation: Interpolation,
}

/// Parameters of `geometry.rotate`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct RotateParams {
    /// Clockwise quarter turns.
    #[param(default = Rotation::Rotate90)]
    pub rotation: Rotation,
}

/// Parameters of `geometry.flip`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct FlipParams {
    /// Mirror axis.
    #[param(default = FlipAxis::Horizontal)]
    pub axis: FlipAxis,
}

/// Parameters of `geometry.crop`: the rectangle, clipped to the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct CropParams {
    /// Left edge in pixels.
    #[param(default = 0, range(-16384, 16384), unit = "px")]
    pub x: i32,
    /// Top edge in pixels.
    #[param(default = 0, range(-16384, 16384), unit = "px")]
    pub y: i32,
    /// Width in pixels.
    #[param(default = 320, range(1, 16384), unit = "px")]
    pub width: u32,
    /// Height in pixels.
    #[param(default = 240, range(1, 16384), unit = "px")]
    pub height: u32,
}

/// Parameters of `geometry.remap`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct RemapParams {
    /// Interpolation of the source samples.
    #[param(default = Interpolation::Linear)]
    pub interpolation: Interpolation,
    /// Source pixels outside the frame.
    #[param(default = BorderMode::Clamp)]
    pub border: BorderMode,
}

/// Parameters of `geometry.warp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct WarpParams {
    /// Output width in pixels.
    #[param(default = 640, range(1, 16384), unit = "px")]
    pub width: u32,
    /// Output height in pixels.
    #[param(default = 480, range(1, 16384), unit = "px")]
    pub height: u32,
    /// Interpolation of the source samples.
    #[param(default = Interpolation::Linear)]
    pub interpolation: Interpolation,
    /// Source pixels outside the frame.
    #[param(default = BorderMode::Clamp)]
    pub border: BorderMode,
}

struct ResizeOp {
    op: NearestResizer,
    params: ResizeParams,
}

impl CatalogOp for ResizeOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_resized_like(dst, src, self.params.width, self.params.height)?;
        stamp(dst, src);
        self.op.apply(ResizeArgs {
            src,
            dst,
            interpolation: self.params.interpolation,
        })
    }
}

struct RotateOp {
    op: FrameRotator,
    rotation: Rotation,
}

impl CatalogOp for RotateOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(&src);
        let (width, height) = self.rotation.output_size(width, height);
        ensure_resized_like(dst, src, width, height)?;
        stamp(dst, src);
        self.op.apply(RotateArgs {
            src,
            dst,
            rotation: self.rotation,
        })
    }
}

struct FlipOp {
    op: FrameFlipper,
    axis: FlipAxis,
}

impl CatalogOp for FlipOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(&src);
        ensure_resized_like(dst, src, width, height)?;
        stamp(dst, src);
        self.op.apply(FlipArgs {
            src,
            dst,
            axis: self.axis,
        })
    }
}

struct CropOp {
    op: FrameCropper,
    params: CropParams,
}

impl CatalogOp for CropOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let CropParams {
            x,
            y,
            width,
            height,
        } = self.params;
        let (frame_width, frame_height) = frame_size(&src);
        let left = i64::from(x).clamp(0, i64::from(frame_width));
        let top = i64::from(y).clamp(0, i64::from(frame_height));
        let right = (i64::from(x) + i64::from(width)).clamp(0, i64::from(frame_width));
        let bottom = (i64::from(y) + i64::from(height)).clamp(0, i64::from(frame_height));
        if right <= left || bottom <= top {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "crop rectangle does not overlap the frame",
            });
        }
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_resized_like(dst, src, (right - left) as u32, (bottom - top) as u32)?;
        stamp(dst, src);
        self.op.apply(CropArgs {
            src,
            dst,
            rect: RectI {
                x,
                y,
                width,
                height,
            },
        })
    }
}

struct RemapOp {
    op: Remapper,
    params: RemapParams,
    /// The grid's points as the remapper reads them.
    points: Vec<PointF>,
}

impl CatalogOp for RemapOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let grid = inputs.get::<DenseRemapMap>(1)?;
        self.points.clear();
        self.points.extend(grid.points.iter().map(|point| PointF {
            x: point.x,
            y: point.y,
        }));
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_resized_like(dst, src, grid.width as u32, grid.height as u32)?;
        stamp(dst, src);
        self.op.apply(RemapArgs {
            src,
            dst,
            map: &self.points,
            interpolation: self.params.interpolation,
            border: self.params.border,
        })
    }
}

struct WarpOp {
    op: FrameWarper,
    params: WarpParams,
}

impl CatalogOp for WarpOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let transform = inputs.get::<PerspectiveTransform>(1)?;
        let dst = outputs.get::<FrameLease>(0)?;
        let WarpParams {
            width,
            height,
            interpolation,
            border,
        } = self.params;
        ensure_resized_like(dst, src, width, height)?;
        stamp(dst, src);
        let m = transform.m;
        if m[2] == [0.0, 0.0, 1.0] {
            self.op.warp_affine(WarpAffineArgs {
                src,
                dst,
                dst_to_src: AffineTransform { m: [m[0], m[1]] },
                interpolation,
                border,
            })
        } else {
            self.op.warp_perspective(WarpPerspectiveArgs {
                src,
                dst,
                dst_to_src: *transform,
                interpolation,
                border,
            })
        }
    }
}

/// Every geometry operation.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::GeometryNearestResize,
        name: "geometry.resize",
        summary: "Resizes a frame to `width` x `height` (R8, GREY or packed RGB).",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: ResizeParams::PARAMS,
        paths: NearestResizer::supported_paths,
        instantiate: |params| {
            boxed(ResizeOp {
                op: NearestResizer::new(),
                params: ResizeParams::from_params(params),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::GeometryFrameRotator,
        name: "geometry.rotate",
        summary: "Rotates a frame by quarter turns (R8, GREY or packed RGB).",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: RotateParams::PARAMS,
        paths: FrameRotator::supported_paths,
        instantiate: |params| {
            boxed(RotateOp {
                op: FrameRotator::default(),
                rotation: RotateParams::from_params(params).rotation,
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::GeometryFrameFlipper,
        name: "geometry.flip",
        summary: "Mirrors a frame (R8, GREY or packed RGB).",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: FlipParams::PARAMS,
        paths: FrameFlipper::supported_paths,
        instantiate: |params| {
            boxed(FlipOp {
                op: FrameFlipper::default(),
                axis: FlipParams::from_params(params).axis,
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::GeometryFrameCropper,
        name: "geometry.crop",
        summary: "Crops a frame to a rectangle clipped to the frame (R8, GREY or packed RGB); an empty intersection is an error.",
        inputs: FRAME_IN,
        outputs: FRAME_OUT,
        params: CropParams::PARAMS,
        paths: FrameCropper::supported_paths,
        instantiate: |params| {
            boxed(CropOp {
                op: FrameCropper::default(),
                params: CropParams::from_params(params),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::GeometryRemapper,
        name: "geometry.remap",
        summary: "Resamples a frame at the source point the `grid` input gives for each output pixel.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("grid", IoKind::RemapGrid),
        ],
        outputs: FRAME_OUT,
        params: RemapParams::PARAMS,
        paths: Remapper::supported_paths,
        instantiate: |params| {
            boxed(RemapOp {
                op: Remapper::new(),
                params: RemapParams::from_params(params),
                points: Vec::new(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::GeometryFrameWarper,
        name: "geometry.warp",
        summary: "Warps a frame by the `transform` input, which maps output pixels to source pixels (affine when its last row is 0, 0, 1).",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("transform", IoKind::Transform),
        ],
        outputs: FRAME_OUT,
        params: WarpParams::PARAMS,
        paths: FrameWarper::supported_paths,
        instantiate: |params| {
            boxed(WarpOp {
                op: FrameWarper::new(),
                params: WarpParams::from_params(params),
            })
        },
    },
];
