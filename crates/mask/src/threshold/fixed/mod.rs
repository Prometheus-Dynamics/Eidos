use super::*;
use crate::telemetry::{
    LumaInput, find_luma_input, luma_input_bytes, luma_to_mask_paths, mask_bytes,
};
use crate::threshold::baseline::{threshold_luma_frame, threshold_luma_roi_rows};
use crate::threshold::output::{allocate_mask_from_spec, mask_storage_bytes};
#[allow(unused_imports)]
use eidos_core::prelude::*;
impl ThresholdLuma {
    pub fn new(config: ThresholdConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskThresholdLuma),
        }
    }

    pub fn config(&self) -> ThresholdConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        THRESHOLD_LUMA_PATHS
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let dst_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, dst_format, dimensions, None);
        let kernel = threshold_luma_kernel(descriptor.fourcc, dst_format)?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-mask::threshold_luma".to_owned(),
                reason: "selected threshold path is not native".to_owned(),
            });
        }
        let source = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if source_rows.len() != dst_shape.height || source_rows.width() != dst_shape.row_bytes {
            return Err(EidosError::IncompatibleFrames {
                reason: "threshold source luma shape and destination mask shape differ",
            });
        }
        self.metrics.select_path(path);
        let (result, backend) = crate::telemetry::tally_route(
            CvBackendKind::Scalar,
            crate::telemetry::pixel_count(descriptor.width, descriptor.height),
            || threshold_luma_frame(self.config.level, &source_rows, args.dst.as_frame_mut()),
        );
        self.metrics.select_backend(backend);
        if let Ok(execution) = &result {
            execution.record_into(&mut self.metrics);
        }
        if result.is_ok() {
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                luma_input_bytes(kernel.format, descriptor.width, descriptor.height),
                mask_bytes(descriptor.width, descriptor.height),
            );
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }

    pub fn apply_roi(&mut self, args: RoiThresholdArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let dst_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let roi_dimensions = Some(CvDimensions {
            width: args.roi.width,
            height: args.roi.height,
        });
        let timer = self
            .metrics
            .begin(descriptor.fourcc, dst_format, dimensions, roi_dimensions);
        let kernel = threshold_luma_kernel(descriptor.fourcc, dst_format)?;
        let path = kernel.path_kind;
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let roi = roi_view_ref(args.src, args.roi)?;
        let source_rows = roi.luma_rows(LumaPolicy::PreferNative)?;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-mask::threshold_luma".to_owned(),
                reason: "selected threshold path is not native".to_owned(),
            });
        }
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        self.metrics.select_path(path);
        let (result, backend) = crate::telemetry::tally_route(
            CvBackendKind::Scalar,
            crate::telemetry::pixel_count(descriptor.width, descriptor.height),
            || threshold_luma_roi_rows(self.config.level, source_rows, &mut dst_rows, args.roi),
        );
        self.metrics.select_backend(backend);
        if result.is_ok() {
            self.metrics
                .select_parallelism(eidos_core::CvParallelismKind::Serial, 1);
            let pixels = u64::from(args.roi.width) * u64::from(args.roi.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                luma_input_bytes(kernel.format, args.roi.width, args.roi.height),
                mask_bytes(args.roi.width, args.roi.height),
            );
        }
        self.metrics.finish(timer);
        result
    }

    pub fn allocate_dst(&self, src: &FrameLease, timestamp: u64) -> EidosResult<MaskFrame> {
        allocate_mask_from_spec(
            src.into(),
            MaskSpec {
                timestamp,
                ..MaskSpec::default()
            },
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        match args.output {
            MaskOutput::Borrowed(dst) => {
                self.apply(ThresholdArgs { src: args.src, dst })?;
                self.metrics.record_borrowed_output();
                Ok(MaskOutputResult::Borrowed(dst))
            }
            MaskOutput::Alloc(spec) => {
                let mut dst = allocate_mask_from_spec(args.src, spec)?;
                let output_bytes = mask_storage_bytes(&dst);
                self.apply(ThresholdArgs {
                    src: args.src,
                    dst: &mut dst,
                })?;
                self.metrics.record_allocated_output(output_bytes);
                Ok(MaskOutputResult::Allocated(dst))
            }
        }
    }

    pub fn apply_to_new(&mut self, src: &FrameLease, timestamp: u64) -> EidosResult<MaskFrame> {
        match self.apply_with_output(ThresholdOutputArgs {
            src: src.into(),
            output: MaskOutput::Alloc(MaskSpec {
                timestamp,
                ..MaskSpec::default()
            }),
        })? {
            MaskOutputResult::Allocated(mask) => Ok(mask),
            MaskOutputResult::Borrowed(_) => unreachable!("alloc output returned borrowed mask"),
        }
    }
}

eidos_core::impl_cv_instrumented_op!(ThresholdLuma, CvOperationId::MaskThresholdLuma);

const THRESHOLD_LUMA_PATHS: &[CvPathDeclaration] =
    &luma_to_mask_paths(CvOperationId::MaskThresholdLuma);

fn threshold_luma_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static LumaInput> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    find_luma_input(input_format).ok_or(EidosError::UnsupportedFormat {
        fourcc: input_format,
    })
}
