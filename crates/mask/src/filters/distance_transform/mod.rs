use super::baseline::*;
use crate::telemetry::{mask_run, pixel_count};
use eidos_frame::row_execution::ExecutionSummary;

impl DistanceTransform {
    pub fn new() -> Self {
        Self {
            scratch: Scratch::new(),
            signed_inverted: None,
            signed_inside: None,
            l2: L2Columns::default(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskDistanceTransform),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        DISTANCE_TRANSFORM_PATHS
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        let mut diagnostics = self.scratch.diagnostics();
        let bytes = self.l2.capacity_bytes();
        diagnostics.live_bytes = diagnostics.live_bytes.saturating_add(bytes);
        diagnostics.capacity_bytes = diagnostics.capacity_bytes.saturating_add(bytes);
        diagnostics.peak_capacity_bytes = diagnostics.peak_capacity_bytes.saturating_add(bytes);
        diagnostics
    }

    pub fn retained_temp_capacity_bytes(&self) -> usize {
        retained_mask_capacity_bytes(self.signed_inverted.as_ref())
            .saturating_add(retained_mask_capacity_bytes(self.signed_inside.as_ref()))
    }

    pub fn apply(&mut self, args: DistanceTransformArgs<'_>) -> EidosResult<()> {
        self.apply_metric(DistanceMetric::L1, args)
    }

    pub fn apply_metric(
        &mut self,
        metric: DistanceMetric,
        args: DistanceTransformArgs<'_>,
    ) -> EidosResult<()> {
        let descriptor = args.src.as_frame().descriptor();
        let (scratch, signed_inverted, signed_inside, l2) = (
            &mut self.scratch,
            &mut self.signed_inverted,
            &mut self.signed_inside,
            &mut self.l2,
        );
        self.metrics.measure_noted(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                let executor = match metric {
                    DistanceMetric::L1 => {
                        distance_transform_l1(args.src, args.dst, scratch)?;
                        ExecutionSummary::serial()
                    }
                    DistanceMetric::Chessboard => {
                        distance_transform_chessboard(args.src, args.dst, scratch)?;
                        ExecutionSummary::serial()
                    }
                    DistanceMetric::L2 => distance_transform_l2(args.src, args.dst, l2)?,
                    DistanceMetric::SignedL2Bias128 => {
                        signed_l2_bias128(args, signed_inverted, signed_inside, l2)?
                    }
                };
                let pixels = pixel_count(descriptor.width, descriptor.height);
                Ok(((), executor.on(distance_run(pixels))))
            },
        )
    }

    pub fn apply_signed_l2_bias128(&mut self, args: DistanceTransformArgs<'_>) -> EidosResult<()> {
        self.apply_metric(DistanceMetric::SignedL2Bias128, args)
    }

    pub fn label_policy(&self) -> DistanceLabelPolicy {
        DistanceLabelPolicy::NotProduced
    }
}

eidos_core::impl_cv_instrumented_op!(DistanceTransform, CvOperationId::MaskDistanceTransform);

const DISTANCE_TRANSFORM_PATHS: &[CvPathDeclaration] = &CvPathDeclaration::native_for(
    CvOperationId::MaskDistanceTransform,
    crate::MASK_FORMATS,
    1,
    1,
);

/// Every distance metric (and the watershed seed threshold built on the L2
/// transform) runs scalar two-pass / Felzenszwalb-Huttenlocher kernels
/// specialised for u8 masks. Only the constant-mask pre-check is vectorized.
pub(super) fn distance_run(pixels: u64) -> CvRun {
    mask_run(CvBackendKind::ScalarSpecialized, pixels, pixels)
}

fn signed_l2_bias128(
    args: DistanceTransformArgs<'_>,
    signed_inverted: &mut Option<MaskFrame>,
    signed_inside: &mut Option<MaskFrame>,
    l2: &mut L2Columns,
) -> EidosResult<ExecutionSummary> {
    validate_mask_dst(args.src)?;
    validate_mask_dst(args.dst)?;
    validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
    validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
    validate_writable(args.dst.as_frame_mut())?;

    ensure_reusable_mask_like(args.src, signed_inverted)?;
    ensure_reusable_mask_like(args.src, signed_inside)?;

    let inverted = signed_inverted
        .as_mut()
        .expect("signed distance inverted buffer");
    invert_binary_mask_into(args.src, inverted)?;

    let inside = signed_inside
        .as_mut()
        .expect("signed distance inside buffer");
    let mut executor = distance_transform_l2(args.src, inside, l2)?;

    executor.merge(distance_transform_l2(inverted, args.dst, l2)?);

    encode_signed_l2_bias128_with_outside_in_dst(args.src, inside, args.dst)?;
    Ok(executor)
}

impl Default for DistanceTransform {
    fn default() -> Self {
        Self::new()
    }
}

fn ensure_reusable_mask_like(src: &MaskFrame, slot: &mut Option<MaskFrame>) -> EidosResult<()> {
    // The slot holds an R8 mask of the source's resolution (as
    // `allocate_mask_like` makes it), so only the resolution can differ;
    // comparing the whole format reallocated it on every call for any
    // source that is not R8 with an unknown colour space.
    let needs_alloc = slot.as_ref().is_none_or(|mask| {
        mask.as_frame().format().resolution != src.as_frame().format().resolution
    });
    if needs_alloc {
        *slot = Some(allocate_mask_like(eidos_frame::AllocateMaskLike {
            src: src.as_frame().into(),
            timestamp: src.as_frame().timestamp_ns(),
            stride_alignment: None,
            plane_alignment: None,
        })?);
    }
    if let Some(mask) = slot.as_mut() {
        let mut entry = *mask.as_frame().entry();
        entry.timestamp_ns = src.as_frame().timestamp_ns();
        mask.as_frame_mut()
            .set_entry(entry)
            .map_err(|_| EidosError::FrameNotWritable {
                mutability: eidos_core::FrameMutability::ReadOnly,
            })?;
    }
    Ok(())
}

fn retained_mask_capacity_bytes(mask: Option<&MaskFrame>) -> usize {
    let Some(mask) = mask else {
        return 0;
    };
    let planes = mask.as_frame().planes();
    planes.first().map(|plane| plane.data().len()).unwrap_or(0)
}

fn invert_binary_mask_into(src: &MaskFrame, dst: &mut MaskFrame) -> EidosResult<()> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut dst| {
        let src = src_rows
            .row(y)
            .expect("signed distance source row should match destination row");
        for (out, &value) in dst.data().iter_mut().zip(src.data().iter()) {
            *out = if value == 0 { 255 } else { 0 };
        }
    });
    Ok(())
}

fn encode_signed_l2_bias128_with_outside_in_dst(
    src: &MaskFrame,
    inside: &MaskFrame,
    dst: &mut MaskFrame,
) -> EidosResult<()> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let inside_rows = inside.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut dst| {
        let src = src_rows
            .row(y)
            .expect("signed distance source row should match destination row");
        let inside = inside_rows
            .row(y)
            .expect("signed distance inside row should match destination row");
        for ((out, &mask), &inside_distance) in dst
            .data()
            .iter_mut()
            .zip(src.data().iter())
            .zip(inside.data().iter())
        {
            let outside_distance = *out;
            *out = if mask == 0 {
                128u8.saturating_sub(outside_distance.min(128))
            } else {
                128u8.saturating_add(inside_distance.min(127))
            };
        }
    });
    Ok(())
}
