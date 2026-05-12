pub(crate) use super::*;
pub(crate) use crate::EidosResult;
pub(crate) use eidos_core::EidosError;
pub(crate) use eidos_frame::{LumaPolicy, LumaRows, LumaSourceKind, luma_source, packed_luma};
pub(crate) use eidos_sampling::sample_luma;

pub(crate) fn min_max_luma(frame: &crate::LumaFrame) -> EidosResult<(u8, u8)> {
    let width = frame.as_frame().plane_shape(0)?.width;
    let rows = frame.as_frame().visible_rows(0)?;
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for y in 0..rows.len() {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "min/max source row is outside frame data",
        })?;
        for value in row.data().iter().take(width) {
            min_value = min_value.min(*value);
            max_value = max_value.max(*value);
        }
    }
    Ok((min_value, max_value))
}
