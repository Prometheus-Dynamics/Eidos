use super::*;

impl FrameCropper {
    pub fn apply(&mut self, args: CropArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.descriptor().fourcc,
            CvDimensions::from(&descriptor),
            Some(CvDimensions {
                width: args.rect.width,
                height: args.rect.height,
            }),
        );
        self.metrics.select_path(CvPathKind::Native);
        self.metrics
            .select_backend(eidos_core::CvBackendKind::ScalarSpecialized);
        finish_transform_metrics(&mut self.metrics, timer, || crop_frame(args))
    }
}

fn crop_frame(args: CropArgs<'_>) -> EidosResult<TransformExecution> {
    let source_descriptor = args.src.descriptor();
    let destination_descriptor = args.dst.descriptor();
    validate_compatible_format(args.src, args.dst)?;
    let mut copy =
        eidos_frame::row_execution::validate_visible_plane_copy_pair(args.src, args.dst)?;
    let bounds = RectI {
        x: 0,
        y: 0,
        width: source_descriptor.width,
        height: source_descriptor.height,
    };
    let rect = args.rect.clipped_to(bounds);
    if rect.width != destination_descriptor.width || rect.height != destination_descriptor.height {
        return Err(EidosError::IncompatibleFrames {
            reason: "crop destination dimensions must match clipped crop rectangle",
        });
    }
    let bpp = first_plane_bytes_per_pixel(copy.source_format_class())?;
    let dst_width = destination_descriptor.width as usize;
    let dst_height = destination_descriptor.height as usize;
    let source_x_bytes =
        (rect.x as usize)
            .checked_mul(bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "crop source byte offset overflowed",
            })?;
    let row_bytes = dst_width.saturating_mul(bpp);
    let rows = if crate::helpers::rayon_pays(
        dst_height,
        row_bytes.saturating_mul(dst_height),
        crate::helpers::RowWork::Copy,
    ) {
        let src_rows = args.src.visible_rows(0)?;
        let source_y = rect.y as usize;
        crate::helpers::for_each_row(args.dst, true, |y, dst_row| {
            let src_row = src_rows
                .row(source_y + y)
                .and_then(|row| row.data().get(source_x_bytes..source_x_bytes + row_bytes))
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "crop source row is outside frame data",
                })?;
            dst_row.copy_from_slice(src_row);
            Ok(())
        })?
    } else {
        copy.copy_window_with_policy(
            0,
            source_x_bytes,
            rect.y as usize,
            eidos_frame::row_execution::RowExecutionPolicy::Serial,
        )?
        .into()
    };
    Ok(TransformExecution::from_row_report(
        rows,
        (dst_width as u64).saturating_mul(dst_height as u64),
        bpp,
    ))
}
