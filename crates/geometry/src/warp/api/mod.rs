pub(crate) use super::*;
pub(crate) use crate::helpers::{first_plane_bytes_per_pixel, validate_compatible_format};
pub(crate) use crate::{
    EidosResult, FrameWarper, Interpolation, PointF, RemapArgs, Remapper, WarpAffineArgs,
    WarpPerspectiveArgs,
};
pub(crate) use eidos_core::EidosError;
pub(crate) use eidos_frame::{
    FrameFormatClass, validate_no_alias_if_required, validate_readable, validate_writable,
};
pub(crate) use eidos_sampling::{BorderMode, border_coord};

impl Remapper {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: RemapArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        let expected =
            dst_width
                .checked_mul(dst_height)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "remap destination dimensions overflowed",
                })?;
        if args.map.len() != expected {
            return Err(EidosError::IncompatibleFrames {
                reason: "remap map point count must match destination dimensions",
            });
        }
        if args.interpolation == Interpolation::Nearest
            && args.border == BorderMode::Clamp
            && is_identity_remap(args.map, dst_width)
        {
            return copy_first_plane(args.src, args.dst);
        }
        remap_rows(
            args.src,
            args.dst,
            args.interpolation,
            args.border,
            |x, y| args.map[y * dst_width + x],
        )
    }
}

impl FrameWarper {
    pub fn new() -> Self {
        Self
    }

    pub fn warp_affine(&mut self, args: WarpAffineArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        if args.interpolation == Interpolation::Nearest
            && args.border == BorderMode::Clamp
            && args.dst_to_src == crate::AffineTransform::IDENTITY
        {
            return copy_first_plane(args.src, args.dst);
        }
        if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
            if let Some((tx, ty)) = integer_translation(args.dst_to_src) {
                return translate_nearest_clamp_first_plane(args.src, args.dst, tx, ty);
            }
            if let Some((sx, sy, tx, ty)) = affine_axis_aligned(args.dst_to_src) {
                let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
                return scale_nearest_clamp_first_plane(args.src, args.dst, bpp, sx, sy, tx, ty);
            }
        }
        if args.interpolation == Interpolation::Linear && args.border == BorderMode::Clamp {
            if let Some((tx, ty)) = affine_translation(args.dst_to_src) {
                let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
                return translate_linear_clamp_first_plane(args.src, args.dst, bpp, tx, ty);
            }
        }
        remap_rows(
            args.src,
            args.dst,
            args.interpolation,
            args.border,
            |x, y| {
                args.dst_to_src.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                })
            },
        )
    }

    pub fn warp_perspective(&mut self, args: WarpPerspectiveArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        remap_rows(
            args.src,
            args.dst,
            args.interpolation,
            args.border,
            |x, y| {
                args.dst_to_src
                    .apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                    .unwrap_or(PointF {
                        x: f32::NAN,
                        y: f32::NAN,
                    })
            },
        )
    }
}
