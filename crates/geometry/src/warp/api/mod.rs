pub(crate) use super::*;
pub(crate) use crate::helpers::{first_plane_bytes_per_pixel, validate_compatible_format};
pub(crate) use crate::{
    EidosResult, FixedPointRemapArgs, FixedPointRemapWindowArgs, FrameWarper, Interpolation,
    PointF, PreparedRemapArgs, PreparedRemapMap, PreparedRemapWindowArgs, RectI, RemapArgs,
    RemapWindowArgs, Remapper, WarpAffineArgs, WarpAffineWindowArgs, WarpPerspectiveArgs,
    WarpPerspectiveWindowArgs,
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

    pub fn apply_window(&mut self, args: RemapWindowArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        let window = validate_dst_window(args.dst_window, dst_width, dst_height)?;
        let expected = (args.dst_window.width as usize)
            .checked_mul(args.dst_window.height as usize)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "windowed remap dimensions overflowed",
            })?;
        if args.map.len() != expected {
            return Err(EidosError::IncompatibleFrames {
                reason: "windowed remap map point count must match destination window dimensions",
            });
        }
        let window_width = window.width as usize;
        let window_x = window.x as usize;
        let window_y = window.y as usize;
        remap_rows_validated_window(
            args.src,
            args.dst,
            window,
            args.interpolation,
            args.border,
            |x, y| args.map[(y - window_y) * window_width + (x - window_x)],
        )
    }

    pub fn apply_fixed_point(&mut self, args: FixedPointRemapArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        let expected =
            dst_width
                .checked_mul(dst_height)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "fixed-point remap destination dimensions overflowed",
                })?;
        if args.map.width as usize != dst_width
            || args.map.height as usize != dst_height
            || args.map.points.len() != expected
            || args.map.scale_bits > 24
        {
            return Err(EidosError::IncompatibleFrames {
                reason: "fixed-point remap map dimensions must match destination dimensions",
            });
        }
        let scale = (1u32 << args.map.scale_bits) as f32;
        remap_rows(
            args.src,
            args.dst,
            args.interpolation,
            args.border,
            |x, y| {
                let point = args.map.points[y * dst_width + x];
                PointF {
                    x: point.0 as f32 / scale,
                    y: point.1 as f32 / scale,
                }
            },
        )
    }

    pub fn apply_fixed_point_window(
        &mut self,
        args: FixedPointRemapWindowArgs<'_>,
    ) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        let window = validate_dst_window(args.dst_window, dst_width, dst_height)?;
        let expected = (window.width as usize)
            .checked_mul(window.height as usize)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "fixed-point windowed remap dimensions overflowed",
            })?;
        if args.map.width != window.width
            || args.map.height != window.height
            || args.map.points.len() != expected
            || args.map.scale_bits > 24
        {
            return Err(EidosError::IncompatibleFrames {
                reason: "fixed-point windowed remap map dimensions must match destination window",
            });
        }
        let scale = (1u32 << args.map.scale_bits) as f32;
        let window_width = window.width as usize;
        let window_x = window.x as usize;
        let window_y = window.y as usize;
        remap_rows_validated_window(
            args.src,
            args.dst,
            window,
            args.interpolation,
            args.border,
            |x, y| {
                let point = args.map.points[(y - window_y) * window_width + (x - window_x)];
                PointF {
                    x: point.0 as f32 / scale,
                    y: point.1 as f32 / scale,
                }
            },
        )
    }

    pub fn apply_prepared(&mut self, args: PreparedRemapArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        validate_prepared_plan_dimensions(
            args.plan.width,
            args.plan.height,
            args.plan.point_count(),
            dst_width,
            dst_height,
        )?;
        match &args.plan.map {
            PreparedRemapMap::Floating(points) => remap_rows(
                args.src,
                args.dst,
                args.interpolation,
                args.border,
                |x, y| points[y * dst_width + x],
            ),
            PreparedRemapMap::FixedPoint { scale_bits, points } => {
                if *scale_bits > 24 {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "prepared fixed-point remap scale is invalid",
                    });
                }
                let scale = (1u32 << *scale_bits) as f32;
                remap_rows(
                    args.src,
                    args.dst,
                    args.interpolation,
                    args.border,
                    |x, y| {
                        let point = points[y * dst_width + x];
                        PointF {
                            x: point.0 as f32 / scale,
                            y: point.1 as f32 / scale,
                        }
                    },
                )
            }
            PreparedRemapMap::CompactFixedPoint { scale_bits, points } => {
                if *scale_bits > 14 {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "prepared compact fixed-point remap scale is invalid",
                    });
                }
                let scale = (1u32 << *scale_bits) as f32;
                remap_rows(
                    args.src,
                    args.dst,
                    args.interpolation,
                    args.border,
                    |x, y| {
                        let point = points[y * dst_width + x];
                        PointF {
                            x: point.0 as f32 / scale,
                            y: point.1 as f32 / scale,
                        }
                    },
                )
            }
            PreparedRemapMap::Affine(transform) => remap_rows(
                args.src,
                args.dst,
                args.interpolation,
                args.border,
                |x, y| {
                    transform.apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                },
            ),
            PreparedRemapMap::Translation { dx, dy } => {
                if args.border == BorderMode::Clamp {
                    match args.interpolation {
                        Interpolation::Nearest => {
                            if dx.fract() == 0.0
                                && dy.fract() == 0.0
                                && *dx >= i32::MIN as f32
                                && *dx <= i32::MAX as f32
                                && *dy >= i32::MIN as f32
                                && *dy <= i32::MAX as f32
                            {
                                return translate_nearest_clamp_first_plane(
                                    args.src, args.dst, *dx as i32, *dy as i32,
                                );
                            }
                        }
                        Interpolation::Linear => {
                            let bpp = first_plane_bytes_per_pixel(
                                validate_readable(args.src)?.format_class(),
                            )?;
                            return translate_linear_clamp_first_plane(
                                args.src, args.dst, bpp, *dx, *dy,
                            );
                        }
                        Interpolation::Area | Interpolation::Cubic | Interpolation::Lanczos3 => {}
                    }
                }
                remap_rows(
                    args.src,
                    args.dst,
                    args.interpolation,
                    args.border,
                    |x, y| PointF {
                        x: x as f32 + *dx,
                        y: y as f32 + *dy,
                    },
                )
            }
        }
    }

    pub fn apply_prepared_window(&mut self, args: PreparedRemapWindowArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        let window = validate_dst_window(args.dst_window, dst_width, dst_height)?;
        validate_prepared_plan_dimensions(
            args.plan.width,
            args.plan.height,
            args.plan.point_count(),
            dst_width,
            dst_height,
        )?;
        match &args.plan.map {
            PreparedRemapMap::Floating(points) => remap_rows_validated_window(
                args.src,
                args.dst,
                window,
                args.interpolation,
                args.border,
                |x, y| points[y * dst_width + x],
            ),
            PreparedRemapMap::FixedPoint { scale_bits, points } => {
                if *scale_bits > 24 {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "prepared fixed-point remap scale is invalid",
                    });
                }
                let scale = (1u32 << *scale_bits) as f32;
                remap_rows_validated_window(
                    args.src,
                    args.dst,
                    window,
                    args.interpolation,
                    args.border,
                    |x, y| {
                        let point = points[y * dst_width + x];
                        PointF {
                            x: point.0 as f32 / scale,
                            y: point.1 as f32 / scale,
                        }
                    },
                )
            }
            PreparedRemapMap::CompactFixedPoint { scale_bits, points } => {
                if *scale_bits > 14 {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "prepared compact fixed-point remap scale is invalid",
                    });
                }
                let scale = (1u32 << *scale_bits) as f32;
                remap_rows_validated_window(
                    args.src,
                    args.dst,
                    window,
                    args.interpolation,
                    args.border,
                    |x, y| {
                        let point = points[y * dst_width + x];
                        PointF {
                            x: point.0 as f32 / scale,
                            y: point.1 as f32 / scale,
                        }
                    },
                )
            }
            PreparedRemapMap::Affine(transform) => remap_rows_validated_window(
                args.src,
                args.dst,
                window,
                args.interpolation,
                args.border,
                |x, y| {
                    transform.apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                },
            ),
            PreparedRemapMap::Translation { dx, dy } => remap_rows_validated_window(
                args.src,
                args.dst,
                window,
                args.interpolation,
                args.border,
                |x, y| PointF {
                    x: x as f32 + *dx,
                    y: y as f32 + *dy,
                },
            ),
        }
    }
}

fn validate_prepared_plan_dimensions(
    plan_width: u32,
    plan_height: u32,
    point_count: usize,
    dst_width: usize,
    dst_height: usize,
) -> EidosResult<()> {
    let expected = dst_width
        .checked_mul(dst_height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "prepared remap destination dimensions overflowed",
        })?;
    if plan_width as usize != dst_width
        || plan_height as usize != dst_height
        || point_count != expected
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "prepared remap plan dimensions must match destination dimensions",
        });
    }
    Ok(())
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
            if affine_nearest_fixed_point_clamp_first_plane(args.src, args.dst, args.dst_to_src)? {
                return Ok(());
            }
        }
        if args.interpolation == Interpolation::Linear && args.border == BorderMode::Clamp {
            if let Some((tx, ty)) = affine_translation(args.dst_to_src) {
                let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
                return translate_linear_clamp_first_plane(args.src, args.dst, bpp, tx, ty);
            }
            if affine_linear_fixed_point_clamp_luma(args.src, args.dst, args.dst_to_src)? {
                return Ok(());
            }
            if affine_linear_fixed_point_clamp_packed_first_plane(
                args.src,
                args.dst,
                args.dst_to_src,
            )? {
                return Ok(());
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

    pub fn warp_affine_window(&mut self, args: WarpAffineWindowArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        if args.interpolation == Interpolation::Nearest
            && args.border == BorderMode::Clamp
            && affine_nearest_fixed_point_clamp_first_plane_window(
                args.src,
                args.dst,
                args.dst_window,
                args.dst_to_src,
            )?
        {
            return Ok(());
        }
        if args.interpolation == Interpolation::Linear
            && args.border == BorderMode::Clamp
            && affine_linear_fixed_point_clamp_luma_window(
                args.src,
                args.dst,
                args.dst_window,
                args.dst_to_src,
            )?
        {
            return Ok(());
        }
        if args.interpolation == Interpolation::Linear
            && args.border == BorderMode::Clamp
            && affine_linear_fixed_point_clamp_packed_first_plane_window(
                args.src,
                args.dst,
                args.dst_window,
                args.dst_to_src,
            )?
        {
            return Ok(());
        }
        remap_rows_window(
            args.src,
            args.dst,
            args.dst_window,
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
        if args.interpolation == Interpolation::Nearest
            && args.border == BorderMode::Clamp
            && perspective_nearest_fixed_point_clamp_first_plane(
                args.src,
                args.dst,
                args.dst_to_src,
            )?
        {
            return Ok(());
        }
        if args.interpolation == Interpolation::Linear
            && args.border == BorderMode::Clamp
            && perspective_linear_fixed_point_clamp_luma(args.src, args.dst, args.dst_to_src)?
        {
            return Ok(());
        }
        if args.interpolation == Interpolation::Linear
            && args.border == BorderMode::Clamp
            && perspective_linear_fixed_point_clamp_packed_first_plane(
                args.src,
                args.dst,
                args.dst_to_src,
            )?
        {
            return Ok(());
        }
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

    pub fn warp_perspective_window(
        &mut self,
        args: WarpPerspectiveWindowArgs<'_>,
    ) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        if args.interpolation == Interpolation::Nearest
            && args.border == BorderMode::Clamp
            && perspective_nearest_fixed_point_clamp_first_plane_window(
                args.src,
                args.dst,
                args.dst_window,
                args.dst_to_src,
            )?
        {
            return Ok(());
        }
        if args.interpolation == Interpolation::Linear
            && args.border == BorderMode::Clamp
            && perspective_linear_fixed_point_clamp_luma_window(
                args.src,
                args.dst,
                args.dst_window,
                args.dst_to_src,
            )?
        {
            return Ok(());
        }
        if args.interpolation == Interpolation::Linear
            && args.border == BorderMode::Clamp
            && perspective_linear_fixed_point_clamp_packed_first_plane_window(
                args.src,
                args.dst,
                args.dst_window,
                args.dst_to_src,
            )?
        {
            return Ok(());
        }
        remap_rows_window(
            args.src,
            args.dst,
            args.dst_window,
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
