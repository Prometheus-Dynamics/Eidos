use crate::{
    CannyStage, CannyStageOwner, FilterFormatPolicy, FilterFormatSupport, FilterMethod,
    GaborFrequencyBoundary, GuidedFilterDecision, HistogramEqualizationHandoff,
    NonLocalMeansBoundary,
};
use eidos_core::FourCc;
use eidos_frame::FrameFormatClass;

impl FilterFormatPolicy {
    pub fn for_method(method: FilterMethod, fourcc: FourCc) -> Self {
        let support = match FrameFormatClass::from_fourcc(fourcc) {
            FrameFormatClass::Luma8 => FilterFormatSupport::NativeLuma8,
            FrameFormatClass::PackedColor(_)
            | FrameFormatClass::Nv12
            | FrameFormatClass::Nv21
            | FrameFormatClass::I420
            | FrameFormatClass::Yv12
            | FrameFormatClass::Yuyv
            | FrameFormatClass::Uyvy => FilterFormatSupport::DerivedLuma8,
            FrameFormatClass::HighBitDepth(_) => FilterFormatSupport::UnsupportedHighBitDepth,
            FrameFormatClass::Bayer(_) => FilterFormatSupport::UnsupportedBayer,
            FrameFormatClass::Compressed => FilterFormatSupport::UnsupportedCompressed,
            _ => FilterFormatSupport::UnsupportedFormat,
        };
        Self {
            method,
            fourcc,
            support,
        }
    }

    pub fn is_supported(self) -> bool {
        matches!(
            self.support,
            FilterFormatSupport::NativeLuma8 | FilterFormatSupport::DerivedLuma8
        )
    }
}

impl GuidedFilterDecision {
    pub fn current() -> Self {
        Self::BelongsInFilter
    }
}

impl NonLocalMeansBoundary {
    pub fn current() -> [Self; 2] {
        [
            Self::DenoisePrimitiveBelongsInFilter,
            Self::PatchSearchAccelerationDeferred,
        ]
    }
}

impl GaborFrequencyBoundary {
    pub fn current() -> [Self; 2] {
        [
            Self::SpatialGaborBelongsInFilter,
            Self::FrequencyDomainTransformsBelongOutsideFilter,
        ]
    }
}

impl CannyStageOwner {
    pub fn for_stage(stage: CannyStage) -> Self {
        match stage {
            CannyStage::Smooth | CannyStage::Gradient | CannyStage::NonMaxSuppression => {
                Self::Filter
            }
            CannyStage::Hysteresis => Self::Mask,
            CannyStage::PipelineComposition => Self::DetectorOrFacade,
        }
    }
}

impl HistogramEqualizationHandoff {
    pub fn unmasked_luma() -> Self {
        Self::UnmaskedLumaEqualizationInFilter
    }

    pub fn masked_or_color() -> Self {
        Self::MaskedHistogramAndColorStatsInColor
    }
}
