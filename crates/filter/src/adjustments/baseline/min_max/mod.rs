pub(crate) use crate::EidosResult;
pub(crate) use eidos_core::EidosError;
pub(crate) use eidos_frame::{
    LumaPolicy, LumaRows, LumaSourceKind, luma_source, min_max_luma_rows, packed_luma,
};
pub(crate) use eidos_sampling::sample_luma;

pub(crate) fn min_max_luma(frame: &crate::LumaFrame) -> EidosResult<(u8, u8)> {
    let rows = luma_source(frame.as_frame(), LumaPolicy::PreferNative)?.rows()?;
    min_max_luma_rows(rows)
}
