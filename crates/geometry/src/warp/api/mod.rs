pub(crate) use super::*;
pub(crate) use crate::helpers::{first_plane_bytes_per_pixel, validate_compatible_format};
pub(crate) use crate::{
    EidosResult, FixedPointRemapArgs, FixedPointRemapWindowArgs, FrameWarper, Interpolation,
    PointF, PreparedRemapArgs, PreparedRemapMap, PreparedRemapWindowArgs, RectI, RemapArgs,
    RemapWindowArgs, Remapper, WarpAffineArgs, WarpAffineWindowArgs, WarpPerspectiveArgs,
    WarpPerspectiveWindowArgs,
};
pub(crate) use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvParallelismKind, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError,
    FourCc,
};
pub(crate) use eidos_frame::{
    FrameFormatClass, validate_no_alias_if_required, validate_readable, validate_writable,
};
pub(crate) use eidos_sampling::{BorderMode, border_coord};

const fn warp_path(
    operation_id: CvOperationId,
    format: FourCc,
    bytes_per_pixel: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        operation_id,
        CvPathKind::Native,
        format,
        format,
        bytes_per_pixel,
        bytes_per_pixel,
    )
}

macro_rules! warp_paths {
    ($name:ident, $operation_id:expr) => {
        const $name: &[CvPathDeclaration] = &[
            warp_path($operation_id, FourCc::R8, 1),
            warp_path($operation_id, FourCc::GREY, 1),
            warp_path($operation_id, FourCc::RG24, 3),
            warp_path($operation_id, FourCc::RGB3, 3),
            warp_path($operation_id, FourCc::BGR3, 3),
            warp_path($operation_id, FourCc::BG24, 3),
            warp_path($operation_id, FourCc::RGBA, 4),
            warp_path($operation_id, FourCc::BGRA, 4),
        ];
    };
}

warp_paths!(REMAP_PATHS, CvOperationId::GeometryRemapper);
warp_paths!(WARP_PATHS, CvOperationId::GeometryFrameWarper);

#[derive(Clone, Copy, Debug)]
struct WarpOperationExecution {
    kernel: WarpRowExecution,
    input_pixels: usize,
    output_pixels: usize,
    bytes_per_pixel: usize,
}

fn finish_warp_metrics(
    metrics: &mut CvMetricsState,
    timer: eidos_core::CvTimer,
    result: EidosResult<WarpOperationExecution>,
) -> EidosResult<()> {
    if let Ok(execution) = &result {
        metrics.select_path(CvPathKind::Native);
        metrics.select_backend(execution.kernel.backend);
        metrics.select_parallelism(
            if execution.kernel.rows.used_rayon() {
                CvParallelismKind::Rayon
            } else {
                CvParallelismKind::Serial
            },
            execution.kernel.rows.worker_threads(),
        );
        metrics.record_pixels(
            execution.input_pixels as u64,
            execution.output_pixels as u64,
        );
        metrics.record_io_bytes(
            execution
                .input_pixels
                .saturating_mul(execution.bytes_per_pixel) as u64,
            execution
                .output_pixels
                .saturating_mul(execution.bytes_per_pixel) as u64,
        );
    }
    metrics.finish(timer);
    result.map(|_| ())
}

fn decorate_execution(
    execution: WarpRowExecution,
    src: &eidos_core::FrameLease,
    output_pixels: usize,
    bytes_per_pixel: usize,
) -> WarpOperationExecution {
    WarpOperationExecution {
        kernel: execution,
        input_pixels: (src.descriptor().width as usize)
            .saturating_mul(src.descriptor().height as usize),
        output_pixels,
        bytes_per_pixel,
    }
}

fn full_output_pixels(dst: &eidos_core::FrameLease) -> usize {
    (dst.descriptor().width as usize).saturating_mul(dst.descriptor().height as usize)
}

fn window_output_pixels(window: RectI) -> usize {
    (window.width as usize).saturating_mul(window.height as usize)
}

impl Remapper {
    pub fn new() -> Self {
        Self {
            metrics: CvMetricsState::new(CvOperationId::GeometryRemapper),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        REMAP_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: RemapArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            None,
        );
        finish_warp_metrics(&mut self.metrics, timer, remap_apply(args))
    }

    pub fn apply_window(&mut self, args: RemapWindowArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            Some(CvDimensions {
                width: args.dst_window.width,
                height: args.dst_window.height,
            }),
        );
        finish_warp_metrics(&mut self.metrics, timer, remap_apply_window(args))
    }

    pub fn apply_fixed_point(&mut self, args: FixedPointRemapArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            None,
        );
        finish_warp_metrics(&mut self.metrics, timer, remap_apply_fixed_point(args))
    }

    pub fn apply_fixed_point_window(
        &mut self,
        args: FixedPointRemapWindowArgs<'_>,
    ) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            Some(CvDimensions {
                width: args.dst_window.width,
                height: args.dst_window.height,
            }),
        );
        finish_warp_metrics(
            &mut self.metrics,
            timer,
            remap_apply_fixed_point_window(args),
        )
    }

    pub fn apply_prepared(&mut self, args: PreparedRemapArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            None,
        );
        finish_warp_metrics(&mut self.metrics, timer, remap_apply_prepared(args))
    }

    pub fn apply_prepared_window(&mut self, args: PreparedRemapWindowArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            Some(CvDimensions {
                width: args.dst_window.width,
                height: args.dst_window.height,
            }),
        );
        finish_warp_metrics(&mut self.metrics, timer, remap_apply_prepared_window(args))
    }
}

impl Default for Remapper {
    fn default() -> Self {
        Self::new()
    }
}

impl CvInstrumentedOp for Remapper {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::GeometryRemapper
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}

fn remap_apply(args: RemapArgs<'_>) -> EidosResult<WarpOperationExecution> {
    validate_warp_frames(args.src, args.dst)?;
    let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
    let dst_width = args.dst.descriptor().width as usize;
    let dst_height = args.dst.descriptor().height as usize;
    let expected = dst_width
        .checked_mul(dst_height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "remap destination dimensions overflowed",
        })?;
    if args.map.len() != expected {
        return Err(EidosError::IncompatibleFrames {
            reason: "remap map point count must match destination dimensions",
        });
    }
    let execution = if args.interpolation == Interpolation::Nearest
        && args.border == BorderMode::Clamp
        && is_identity_remap(args.map, dst_width)
    {
        execute_copy_first_plane(args.src, args.dst)?
    } else if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
        execute_nearest_clamp_dense_rows(args.src, args.dst, args.map)?
    } else {
        execute_remap_rows(
            args.src,
            args.dst,
            args.interpolation,
            args.border,
            |x, y| args.map[y * dst_width + x],
        )?
    };
    Ok(decorate_execution(execution, args.src, expected, bpp))
}

fn remap_apply_window(args: RemapWindowArgs<'_>) -> EidosResult<WarpOperationExecution> {
    validate_warp_frames(args.src, args.dst)?;
    let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
    let dst_width = args.dst.descriptor().width as usize;
    let dst_height = args.dst.descriptor().height as usize;
    let window = validate_dst_window(args.dst_window, dst_width, dst_height)?;
    let expected = (window.width as usize)
        .checked_mul(window.height as usize)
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
    let execution =
        if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
            execute_nearest_clamp_dense_rows_validated_window(
                args.src,
                args.dst,
                window,
                args.map,
                window_width,
                window_x,
                window_y,
            )?
        } else {
            execute_remap_rows_validated_window(
                args.src,
                args.dst,
                window,
                args.interpolation,
                args.border,
                |x, y| args.map[(y - window_y) * window_width + (x - window_x)],
            )?
        };
    Ok(decorate_execution(execution, args.src, expected, bpp))
}

fn remap_apply_fixed_point(args: FixedPointRemapArgs<'_>) -> EidosResult<WarpOperationExecution> {
    validate_warp_frames(args.src, args.dst)?;
    let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
    let dst_width = args.dst.descriptor().width as usize;
    let dst_height = args.dst.descriptor().height as usize;
    let expected = dst_width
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
    let execution =
        if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
            execute_nearest_clamp_dense_fixed_rows(
                args.src,
                args.dst,
                &args.map.points,
                args.map.scale_bits,
            )?
        } else {
            let scale = (1u32 << args.map.scale_bits) as f32;
            execute_remap_rows(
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
            )?
        };
    Ok(decorate_execution(execution, args.src, expected, bpp))
}

fn remap_apply_fixed_point_window(
    args: FixedPointRemapWindowArgs<'_>,
) -> EidosResult<WarpOperationExecution> {
    validate_warp_frames(args.src, args.dst)?;
    let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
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
    let window_width = window.width as usize;
    let window_x = window.x as usize;
    let window_y = window.y as usize;
    let execution =
        if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
            execute_nearest_clamp_dense_fixed_rows_validated_window(
                args.src,
                args.dst,
                window,
                &args.map.points,
                args.map.scale_bits,
                window_width,
                window_x,
                window_y,
            )?
        } else {
            let scale = (1u32 << args.map.scale_bits) as f32;
            execute_remap_rows_validated_window(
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
            )?
        };
    Ok(decorate_execution(execution, args.src, expected, bpp))
}

fn remap_apply_prepared(args: PreparedRemapArgs<'_>) -> EidosResult<WarpOperationExecution> {
    validate_warp_frames(args.src, args.dst)?;
    let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
    let dst_width = args.dst.descriptor().width as usize;
    let dst_height = args.dst.descriptor().height as usize;
    validate_prepared_plan_dimensions(
        args.plan.width,
        args.plan.height,
        args.plan.point_count(),
        dst_width,
        dst_height,
    )?;
    let execution = match &args.plan.map {
        PreparedRemapMap::Floating(points) => {
            if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
                execute_nearest_clamp_dense_rows(args.src, args.dst, points)?
            } else {
                execute_remap_rows(
                    args.src,
                    args.dst,
                    args.interpolation,
                    args.border,
                    |x, y| points[y * dst_width + x],
                )?
            }
        }
        PreparedRemapMap::FixedPoint { scale_bits, points } => {
            if *scale_bits > 24 {
                return Err(EidosError::IncompatibleFrames {
                    reason: "prepared fixed-point remap scale is invalid",
                });
            }
            if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
                execute_nearest_clamp_dense_fixed_rows(args.src, args.dst, points, *scale_bits)?
            } else {
                let scale = (1u32 << *scale_bits) as f32;
                execute_remap_rows(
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
                )?
            }
        }
        PreparedRemapMap::CompactFixedPoint { scale_bits, points } => {
            if *scale_bits > 14 {
                return Err(EidosError::IncompatibleFrames {
                    reason: "prepared compact fixed-point remap scale is invalid",
                });
            }
            if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
                execute_nearest_clamp_dense_compact_rows(args.src, args.dst, points, *scale_bits)?
            } else {
                let scale = (1u32 << *scale_bits) as f32;
                execute_remap_rows(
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
                )?
            }
        }
        PreparedRemapMap::Affine(transform) => execute_remap_rows(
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
        )?,
        PreparedRemapMap::Translation { dx, dy } => {
            if args.border == BorderMode::Clamp {
                match args.interpolation {
                    Interpolation::Nearest
                        if dx.fract() == 0.0
                            && dy.fract() == 0.0
                            && *dx >= i32::MIN as f32
                            && *dx <= i32::MAX as f32
                            && *dy >= i32::MIN as f32
                            && *dy <= i32::MAX as f32 =>
                    {
                        execute_translate_nearest_clamp_first_plane(
                            args.src, args.dst, *dx as i32, *dy as i32,
                        )?
                    }
                    Interpolation::Linear => execute_translate_linear_clamp_first_plane(
                        args.src, args.dst, bpp, *dx, *dy,
                    )?,
                    _ => execute_remap_rows(
                        args.src,
                        args.dst,
                        args.interpolation,
                        args.border,
                        |x, y| PointF {
                            x: x as f32 + *dx,
                            y: y as f32 + *dy,
                        },
                    )?,
                }
            } else {
                execute_remap_rows(
                    args.src,
                    args.dst,
                    args.interpolation,
                    args.border,
                    |x, y| PointF {
                        x: x as f32 + *dx,
                        y: y as f32 + *dy,
                    },
                )?
            }
        }
    };
    Ok(decorate_execution(
        execution,
        args.src,
        full_output_pixels(args.dst),
        bpp,
    ))
}

fn remap_apply_prepared_window(
    args: PreparedRemapWindowArgs<'_>,
) -> EidosResult<WarpOperationExecution> {
    validate_warp_frames(args.src, args.dst)?;
    let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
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
    let execution = match &args.plan.map {
        PreparedRemapMap::Floating(points) => {
            if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
                execute_nearest_clamp_dense_rows_validated_window(
                    args.src, args.dst, window, points, dst_width, 0, 0,
                )?
            } else {
                execute_remap_rows_validated_window(
                    args.src,
                    args.dst,
                    window,
                    args.interpolation,
                    args.border,
                    |x, y| points[y * dst_width + x],
                )?
            }
        }
        PreparedRemapMap::FixedPoint { scale_bits, points } => {
            if *scale_bits > 24 {
                return Err(EidosError::IncompatibleFrames {
                    reason: "prepared fixed-point remap scale is invalid",
                });
            }
            if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
                execute_nearest_clamp_dense_fixed_rows_validated_window(
                    args.src,
                    args.dst,
                    window,
                    points,
                    *scale_bits,
                    dst_width,
                    0,
                    0,
                )?
            } else {
                let scale = (1u32 << *scale_bits) as f32;
                execute_remap_rows_validated_window(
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
                )?
            }
        }
        PreparedRemapMap::CompactFixedPoint { scale_bits, points } => {
            if *scale_bits > 14 {
                return Err(EidosError::IncompatibleFrames {
                    reason: "prepared compact fixed-point remap scale is invalid",
                });
            }
            if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
                execute_nearest_clamp_dense_compact_rows_validated_window(
                    args.src,
                    args.dst,
                    window,
                    points,
                    *scale_bits,
                    dst_width,
                    0,
                    0,
                )?
            } else {
                let scale = (1u32 << *scale_bits) as f32;
                execute_remap_rows_validated_window(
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
                )?
            }
        }
        PreparedRemapMap::Affine(transform) => execute_remap_rows_validated_window(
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
        )?,
        PreparedRemapMap::Translation { dx, dy } => execute_remap_rows_validated_window(
            args.src,
            args.dst,
            window,
            args.interpolation,
            args.border,
            |x, y| PointF {
                x: x as f32 + *dx,
                y: y as f32 + *dy,
            },
        )?,
    };
    Ok(decorate_execution(
        execution,
        args.src,
        window_output_pixels(window),
        bpp,
    ))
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
        Self {
            metrics: CvMetricsState::new(CvOperationId::GeometryFrameWarper),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        WARP_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn warp_affine(&mut self, args: WarpAffineArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            None,
        );
        finish_warp_metrics(&mut self.metrics, timer, warp_affine_apply(args))
    }

    pub fn warp_affine_window(&mut self, args: WarpAffineWindowArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            Some(CvDimensions {
                width: args.dst_window.width,
                height: args.dst_window.height,
            }),
        );
        finish_warp_metrics(&mut self.metrics, timer, warp_affine_window_apply(args))
    }

    pub fn warp_perspective(&mut self, args: WarpPerspectiveArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            None,
        );
        finish_warp_metrics(&mut self.metrics, timer, warp_perspective_apply(args))
    }

    pub fn warp_perspective_window(
        &mut self,
        args: WarpPerspectiveWindowArgs<'_>,
    ) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            Some(CvDimensions {
                width: args.dst_window.width,
                height: args.dst_window.height,
            }),
        );
        finish_warp_metrics(
            &mut self.metrics,
            timer,
            warp_perspective_window_apply(args),
        )
    }
}

impl Default for FrameWarper {
    fn default() -> Self {
        Self::new()
    }
}

impl CvInstrumentedOp for FrameWarper {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::GeometryFrameWarper
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}

fn warp_affine_apply(args: WarpAffineArgs<'_>) -> EidosResult<WarpOperationExecution> {
    validate_warp_frames(args.src, args.dst)?;
    let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
    let execution = if args.interpolation == Interpolation::Nearest
        && args.border == BorderMode::Clamp
        && args.dst_to_src == crate::AffineTransform::IDENTITY
    {
        execute_copy_first_plane(args.src, args.dst)?
    } else if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
        if let Some((tx, ty)) = integer_translation(args.dst_to_src) {
            execute_translate_nearest_clamp_first_plane(args.src, args.dst, tx, ty)?
        } else if let Some((sx, sy, tx, ty)) = affine_axis_aligned(args.dst_to_src) {
            execute_scale_nearest_clamp_first_plane(args.src, args.dst, bpp, sx, sy, tx, ty)?
        } else if let Some(execution) = execute_affine_nearest_fixed_point_clamp_first_plane(
            args.src,
            args.dst,
            args.dst_to_src,
        )? {
            execution
        } else {
            execute_affine_general(
                args.src,
                args.dst,
                args.dst_to_src,
                args.interpolation,
                args.border,
            )?
        }
    } else if args.interpolation == Interpolation::Linear && args.border == BorderMode::Clamp {
        if let Some((tx, ty)) = affine_translation(args.dst_to_src) {
            execute_translate_linear_clamp_first_plane(args.src, args.dst, bpp, tx, ty)?
        } else if let Some(execution) =
            execute_affine_linear_fixed_point_clamp_luma(args.src, args.dst, args.dst_to_src)?
        {
            execution
        } else if let Some(execution) = execute_affine_linear_fixed_point_clamp_packed_first_plane(
            args.src,
            args.dst,
            args.dst_to_src,
        )? {
            execution
        } else {
            execute_affine_general(
                args.src,
                args.dst,
                args.dst_to_src,
                args.interpolation,
                args.border,
            )?
        }
    } else {
        execute_affine_general(
            args.src,
            args.dst,
            args.dst_to_src,
            args.interpolation,
            args.border,
        )?
    };
    Ok(decorate_execution(
        execution,
        args.src,
        full_output_pixels(args.dst),
        bpp,
    ))
}

fn execute_affine_general(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::AffineTransform,
    interpolation: Interpolation,
    border: BorderMode,
) -> EidosResult<WarpRowExecution> {
    execute_remap_rows(src, dst, interpolation, border, |x, y| {
        transform.apply(PointF {
            x: x as f32,
            y: y as f32,
        })
    })
}

fn warp_affine_window_apply(args: WarpAffineWindowArgs<'_>) -> EidosResult<WarpOperationExecution> {
    validate_warp_frames(args.src, args.dst)?;
    let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
    let window = validate_dst_window(
        args.dst_window,
        args.dst.descriptor().width as usize,
        args.dst.descriptor().height as usize,
    )?;
    let execution =
        if args.interpolation == Interpolation::Nearest && args.border == BorderMode::Clamp {
            if let Some(execution) = execute_affine_nearest_fixed_point_clamp_first_plane_window(
                args.src,
                args.dst,
                window,
                args.dst_to_src,
            )? {
                execution
            } else {
                execute_affine_general_window(
                    args.src,
                    args.dst,
                    window,
                    args.dst_to_src,
                    args.interpolation,
                    args.border,
                )?
            }
        } else if args.interpolation == Interpolation::Linear && args.border == BorderMode::Clamp {
            if let Some(execution) = execute_affine_linear_fixed_point_clamp_luma_window(
                args.src,
                args.dst,
                window,
                args.dst_to_src,
            )? {
                execution
            } else if let Some(execution) =
                execute_affine_linear_fixed_point_clamp_packed_first_plane_window(
                    args.src,
                    args.dst,
                    window,
                    args.dst_to_src,
                )?
            {
                execution
            } else {
                execute_affine_general_window(
                    args.src,
                    args.dst,
                    window,
                    args.dst_to_src,
                    args.interpolation,
                    args.border,
                )?
            }
        } else {
            execute_affine_general_window(
                args.src,
                args.dst,
                window,
                args.dst_to_src,
                args.interpolation,
                args.border,
            )?
        };
    Ok(decorate_execution(
        execution,
        args.src,
        window_output_pixels(window),
        bpp,
    ))
}

fn execute_affine_general_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::AffineTransform,
    interpolation: Interpolation,
    border: BorderMode,
) -> EidosResult<WarpRowExecution> {
    execute_remap_rows_validated_window(src, dst, window, interpolation, border, |x, y| {
        transform.apply(PointF {
            x: x as f32,
            y: y as f32,
        })
    })
}

fn warp_perspective_apply(args: WarpPerspectiveArgs<'_>) -> EidosResult<WarpOperationExecution> {
    validate_warp_frames(args.src, args.dst)?;
    let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
    let execution = if args.interpolation == Interpolation::Nearest
        && args.border == BorderMode::Clamp
    {
        if let Some(execution) = execute_perspective_nearest_fixed_point_clamp_first_plane(
            args.src,
            args.dst,
            args.dst_to_src,
        )? {
            execution
        } else {
            execute_perspective_general(
                args.src,
                args.dst,
                args.dst_to_src,
                args.interpolation,
                args.border,
            )?
        }
    } else if args.interpolation == Interpolation::Linear && args.border == BorderMode::Clamp {
        if let Some(execution) =
            execute_perspective_linear_fixed_point_clamp_luma(args.src, args.dst, args.dst_to_src)?
        {
            execution
        } else if let Some(execution) =
            execute_perspective_linear_fixed_point_clamp_packed_first_plane(
                args.src,
                args.dst,
                args.dst_to_src,
            )?
        {
            execution
        } else {
            execute_perspective_general(
                args.src,
                args.dst,
                args.dst_to_src,
                args.interpolation,
                args.border,
            )?
        }
    } else {
        execute_perspective_general(
            args.src,
            args.dst,
            args.dst_to_src,
            args.interpolation,
            args.border,
        )?
    };
    Ok(decorate_execution(
        execution,
        args.src,
        full_output_pixels(args.dst),
        bpp,
    ))
}

fn execute_perspective_general(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::PerspectiveTransform,
    interpolation: Interpolation,
    border: BorderMode,
) -> EidosResult<WarpRowExecution> {
    execute_remap_rows(src, dst, interpolation, border, |x, y| {
        transform
            .apply(PointF {
                x: x as f32,
                y: y as f32,
            })
            .unwrap_or(PointF {
                x: f32::NAN,
                y: f32::NAN,
            })
    })
}

fn warp_perspective_window_apply(
    args: WarpPerspectiveWindowArgs<'_>,
) -> EidosResult<WarpOperationExecution> {
    validate_warp_frames(args.src, args.dst)?;
    let bpp = first_plane_bytes_per_pixel(validate_readable(args.src)?.format_class())?;
    let window = validate_dst_window(
        args.dst_window,
        args.dst.descriptor().width as usize,
        args.dst.descriptor().height as usize,
    )?;
    let execution = if args.interpolation == Interpolation::Nearest
        && args.border == BorderMode::Clamp
    {
        if let Some(execution) = execute_perspective_nearest_fixed_point_clamp_first_plane_window(
            args.src,
            args.dst,
            window,
            args.dst_to_src,
        )? {
            execution
        } else {
            execute_perspective_general_window(
                args.src,
                args.dst,
                window,
                args.dst_to_src,
                args.interpolation,
                args.border,
            )?
        }
    } else if args.interpolation == Interpolation::Linear && args.border == BorderMode::Clamp {
        if let Some(execution) = execute_perspective_linear_fixed_point_clamp_luma_window(
            args.src,
            args.dst,
            window,
            args.dst_to_src,
        )? {
            execution
        } else if let Some(execution) =
            execute_perspective_linear_fixed_point_clamp_packed_first_plane_window(
                args.src,
                args.dst,
                window,
                args.dst_to_src,
            )?
        {
            execution
        } else {
            execute_perspective_general_window(
                args.src,
                args.dst,
                window,
                args.dst_to_src,
                args.interpolation,
                args.border,
            )?
        }
    } else {
        execute_perspective_general_window(
            args.src,
            args.dst,
            window,
            args.dst_to_src,
            args.interpolation,
            args.border,
        )?
    };
    Ok(decorate_execution(
        execution,
        args.src,
        window_output_pixels(window),
        bpp,
    ))
}

fn execute_perspective_general_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::PerspectiveTransform,
    interpolation: Interpolation,
    border: BorderMode,
) -> EidosResult<WarpRowExecution> {
    execute_remap_rows_validated_window(src, dst, window, interpolation, border, |x, y| {
        transform
            .apply(PointF {
                x: x as f32,
                y: y as f32,
            })
            .unwrap_or(PointF {
                x: f32::NAN,
                y: f32::NAN,
            })
    })
}
