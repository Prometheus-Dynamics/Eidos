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
    let bpp = channels.bytes_per_pixel();
    let (r_index, g_index, b_index, a_index) = alpha_offsets(channels);
    let table = if premultiply {
        alpha_premultiply_table()
    } else {
        alpha_unpremultiply_table()
    };
    let mut rows = frame.visible_rows_mut(0)?;
    rows.for_each_row_mut(|_, mut row| {
        for pixel in row.data().chunks_exact_mut(bpp).take(width) {
            let offset = pixel[a_index] as usize * 256;
            pixel[r_index] = table[offset + pixel[r_index] as usize];
            pixel[g_index] = table[offset + pixel[g_index] as usize];
            pixel[b_index] = table[offset + pixel[b_index] as usize];
        }
    });
    Ok(())
}

pub(crate) fn alpha_premultiply_table() -> &'static Box<[u8; 256 * 256]> {
    static TABLE: OnceLock<Box<[u8; 256 * 256]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0; 256 * 256]);
        for alpha in 0..256 {
            for value in 0..256 {
                table[alpha * 256 + value] = ((value as u16 * alpha as u16 + 127) / 255) as u8;
            }
        }
        table
    })
}

pub(crate) fn alpha_unpremultiply_table() -> &'static Box<[u8; 256 * 256]> {
    static TABLE: OnceLock<Box<[u8; 256 * 256]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0; 256 * 256]);
        for value in 0..256 {
            table[value] = value as u8;
        }
        for alpha in 1..256 {
            for value in 0..256 {
                table[alpha * 256 + value] =
                    ((value as u16 * 255 + alpha as u16 / 2) / alpha as u16).min(255) as u8;
            }
        }
        table
    })
}

pub(crate) fn alpha_offsets(channels: PackedChannels) -> (usize, usize, usize, usize) {
    match channels {
        PackedChannels::Rgba => (0, 1, 2, 3),
        PackedChannels::Bgra => (2, 1, 0, 3),
        PackedChannels::Rgb | PackedChannels::Bgr => unreachable!(),
    }
}
