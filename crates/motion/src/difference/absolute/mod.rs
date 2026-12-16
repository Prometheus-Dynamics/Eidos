use super::*;
use crate::difference::baseline::{luma_pair_roi_rows, luma_pair_rows, validate_heatmap_r8};
use crate::lanes::PairRow;
use crate::luma_pair::luma_pair_path;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::backend_tally::tally;
impl AbsoluteDifference {
    pub fn new(luma_policy: eidos_frame::LumaPolicy) -> Self {
        Self {
            luma_policy,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionAbsoluteDifference),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        ABSOLUTE_DIFFERENCE_PATHS
    }

    pub fn apply(&mut self, args: AbsoluteDifferenceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.prev.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        validate_same_dimensions_ref(args.prev, args.current)?;
        validate_same_dimensions_ref(args.prev, args.dst.as_frame())?;
        validate_heatmap_r8(args.dst)?;
        validate_no_alias_if_required_ref(args.prev, args.dst.as_frame())?;
        validate_no_alias_if_required_ref(args.current, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        let prev = luma_source_ref(args.prev, self.luma_policy)?;
        let current = luma_source_ref(args.current, self.luma_policy)?;
        let prev_rows = prev.rows()?;
        let current_rows = current.rows()?;
        let path = luma_pair_path(prev_rows.kind(), current_rows.kind());
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-motion::absolute_difference".to_owned(),
                reason: "selected absolute-difference path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        let (result, backend) = tally(CvBackendKind::ScalarSpecialized, || {
            luma_pair_rows(
                PairRow::AbsDiff,
                prev_rows,
                current_rows,
                args.dst.as_frame_mut(),
                "absolute difference source luma and destination heatmap shapes differ",
            )
        });
        if let Ok(execution) = &result {
            self.metrics.select_backend(backend);
            execution.record_into(&mut self.metrics);
            record_absolute_difference_metrics(
                &mut self.metrics,
                args.prev,
                args.current,
                descriptor.width,
                descriptor.height,
            );
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }

    pub fn apply_roi(&mut self, args: AbsoluteDifferenceRoiArgs<'_>) -> EidosResult<()> {
        let descriptor = args.prev.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            Some(CvDimensions {
                width: args.roi.width,
                height: args.roi.height,
            }),
        );
        validate_same_dimensions_ref(args.prev, args.current)?;
        validate_same_dimensions_ref(args.prev, args.dst.as_frame())?;
        validate_heatmap_r8(args.dst)?;
        validate_no_alias_if_required_ref(args.prev, args.dst.as_frame())?;
        validate_no_alias_if_required_ref(args.current, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        let prev = luma_source_ref(args.prev, self.luma_policy)?;
        let current = luma_source_ref(args.current, self.luma_policy)?;
        let prev_rows = prev.rows()?;
        let current_rows = current.rows()?;
        let path = luma_pair_path(prev_rows.kind(), current_rows.kind());
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-motion::absolute_difference".to_owned(),
                reason: "selected ROI absolute-difference path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        let (result, backend) = tally(CvBackendKind::ScalarSpecialized, || {
            luma_pair_roi_rows(
                PairRow::AbsDiff,
                prev_rows,
                current_rows,
                &mut dst_rows,
                args.roi,
            )
        });
        if result.is_ok() {
            self.metrics.select_backend(backend);
            self.metrics
                .select_parallelism(eidos_core::CvParallelismKind::Serial, 1);
            record_absolute_difference_metrics(
                &mut self.metrics,
                args.prev,
                args.current,
                args.roi.width,
                args.roi.height,
            );
        }
        self.metrics.finish(timer);
        result
    }
}

eidos_core::impl_cv_instrumented_op!(AbsoluteDifference, CvOperationId::MotionAbsoluteDifference);

fn record_absolute_difference_metrics(
    metrics: &mut eidos_core::CvMetricsState,
    prev: eidos_core::FrameRef<'_>,
    current: eidos_core::FrameRef<'_>,
    width: u32,
    height: u32,
) {
    let pixels = u64::from(width) * u64::from(height);
    metrics.record_pixels(pixels.saturating_mul(2), pixels);
    metrics.record_pair_input_bytes(
        absolute_difference_input_bytes(prev.descriptor().fourcc, width, height),
        absolute_difference_input_bytes(current.descriptor().fourcc, width, height),
    );
    metrics.record_io_bytes(0, pixels);
}

fn absolute_difference_input_bytes(input_format: FourCc, width: u32, height: u32) -> u64 {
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

macro_rules! absolute_difference_paths {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const ABSOLUTE_DIFFERENCE_PATHS: &[CvPathDeclaration] = &[
            $(
                absolute_difference_path_declaration($input, FourCc::R8, $path, $reads),
                absolute_difference_path_declaration($input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

absolute_difference_paths! {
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

const fn absolute_difference_path_declaration(
    input: FourCc,
    output: FourCc,
    path: CvPathKind,
    reads: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MotionAbsoluteDifference,
        path,
        input,
        output,
        reads,
        1,
    )
}
