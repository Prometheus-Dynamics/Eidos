use super::*;
use crate::difference::baseline::{
    StateRing, threshold_hysteresis_rows, threshold_hysteresis_rows_parallel,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::row_execution::ExecutionSummary;

macro_rules! threshold_difference_paths {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const THRESHOLD_DIFFERENCE_PATHS: &[CvPathDeclaration] = &[
            $(
                threshold_difference_path($input, FourCc::R8, $path, $reads),
                threshold_difference_path($input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

threshold_difference_paths! {
    (FourCc::R8, CvPathKind::Native, 2),
    (FourCc::GREY, CvPathKind::Native, 2),
    (FourCc::NV12, CvPathKind::Native, 2),
    (FourCc::YUYV, CvPathKind::DerivedLuma, 4),
    (FourCc::RG24, CvPathKind::DerivedLuma, 6),
    (FourCc::RGB3, CvPathKind::DerivedLuma, 6),
    (FourCc::BGR3, CvPathKind::DerivedLuma, 6),
    (FourCc::BG24, CvPathKind::DerivedLuma, 6),
    (FourCc::RGBA, CvPathKind::DerivedLuma, 8),
    (FourCc::BGRA, CvPathKind::DerivedLuma, 8),
}

const fn threshold_difference_path(
    input: FourCc,
    output: FourCc,
    path: CvPathKind,
    reads: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MotionThresholdDifference,
        path,
        input,
        output,
        reads,
        1,
    )
    .with_scratch(true)
}

impl ThresholdDifference {
    pub fn new(config: ThresholdDifferenceConfig) -> Self {
        Self {
            config,
            state_ring: Vec::new(),
            state_tags: Vec::new(),
            state_pool: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionThresholdDifference),
        }
    }

    pub fn config(&self) -> ThresholdDifferenceConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        THRESHOLD_DIFFERENCE_PATHS
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.state_ring
            .capacity()
            .saturating_add(
                self.state_tags
                    .capacity()
                    .saturating_mul(core::mem::size_of::<usize>()),
            )
            .saturating_add(self.state_pool.retained_bytes(StateRing::capacity_bytes))
    }

    pub fn apply(&mut self, args: FrameDifferenceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.prev.descriptor();
        let current_descriptor = args.current.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let timer = self.metrics.begin(
            descriptor.fourcc,
            output_format,
            CvDimensions::from(&descriptor),
            None,
        );
        if self.config.low > self.config.high {
            self.metrics.finish(timer);
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold-difference low threshold exceeds high threshold",
            });
        }
        validate_same_dimensions_ref(args.prev, args.current)?;
        validate_same_dimensions_ref(args.prev, args.dst.as_frame())?;
        validate_motion_dst(args.dst)?;
        validate_writable(args.dst.as_frame_mut())?;
        let prev = luma_source_ref(args.prev, self.config.luma_policy)?;
        let current = luma_source_ref(args.current, self.config.luma_policy)?;
        let prev_rows = prev.rows()?;
        let current_rows = current.rows()?;
        let path = threshold_difference_kind(prev_rows.kind(), current_rows.kind());
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-motion::threshold_difference".to_owned(),
                reason: "selected threshold-difference path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        let (result, executor) = match threshold_hysteresis_rows_parallel(
            self.config,
            &prev_rows,
            &current_rows,
            args.dst.as_frame_mut(),
            &self.state_pool,
        ) {
            Ok(Some((report, backend))) => (Ok(backend), ExecutionSummary::from(report)),
            Ok(None) => (
                threshold_hysteresis_rows(
                    self.config,
                    &prev_rows,
                    &current_rows,
                    args.dst.as_frame_mut(),
                    &mut self.state_ring,
                    &mut self.state_tags,
                )
                // The serial rows do not note what they write.
                .inspect(|&backend| {
                    eidos_frame::backend_tally::note(
                        backend,
                        (descriptor.width as usize).saturating_mul(descriptor.height as usize),
                    );
                }),
                ExecutionSummary::serial(),
            ),
            Err(err) => (Err(err), ExecutionSummary::serial()),
        };
        if let Ok(backend) = result {
            self.metrics.select_backend(backend);
            executor.record_into(&mut self.metrics);
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels.saturating_mul(2), pixels);
            self.metrics.record_pair_input_bytes(
                threshold_input_bytes(descriptor.fourcc, descriptor.width, descriptor.height),
                threshold_input_bytes(
                    current_descriptor.fourcc,
                    current_descriptor.width,
                    current_descriptor.height,
                ),
            );
            self.metrics.record_io_bytes(0, pixels);
            self.metrics
                .record_scratch_high_water(self.scratch_capacity_bytes());
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

eidos_core::impl_cv_instrumented_op!(
    ThresholdDifference,
    CvOperationId::MotionThresholdDifference
);

fn threshold_difference_kind(prev: LumaSourceKind, current: LumaSourceKind) -> CvPathKind {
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

fn threshold_input_bytes(format: FourCc, width: u32, height: u32) -> u64 {
    let format = match format {
        FourCc::R8
        | FourCc::GREY
        | FourCc::NV12
        | FourCc::NV21
        | FourCc::I420
        | FourCc::YU12
        | FourCc::YV12 => FrameFormatClass::Luma8,
        FourCc::YUYV => FrameFormatClass::Yuyv,
        FourCc::UYVY => FrameFormatClass::Uyvy,
        FourCc::RG24 | FourCc::RGB3 => FrameFormatClass::PackedColor(PackedChannels::Rgb),
        FourCc::BG24 | FourCc::BGR3 => FrameFormatClass::PackedColor(PackedChannels::Bgr),
        FourCc::RGBA => FrameFormatClass::PackedColor(PackedChannels::Rgba),
        FourCc::BGRA => FrameFormatClass::PackedColor(PackedChannels::Bgra),
        _ => return 0,
    };
    visible_frame_bytes(width, height, format).unwrap_or(0) as u64
}
