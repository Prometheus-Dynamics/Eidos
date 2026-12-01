use super::*;
use crate::blur::luma_source_path;
use crate::edges::baseline::{
    gradient_kernel, gradient_output_direct_native_rows_parallel, gradient_output_rows,
    gradient_output_rows_clamp_direct,
};
use eidos_core::CvRun;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::derived_luma::DerivedLumaPlane;
use eidos_frame::row_execution::ExecutionSummary;

edge_filter_paths!(
    GRADIENT_OUTPUT_PATHS,
    gradient_output_path,
    CvOperationId::FilterGradientOutput
);

impl GradientOutput {
    pub fn new(config: EdgeConfig) -> Self {
        Self {
            config,
            orientation_values: Vec::new(),
            luma_scratch: Vec::new(),
            derived_luma: eidos_frame::derived_luma::DerivedLumaPlane::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterGradientOutput),
        }
    }

    pub fn config(&self) -> EdgeConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.orientation_values
            .capacity()
            .saturating_add(self.luma_scratch.capacity())
            .saturating_add(self.derived_luma.capacity_bytes())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: GradientOutputArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.magnitude.as_frame().descriptor().fourcc;
        let Self {
            config,
            orientation_values,
            luma_scratch,
            derived_luma,
            metrics,
        } = self;
        let config = *config;
        metrics.measure(
            descriptor.fourcc,
            output_format,
            CvDimensions::from(&descriptor),
            || {
                let with_orientation = args.orientation.is_some();
                let (path, backend, executor) =
                    gradient_output(config, args, orientation_values, luma_scratch, derived_luma)?;
                let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
                let outputs = if with_orientation { 2 } else { 1 };
                let run = executor
                    .on(CvRun::new(path, backend))
                    .with_pixels(pixels, pixels * outputs)
                    .with_io_bytes(
                        luma_filter_input_bytes(
                            descriptor.fourcc,
                            descriptor.width,
                            descriptor.height,
                        ),
                        luma_filter_output_bytes(descriptor.width, descriptor.height) * outputs,
                    );
                Ok(((), run))
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(
    GradientOutput,
    CvOperationId::FilterGradientOutput,
    paths = GRADIENT_OUTPUT_PATHS
);

/// Runs the gradient and returns its path, the backend of the magnitude
/// kernel and the executor. Only the direct clamp route with orientation
/// uses the vectorized frame magnitude row and the row executor; every other
/// route is serial scalar.
fn gradient_output(
    config: EdgeConfig,
    args: GradientOutputArgs<'_>,
    orientation_values: &mut Vec<u8>,
    luma_scratch: &mut Vec<u8>,
    derived_luma: &mut DerivedLumaPlane,
) -> EidosResult<(CvPathKind, CvBackendKind, ExecutionSummary)> {
    validate_same_dimensions_ref(args.src, args.magnitude.as_frame())?;
    validate_edge_dst(args.magnitude)?;
    validate_no_alias_if_required_ref(args.src, args.magnitude.as_frame())?;
    validate_writable(args.magnitude.as_frame_mut())?;
    if let Some(orientation) = args.orientation.as_ref() {
        validate_same_dimensions_ref(args.src, orientation.as_frame())?;
        validate_luma_dst(orientation)?;
        validate_no_alias_if_required_ref(args.src, orientation.as_frame())?;
        validate_no_alias_if_required(args.magnitude.as_frame(), orientation.as_frame())?;
    }

    let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
    let src_rows = src.rows()?;
    let path = luma_source_path(src_rows.kind());
    let mut executor = ExecutionSummary::serial();
    let backend = match args.orientation {
        Some(orientation) => {
            validate_writable(orientation.as_frame_mut())?;
            if let Some(plan) = gradient_kernel(config.kernel)
                && config.border == BorderMode::Clamp
            {
                // Under Rayon, derived luma is decoded once so the native
                // rows run in parallel. Not gated: with the decode the CM5
                // ran 1080p packed and YUYV gradients 2x faster than serial.
                executor = derived_luma.decode(
                    &src_rows,
                    eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
                )?;
                let src_rows = derived_luma.rows_or(src_rows)?;
                match gradient_output_direct_native_rows_parallel(
                    &src_rows,
                    plan,
                    args.magnitude,
                    orientation,
                )? {
                    Some((report, backend)) => {
                        executor.merge(report);
                        Ok(backend)
                    }
                    None => gradient_output_rows_clamp_direct(
                        config,
                        &src_rows,
                        args.magnitude,
                        orientation,
                        luma_scratch,
                    ),
                }
            } else {
                let mut magnitude_rows = args.magnitude.as_frame_mut().visible_rows_mut(0)?;
                if src_rows.len() != magnitude_rows.len()
                    || src_rows.width() != magnitude_rows.row_bytes()
                {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "gradient source luma shape and magnitude shape differ",
                    });
                }
                let mut orientation_rows = orientation.as_frame_mut().visible_rows_mut(0)?;
                if src_rows.len() != orientation_rows.len()
                    || src_rows.width() != orientation_rows.row_bytes()
                {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "gradient source luma shape and orientation shape differ",
                    });
                }
                gradient_output_rows(
                    config,
                    &src_rows,
                    &mut magnitude_rows,
                    Some(&mut orientation_rows),
                    orientation_values,
                )
                .map(|()| CvBackendKind::ScalarSpecialized)
            }
        }
        None => {
            let mut magnitude_rows = args.magnitude.as_frame_mut().visible_rows_mut(0)?;
            if src_rows.len() != magnitude_rows.len()
                || src_rows.width() != magnitude_rows.row_bytes()
            {
                return Err(EidosError::IncompatibleFrames {
                    reason: "gradient source luma shape and magnitude shape differ",
                });
            }
            gradient_output_rows(
                config,
                &src_rows,
                &mut magnitude_rows,
                None,
                orientation_values,
            )
            .map(|()| CvBackendKind::ScalarSpecialized)
        }
    }?;
    Ok((path, backend, executor))
}
