pub(crate) use super::*;

pub(crate) struct AlphaRowsExecution {
    pub(crate) rows: Option<eidos_frame::row_execution::RowExecutionReport>,
    pub(crate) channels: PackedChannels,
    /// The backend that wrote the rows.
    pub(crate) backend: CvBackendKind,
}

pub(crate) fn alpha_rows(
    frame: &mut eidos_core::FrameLease,
    premultiply: bool,
) -> EidosResult<AlphaRowsExecution> {
    let writable = validate_writable(frame)?;
    let channels = match writable.format_class() {
        FrameFormatClass::PackedColor(PackedChannels::Rgba | PackedChannels::Bgra) => {
            match writable.format_class() {
                FrameFormatClass::PackedColor(channels) => channels,
                _ => unreachable!(),
            }
        }
        FrameFormatClass::PackedColor(channels) => {
            return Ok(AlphaRowsExecution {
                rows: None,
                channels,
                backend: CvBackendKind::ScalarSpecialized,
            });
        }
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.descriptor().fourcc,
            });
        }
    };
    let width = frame.plane_shape(0)?.width;
    let (rows, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut(frame, 0, |_, row| {
                // Unpremultiplying divides by each pixel's alpha. The lane
                // layer has no division or table lookup, and a bitwise
                // quotient search measured slower than the scalar table on
                // every backend.
                let backend = if premultiply {
                    crate::rows::alpha_premultiply_row(width, row)
                } else {
                    eidos_frame::alpha_unpremultiply_packed_row(channels, width, row);
                    CvBackendKind::ScalarSpecialized
                };
                eidos_frame::backend_tally::note(backend, width);
                Ok(())
            })
        });
    Ok(AlphaRowsExecution {
        rows: Some(rows?),
        channels,
        backend,
    })
}
