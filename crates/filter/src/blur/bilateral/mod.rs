use super::*;
use crate::blur::baseline::{
    BilateralStageTimings, bilateral_rows, try_bilateral_rows_parallel, validate_positive_sigma,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::time::Instant;
impl BilateralFilter {
    pub fn new(config: BilateralConfig) -> Self {
        Self {
            config,
            spatial_weights: Vec::new(),
            range_weights: Vec::new(),
            fixed_weights: Vec::new(),
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
            derived_pool: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            color_taps: Vec::new(),
            color_range_weights: Vec::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterBilateral),
        }
    }

    pub fn config(&self) -> BilateralConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.spatial_weights
            .capacity()
            .saturating_add(self.range_weights.capacity())
            .saturating_mul(core::mem::size_of::<f32>())
            .saturating_add(
                self.fixed_weights
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u32>()),
            )
            .saturating_add(self.luma_ring.capacity())
            .saturating_add(
                self.luma_tags
                    .capacity()
                    .saturating_mul(core::mem::size_of::<usize>()),
            )
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        BILATERAL_PATHS
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        validate_positive_sigma(self.config.spatial_sigma, "bilateral spatial sigma")?;
        validate_positive_sigma(self.config.range_sigma, "bilateral range sigma")?;

        let kernel = bilateral_kernel(descriptor.fourcc, output_format)?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::bilateral".to_owned(),
                reason: "selected bilateral path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);

        let luma_start = Instant::now();
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if src_rows.len() != dst_shape.height || src_rows.width() != dst_shape.row_bytes {
            return Err(EidosError::IncompatibleFrames {
                reason: "bilateral source luma shape and destination luma shape differ",
            });
        }
        let mut stage_timings = BilateralStageTimings::new(self.metrics_level().records_detailed());
        // Radius-1 clamp rows note the backend of every pixel they write;
        // the general float route writes every pixel with its label, which is
        // noted for it.
        let ((result, execution, transient_scratch_per_worker), backend) =
            crate::backend::tally_route(
                bilateral_backend(self.config),
                u64::from(descriptor.width) * u64::from(descriptor.height),
                || {
                    let parallel = try_bilateral_rows_parallel(
                        self.config,
                        src_rows,
                        args.dst.as_frame_mut(),
                        &mut self.spatial_weights,
                        &mut self.range_weights,
                        &mut self.fixed_weights,
                        &mut stage_timings,
                        &self.derived_pool,
                    );
                    match parallel {
                        Ok(Some(execution)) => (
                            Ok(()),
                            Some(execution.report),
                            execution.transient_scratch_per_worker,
                        ),
                        Ok(None) => {
                            let result = args
                                .dst
                                .as_frame_mut()
                                .visible_rows_mut(0)
                                .map_err(EidosError::from)
                                .and_then(|mut dst_rows| {
                                    bilateral_rows(
                                        self.config,
                                        src_rows,
                                        &mut dst_rows,
                                        &mut self.spatial_weights,
                                        &mut self.range_weights,
                                        &mut self.fixed_weights,
                                        &mut self.luma_ring,
                                        &mut self.luma_tags,
                                        &mut stage_timings,
                                    )
                                });
                            (result, None, 0)
                        }
                        Err(err) => (Err(err), None, 0),
                    }
                },
            );
        self.metrics
            .record_stage_timing(2, stage_timings.weight_prep_ns);
        self.metrics
            .record_stage_timing(3, stage_timings.neighborhood_load_ns);
        self.metrics
            .record_stage_timing(4, stage_timings.accumulation_ns);
        if result.is_ok() {
            self.metrics.select_backend(backend);
            self.metrics.select_parallelism(
                if execution.is_some_and(|report| report.used_rayon()) {
                    CvParallelismKind::Rayon
                } else {
                    CvParallelismKind::Serial
                },
                execution.map_or(1, |report| report.worker_threads()),
            );
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                luma_filter_input_bytes(kernel.input_format, descriptor.width, descriptor.height),
                luma_filter_output_bytes(descriptor.width, descriptor.height),
            );
            let transient_scratch = transient_scratch_per_worker
                .saturating_mul(execution.map_or(1, |report| report.worker_threads()));
            self.metrics.record_scratch_high_water(
                self.scratch_capacity_bytes()
                    .saturating_add(transient_scratch),
            );
        }
        self.metrics.finish(timer);
        result
    }
}

/// Label when no row noted its backend: the general float route.
fn bilateral_backend(config: BilateralConfig) -> CvBackendKind {
    if config.radius == 1 && config.border == BorderMode::Clamp {
        CvBackendKind::ScalarSpecialized
    } else {
        CvBackendKind::Scalar
    }
}

eidos_core::impl_cv_instrumented_op!(BilateralFilter, CvOperationId::FilterBilateral);

macro_rules! bilateral_kernels {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const BILATERAL_KERNELS: &[LumaFilterKernel] = &[
            $(
                LumaFilterKernel {
                    input_format: $input,
                    path_kind: $path,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const BILATERAL_PATHS: &[CvPathDeclaration] = &[
            $(
                luma_filter_path(CvOperationId::FilterBilateral, $input, FourCc::R8, $path, $reads),
                luma_filter_path(CvOperationId::FilterBilateral, $input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

bilateral_kernels! {
    (FourCc::R8, CvPathKind::Native, 1),
    (FourCc::GREY, CvPathKind::Native, 1),
    (FourCc::NV12, CvPathKind::Native, 1),
    (FourCc::YUYV, CvPathKind::DerivedLuma, 2),
    (FourCc::RG24, CvPathKind::DerivedLuma, 3),
    (FourCc::RGB3, CvPathKind::DerivedLuma, 3),
    (FourCc::BGR3, CvPathKind::DerivedLuma, 3),
    (FourCc::BG24, CvPathKind::DerivedLuma, 3),
    (FourCc::RGBA, CvPathKind::DerivedLuma, 4),
    (FourCc::BGRA, CvPathKind::DerivedLuma, 4),
}

fn bilateral_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static LumaFilterKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    BILATERAL_KERNELS
        .iter()
        .find(|kernel| kernel.input_format == eidos_frame::luma_layout_twin(input_format))
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}
