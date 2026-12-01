use super::*;
pub(crate) fn run_resize_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    interpolation: Interpolation,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let dst_size = BenchFrameSize {
        width: size.width.saturating_div(2).max(1),
        height: size.height.saturating_div(2).max(1),
    };
    let mut dst = build_frame(dst_size, row.output_format)?;
    let mut op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    crate::case::counted(|| -> Result<(), EidosError> {
        for _ in 0..iterations {
            op.apply(ResizeArgs {
                src: (&src).into(),
                dst: &mut dst,
                interpolation,
            })?;
            checksum = checksum.saturating_add(dst.descriptor().width as u64);
        }
        Ok(())
    })?;
    finish_report(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        op.metrics(),
    )
}

/// A mild keystone, so perspective rows take the general per-pixel divide.
const BENCH_KEYSTONE: PerspectiveTransform = PerspectiveTransform {
    m: [
        [1.0, 0.02, 0.5],
        [0.01, 1.0, 0.5],
        [0.000_02, 0.000_01, 1.0],
    ],
};

pub(crate) fn run_geometry_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_frame(size, row.output_format)?;
    let map = RemapGrid::from_affine(size.width, size.height, AffineTransform::IDENTITY)?;
    let linear_map = RemapGrid::from_affine(
        size.width,
        size.height,
        AffineTransform::translation(0.5, 0.5),
    )?;
    let general_map = general_nearest_remap_grid(size)?;
    let fixed_linear_map = fixed_half_pixel_remap_grid(size)?;
    let fixed_linear_plan = PreparedRemapPlan::from_fixed_point_grid(fixed_linear_map);
    let compact_fixed_linear_map = compact_fixed_half_pixel_remap_grid(size)?;
    let compact_fixed_linear_plan =
        PreparedRemapPlan::from_compact_fixed_point_grid(compact_fixed_linear_map);
    let translation_plan = PreparedRemapPlan::from_translation(size.width, size.height, 1.0, 1.0);
    let rect = RectI {
        x: 0,
        y: 0,
        width: size.width,
        height: size.height,
    };
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    let mut retained_buffer_bytes = 0usize;
    let operation_metrics;

    match row.operation {
        "rotate" => {
            let mut op = FrameRotator::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(RotateArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        rotation: Rotation::Rotate180,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "flip" => {
            let mut op = FrameFlipper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FlipArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        axis: FlipAxis::Horizontal,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "crop" => {
            let mut op = FrameCropper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(CropArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        rect,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "remap" => {
            let mut op = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(RemapArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        map: &map.points,
                        interpolation: Interpolation::Nearest,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            retained_buffer_bytes = map.storage_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "remap_linear" => {
            let mut op = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(RemapArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        map: &linear_map.points,
                        interpolation: Interpolation::Linear,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            retained_buffer_bytes = linear_map.storage_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "remap_general_nearest" => {
            let mut op = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(RemapArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        map: &general_map.points,
                        interpolation: Interpolation::Nearest,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            retained_buffer_bytes = general_map.storage_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "remap_prepared_translation_nearest" => {
            let mut op = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply_prepared(PreparedRemapArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        plan: &translation_plan,
                        interpolation: Interpolation::Nearest,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            retained_buffer_bytes = translation_plan.storage_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "remap_prepared_fixed_point_linear" => {
            let mut op = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply_prepared(PreparedRemapArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        plan: &fixed_linear_plan,
                        interpolation: Interpolation::Linear,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            retained_buffer_bytes = fixed_linear_plan.storage_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "remap_prepared_compact_fixed_point_linear" => {
            let mut op = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply_prepared(PreparedRemapArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        plan: &compact_fixed_linear_plan,
                        interpolation: Interpolation::Linear,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            retained_buffer_bytes = compact_fixed_linear_plan.storage_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "warp_affine_identity_copy" => {
            let mut op = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.warp_affine(WarpAffineArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        dst_to_src: AffineTransform::IDENTITY,
                        interpolation: Interpolation::Nearest,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "warp_affine_translation_nearest" => {
            let mut op = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.warp_affine(WarpAffineArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        dst_to_src: AffineTransform::translation(1.0, 1.0),
                        interpolation: Interpolation::Nearest,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "warp_affine_linear" => {
            let mut op = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.warp_affine(WarpAffineArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        dst_to_src: AffineTransform::translation(0.5, 0.5),
                        interpolation: Interpolation::Linear,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "warp_affine_cubic" => {
            let mut op = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.warp_affine(WarpAffineArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        dst_to_src: AffineTransform::translation(0.5, 0.5),
                        interpolation: Interpolation::Cubic,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "remap_cubic" => {
            let mut op = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(RemapArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        map: &linear_map.points,
                        interpolation: Interpolation::Cubic,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            retained_buffer_bytes = linear_map.storage_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "warp_affine_lanczos3" => {
            let mut op = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.warp_affine(WarpAffineArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        dst_to_src: AffineTransform::translation(0.5, 0.5),
                        interpolation: Interpolation::Lanczos3,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "remap_lanczos3" => {
            let mut op = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(RemapArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        map: &linear_map.points,
                        interpolation: Interpolation::Lanczos3,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            retained_buffer_bytes = linear_map.storage_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "warp_perspective_linear" => {
            let mut op = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.warp_perspective(WarpPerspectiveArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        dst_to_src: BENCH_KEYSTONE,
                        interpolation: Interpolation::Linear,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "warp_perspective_cubic" => {
            let mut op = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.warp_perspective(WarpPerspectiveArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        dst_to_src: BENCH_KEYSTONE,
                        interpolation: Interpolation::Cubic,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "warp_perspective_lanczos3" => {
            let mut op = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.warp_perspective(WarpPerspectiveArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        dst_to_src: BENCH_KEYSTONE,
                        interpolation: Interpolation::Lanczos3,
                        border: BorderMode::Clamp,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!(
                    "geometry operation `{}` has no benchmark runner",
                    row.operation
                ),
            });
        }
    }

    finish_report_with_optional_metrics_and_memory(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        operation_metrics,
        0,
        retained_buffer_bytes,
    )
}

fn general_nearest_remap_grid(size: BenchFrameSize) -> Result<RemapGrid, EidosError> {
    let point_count = (size.width as usize)
        .checked_mul(size.height as usize)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "general remap grid dimensions overflowed",
        })?;
    let mut points = Vec::with_capacity(point_count);
    let width = size.width as f32;
    let height = size.height as f32;
    for y in 0..size.height {
        for x in 0..size.width {
            let x_wave = ((y % 17) as f32 - 8.0) * 0.125;
            let y_wave = ((x % 13) as f32 - 6.0) * 0.125;
            points.push(PointF {
                x: (x as f32 + x_wave).clamp(0.0, width - 1.0),
                y: (y as f32 + y_wave).clamp(0.0, height - 1.0),
            });
        }
    }
    RemapGrid::new(size.width, size.height, points)
}

fn fixed_half_pixel_remap_grid(size: BenchFrameSize) -> Result<FixedPointRemapGrid, EidosError> {
    let point_count = (size.width as usize)
        .checked_mul(size.height as usize)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point remap grid dimensions overflowed",
        })?;
    let scale_bits = 8u8;
    let scale = 1i32 << scale_bits;
    let half = scale / 2;
    let mut points = Vec::with_capacity(point_count);
    for y in 0..size.height as i32 {
        for x in 0..size.width as i32 {
            points.push((
                x.saturating_mul(scale).saturating_add(half),
                y.saturating_mul(scale).saturating_add(half),
            ));
        }
    }
    FixedPointRemapGrid::new(size.width, size.height, scale_bits, points)
}

fn compact_fixed_half_pixel_remap_grid(
    size: BenchFrameSize,
) -> Result<CompactFixedPointRemapGrid, EidosError> {
    let point_count = (size.width as usize)
        .checked_mul(size.height as usize)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "compact fixed-point remap grid dimensions overflowed",
        })?;
    let scale_bits = 4u8;
    let scale = 1i32 << scale_bits;
    let half = scale / 2;
    let mut points = Vec::with_capacity(point_count);
    for y in 0..size.height as i32 {
        for x in 0..size.width as i32 {
            let fixed_x = x.saturating_mul(scale).saturating_add(half);
            let fixed_y = y.saturating_mul(scale).saturating_add(half);
            if fixed_x > i16::MAX as i32 || fixed_y > i16::MAX as i32 {
                return Err(EidosError::IncompatibleFrames {
                    reason: "compact fixed-point remap grid exceeds i16 coordinate range",
                });
            }
            points.push((fixed_x as i16, fixed_y as i16));
        }
    }
    CompactFixedPointRemapGrid::new(size.width, size.height, scale_bits, points)
}
