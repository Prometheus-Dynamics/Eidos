pub(crate) use super::*;
pub(crate) fn stretch_luma(frame: &mut crate::LumaFrame, low: u8, high: u8) -> EidosResult<()> {
    let width = frame.as_frame().plane_shape(0)?.width;
    let low = low as i32;
    let range = (high as i32 - low).max(1);
    let mut rows = frame.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|_, mut row| {
        for value in row.data().iter_mut().take(width) {
            let scaled = ((*value as i32 - low) * 255 + range / 2) / range;
            *value = scaled.clamp(0, 255) as u8;
        }
    });
    Ok(())
}

pub(crate) fn build_equalize_table(histogram: &[u32; 256], table: &mut [u8; 256]) {
    let total: u32 = histogram.iter().sum();
    if total == 0 {
        table.fill(0);
        return;
    }
    let cdf_min = histogram
        .iter()
        .copied()
        .find(|count| *count != 0)
        .unwrap_or(0);
    if cdf_min == total {
        for (i, value) in table.iter_mut().enumerate() {
            *value = i as u8;
        }
        return;
    }
    let mut cdf = 0u32;
    for (i, count) in histogram.iter().enumerate() {
        cdf += *count;
        let value = ((cdf.saturating_sub(cdf_min)) as f32 / (total - cdf_min) as f32) * 255.0;
        table[i] = value.round().clamp(0.0, 255.0) as u8;
    }
}
