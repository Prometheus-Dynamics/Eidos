use super::*;

impl FrameFlipper {
    pub fn apply(&mut self, args: FlipArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.descriptor().fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        let result = flip_frame(args);
        finish_transform_metrics(&mut self.metrics, timer, result)
    }
}

fn flip_frame(args: FlipArgs<'_>) -> EidosResult<TransformExecution> {
    validate_compatible_format(args.src, args.dst)?;
    validate_no_alias_if_required(args.src, args.dst)?;
    let readable = validate_readable(args.src)?;
    validate_writable(args.dst)?;
    let src_width = args.src.descriptor().width as usize;
    let src_height = args.src.descriptor().height as usize;
    if args.dst.descriptor().width as usize != src_width
        || args.dst.descriptor().height as usize != src_height
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "flip destination dimensions must match source dimensions",
        });
    }
    let bpp =
        writable_transform_bytes_per_pixel(readable.format_class(), args.src.descriptor().fourcc)?;
    let visible_bytes = src_width.saturating_mul(src_height).saturating_mul(bpp);
    if !eidos_frame::row_execution::auto_prefers_rayon_with_hint(
        src_height,
        visible_bytes,
        eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound,
    ) {
        let backend = transfer_visible_rows_serial(
            args.src,
            args.dst,
            src_width,
            src_height,
            bpp,
            !matches!(args.axis, FlipAxis::Horizontal),
            !matches!(args.axis, FlipAxis::Vertical),
        )?;
        return Ok(TransformExecution::serial(
            (src_width as u64).saturating_mul(src_height as u64),
            bpp,
        )
        .with_backend(backend));
    }
    let src_rows = args.src.visible_rows(0)?;
    let (rows, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
                args.dst,
                0,
                eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound,
                |dy, dst_row| {
                    let sy = match args.axis {
                        FlipAxis::Vertical | FlipAxis::Both => src_height - 1 - dy,
                        FlipAxis::Horizontal => dy,
                    };
                    let src_row = src_rows.row(sy).ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "flip source row is outside frame data",
                    })?;
                    let row_len = src_width.saturating_mul(bpp);
                    if matches!(args.axis, FlipAxis::Vertical) {
                        if let (Some(src), Some(dst)) =
                            (src_row.data().get(..row_len), dst_row.get_mut(..row_len))
                        {
                            dst.copy_from_slice(src);
                            return Ok(());
                        }
                    } else if let (Some(src), Some(dst)) =
                        (src_row.data().get(..row_len), dst_row.get_mut(..row_len))
                    {
                        let backend = reverse_row(src, dst, bpp);
                        eidos_frame::backend_tally::note(backend, src_width);
                        return Ok(());
                    }
                    for dx in 0..src_width {
                        let sx = match args.axis {
                            FlipAxis::Horizontal | FlipAxis::Both => src_width - 1 - dx,
                            FlipAxis::Vertical => dx,
                        };
                        copy_pixel(src_row.data(), dst_row, sx, dx, bpp, "flip")?;
                    }
                    Ok(())
                },
            )
        });
    Ok(TransformExecution::from_row_report(
        rows?,
        (src_width as u64).saturating_mul(src_height as u64),
        bpp,
    )
    .with_backend(backend))
}
