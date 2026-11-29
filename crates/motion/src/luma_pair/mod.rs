//! Shared plumbing for operations that read a previous/current luma pair.

use crate::EidosResult;
use eidos_core::{CvPathKind, EidosError, FrameLease, FrameRef};
use eidos_frame::{LumaPolicy, LumaRows, LumaSourceKind, luma_source_ref};

/// Path a luma pair takes: native only when both sources expose a luma plane.
pub(crate) fn luma_pair_path(prev: LumaSourceKind, current: LumaSourceKind) -> CvPathKind {
    if matches!(
        (prev, current),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    ) {
        CvPathKind::Native
    } else {
        CvPathKind::DerivedLuma
    }
}

/// Validates a same-sized frame pair and returns its luma rows.
pub(crate) fn luma_pair_rows<'a>(
    prev: &'a FrameLease,
    current: &'a FrameLease,
    luma_policy: LumaPolicy,
    shape_mismatch: &'static str,
) -> EidosResult<(LumaRows<'a>, LumaRows<'a>)> {
    luma_pair_rows_ref(prev.into(), current.into(), luma_policy, shape_mismatch)
}

/// [`luma_pair_rows`] over borrowed frame views.
pub(crate) fn luma_pair_rows_ref<'a>(
    prev: FrameRef<'a>,
    current: FrameRef<'a>,
    luma_policy: LumaPolicy,
    shape_mismatch: &'static str,
) -> EidosResult<(LumaRows<'a>, LumaRows<'a>)> {
    let (src, dst) = (prev.descriptor(), current.descriptor());
    if src.width != dst.width || src.height != dst.height {
        return Err(EidosError::IncompatibleFrames {
            reason: "source and destination dimensions differ",
        });
    }
    let prev = luma_source_ref(prev, luma_policy)?;
    let current = luma_source_ref(current, luma_policy)?;
    let prev_rows = prev.rows()?;
    let current_rows = current.rows()?;
    if prev_rows.len() != current_rows.len() || prev_rows.width() != current_rows.width() {
        return Err(EidosError::IncompatibleFrames {
            reason: shape_mismatch,
        });
    }
    Ok((prev_rows, current_rows))
}

/// Declares every luma-pair source format an operation reads. Results are
/// luma-domain, so each path reports `R8` output; reads count both frames.
macro_rules! luma_pair_paths {
    ($name:ident, $operation:expr) => {
        pub(crate) const $name: &[eidos_core::CvPathDeclaration] = &[
            $crate::background::background_path(
                $operation,
                eidos_core::FourCc::R8,
                eidos_core::FourCc::R8,
                eidos_core::CvPathKind::Native,
                2,
            ),
            $crate::background::background_path(
                $operation,
                eidos_core::FourCc::GREY,
                eidos_core::FourCc::R8,
                eidos_core::CvPathKind::Native,
                2,
            ),
            $crate::background::background_path(
                $operation,
                eidos_core::FourCc::NV12,
                eidos_core::FourCc::R8,
                eidos_core::CvPathKind::Native,
                2,
            ),
            $crate::background::background_path(
                $operation,
                eidos_core::FourCc::YUYV,
                eidos_core::FourCc::R8,
                eidos_core::CvPathKind::DerivedLuma,
                4,
            ),
            $crate::background::background_path(
                $operation,
                eidos_core::FourCc::RG24,
                eidos_core::FourCc::R8,
                eidos_core::CvPathKind::DerivedLuma,
                6,
            ),
            $crate::background::background_path(
                $operation,
                eidos_core::FourCc::RGB3,
                eidos_core::FourCc::R8,
                eidos_core::CvPathKind::DerivedLuma,
                6,
            ),
            $crate::background::background_path(
                $operation,
                eidos_core::FourCc::BGR3,
                eidos_core::FourCc::R8,
                eidos_core::CvPathKind::DerivedLuma,
                6,
            ),
            $crate::background::background_path(
                $operation,
                eidos_core::FourCc::BG24,
                eidos_core::FourCc::R8,
                eidos_core::CvPathKind::DerivedLuma,
                6,
            ),
            $crate::background::background_path(
                $operation,
                eidos_core::FourCc::RGBA,
                eidos_core::FourCc::R8,
                eidos_core::CvPathKind::DerivedLuma,
                8,
            ),
            $crate::background::background_path(
                $operation,
                eidos_core::FourCc::BGRA,
                eidos_core::FourCc::R8,
                eidos_core::CvPathKind::DerivedLuma,
                8,
            ),
        ];
    };
}

pub(crate) use luma_pair_paths;
