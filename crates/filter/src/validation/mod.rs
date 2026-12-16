use crate::{EdgeFrame, EidosResult, LumaFrame};
use eidos_core::EidosError;
use eidos_core::FrameLeaseCompat as _;
use eidos_frame::FrameFormatClass;

pub(crate) fn validate_luma_dst(dst: &LumaFrame) -> EidosResult<()> {
    let descriptor = dst.as_frame().descriptor();
    if matches!(
        FrameFormatClass::from_fourcc(descriptor.fourcc),
        FrameFormatClass::Luma8
    ) {
        Ok(())
    } else {
        Err(EidosError::InvalidRasterRole {
            role: dst.role(),
            fourcc: descriptor.fourcc,
        })
    }
}

pub(crate) fn validate_edge_dst(dst: &EdgeFrame) -> EidosResult<()> {
    let descriptor = dst.as_frame().descriptor();
    if matches!(
        FrameFormatClass::from_fourcc(descriptor.fourcc),
        FrameFormatClass::Luma8
    ) {
        Ok(())
    } else {
        Err(EidosError::InvalidRasterRole {
            role: dst.role(),
            fourcc: descriptor.fourcc,
        })
    }
}
