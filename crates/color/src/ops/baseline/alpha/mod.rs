pub(crate) use super::*;

pub(crate) struct AlphaRowsExecution {
    pub(crate) rows: Option<eidos_frame::row_execution::RowExecutionReport>,
    pub(crate) channels: PackedChannels,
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
            });
        }
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.descriptor().fourcc,
            });
        }
    };
    let width = frame.plane_shape(0)?.width;
    let rows = eidos_frame::row_execution::for_each_visible_row_mut(frame, 0, |_, row| {
        if premultiply {
            eidos_frame::alpha_premultiply_packed_row(channels, width, row);
        } else {
            eidos_frame::alpha_unpremultiply_packed_row(channels, width, row);
        }
        Ok(())
    })?;
    Ok(AlphaRowsExecution {
        rows: Some(rows),
        channels,
    })
}
