use crate::EidosResult;
use eidos_core::{EidosError, FrameLeaseCompat as _, MotionMask};
use eidos_frame::FrameFormatClass;

pub(crate) fn validate_motion_dst(dst: &MotionMask) -> EidosResult<()> {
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
