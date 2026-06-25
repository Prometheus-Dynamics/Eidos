use crate::{ArucoQuads, detection_runtime::dedup_roi_quads_before_decode};

use crate::live_fastedge_runtime::PredecodeVariantSource;

pub(crate) fn prepare_predecode_variant_source_quads(
    source: PredecodeVariantSource,
    traced_quads: &ArucoQuads,
    dst: &mut ArucoQuads,
) {
    dst.items.clear();
    match source {
        PredecodeVariantSource::All => {}
        PredecodeVariantSource::Trace => {
            dst.items.extend(traced_quads.items.iter().copied());
            dedup_roi_quads_before_decode(dst);
        }
    }
}

pub(crate) fn prepare_supplemental_variant_source_quads(
    source: PredecodeVariantSource,
    traced_quads: &ArucoQuads,
    dst: &mut ArucoQuads,
) {
    match source {
        PredecodeVariantSource::All => {
            dst.items.clear();
            dst.items.extend(traced_quads.items.iter().copied());
        }
        _ => prepare_predecode_variant_source_quads(source, traced_quads, dst),
    }
}
