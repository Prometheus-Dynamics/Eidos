use super::*;
pub(crate) fn run_nearest_resize_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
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
    for _ in 0..iterations {
        op.apply(ResizeArgs {
            src: &src,
            dst: &mut dst,
            interpolation: Interpolation::Nearest,
        })?;
        checksum = checksum.saturating_add(dst.descriptor().width as u64);
    }
    finish_report(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        op.metrics(),
    )
}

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
    let rect = RectI {
        x: 0,
        y: 0,
        width: size.width,
        height: size.height,
    };
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;

    match row.operation {
        "rotate" => {
            let mut op = FrameRotator::new();
            for _ in 0..iterations {
                op.apply(RotateArgs {
                    src: &src,
                    dst: &mut dst,
                    rotation: Rotation::Rotate180,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "flip" => {
            let mut op = FrameFlipper::new();
            for _ in 0..iterations {
                op.apply(FlipArgs {
                    src: &src,
                    dst: &mut dst,
                    axis: FlipAxis::Horizontal,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "crop" => {
            let mut op = FrameCropper::new();
            for _ in 0..iterations {
                op.apply(CropArgs {
                    src: &src,
                    dst: &mut dst,
                    rect,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "remap" => {
            let mut op = Remapper::new();
            for _ in 0..iterations {
                op.apply(RemapArgs {
                    src: &src,
                    dst: &mut dst,
                    map: &map.points,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "remap_linear" => {
            let mut op = Remapper::new();
            for _ in 0..iterations {
                op.apply(RemapArgs {
                    src: &src,
                    dst: &mut dst,
                    map: &linear_map.points,
                    interpolation: Interpolation::Linear,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "warp_affine_identity_copy" => {
            let mut op = FrameWarper::new();
            for _ in 0..iterations {
                op.warp_affine(WarpAffineArgs {
                    src: &src,
                    dst: &mut dst,
                    dst_to_src: AffineTransform::IDENTITY,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "warp_affine_translation_nearest" => {
            let mut op = FrameWarper::new();
            for _ in 0..iterations {
                op.warp_affine(WarpAffineArgs {
                    src: &src,
                    dst: &mut dst,
                    dst_to_src: AffineTransform::translation(1.0, 1.0),
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "warp_affine_linear" => {
            let mut op = FrameWarper::new();
            for _ in 0..iterations {
                op.warp_affine(WarpAffineArgs {
                    src: &src,
                    dst: &mut dst,
                    dst_to_src: AffineTransform::translation(0.5, 0.5),
                    interpolation: Interpolation::Linear,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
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

    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}
