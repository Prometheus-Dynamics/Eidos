pub(crate) use super::*;
use crate::lanes::PairRow;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) fn difference_rows(
    config: FrameDifferenceConfig,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    cleanup_scratch: &mut Vec<u8>,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let width = prev.width();
    let height = prev.len();
    let execution = luma_pair_rows(
        PairRow::Exceeds(config.mode, config.threshold),
        prev,
        current,
        dst,
        "motion difference source luma and destination mask shapes differ",
    )?;
    if let Some(cleanup_config) = config.cleanup {
        let rows = dst.visible_rows(0)?;
        // The unmasked copy of the mask, kept by the caller between frames.
        let cleanup = cleanup_scratch;
        cleanup.clear();
        cleanup.reserve(width.saturating_mul(height));
        for y in 0..height {
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "motion cleanup source row is outside frame data",
            })?;
            cleanup.extend_from_slice(&row.data()[..width]);
        }
        drop(rows);
        // The scalar cleanup rewrites every mask pixel; on a tie with the
        // difference pass the tally reports the scalar kind.
        eidos_frame::backend_tally::note(
            eidos_core::CvBackendKind::ScalarSpecialized,
            width.saturating_mul(height),
        );
        return cleanup_motion_rows(cleanup_config, width, height, cleanup.as_slice(), dst)
            .map(eidos_frame::row_execution::ExecutionSummary::from_rows);
    }
    Ok(execution)
}
