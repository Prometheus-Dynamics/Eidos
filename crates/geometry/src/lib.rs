use eidos_core::EidosError;
pub use eidos_core::PixelValue;

pub type EidosResult<T> = Result<T, EidosError>;

mod helpers;
mod pixel;
mod resize;
mod transform;
mod types;
mod warp;

pub use pixel::{sample_pixel, write_pixel};
pub use resize::{allocate_luma_area_pyramid, build_luma_area_pyramid};
pub use types::{
    AffineTransform, CameraMapModel, CompactFixedPointRemapGrid, CoordinateOrigin, CropArgs,
    FixedPointRemapArgs, FixedPointRemapGrid, FixedPointRemapWindowArgs, FlipArgs, FlipAxis,
    FrameCropper, FrameFlipper, FrameRotator, FrameWarper, GeometryFormatPolicy,
    GeometryFormatSupport, InPlaceTransformPolicy, Interpolation, LineSegment,
    MultiPlaneWritePolicy, NearestResizer, PerspectiveTransform, PointF, PointI, PreparedRemapArgs,
    PreparedRemapMap, PreparedRemapPlan, PreparedRemapWindowArgs, Quad, RectF, RectI, RemapArgs,
    RemapGrid, RemapWindowArgs, RemapWorkspace, Remapper, ResizeArgs, ResizeRoiArgs, RoiDescriptor,
    RotateArgs, RotatedRect, Rotation, Size, SizeF, UndistortArgs, WarpAffineArgs,
    WarpAffineWindowArgs, WarpPerspectiveArgs, WarpPerspectiveWindowArgs,
};

#[cfg(test)]
mod tests;
