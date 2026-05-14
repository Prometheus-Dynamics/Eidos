pub(crate) use super::*;
pub(crate) fn alpha_rows(frame: &mut eidos_core::FrameLease, premultiply: bool) -> EidosResult<()> {
    let writable = validate_writable(frame)?;
    let channels = match writable.format_class() {
        FrameFormatClass::PackedColor(PackedChannels::Rgba | PackedChannels::Bgra) => {
            match writable.format_class() {
                FrameFormatClass::PackedColor(channels) => channels,
                _ => unreachable!(),
            }
        }
        FrameFormatClass::PackedColor(_) => return Ok(()),
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.descriptor().fourcc,
            });
        }
    };
    let width = frame.plane_shape(0)?.width;
    if premultiply {
        let mut rows = frame.visible_rows_mut(0)?;
        rows.for_each_row_mut(|_, mut row| {
            eidos_frame::alpha_premultiply_packed_row(channels, width, row.data());
        });
        return Ok(());
    }
    let mut rows = frame.visible_rows_mut(0)?;
    rows.for_each_row_mut(|_, mut row| {
        eidos_frame::alpha_unpremultiply_packed_row(channels, width, row.data());
    });
    Ok(())
}
