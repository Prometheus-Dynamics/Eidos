use super::*;
use crate::blur::baseline::{
    ParallelBlurExecution, blur_rows, box_3x3_vector_route_applies, box_blur_rows_3x3_clamp_vector,
    try_blur_rows_3x3_clamp_parallel, try_box_ring_parallel,
};
use core::mem::size_of;
#[allow(unused_imports)]
use eidos_core::prelude::*;
impl BoxBlur {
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
            derived_luma: eidos_frame::derived_luma::DerivedLumaPlane::new(),
            band_pool: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            ring_pools: crate::blur::baseline::RingPools::default(),
            luma_rings: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            color_planes: Default::default(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::FilterBoxBlur),
        }
    }

    pub fn config(&self) -> BlurConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.vertical_sums
            .len()
            .min(self.horizontal_sums.len())
            .max(
                self.vertical_sums.len().min(
                    self.horizontal_sums_u16
                        .len()
                        .max(self.horizontal_sums_i16.len()),
                ),
            )
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        BOX_BLUR_PATHS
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
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            dimensions,
            None,
        );
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let kernel = box_blur_kernel(descriptor.fourcc, args.dst.as_frame().descriptor().fourcc)?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::box_blur".to_owned(),
                reason: "selected blur path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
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
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if src_rows.len() != dst_shape.height || src_rows.width() != dst_shape.row_bytes {
            return Err(EidosError::IncompatibleFrames {
                reason: "blur source luma shape and destination luma shape differ",
            });
        }

        let clamp_3x3 = self.config.radius == 1 && self.config.border == BorderMode::Clamp;
        let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
        let routed = crate::backend::noted_route(pixels, || {
            let parallel = if clamp_3x3 && box_3x3_vector_route_applies(src_rows.kind()) {
                box_blur_rows_3x3_clamp_vector(&src_rows, args.dst.as_frame_mut(), &self.luma_rings)
                    .map(|(report, backend)| {
                        Some((
                            ParallelBlurExecution {
                                report,
                                transient_scratch_bytes: 0,
                            },
                            backend,
                        ))
                    })
            } else if clamp_3x3 {
                try_blur_rows_3x3_clamp_parallel(
                    &src_rows,
                    args.dst.as_frame_mut(),
                    &self.band_pool,
                )
            } else if self.config.border == BorderMode::Clamp {
                try_box_ring_parallel(
                    self.config.radius,
                    &src_rows,
                    args.dst.as_frame_mut(),
                    &self.ring_pools,
                )
                .map(|execution| {
                    execution.map(|execution| (execution, CvBackendKind::ScalarSpecialized))
                })
            } else {
                Ok(None)
            };
            // The reported backend is the one the vertical pass (which writes the
            // output pixels) ran; see `crate::backend` for the labeling rule.
            match parallel {
                Ok(Some((execution, backend))) => Ok((Some(execution), backend)),
                Ok(None) => blur_rows(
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
                )
                .map(|backend| (None, backend)),
                Err(err) => Err(err),
            }
        });
        let (result, execution) = match routed {
            Ok((execution, backend)) => (Ok(backend), execution),
            Err(err) => (Err(err), None),
        };
        if let Ok(backend) = result {
            self.metrics.select_backend(backend);
            let mut executor = decoded;
            if let Some(execution) = execution {
                executor.merge(execution.report);
            }
            executor.record_into(&mut self.metrics);
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            let scratch_bytes = (self.vertical_sums.len() + self.horizontal_sums.len())
                * size_of::<u32>()
                + (self.horizontal_sums_u16.len() + self.horizontal_sums_i16.len())
                    * size_of::<u16>()
                + self.horizontal_tags.len() * size_of::<usize>()
                + self.luma_ring.len()
                + self.luma_tags.len() * size_of::<usize>()
                + self.derived_luma.capacity_bytes()
                + self.ring_pools.capacity_bytes()
                + self
                    .luma_rings
                    .retained_bytes(crate::blur::baseline::BoxLumaRing::capacity_bytes)
                + execution.map_or(0, |execution| execution.transient_scratch_bytes);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                box_blur_input_bytes(kernel.input_format, descriptor.width, descriptor.height),
                box_blur_output_bytes(descriptor.width, descriptor.height),
            );
            self.metrics.record_scratch_high_water(scratch_bytes);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

eidos_core::impl_cv_instrumented_op!(BoxBlur, CvOperationId::FilterBoxBlur);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BoxBlurKernel {
    input_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
}

macro_rules! box_blur_kernels {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const BOX_BLUR_KERNELS: &[BoxBlurKernel] = &[
            $(
                BoxBlurKernel {
                    input_format: $input,
                    path_kind: $path,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const BOX_BLUR_PATHS: &[CvPathDeclaration] = &[
            $(
                blur_path($input, FourCc::R8, $path, $reads),
                blur_path($input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

box_blur_kernels! {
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

fn box_blur_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static BoxBlurKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    BOX_BLUR_KERNELS
        .iter()
        .find(|kernel| kernel.input_format == eidos_frame::luma_layout_twin(input_format))
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}

fn box_blur_input_bytes(input_format: FourCc, width: u32, height: u32) -> u64 {
    let format = match input_format {
        FourCc::R8
        | FourCc::GREY
        | FourCc::NV12
        | FourCc::NV21
        | FourCc::I420
        | FourCc::YU12
        | FourCc::YV12 => FrameFormatClass::Luma8,
        FourCc::YUYV => FrameFormatClass::Yuyv,
        FourCc::UYVY => FrameFormatClass::Uyvy,
        FourCc::RG24 | FourCc::RGB3 | FourCc::BG24 | FourCc::BGR3 => {
            FrameFormatClass::PackedColor(PackedChannels::Rgb)
        }
        FourCc::RGBA | FourCc::BGRA => FrameFormatClass::PackedColor(PackedChannels::Rgba),
        _ => return 0,
    };
    visible_frame_bytes(width, height, format).unwrap_or(0) as u64
}

fn box_blur_output_bytes(width: u32, height: u32) -> u64 {
    visible_frame_bytes(width, height, FrameFormatClass::Luma8).unwrap_or(0) as u64
}

const fn blur_path(
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::FilterBoxBlur,
        path_kind,
        input_format,
        output_format,
        input_reads_per_pixel,
        1,
    )
    .with_scratch(true)
}
