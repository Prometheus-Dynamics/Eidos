use super::*;
use crate::blur::baseline::{
    GaussianStageTimings, gaussian_blur_rows, try_gaussian_blur_rows_3x3_parallel,
    try_gaussian_ring_parallel,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::time::Instant;
impl GaussianBlur {
    pub fn new(config: BlurConfig) -> Self {
        Self {
            config,
            vertical_sums: Vec::new(),
            horizontal_sums: Vec::new(),
            horizontal_sums_u16: Vec::new(),
            horizontal_sums_i16: Vec::new(),
            horizontal_tags: Vec::new(),
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
            kernel: Vec::new(),
            exact: Default::default(),
            derived_luma: eidos_frame::derived_luma::DerivedLumaPlane::new(),
            band_pool: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            ring_pools: crate::blur::baseline::RingPools::default(),
            color_planes: Default::default(),
            metrics: CvMetricsState::new(CvOperationId::FilterGaussianBlur),
        }
    }

    pub fn config(&self) -> BlurConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.vertical_sums.len()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.vertical_sums
            .capacity()
            .saturating_add(self.horizontal_sums.capacity())
            .saturating_add(self.kernel.capacity())
            .saturating_mul(core::mem::size_of::<u32>())
            .saturating_add(
                self.horizontal_sums_u16
                    .capacity()
                    .saturating_add(self.horizontal_sums_i16.capacity())
                    .saturating_mul(core::mem::size_of::<u16>()),
            )
            .saturating_add(
                self.horizontal_tags
                    .capacity()
                    .saturating_mul(core::mem::size_of::<usize>()),
            )
            .saturating_add(self.luma_ring.capacity())
            .saturating_add(
                self.luma_tags
                    .capacity()
                    .saturating_mul(core::mem::size_of::<usize>()),
            )
            .saturating_add(self.exact.capacity_bytes())
            .saturating_add(self.derived_luma.capacity_bytes())
            .saturating_add(self.ring_pools.capacity_bytes())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        GAUSSIAN_BLUR_PATHS
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        if crate::border_pad::uses_padded_source(self.config.border) {
            let (border, pad) = (self.config.border, self.config.radius as usize);
            return crate::border_pad::apply_padded(border, pad, args, |args| {
                let saved = core::mem::replace(&mut self.config.border, BorderMode::Clamp);
                let result = self.apply(args);
                self.config.border = saved;
                result
            });
        }
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let kernel = gaussian_blur_kernel(descriptor.fourcc, output_format)?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::gaussian_blur".to_owned(),
                reason: "selected blur path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);

        let luma_start = Instant::now();
        let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        // Under Rayon, derived luma is decoded once so the native 3x3, 5x5
        // and 7x7 routes run in parallel; the other routes stream their own
        // luma rings.
        let decoded = self.derived_luma.decode_if(
            (1..=3).contains(&self.config.radius) && self.config.border == BorderMode::Clamp,
            &src_rows,
            crate::blur::BLUR_3X3_DERIVED_DECODE_HINT,
        )?;
        let src_rows = self.derived_luma.rows_or(src_rows)?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if src_rows.len() != dst_shape.height || src_rows.width() != dst_shape.row_bytes {
            return Err(EidosError::IncompatibleFrames {
                reason: "Gaussian blur source luma shape and destination luma shape differ",
            });
        }
        let mut stage_timings = GaussianStageTimings::new(self.metrics_level().records_detailed());
        let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
        let routed = crate::backend::noted_route(pixels, || {
            let parallel = if self.config.radius == 1 && self.config.border == BorderMode::Clamp {
                try_gaussian_blur_rows_3x3_parallel(
                    &src_rows,
                    args.dst.as_frame_mut(),
                    &mut self.horizontal_sums_u16,
                    &mut stage_timings,
                    &self.band_pool,
                )
            } else {
                try_gaussian_ring_parallel(
                    self.config,
                    &src_rows,
                    args.dst.as_frame_mut(),
                    &self.ring_pools,
                )
            };
            let (result, execution) = match parallel {
                Ok(Some(execution)) => {
                    self.horizontal_tags.clear();
                    self.luma_tags.clear();
                    self.kernel.clear();
                    self.vertical_sums.clear();
                    self.horizontal_sums.clear();
                    (Ok(()), Some(execution))
                }
                Ok(None) => (
                    gaussian_blur_rows(
                        self.config,
                        &src_rows,
                        args.dst.as_frame_mut(),
                        &mut self.vertical_sums,
                        &mut self.horizontal_sums,
                        &mut self.horizontal_sums_u16,
                        &mut self.horizontal_sums_i16,
                        &mut self.horizontal_tags,
                        &mut self.luma_ring,
                        &mut self.luma_tags,
                        &mut self.kernel,
                        &mut self.exact,
                        &mut stage_timings,
                    ),
                    None,
                ),
                Err(err) => (Err(err), None),
            };
            result.map(|()| (execution, CvBackendKind::ScalarSpecialized))
        });
        let (result, execution) = match routed {
            Ok((execution, backend)) => {
                self.metrics.select_backend(backend);
                (Ok(()), execution)
            }
            Err(err) => (Err(err), None),
        };
        self.metrics
            .record_stage_timing(2, stage_timings.horizontal_ns);
        self.metrics
            .record_stage_timing(3, stage_timings.vertical_output_ns);
        if result.is_ok() {
            let mut executor = decoded;
            if let Some(execution) = execution {
                executor.merge(execution.report);
            }
            executor.record_into(&mut self.metrics);
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                luma_filter_input_bytes(kernel.input_format, descriptor.width, descriptor.height),
                luma_filter_output_bytes(descriptor.width, descriptor.height),
            );
            self.metrics
                .record_scratch_high_water(self.scratch_capacity_bytes().saturating_add(
                    execution.map_or(0, |execution| execution.transient_scratch_bytes),
                ));
        }
        self.metrics.finish(timer);
        result
    }
}

eidos_core::impl_cv_instrumented_op!(GaussianBlur, CvOperationId::FilterGaussianBlur);

macro_rules! gaussian_blur_kernels {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const GAUSSIAN_BLUR_KERNELS: &[LumaFilterKernel] = &[
            $(
                LumaFilterKernel {
                    input_format: $input,
                    path_kind: $path,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const GAUSSIAN_BLUR_PATHS: &[CvPathDeclaration] = &[
            $(
                luma_filter_path(CvOperationId::FilterGaussianBlur, $input, FourCc::R8, $path, $reads),
                luma_filter_path(CvOperationId::FilterGaussianBlur, $input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

gaussian_blur_kernels! {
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

fn gaussian_blur_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static LumaFilterKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    GAUSSIAN_BLUR_KERNELS
        .iter()
        .find(|kernel| kernel.input_format == eidos_frame::luma_layout_twin(input_format))
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}
