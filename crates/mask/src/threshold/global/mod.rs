use super::*;
use crate::threshold::baseline::{
    GlobalThresholdLumaLocation, build_global_threshold_histogram, otsu_level, threshold_luma_rows,
    threshold_materialized_luma_rows, triangle_level,
};
use crate::threshold::output::allocate_mask_from_spec;

#[inline]
fn apply_histogram_threshold(
    histogram: &mut [u32; 256],
    args: OtsuThresholdArgs<'_>,
    level_for_histogram: fn(&[u32; 256]) -> u8,
    incompatible_shape_reason: &'static str,
) -> EidosResult<u8> {
    let source = luma_source(args.src, LumaPolicy::PreferNative)?;
    validate_same_dimensions(args.src, args.dst.as_frame())?;
    validate_mask_dst(args.dst)?;
    validate_no_alias_if_required(args.src, args.dst.as_frame())?;
    validate_writable(args.dst.as_frame_mut())?;

    let source_rows = source.rows()?;
    let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
    if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: incompatible_shape_reason,
        });
    }
    let luma_location = build_global_threshold_histogram(source_rows, &mut dst_rows, histogram)?;
    let level = level_for_histogram(histogram);
    match luma_location {
        GlobalThresholdLumaLocation::Source => {
            threshold_luma_rows(level, source_rows, &mut dst_rows)?;
        }
        GlobalThresholdLumaLocation::Destination => {
            threshold_materialized_luma_rows(level, &mut dst_rows);
        }
    }
    Ok(level)
}

pub struct OtsuThreshold {
    histogram: [u32; 256],
}

impl OtsuThreshold {
    pub fn new() -> Self {
        Self {
            histogram: [0; 256],
        }
    }

    pub fn histogram(&self) -> &[u32; 256] {
        &self.histogram
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        std::mem::size_of_val(&self.histogram)
    }

    pub fn apply(&mut self, args: OtsuThresholdArgs<'_>) -> EidosResult<u8> {
        apply_histogram_threshold(
            &mut self.histogram,
            args,
            otsu_level,
            "Otsu source luma shape and destination mask shape differ",
        )
    }

    pub fn apply_to_new(
        &mut self,
        src: &FrameLease,
        timestamp: u64,
    ) -> EidosResult<(MaskFrame, u8)> {
        let mut dst = allocate_mask_from_spec(
            src,
            MaskSpec {
                timestamp,
                ..MaskSpec::default()
            },
        )?;
        let level = self.apply(OtsuThresholdArgs { src, dst: &mut dst })?;
        Ok((dst, level))
    }
}

impl Default for OtsuThreshold {
    fn default() -> Self {
        Self::new()
    }
}

impl TriangleThreshold {
    pub fn new() -> Self {
        Self {
            histogram: [0; 256],
        }
    }

    pub fn histogram(&self) -> &[u32; 256] {
        &self.histogram
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        std::mem::size_of_val(&self.histogram)
    }

    pub fn apply(&mut self, args: OtsuThresholdArgs<'_>) -> EidosResult<u8> {
        apply_histogram_threshold(
            &mut self.histogram,
            args,
            triangle_level,
            "Triangle source luma shape and destination mask shape differ",
        )
    }
}

impl Default for TriangleThreshold {
    fn default() -> Self {
        Self::new()
    }
}
