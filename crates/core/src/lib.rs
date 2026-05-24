//! Shared contracts for Eidos crates.
//!
//! This crate owns cross-crate value types, frame aliases re-exported from
//! Styx, semantic raster wrappers, and common error/report metadata. It should
//! not own image-processing algorithms, detector orchestration, codec loading,
//! or facade policy.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};
#[cfg(feature = "metrics")]
use std::time::Instant;

pub use styx::core::{
    buffer::{
        BufferPool, ExternalBacking, FrameAllocation, FrameLease, FrameLeaseDescriptor, FrameMeta,
        FrameMutability, FramePlaneDescriptor, FramePlaneShape, FrameResidency,
        FrameValidationError, Plane, PlaneLayout, PlaneMut, VisibleRow, VisibleRowMut, VisibleRows,
        VisibleRowsMut, plane_layout_from_dims, plane_layout_with_stride,
    },
    format::{
        BitDepth, Channel, ChromaSubsampling, ColorSpace, FourCc, FrameLayoutInfo,
        FrameStorageKind, MediaFormat, PackedChannelOrder, PackedPixelSchema, PlaneSchema,
        Resolution,
    },
};

pub type EidosResult<T> = Result<T, EidosError>;

static GLOBAL_METRICS_LEVEL: AtomicU8 = AtomicU8::new(CvMetricsLevel::Off as u8);
static GLOBAL_PATH_POLICY: AtomicU8 = AtomicU8::new(CvPathPolicy::Auto as u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum X86Feature {
    Sse2,
    Ssse3,
    Sse41,
    Avx2,
}

impl X86Feature {
    pub const fn backend_label(self) -> &'static str {
        match self {
            Self::Sse2 => "x86-sse2",
            Self::Ssse3 => "x86-ssse3",
            Self::Sse41 => "x86-sse4.1",
            Self::Avx2 => "x86-avx2",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct X86FeatureSet {
    pub sse2: bool,
    pub ssse3: bool,
    pub sse41: bool,
    pub avx2: bool,
}

impl X86FeatureSet {
    pub fn detect() -> Self {
        detected_x86_features()
    }

    pub const fn supports(self, feature: X86Feature) -> bool {
        match feature {
            X86Feature::Sse2 => self.sse2,
            X86Feature::Ssse3 => self.ssse3,
            X86Feature::Sse41 => self.sse41 && self.ssse3,
            X86Feature::Avx2 => self.avx2,
        }
    }

    pub fn backend_label(self, feature: X86Feature) -> &'static str {
        if self.supports(feature) {
            feature.backend_label()
        } else {
            "scalar"
        }
    }

    pub fn backend_label_with_fallback(
        self,
        primary: X86Feature,
        fallback: X86Feature,
    ) -> &'static str {
        let primary_label = self.backend_label(primary);
        if primary_label != "scalar" {
            primary_label
        } else {
            self.backend_label(fallback)
        }
    }

    pub fn strongest_label(self) -> &'static str {
        if self.supports(X86Feature::Avx2) {
            X86Feature::Avx2.backend_label()
        } else if self.supports(X86Feature::Sse41) {
            X86Feature::Sse41.backend_label()
        } else if self.supports(X86Feature::Ssse3) {
            X86Feature::Ssse3.backend_label()
        } else if self.supports(X86Feature::Sse2) {
            X86Feature::Sse2.backend_label()
        } else {
            "scalar"
        }
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub fn detected_x86_features() -> X86FeatureSet {
    X86FeatureSet {
        sse2: std::is_x86_feature_detected!("sse2"),
        ssse3: std::is_x86_feature_detected!("ssse3"),
        sse41: std::is_x86_feature_detected!("sse4.1"),
        avx2: std::is_x86_feature_detected!("avx2"),
    }
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
pub fn detected_x86_features() -> X86FeatureSet {
    X86FeatureSet::default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeonFeature {
    Neon,
}

impl NeonFeature {
    pub const fn backend_label(self) -> &'static str {
        match self {
            Self::Neon => "neon",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NeonFeatureSet {
    pub neon: bool,
}

impl NeonFeatureSet {
    pub fn detect() -> Self {
        detected_neon_features()
    }

    pub const fn supports(self, feature: NeonFeature) -> bool {
        match feature {
            NeonFeature::Neon => self.neon,
        }
    }

    pub fn backend_label(self, feature: NeonFeature) -> &'static str {
        if self.supports(feature) {
            feature.backend_label()
        } else {
            "scalar"
        }
    }

    pub fn strongest_label(self) -> &'static str {
        self.backend_label(NeonFeature::Neon)
    }
}

#[cfg(target_arch = "aarch64")]
pub fn detected_neon_features() -> NeonFeatureSet {
    NeonFeatureSet { neon: true }
}

#[cfg(not(target_arch = "aarch64"))]
pub fn detected_neon_features() -> NeonFeatureSet {
    NeonFeatureSet::default()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum CvMetricsLevel {
    #[default]
    Off = 0,
    Timing = 1,
    Summary = 2,
    Detailed = 3,
    Trace = 4,
}

impl CvMetricsLevel {
    pub fn records_timing(self) -> bool {
        self >= Self::Timing
    }

    pub fn records_summary(self) -> bool {
        self >= Self::Summary
    }

    pub fn records_detailed(self) -> bool {
        self >= Self::Detailed
    }
}

#[cfg(feature = "serde")]
impl Serialize for CvMetricsLevel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for CvMetricsLevel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u8::deserialize(deserializer)? {
            0 => Ok(Self::Off),
            1 => Ok(Self::Timing),
            2 => Ok(Self::Summary),
            3 => Ok(Self::Detailed),
            4 => Ok(Self::Trace),
            value => Err(serde::de::Error::custom(format!(
                "unknown CvMetricsLevel id {value}"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CvPathPolicy {
    #[default]
    Auto = 0,
    PreferNative = 1,
    RequireNative = 2,
    AllowDerivedLuma = 3,
    AllowMaterializedIntermediate = 4,
}

#[cfg(feature = "serde")]
impl Serialize for CvPathPolicy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for CvPathPolicy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u8::deserialize(deserializer)? {
            0 => Ok(Self::Auto),
            1 => Ok(Self::PreferNative),
            2 => Ok(Self::RequireNative),
            3 => Ok(Self::AllowDerivedLuma),
            4 => Ok(Self::AllowMaterializedIntermediate),
            value => Err(serde::de::Error::custom(format!(
                "unknown CvPathPolicy id {value}"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u16)]
pub enum CvOperationId {
    #[default]
    Unknown = 0,
    MaskThresholdLuma = 1_000,
    MaskInvert = 1_001,
    MaskOtsuThreshold = 1_002,
    MaskAdaptiveMeanThreshold = 1_003,
    MaskAdaptiveGaussianThreshold = 1_004,
    MaskHysteresisThreshold = 1_005,
    MaskTriangleThreshold = 1_006,
    MaskSauvolaThreshold = 1_007,
    MaskNiblackThreshold = 1_008,
    MaskGrayscaleArithmetic = 1_009,
    MaskCombine = 1_010,
    MaskMorphology = 1_011,
    MaskHitOrMiss = 1_012,
    MaskMorphologicalReconstruction = 1_013,
    MaskConnectedComponents = 1_014,
    MaskDownscale = 1_015,
    MaskHoleFill = 1_016,
    MaskBorderClear = 1_017,
    MaskSeededFloodFill = 1_018,
    MaskToleranceLumaFloodFill = 1_019,
    MaskDistanceTransform = 1_020,
    MaskRemoveSmallNoise = 1_021,
    MaskRemoveSmallHoles = 1_022,
    MaskWatershedPrep = 1_023,
    MaskMajorityFilter = 1_024,
    MaskSparsePruner = 1_025,
    MaskSkeletonize = 1_026,
    MaskGradientGate = 1_027,
    MaskCopy = 1_028,
    MaskFill = 1_029,
    MaskSparseApply = 1_030,
    MaskBradleyRothThreshold = 1_031,
    MaskIntegralSauvolaThreshold = 1_032,
    MaskIntegralNiblackThreshold = 1_033,
    MaskMeanSauvolaCascadeThreshold = 1_034,
    FilterBoxBlur = 2_000,
    FilterGaussianBlur = 2_001,
    FilterMedianBlur = 2_002,
    FilterConvolveLuma = 2_003,
    FilterEdgeLuma = 2_004,
    FilterSobelEdges = 2_005,
    FilterGradientOutput = 2_006,
    FilterConvolveLumaF32 = 2_007,
    FilterContrastStretch = 2_008,
    FilterMinMaxNormalize = 2_009,
    FilterApplyLut = 2_010,
    FilterBilateral = 2_011,
    FilterLocal = 2_012,
    FilterSpeckleDenoise = 2_013,
    FilterDifferenceOfGaussians = 2_014,
    FilterLaplacianOfGaussian = 2_015,
    FilterNonMaxSuppression = 2_016,
    FilterImagePyramid = 2_017,
    FilterGammaCorrection = 2_018,
    FilterEqualizeHistogram = 2_019,
    FilterUnsharpMask = 2_020,
    FilterHighBoostSharpen = 2_021,
    FilterClahe = 2_022,
    FilterLogIntensityCorrection = 2_023,
    FilterTilePercentileContrastStretch = 2_024,
    FilterTileMeanStddevNormalize = 2_025,
    FilterClahe64 = 2_026,
    FilterTileMeanGainMapCorrection = 2_027,
    FilterIntegralMeanStddevNormalize = 2_028,
    FilterRowRingMeanStddevNormalize = 2_029,
    FilterTileMeanStddevFixedPointNormalize = 2_030,
    FilterFastGuided = 2_031,
    ColorToLuma = 3_000,
    ColorMask = 3_001,
    ColorAdjust = 3_002,
    ColorConvert = 3_003,
    ColorBayerToLuma = 3_004,
    ColorBayerDemosaicToRgb = 3_005,
    ColorChannelSwap = 3_006,
    ColorInPlaceChannelSwap = 3_007,
    ColorAlphaPremultiply = 3_008,
    ColorAlphaUnpremultiply = 3_009,
    ColorRgbToHsv = 3_010,
    ColorHsvToRgb = 3_011,
    ColorRgbToYcbcr = 3_012,
    ColorYcbcrToRgb = 3_013,
    ColorRgbToLab = 3_014,
    ColorLabToRgb = 3_015,
    ColorHistogram = 3_016,
    ColorJointHistogram = 3_017,
    ColorStats = 3_018,
    ColorPercentileStats = 3_019,
    ColorMaskApplicator = 3_020,
    ColorMergeMasks = 3_021,
    MotionFrameDifference = 4_000,
    MotionAbsoluteDifference = 4_001,
    MotionThresholdDifference = 4_002,
    MotionTrail = 4_003,
    MotionHeatMapFade = 4_004,
    MotionHighlighter = 4_005,
    MotionRunningAverageBackground = 4_006,
    MotionRunningVarianceBackground = 4_007,
    MotionSparseLucasKanade = 4_008,
    MotionDenseBlockMatching = 4_009,
    MotionRegionTracks = 4_010,
    GeometryNearestResize = 5_000,
    GeometryFrameRotator = 5_001,
    GeometryFrameFlipper = 5_002,
    GeometryFrameCropper = 5_003,
    GeometryRemapper = 5_004,
    GeometryFrameWarper = 5_005,
    ContourConnectedComponents = 6_000,
    ContourFinder = 6_001,
    ContourMeasurer = 6_002,
    ContourFilter = 6_003,
    ContourLargest = 6_004,
    ContourRanker = 6_005,
    ContourAnalysis = 6_006,
    ContourConvexHull = 6_007,
    ContourConvexityDefects = 6_008,
    ContourEnclosingCircle = 6_009,
    ContourSimplifier = 6_010,
    ContourQuadExtraction = 6_011,
    SamplingGridSampler = 7_000,
    CalibrationFixedIntrinsicsSolver = 8_000,
    ArucoQuadDecoder = 9_000,
    ArucoBitGridSampler = 9_001,
    ArucoQuadDetectionDecoder = 9_002,
    ArucoTagPoseEstimator = 9_003,
    DetectorArucoMaskPrep = 10_000,
    DetectorCandidateQuadFinder = 10_001,
    DetectorAruco = 10_002,
    DrawPrimitives = 11_000,
    DrawMaskOverlayReplace = 11_001,
    DrawMaskOverlaySourceOver = 11_002,
    DrawMaskOverlayAdditive = 11_003,
    DrawContours = 11_004,
    DrawDetections = 11_005,
    DrawComponentLabels = 11_006,
    DrawPoseAxes = 11_007,
    DrawFlowVectors = 11_008,
    DrawHeatMap = 11_009,
    DrawLabelMap = 11_010,
    DrawFrameOverlayReplace = 11_011,
    DrawFrameOverlaySourceOver = 11_012,
    DrawFrameOverlayAdditive = 11_013,
    FrameLumaAccess = 12_000,
    IoPgmDecode = 13_000,
    IoPpmDecode = 13_001,
    IoRawFrameDecode = 13_002,
}

#[cfg(feature = "serde")]
impl Serialize for CvOperationId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u16(*self as u16)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for CvOperationId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u16::deserialize(deserializer)? {
            0 => Ok(Self::Unknown),
            1_000 => Ok(Self::MaskThresholdLuma),
            1_001 => Ok(Self::MaskInvert),
            1_002 => Ok(Self::MaskOtsuThreshold),
            1_003 => Ok(Self::MaskAdaptiveMeanThreshold),
            1_004 => Ok(Self::MaskAdaptiveGaussianThreshold),
            1_005 => Ok(Self::MaskHysteresisThreshold),
            1_006 => Ok(Self::MaskTriangleThreshold),
            1_007 => Ok(Self::MaskSauvolaThreshold),
            1_008 => Ok(Self::MaskNiblackThreshold),
            1_009 => Ok(Self::MaskGrayscaleArithmetic),
            1_010 => Ok(Self::MaskCombine),
            1_011 => Ok(Self::MaskMorphology),
            1_012 => Ok(Self::MaskHitOrMiss),
            1_013 => Ok(Self::MaskMorphologicalReconstruction),
            1_014 => Ok(Self::MaskConnectedComponents),
            1_015 => Ok(Self::MaskDownscale),
            1_016 => Ok(Self::MaskHoleFill),
            1_017 => Ok(Self::MaskBorderClear),
            1_018 => Ok(Self::MaskSeededFloodFill),
            1_019 => Ok(Self::MaskToleranceLumaFloodFill),
            1_020 => Ok(Self::MaskDistanceTransform),
            1_021 => Ok(Self::MaskRemoveSmallNoise),
            1_022 => Ok(Self::MaskRemoveSmallHoles),
            1_023 => Ok(Self::MaskWatershedPrep),
            1_024 => Ok(Self::MaskMajorityFilter),
            1_025 => Ok(Self::MaskSparsePruner),
            1_026 => Ok(Self::MaskSkeletonize),
            1_027 => Ok(Self::MaskGradientGate),
            1_028 => Ok(Self::MaskCopy),
            1_029 => Ok(Self::MaskFill),
            1_030 => Ok(Self::MaskSparseApply),
            1_031 => Ok(Self::MaskBradleyRothThreshold),
            1_032 => Ok(Self::MaskIntegralSauvolaThreshold),
            1_033 => Ok(Self::MaskIntegralNiblackThreshold),
            1_034 => Ok(Self::MaskMeanSauvolaCascadeThreshold),
            2_000 => Ok(Self::FilterBoxBlur),
            2_001 => Ok(Self::FilterGaussianBlur),
            2_002 => Ok(Self::FilterMedianBlur),
            2_003 => Ok(Self::FilterConvolveLuma),
            2_004 => Ok(Self::FilterEdgeLuma),
            2_005 => Ok(Self::FilterSobelEdges),
            2_006 => Ok(Self::FilterGradientOutput),
            2_007 => Ok(Self::FilterConvolveLumaF32),
            2_008 => Ok(Self::FilterContrastStretch),
            2_009 => Ok(Self::FilterMinMaxNormalize),
            2_010 => Ok(Self::FilterApplyLut),
            2_011 => Ok(Self::FilterBilateral),
            2_012 => Ok(Self::FilterLocal),
            2_013 => Ok(Self::FilterSpeckleDenoise),
            2_014 => Ok(Self::FilterDifferenceOfGaussians),
            2_015 => Ok(Self::FilterLaplacianOfGaussian),
            2_016 => Ok(Self::FilterNonMaxSuppression),
            2_017 => Ok(Self::FilterImagePyramid),
            2_018 => Ok(Self::FilterGammaCorrection),
            2_019 => Ok(Self::FilterEqualizeHistogram),
            2_020 => Ok(Self::FilterUnsharpMask),
            2_021 => Ok(Self::FilterHighBoostSharpen),
            2_022 => Ok(Self::FilterClahe),
            2_023 => Ok(Self::FilterLogIntensityCorrection),
            2_024 => Ok(Self::FilterTilePercentileContrastStretch),
            2_025 => Ok(Self::FilterTileMeanStddevNormalize),
            2_026 => Ok(Self::FilterClahe64),
            2_027 => Ok(Self::FilterTileMeanGainMapCorrection),
            2_028 => Ok(Self::FilterIntegralMeanStddevNormalize),
            2_029 => Ok(Self::FilterRowRingMeanStddevNormalize),
            2_030 => Ok(Self::FilterTileMeanStddevFixedPointNormalize),
            2_031 => Ok(Self::FilterFastGuided),
            3_000 => Ok(Self::ColorToLuma),
            3_001 => Ok(Self::ColorMask),
            3_002 => Ok(Self::ColorAdjust),
            3_003 => Ok(Self::ColorConvert),
            3_004 => Ok(Self::ColorBayerToLuma),
            3_005 => Ok(Self::ColorBayerDemosaicToRgb),
            3_006 => Ok(Self::ColorChannelSwap),
            3_007 => Ok(Self::ColorInPlaceChannelSwap),
            3_008 => Ok(Self::ColorAlphaPremultiply),
            3_009 => Ok(Self::ColorAlphaUnpremultiply),
            3_010 => Ok(Self::ColorRgbToHsv),
            3_011 => Ok(Self::ColorHsvToRgb),
            3_012 => Ok(Self::ColorRgbToYcbcr),
            3_013 => Ok(Self::ColorYcbcrToRgb),
            3_014 => Ok(Self::ColorRgbToLab),
            3_015 => Ok(Self::ColorLabToRgb),
            3_016 => Ok(Self::ColorHistogram),
            3_017 => Ok(Self::ColorJointHistogram),
            3_018 => Ok(Self::ColorStats),
            3_019 => Ok(Self::ColorPercentileStats),
            3_020 => Ok(Self::ColorMaskApplicator),
            3_021 => Ok(Self::ColorMergeMasks),
            4_000 => Ok(Self::MotionFrameDifference),
            4_001 => Ok(Self::MotionAbsoluteDifference),
            4_002 => Ok(Self::MotionThresholdDifference),
            4_003 => Ok(Self::MotionTrail),
            4_004 => Ok(Self::MotionHeatMapFade),
            4_005 => Ok(Self::MotionHighlighter),
            4_006 => Ok(Self::MotionRunningAverageBackground),
            4_007 => Ok(Self::MotionRunningVarianceBackground),
            4_008 => Ok(Self::MotionSparseLucasKanade),
            4_009 => Ok(Self::MotionDenseBlockMatching),
            4_010 => Ok(Self::MotionRegionTracks),
            5_000 => Ok(Self::GeometryNearestResize),
            5_001 => Ok(Self::GeometryFrameRotator),
            5_002 => Ok(Self::GeometryFrameFlipper),
            5_003 => Ok(Self::GeometryFrameCropper),
            5_004 => Ok(Self::GeometryRemapper),
            5_005 => Ok(Self::GeometryFrameWarper),
            6_000 => Ok(Self::ContourConnectedComponents),
            6_001 => Ok(Self::ContourFinder),
            6_002 => Ok(Self::ContourMeasurer),
            6_003 => Ok(Self::ContourFilter),
            6_004 => Ok(Self::ContourLargest),
            6_005 => Ok(Self::ContourRanker),
            6_006 => Ok(Self::ContourAnalysis),
            6_007 => Ok(Self::ContourConvexHull),
            6_008 => Ok(Self::ContourConvexityDefects),
            6_009 => Ok(Self::ContourEnclosingCircle),
            6_010 => Ok(Self::ContourSimplifier),
            6_011 => Ok(Self::ContourQuadExtraction),
            7_000 => Ok(Self::SamplingGridSampler),
            8_000 => Ok(Self::CalibrationFixedIntrinsicsSolver),
            9_000 => Ok(Self::ArucoQuadDecoder),
            9_001 => Ok(Self::ArucoBitGridSampler),
            9_002 => Ok(Self::ArucoQuadDetectionDecoder),
            9_003 => Ok(Self::ArucoTagPoseEstimator),
            10_000 => Ok(Self::DetectorArucoMaskPrep),
            10_001 => Ok(Self::DetectorCandidateQuadFinder),
            10_002 => Ok(Self::DetectorAruco),
            11_000 => Ok(Self::DrawPrimitives),
            11_001 => Ok(Self::DrawMaskOverlayReplace),
            11_002 => Ok(Self::DrawMaskOverlaySourceOver),
            11_003 => Ok(Self::DrawMaskOverlayAdditive),
            11_004 => Ok(Self::DrawContours),
            11_005 => Ok(Self::DrawDetections),
            11_006 => Ok(Self::DrawComponentLabels),
            11_007 => Ok(Self::DrawPoseAxes),
            11_008 => Ok(Self::DrawFlowVectors),
            11_009 => Ok(Self::DrawHeatMap),
            11_010 => Ok(Self::DrawLabelMap),
            11_011 => Ok(Self::DrawFrameOverlayReplace),
            11_012 => Ok(Self::DrawFrameOverlaySourceOver),
            11_013 => Ok(Self::DrawFrameOverlayAdditive),
            12_000 => Ok(Self::FrameLumaAccess),
            13_000 => Ok(Self::IoPgmDecode),
            13_001 => Ok(Self::IoPpmDecode),
            13_002 => Ok(Self::IoRawFrameDecode),
            value => Err(serde::de::Error::custom(format!(
                "unknown CvOperationId id {value}"
            ))),
        }
    }
}

#[cfg(feature = "labels")]
impl CvOperationId {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::MaskThresholdLuma => "mask.threshold_luma",
            Self::MaskGrayscaleArithmetic => "mask.grayscale_arithmetic",
            Self::FilterBoxBlur => "filter.box_blur",
            Self::ColorToLuma => "color.to_luma",
            Self::MotionFrameDifference => "motion.frame_difference",
            Self::GeometryNearestResize => "geometry.nearest_resize",
            Self::ContourConnectedComponents => "contour.connected_components",
            Self::ContourFinder => "contour.connected_component_boundary",
            Self::DrawPrimitives => "draw.primitives",
            Self::DrawMaskOverlayReplace => "draw.mask_overlay.replace",
            Self::DrawMaskOverlaySourceOver => "draw.mask_overlay.source_over",
            Self::DrawMaskOverlayAdditive => "draw.mask_overlay.additive",
            Self::DrawFrameOverlayReplace => "draw.frame_overlay.replace",
            Self::DrawFrameOverlaySourceOver => "draw.frame_overlay.source_over",
            Self::DrawFrameOverlayAdditive => "draw.frame_overlay.additive",
            Self::FrameLumaAccess => "frame.luma_access",
            Self::IoPgmDecode => "io.pgm_decode",
            Self::IoPpmDecode => "io.ppm_decode",
            Self::IoRawFrameDecode => "io.raw_frame_decode",
            _ => "reserved",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CvPathKind {
    #[default]
    Unsupported = 0,
    Native = 1,
    DerivedLuma = 2,
    Converted = 3,
    MaterializedIntermediate = 4,
}

impl CvPathKind {
    pub fn is_native(self) -> bool {
        matches!(self, Self::Native)
    }

    #[cfg(feature = "labels")]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported",
            Self::Native => "native",
            Self::DerivedLuma => "derived_luma",
            Self::Converted => "converted",
            Self::MaterializedIntermediate => "materialized_intermediate",
        }
    }
}

#[cfg(feature = "serde")]
impl Serialize for CvPathKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for CvPathKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u8::deserialize(deserializer)? {
            0 => Ok(Self::Unsupported),
            1 => Ok(Self::Native),
            2 => Ok(Self::DerivedLuma),
            3 => Ok(Self::Converted),
            4 => Ok(Self::MaterializedIntermediate),
            value => Err(serde::de::Error::custom(format!(
                "unknown CvPathKind id {value}"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CvBackendKind {
    #[default]
    Unknown = 0,
    Scalar = 1,
    ScalarSpecialized = 2,
    X86Sse2 = 3,
    X86Ssse3 = 4,
    X86Sse41 = 5,
    X86Avx2 = 6,
    Neon = 7,
}

impl CvBackendKind {
    #[cfg(feature = "labels")]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Scalar => "scalar",
            Self::ScalarSpecialized => "scalar-specialized",
            Self::X86Sse2 => "x86-sse2",
            Self::X86Ssse3 => "x86-ssse3",
            Self::X86Sse41 => "x86-sse4.1",
            Self::X86Avx2 => "x86-avx2",
            Self::Neon => "neon",
        }
    }
}

#[cfg(feature = "serde")]
impl Serialize for CvBackendKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for CvBackendKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u8::deserialize(deserializer)? {
            0 => Ok(Self::Unknown),
            1 => Ok(Self::Scalar),
            2 => Ok(Self::ScalarSpecialized),
            3 => Ok(Self::X86Sse2),
            4 => Ok(Self::X86Ssse3),
            5 => Ok(Self::X86Sse41),
            6 => Ok(Self::X86Avx2),
            7 => Ok(Self::Neon),
            value => Err(serde::de::Error::custom(format!(
                "unknown CvBackendKind id {value}"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum CvEventKind {
    SelectedNativePath = 1,
    SelectedDerivedLumaPath = 2,
    ConvertedFormat = 3,
    AllocatedTemporary = 4,
    ReusedScratch = 5,
    FallbackPath = 6,
    PathRejectedByPolicy = 7,
    BorrowedOutput = 8,
    AllocatedOutput = 9,
    CoefficientPolicy = 10,
    SelectedBackend = 11,
    BackendRejected = 12,
    SelectedLabelStorage = 13,
}

#[cfg(feature = "labels")]
impl CvEventKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::SelectedNativePath => "selected_native_path",
            Self::SelectedDerivedLumaPath => "selected_derived_luma_path",
            Self::ConvertedFormat => "converted_format",
            Self::AllocatedTemporary => "allocated_temporary",
            Self::ReusedScratch => "reused_scratch",
            Self::FallbackPath => "fallback_path",
            Self::PathRejectedByPolicy => "path_rejected_by_policy",
            Self::BorrowedOutput => "borrowed_output",
            Self::AllocatedOutput => "allocated_output",
            Self::CoefficientPolicy => "coefficient_policy",
            Self::SelectedBackend => "selected_backend",
            Self::BackendRejected => "backend_rejected",
            Self::SelectedLabelStorage => "selected_label_storage",
        }
    }
}

#[cfg(feature = "serde")]
impl Serialize for CvEventKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u16(*self as u16)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for CvEventKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u16::deserialize(deserializer)? {
            1 => Ok(Self::SelectedNativePath),
            2 => Ok(Self::SelectedDerivedLumaPath),
            3 => Ok(Self::ConvertedFormat),
            4 => Ok(Self::AllocatedTemporary),
            5 => Ok(Self::ReusedScratch),
            6 => Ok(Self::FallbackPath),
            7 => Ok(Self::PathRejectedByPolicy),
            8 => Ok(Self::BorrowedOutput),
            9 => Ok(Self::AllocatedOutput),
            10 => Ok(Self::CoefficientPolicy),
            11 => Ok(Self::SelectedBackend),
            12 => Ok(Self::BackendRejected),
            13 => Ok(Self::SelectedLabelStorage),
            value => Err(serde::de::Error::custom(format!(
                "unknown CvEventKind id {value}"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvEvent {
    pub kind: CvEventKind,
    pub a: u32,
    pub b: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvDimensions {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CvOutputStorage {
    #[default]
    Unknown = 0,
    Borrowed = 1,
    Allocated = 2,
}

#[cfg(feature = "labels")]
impl CvOutputStorage {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Borrowed => "borrowed",
            Self::Allocated => "allocated",
        }
    }
}

#[cfg(feature = "serde")]
impl Serialize for CvOutputStorage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for CvOutputStorage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u8::deserialize(deserializer)? {
            0 => Ok(Self::Unknown),
            1 => Ok(Self::Borrowed),
            2 => Ok(Self::Allocated),
            value => Err(serde::de::Error::custom(format!(
                "unknown CvOutputStorage id {value}"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvPixelIoShape {
    pub input_reads_per_pixel: u8,
    pub output_writes_per_pixel: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvPathDeclaration {
    pub operation_id: CvOperationId,
    pub path_kind: CvPathKind,
    #[cfg_attr(feature = "serde", serde(with = "serde_fourcc"))]
    pub input_format: FourCc,
    #[cfg_attr(feature = "serde", serde(with = "serde_fourcc"))]
    pub output_format: FourCc,
    pub io_shape: CvPixelIoShape,
    pub materializes_intermediate: bool,
    pub expects_scratch: bool,
}

impl CvPathDeclaration {
    pub const fn new(
        operation_id: CvOperationId,
        path_kind: CvPathKind,
        input_format: FourCc,
        output_format: FourCc,
        input_reads_per_pixel: u8,
        output_writes_per_pixel: u8,
    ) -> Self {
        Self {
            operation_id,
            path_kind,
            input_format,
            output_format,
            io_shape: CvPixelIoShape {
                input_reads_per_pixel,
                output_writes_per_pixel,
            },
            materializes_intermediate: false,
            expects_scratch: false,
        }
    }

    pub const fn with_materialized_intermediate(mut self, enabled: bool) -> Self {
        self.materializes_intermediate = enabled;
        self
    }

    pub const fn with_scratch(mut self, enabled: bool) -> Self {
        self.expects_scratch = enabled;
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvOperationCounters {
    pub input_pixels_read: u64,
    pub output_pixels_written: u64,
    pub input_bytes_read: u64,
    pub previous_input_bytes_read: u64,
    pub model_bytes_read: u64,
    pub model_footprint_bytes: u64,
    pub output_bytes_written: u64,
    pub output_items: u64,
    pub hierarchy_nodes: u64,
    pub points_emitted: u64,
    pub borders_followed: u64,
    pub border_pixels_visited: u64,
    pub queue_pushes: u64,
    pub queue_pops: u64,
    pub iterations: u64,
    pub active_pixels: u64,
    pub skipped_rows: u64,
    pub changed_pixels: u64,
    pub temporary_bytes_allocated: usize,
    pub output_bytes_allocated: usize,
    pub scratch_high_water_bytes: usize,
    pub retained_buffer_high_water_bytes: usize,
    pub conversions: u32,
    pub materializations: u32,
    pub fallback_paths: u32,
    pub output_allocations: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvStageTiming {
    pub stage_id: u16,
    pub elapsed_ns: u128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CvOperationMetrics {
    pub operation_id: CvOperationId,
    pub selected_path: CvPathKind,
    pub selected_backend: CvBackendKind,
    #[cfg_attr(feature = "serde", serde(with = "serde_optional_fourcc"))]
    pub input_format: Option<FourCc>,
    #[cfg_attr(feature = "serde", serde(with = "serde_optional_fourcc"))]
    pub output_format: Option<FourCc>,
    pub dimensions: Option<CvDimensions>,
    pub roi_dimensions: Option<CvDimensions>,
    pub elapsed_ns: Option<u128>,
    pub output_storage: CvOutputStorage,
    pub counters: CvOperationCounters,
    pub stage_timings: Vec<CvStageTiming>,
    pub events: Vec<CvEvent>,
}

impl Default for CvOperationMetrics {
    fn default() -> Self {
        Self {
            operation_id: CvOperationId::Unknown,
            selected_path: CvPathKind::Unsupported,
            selected_backend: CvBackendKind::Unknown,
            input_format: None,
            output_format: None,
            dimensions: None,
            roi_dimensions: None,
            elapsed_ns: None,
            output_storage: CvOutputStorage::Unknown,
            counters: CvOperationCounters::default(),
            stage_timings: Vec::new(),
            events: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CvMetricsState {
    level: CvMetricsLevel,
    path_policy: CvPathPolicy,
    metrics: CvOperationMetrics,
    event_capacity: usize,
}

impl CvMetricsState {
    pub fn new(operation_id: CvOperationId) -> Self {
        Self {
            level: global_metrics_level(),
            path_policy: global_path_policy(),
            metrics: CvOperationMetrics {
                operation_id,
                ..CvOperationMetrics::default()
            },
            event_capacity: 16,
        }
    }

    pub fn level(&self) -> CvMetricsLevel {
        self.level
    }

    pub fn set_level(&mut self, level: CvMetricsLevel) {
        self.level = level;
    }

    pub fn path_policy(&self) -> CvPathPolicy {
        self.path_policy
    }

    pub fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.path_policy = policy;
    }

    pub fn metrics(&self) -> &CvOperationMetrics {
        &self.metrics
    }

    pub fn reset(&mut self) {
        let operation_id = self.metrics.operation_id;
        self.metrics = CvOperationMetrics {
            operation_id,
            ..CvOperationMetrics::default()
        };
    }

    pub fn begin(
        &mut self,
        input_format: FourCc,
        output_format: FourCc,
        dimensions: CvDimensions,
        roi_dimensions: Option<CvDimensions>,
    ) -> CvTimer {
        self.reset();
        self.metrics.input_format = Some(input_format);
        self.metrics.output_format = Some(output_format);
        self.metrics.dimensions = Some(dimensions);
        self.metrics.roi_dimensions = roi_dimensions;
        CvTimer::start(self.level)
    }

    pub fn begin_output_only(
        &mut self,
        output_format: FourCc,
        dimensions: CvDimensions,
        roi_dimensions: Option<CvDimensions>,
    ) -> CvTimer {
        self.reset();
        self.metrics.output_format = Some(output_format);
        self.metrics.dimensions = Some(dimensions);
        self.metrics.roi_dimensions = roi_dimensions;
        CvTimer::start(self.level)
    }

    pub fn finish(&mut self, timer: CvTimer) {
        if self.level.records_timing() {
            self.metrics.elapsed_ns = timer.elapsed_ns();
        }
    }

    pub fn select_path(&mut self, path: CvPathKind) {
        self.metrics.selected_path = path;
        if !self.level.records_summary() {
            return;
        }
        let kind = match path {
            CvPathKind::Native => CvEventKind::SelectedNativePath,
            CvPathKind::DerivedLuma => CvEventKind::SelectedDerivedLumaPath,
            CvPathKind::Converted => CvEventKind::ConvertedFormat,
            CvPathKind::MaterializedIntermediate => CvEventKind::AllocatedTemporary,
            CvPathKind::Unsupported => return,
        };
        self.push_event(kind, 0, 0);
    }

    pub fn select_backend(&mut self, backend: CvBackendKind) {
        self.metrics.selected_backend = backend;
        if self.level.records_summary() && backend != CvBackendKind::Unknown {
            self.push_event(CvEventKind::SelectedBackend, backend as u32, 0);
        }
    }

    pub fn reject_backend(&mut self, backend: CvBackendKind, reason_id: u32) {
        self.metrics.counters.fallback_paths =
            self.metrics.counters.fallback_paths.saturating_add(1);
        if self.level.records_summary() {
            self.push_event(CvEventKind::BackendRejected, backend as u32, reason_id);
        }
    }

    pub fn reject_path_by_policy(&mut self, required: CvPathPolicy, actual: CvPathKind) {
        self.metrics.counters.fallback_paths =
            self.metrics.counters.fallback_paths.saturating_add(1);
        if self.level.records_summary() {
            self.push_event(
                CvEventKind::PathRejectedByPolicy,
                required as u32,
                actual as u32,
            );
        }
    }

    pub fn record_fallback_path(&mut self, path_id: u32) {
        self.metrics.counters.fallback_paths =
            self.metrics.counters.fallback_paths.saturating_add(1);
        if self.level.records_summary() {
            self.push_event(CvEventKind::FallbackPath, path_id, 0);
        }
    }

    pub fn record_pixels(&mut self, input_pixels: u64, output_pixels: u64) {
        if self.level.records_summary() {
            self.metrics.counters.input_pixels_read = self
                .metrics
                .counters
                .input_pixels_read
                .saturating_add(input_pixels);
            self.metrics.counters.output_pixels_written = self
                .metrics
                .counters
                .output_pixels_written
                .saturating_add(output_pixels);
        }
    }

    pub fn record_io_bytes(&mut self, input_bytes: u64, output_bytes: u64) {
        if self.level.records_summary() {
            self.metrics.counters.input_bytes_read = self
                .metrics
                .counters
                .input_bytes_read
                .saturating_add(input_bytes);
            self.metrics.counters.output_bytes_written = self
                .metrics
                .counters
                .output_bytes_written
                .saturating_add(output_bytes);
        }
    }

    pub fn record_pair_input_bytes(&mut self, previous_bytes: u64, current_bytes: u64) {
        if self.level.records_summary() {
            self.metrics.counters.previous_input_bytes_read = self
                .metrics
                .counters
                .previous_input_bytes_read
                .saturating_add(previous_bytes);
            self.metrics.counters.input_bytes_read = self
                .metrics
                .counters
                .input_bytes_read
                .saturating_add(current_bytes);
        }
    }

    pub fn record_model_bytes(&mut self, bytes: u64) {
        if self.level.records_summary() {
            self.metrics.counters.model_bytes_read =
                self.metrics.counters.model_bytes_read.saturating_add(bytes);
        }
    }

    pub fn record_model_footprint_bytes(&mut self, bytes: u64) {
        if self.level.records_summary() {
            self.metrics.counters.model_footprint_bytes =
                self.metrics.counters.model_footprint_bytes.max(bytes);
        }
    }

    pub fn record_output_items(&mut self, items: u64) {
        if self.level.records_summary() {
            self.metrics.counters.output_items =
                self.metrics.counters.output_items.saturating_add(items);
        }
    }

    pub fn record_hierarchy_nodes(&mut self, nodes: u64) {
        if self.level.records_summary() {
            self.metrics.counters.hierarchy_nodes =
                self.metrics.counters.hierarchy_nodes.saturating_add(nodes);
        }
    }

    pub fn record_points_emitted(&mut self, points: u64) {
        if self.level.records_summary() {
            self.metrics.counters.points_emitted =
                self.metrics.counters.points_emitted.saturating_add(points);
        }
    }

    pub fn record_border_tracing(&mut self, borders: u64, pixels_visited: u64) {
        if self.level.records_summary() {
            self.metrics.counters.borders_followed = self
                .metrics
                .counters
                .borders_followed
                .saturating_add(borders);
            self.metrics.counters.border_pixels_visited = self
                .metrics
                .counters
                .border_pixels_visited
                .saturating_add(pixels_visited);
        }
    }

    pub fn record_queue_activity(&mut self, pushes: u64, pops: u64) {
        if self.level.records_summary() {
            self.metrics.counters.queue_pushes =
                self.metrics.counters.queue_pushes.saturating_add(pushes);
            self.metrics.counters.queue_pops =
                self.metrics.counters.queue_pops.saturating_add(pops);
        }
    }

    pub fn record_iteration_activity(
        &mut self,
        iterations: u64,
        active_pixels: u64,
        skipped_rows: u64,
        changed_pixels: u64,
    ) {
        if self.level.records_summary() {
            self.metrics.counters.iterations =
                self.metrics.counters.iterations.saturating_add(iterations);
            self.metrics.counters.active_pixels = self
                .metrics
                .counters
                .active_pixels
                .saturating_add(active_pixels);
            self.metrics.counters.skipped_rows = self
                .metrics
                .counters
                .skipped_rows
                .saturating_add(skipped_rows);
            self.metrics.counters.changed_pixels = self
                .metrics
                .counters
                .changed_pixels
                .saturating_add(changed_pixels);
        }
    }

    pub fn record_temporary_allocation(&mut self, bytes: usize) {
        self.metrics.counters.temporary_bytes_allocated = self
            .metrics
            .counters
            .temporary_bytes_allocated
            .saturating_add(bytes);
        self.metrics.counters.materializations =
            self.metrics.counters.materializations.saturating_add(1);
        if self.level.records_summary() {
            self.push_event(CvEventKind::AllocatedTemporary, bytes as u32, 0);
        }
    }

    pub fn record_borrowed_output(&mut self) {
        self.metrics.output_storage = CvOutputStorage::Borrowed;
        if self.level.records_summary() {
            self.push_event(CvEventKind::BorrowedOutput, 0, 0);
        }
    }

    pub fn record_allocated_output(&mut self, bytes: usize) {
        self.metrics.output_storage = CvOutputStorage::Allocated;
        self.metrics.counters.output_allocations =
            self.metrics.counters.output_allocations.saturating_add(1);
        self.metrics.counters.output_bytes_allocated = self
            .metrics
            .counters
            .output_bytes_allocated
            .saturating_add(bytes);
        if self.level.records_summary() {
            self.push_event(CvEventKind::AllocatedOutput, bytes as u32, 0);
        }
    }

    pub fn record_conversion(&mut self, from: FourCc, to: FourCc) {
        self.metrics.counters.conversions = self.metrics.counters.conversions.saturating_add(1);
        if self.level.records_summary() {
            self.push_event(CvEventKind::ConvertedFormat, from.to_u32(), to.to_u32());
        }
    }

    pub fn record_coefficient_policy(&mut self, policy_id: u32) {
        if self.level.records_summary() {
            self.push_event(CvEventKind::CoefficientPolicy, policy_id, 0);
        }
    }

    pub fn record_label_storage(&mut self, width_bits: u32, retained_bytes: usize) {
        if self.level.records_summary() {
            self.push_event(
                CvEventKind::SelectedLabelStorage,
                width_bits,
                retained_bytes.min(u32::MAX as usize) as u32,
            );
        }
    }

    pub fn record_scratch_high_water(&mut self, bytes: usize) {
        self.metrics.counters.scratch_high_water_bytes =
            self.metrics.counters.scratch_high_water_bytes.max(bytes);
        if self.level.records_detailed() {
            self.push_event(CvEventKind::ReusedScratch, bytes as u32, 0);
        }
    }

    pub fn record_retained_buffer_high_water(&mut self, bytes: usize) {
        self.metrics.counters.retained_buffer_high_water_bytes = self
            .metrics
            .counters
            .retained_buffer_high_water_bytes
            .max(bytes);
    }

    pub fn record_stage_timing(&mut self, stage_id: u16, elapsed_ns: u128) {
        if self.level.records_detailed() && self.metrics.stage_timings.len() < self.event_capacity {
            self.metrics.stage_timings.push(CvStageTiming {
                stage_id,
                elapsed_ns,
            });
        }
    }

    fn push_event(&mut self, kind: CvEventKind, a: u32, b: u32) {
        if self.metrics.events.len() < self.event_capacity {
            self.metrics.events.push(CvEvent { kind, a, b });
        }
    }
}

pub struct CvTimer {
    #[cfg(feature = "metrics")]
    start: Option<Instant>,
}

impl CvTimer {
    pub fn start(level: CvMetricsLevel) -> Self {
        #[cfg(feature = "metrics")]
        {
            Self {
                start: level.records_timing().then(Instant::now),
            }
        }
        #[cfg(not(feature = "metrics"))]
        {
            let _ = level;
            Self {}
        }
    }

    pub fn elapsed_ns(self) -> Option<u128> {
        #[cfg(feature = "metrics")]
        {
            self.start.map(|start| start.elapsed().as_nanos())
        }
        #[cfg(not(feature = "metrics"))]
        {
            None
        }
    }
}

pub trait CvInstrumentedOp {
    fn operation_id(&self) -> CvOperationId;
    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        &[]
    }
    fn metrics_level(&self) -> CvMetricsLevel;
    fn set_metrics_level(&mut self, level: CvMetricsLevel);
    fn path_policy(&self) -> CvPathPolicy;
    fn set_path_policy(&mut self, policy: CvPathPolicy);
    fn metrics(&self) -> &CvOperationMetrics;
    fn reset_metrics(&mut self);
}

pub fn cv_path_declaration(
    paths: &[CvPathDeclaration],
    input_format: FourCc,
    output_format: FourCc,
) -> Option<&CvPathDeclaration> {
    paths
        .iter()
        .find(|path| path.input_format == input_format && path.output_format == output_format)
}

pub fn global_metrics_level() -> CvMetricsLevel {
    metrics_level_from_u8(GLOBAL_METRICS_LEVEL.load(Ordering::Relaxed))
}

pub fn set_global_metrics_level(level: CvMetricsLevel) {
    GLOBAL_METRICS_LEVEL.store(level as u8, Ordering::Relaxed);
}

pub fn global_path_policy() -> CvPathPolicy {
    path_policy_from_u8(GLOBAL_PATH_POLICY.load(Ordering::Relaxed))
}

pub fn set_global_path_policy(policy: CvPathPolicy) {
    GLOBAL_PATH_POLICY.store(policy as u8, Ordering::Relaxed);
}

fn metrics_level_from_u8(value: u8) -> CvMetricsLevel {
    match value {
        1 => CvMetricsLevel::Timing,
        2 => CvMetricsLevel::Summary,
        3 => CvMetricsLevel::Detailed,
        4 => CvMetricsLevel::Trace,
        _ => CvMetricsLevel::Off,
    }
}

fn path_policy_from_u8(value: u8) -> CvPathPolicy {
    match value {
        1 => CvPathPolicy::PreferNative,
        2 => CvPathPolicy::RequireNative,
        3 => CvPathPolicy::AllowDerivedLuma,
        4 => CvPathPolicy::AllowMaterializedIntermediate,
        _ => CvPathPolicy::Auto,
    }
}

#[cfg(feature = "serde")]
mod serde_fourcc {
    use super::FourCc;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S>(value: &FourCc, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.to_u32().serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<FourCc, D::Error>
    where
        D: Deserializer<'de>,
    {
        u32::deserialize(deserializer).map(FourCc::from)
    }
}

#[cfg(feature = "serde")]
mod serde_optional_fourcc {
    use super::FourCc;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S>(value: &Option<FourCc>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.map(FourCc::to_u32).serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<FourCc>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<u32>::deserialize(deserializer).map(|value| value.map(FourCc::from))
    }
}

/// Canonical high-bit-depth scalar values shared by image crates.
///
/// Algorithm crates should use this type at API boundaries when a method can
/// accept more than 8-bit luma/color data but does not need to expose the
/// backing frame layout directly.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum HighBitDepthValue {
    Luma16(u16),
    DepthF32(f32),
    Rgb16 { r: u16, g: u16, b: u16 },
    Bgr16 { b: u16, g: u16, r: u16 },
}

impl HighBitDepthValue {
    pub fn channels(self) -> usize {
        match self {
            Self::Luma16(_) | Self::DepthF32(_) => 1,
            Self::Rgb16 { .. } | Self::Bgr16 { .. } => 3,
        }
    }
}

/// Canonical normalized scalar value used for interpolation, color conversion,
/// masks with soft confidence, and report-friendly scalar outputs.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NormalizedValue(pub f32);

impl NormalizedValue {
    pub const MIN: Self = Self(0.0);
    pub const MAX: Self = Self(1.0);

    pub fn new(value: f32) -> Option<Self> {
        value.is_finite().then_some(Self(value.clamp(0.0, 1.0)))
    }

    pub fn get(self) -> f32 {
        self.0
    }
}

/// Lightweight operation label attached to diagnostics and error conversion.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct OperationContext {
    pub crate_name: String,
    pub operation: String,
    pub stage: Option<String>,
}

impl OperationContext {
    pub fn new(crate_name: impl Into<String>, operation: impl Into<String>) -> Self {
        Self {
            crate_name: crate_name.into(),
            operation: operation.into(),
            stage: None,
        }
    }

    pub fn with_stage(mut self, stage: impl Into<String>) -> Self {
        self.stage = Some(stage.into());
        self
    }

    pub fn label(&self) -> String {
        match &self.stage {
            Some(stage) => format!("{}::{}::{stage}", self.crate_name, self.operation),
            None => format!("{}::{}", self.crate_name, self.operation),
        }
    }
}

/// Describes a temporary allocation request that failed or exceeded policy.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AllocationRequest {
    pub owner: String,
    pub name: String,
    pub element_type: String,
    pub elements: usize,
    pub bytes: usize,
}

impl AllocationRequest {
    pub fn new(
        owner: impl Into<String>,
        name: impl Into<String>,
        element_type: impl Into<String>,
        elements: usize,
        bytes_per_element: usize,
    ) -> Result<Self, EidosError> {
        let bytes =
            elements
                .checked_mul(bytes_per_element)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "allocation byte count overflowed",
                })?;
        Ok(Self {
            owner: owner.into(),
            name: name.into(),
            element_type: element_type.into(),
            elements,
            bytes,
        })
    }
}

macro_rules! raster_wrapper {
    ($name:ident, $role:expr, [$($format:pat),+ $(,)?]) => {
        #[repr(transparent)]
        pub struct $name {
            frame: FrameLease,
        }

        impl $name {
            /// Wraps a frame without validating that its descriptor matches this semantic role.
            ///
            /// The workspace forbids Rust `unsafe` code, so callers must treat this as the
            /// unchecked invariant boundary and prefer `try_from_frame` whenever the frame did
            /// not just come from a role-specific allocator.
            pub fn from_frame_unchecked(frame: FrameLease) -> Self {
                Self { frame }
            }

            pub fn try_from_frame(frame: FrameLease) -> Result<Self, EidosError> {
                let fourcc = frame.meta().format.code;
                if matches!(fourcc, $($format)|+) {
                    Ok(Self { frame })
                } else {
                    Err(EidosError::InvalidRasterRole {
                        role: $role,
                        fourcc,
                    })
                }
            }

            pub fn role(&self) -> RasterRole {
                $role
            }

            pub fn as_frame(&self) -> &FrameLease {
                &self.frame
            }

            pub fn as_frame_mut(&mut self) -> &mut FrameLease {
                &mut self.frame
            }

            pub fn into_frame(self) -> FrameLease {
                self.frame
            }
        }

        impl From<FrameLease> for $name {
            fn from(frame: FrameLease) -> Self {
                Self::from_frame_unchecked(frame)
            }
        }

        impl From<$name> for FrameLease {
            fn from(value: $name) -> Self {
                value.into_frame()
            }
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum RasterRole {
    Frame,
    Mask,
    Luma,
    Edge,
    Motion,
    HeatMap,
    Overlay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum EdgeEncoding {
    Magnitude,
    Binary,
    GradientX,
    GradientY,
}

raster_wrapper!(MaskFrame, RasterRole::Mask, [FourCc::R8, FourCc::GREY]);
raster_wrapper!(LumaFrame, RasterRole::Luma, [FourCc::R8, FourCc::GREY]);
raster_wrapper!(EdgeFrame, RasterRole::Edge, [FourCc::R8, FourCc::GREY]);
raster_wrapper!(MotionMask, RasterRole::Motion, [FourCc::R8, FourCc::GREY]);
raster_wrapper!(
    HeatMapFrame,
    RasterRole::HeatMap,
    [FourCc::R8, FourCc::GREY, FourCc::RGBA, FourCc::BGRA]
);
raster_wrapper!(
    OverlayFrame,
    RasterRole::Overlay,
    [
        FourCc::RG24,
        FourCc::RGB3,
        FourCc::BGR3,
        FourCc::BG24,
        FourCc::RGBA,
        FourCc::BGRA
    ]
);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct EidosId(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rgb8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const RED: Self = Self {
        r: 255,
        g: 0,
        b: 0,
        a: 255,
    };

    pub const GREEN: Self = Self {
        r: 0,
        g: 255,
        b: 0,
        a: 255,
    };

    pub const BLUE: Self = Self {
        r: 0,
        g: 0,
        b: 255,
        a: 255,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PixelValue {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: Option<u8>,
}

impl PixelValue {
    pub const fn luma(value: u8) -> Self {
        Self {
            r: value,
            g: value,
            b: value,
            a: None,
        }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: None }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r,
            g,
            b,
            a: Some(a),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum EidosError {
    #[error("invalid Eidos id")]
    InvalidId,
    #[error("unsupported frame format: {fourcc}")]
    UnsupportedFormat { fourcc: FourCc },
    #[error("frame is not host-readable: residency is {residency}")]
    FrameNotReadable { residency: FrameResidency },
    #[error("frame is not writable: mutability is {mutability:?}")]
    FrameNotWritable { mutability: FrameMutability },
    #[error("source and destination frames are incompatible: {reason}")]
    IncompatibleFrames { reason: &'static str },
    #[error("invalid raster role {role:?} for format {fourcc}")]
    InvalidRasterRole { role: RasterRole, fourcc: FourCc },
    #[error("invalid frame descriptor: {reason}")]
    InvalidFrameDescriptor { reason: &'static str },
    #[error("invalid frame layout: {reason}")]
    InvalidFrameLayout { reason: String },
    #[error("operation {context} failed: {reason}")]
    OperationFailed { context: String, reason: String },
    #[error(
        "allocation request {owner}::{name} for {elements} {element_type} elements ({bytes} bytes) failed"
    )]
    AllocationFailed {
        owner: String,
        name: String,
        element_type: String,
        elements: usize,
        bytes: usize,
    },
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<AllocationRequest> for EidosError {
    fn from(value: AllocationRequest) -> Self {
        Self::AllocationFailed {
            owner: value.owner,
            name: value.name,
            element_type: value.element_type,
            elements: value.elements,
            bytes: value.bytes,
        }
    }
}

impl From<FrameValidationError> for EidosError {
    fn from(value: FrameValidationError) -> Self {
        Self::InvalidFrameLayout {
            reason: value.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_frame(fourcc: FourCc) -> FrameLease {
        let resolution = Resolution::new(2, 1).expect("resolution");
        let format = MediaFormat::new(
            fourcc,
            resolution,
            fourcc
                .info()
                .default_color_space
                .unwrap_or(ColorSpace::Unknown),
        );
        let layout = plane_layout_with_stride(resolution.width, resolution.height, 2);
        let pool = BufferPool::with_limits(1, layout.len.max(1), 1);
        FrameLease::single_plane(FrameMeta::new(format, 0), pool.lease(), layout.len, 2)
    }

    #[test]
    fn wrapper_conversion_moves_frame_without_copying_storage() {
        let frame = test_frame(FourCc::R8);
        let ptr = frame.planes().pop().expect("plane").data().as_ptr();

        let mask = MaskFrame::try_from_frame(frame).expect("mask");
        let frame = mask.into_frame();

        assert_eq!(frame.planes().pop().expect("plane").data().as_ptr(), ptr);
    }

    #[test]
    fn normalized_values_clamp_and_reject_non_finite_inputs() {
        assert_eq!(NormalizedValue::new(-0.25), Some(NormalizedValue::MIN));
        assert_eq!(NormalizedValue::new(1.25), Some(NormalizedValue::MAX));
        assert!(NormalizedValue::new(f32::NAN).is_none());
    }

    #[test]
    fn high_bit_depth_values_and_allocation_requests_are_contract_types() {
        assert_eq!(HighBitDepthValue::Luma16(1024).channels(), 1);
        assert_eq!(HighBitDepthValue::DepthF32(0.5).channels(), 1);
        assert_eq!(HighBitDepthValue::Rgb16 { r: 1, g: 2, b: 3 }.channels(), 3);
        assert_eq!(HighBitDepthValue::Bgr16 { b: 1, g: 2, r: 3 }.channels(), 3);

        let err = EidosError::from(AllocationRequest {
            owner: "eidos-mask".to_string(),
            name: "labels".to_string(),
            element_type: "u32".to_string(),
            elements: 32,
            bytes: 128,
        });
        assert!(matches!(
            err,
            EidosError::AllocationFailed {
                owner,
                name,
                element_type,
                elements: 32,
                bytes: 128,
            } if owner == "eidos-mask" && name == "labels" && element_type == "u32"
        ));
    }

    #[test]
    fn operation_context_builds_stable_labels() {
        let context = OperationContext::new("eidos-mask", "threshold").with_stage("prepare");
        assert_eq!(context.label(), "eidos-mask::threshold::prepare");
    }

    #[test]
    fn x86_feature_set_reports_backend_labels() {
        let none = X86FeatureSet::default();
        assert_eq!(none.backend_label(X86Feature::Sse2), "scalar");
        assert_eq!(none.strongest_label(), "scalar");

        let ssse3 = X86FeatureSet {
            sse2: true,
            ssse3: true,
            sse41: false,
            avx2: false,
        };
        assert!(ssse3.supports(X86Feature::Sse2));
        assert!(ssse3.supports(X86Feature::Ssse3));
        assert_eq!(ssse3.backend_label(X86Feature::Ssse3), "x86-ssse3");
        assert_eq!(
            ssse3.backend_label_with_fallback(X86Feature::Avx2, X86Feature::Sse2),
            "x86-sse2"
        );

        let sse41_without_ssse3 = X86FeatureSet {
            sse2: true,
            ssse3: false,
            sse41: true,
            avx2: false,
        };
        assert!(!sse41_without_ssse3.supports(X86Feature::Sse41));

        let detected = detected_x86_features();
        assert!(matches!(
            detected.strongest_label(),
            "scalar" | "x86-sse2" | "x86-ssse3" | "x86-sse4.1" | "x86-avx2"
        ));
    }

    #[test]
    fn neon_feature_set_reports_backend_labels() {
        let none = NeonFeatureSet::default();
        assert_eq!(none.backend_label(NeonFeature::Neon), "scalar");
        assert_eq!(none.strongest_label(), "scalar");

        let neon = NeonFeatureSet { neon: true };
        assert!(neon.supports(NeonFeature::Neon));
        assert_eq!(neon.backend_label(NeonFeature::Neon), "neon");
        assert_eq!(neon.strongest_label(), "neon");

        let detected = detected_neon_features();
        assert!(matches!(detected.strongest_label(), "scalar" | "neon"));
    }

    #[test]
    fn cv_metrics_global_defaults_and_state_are_compact() {
        set_global_metrics_level(CvMetricsLevel::Summary);
        set_global_path_policy(CvPathPolicy::RequireNative);

        let mut state = CvMetricsState::new(CvOperationId::MaskThresholdLuma);
        assert_eq!(state.level(), CvMetricsLevel::Summary);
        assert_eq!(state.path_policy(), CvPathPolicy::RequireNative);

        let timer = state.begin(
            FourCc::R8,
            FourCc::R8,
            CvDimensions {
                width: 4,
                height: 2,
            },
            None,
        );
        state.select_path(CvPathKind::Native);
        state.select_backend(CvBackendKind::ScalarSpecialized);
        state.record_pixels(8, 8);
        state.record_io_bytes(16, 8);
        state.record_pair_input_bytes(4, 8);
        state.record_model_bytes(2);
        state.record_model_footprint_bytes(32);
        state.record_output_items(3);
        state.record_hierarchy_nodes(2);
        state.record_points_emitted(9);
        state.record_border_tracing(4, 11);
        state.record_queue_activity(5, 4);
        state.record_iteration_activity(7, 12, 6, 5);
        state.record_stage_timing(1, 10);
        state.finish(timer);

        let metrics = state.metrics();
        assert_eq!(metrics.operation_id, CvOperationId::MaskThresholdLuma);
        assert_eq!(metrics.selected_path, CvPathKind::Native);
        assert_eq!(metrics.selected_backend, CvBackendKind::ScalarSpecialized);
        assert_eq!(metrics.counters.input_pixels_read, 8);
        assert_eq!(metrics.counters.input_bytes_read, 24);
        assert_eq!(metrics.counters.previous_input_bytes_read, 4);
        assert_eq!(metrics.counters.model_bytes_read, 2);
        assert_eq!(metrics.counters.model_footprint_bytes, 32);
        assert_eq!(metrics.counters.output_bytes_written, 8);
        assert_eq!(metrics.counters.output_items, 3);
        assert_eq!(metrics.counters.hierarchy_nodes, 2);
        assert_eq!(metrics.counters.points_emitted, 9);
        assert_eq!(metrics.counters.borders_followed, 4);
        assert_eq!(metrics.counters.border_pixels_visited, 11);
        assert_eq!(metrics.counters.queue_pushes, 5);
        assert_eq!(metrics.counters.queue_pops, 4);
        assert_eq!(metrics.counters.iterations, 7);
        assert_eq!(metrics.counters.active_pixels, 12);
        assert_eq!(metrics.counters.skipped_rows, 6);
        assert_eq!(metrics.counters.changed_pixels, 5);
        assert!(metrics.stage_timings.is_empty());
        assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
        assert_eq!(metrics.events[1].kind, CvEventKind::SelectedBackend);

        state.set_level(CvMetricsLevel::Detailed);
        let timer = state.begin(
            FourCc::R8,
            FourCc::R8,
            CvDimensions {
                width: 4,
                height: 2,
            },
            None,
        );
        state.record_stage_timing(7, 100);
        state.finish(timer);
        assert_eq!(
            state.metrics().stage_timings,
            vec![CvStageTiming {
                stage_id: 7,
                elapsed_ns: 100
            }]
        );

        state.record_borrowed_output();
        assert_eq!(state.metrics().output_storage, CvOutputStorage::Borrowed);
        state.record_allocated_output(64);
        assert_eq!(state.metrics().output_storage, CvOutputStorage::Allocated);
        assert_eq!(state.metrics().counters.output_allocations, 1);
        assert_eq!(state.metrics().counters.output_bytes_allocated, 64);

        set_global_metrics_level(CvMetricsLevel::Off);
        set_global_path_policy(CvPathPolicy::Auto);
    }

    #[test]
    fn cv_path_declaration_finds_format_pair_without_running_operation() {
        const PATHS: &[CvPathDeclaration] = &[
            CvPathDeclaration::new(
                CvOperationId::MaskThresholdLuma,
                CvPathKind::Native,
                FourCc::R8,
                FourCc::R8,
                1,
                1,
            ),
            CvPathDeclaration::new(
                CvOperationId::MaskThresholdLuma,
                CvPathKind::DerivedLuma,
                FourCc::BGR3,
                FourCc::R8,
                3,
                1,
            ),
        ];

        let path = cv_path_declaration(PATHS, FourCc::BGR3, FourCc::R8).expect("path");
        assert_eq!(path.path_kind, CvPathKind::DerivedLuma);
        assert_eq!(path.io_shape.input_reads_per_pixel, 3);
        assert!(cv_path_declaration(PATHS, FourCc::NV12, FourCc::R8).is_none());
    }

    #[test]
    #[cfg(feature = "labels")]
    fn cv_observability_labels_are_feature_gated() {
        assert_eq!(CvOperationId::FilterBoxBlur.label(), "filter.box_blur");
        assert_eq!(CvPathKind::DerivedLuma.label(), "derived_luma");
        assert_eq!(CvBackendKind::X86Avx2.label(), "x86-avx2");
        assert_eq!(CvBackendKind::Neon.label(), "neon");
        assert_eq!(CvEventKind::ReusedScratch.label(), "reused_scratch");
        assert_eq!(CvOutputStorage::Allocated.label(), "allocated");
    }

    #[test]
    #[cfg(feature = "serde")]
    fn cv_observability_serde_uses_compact_numeric_ids() {
        let metrics = CvOperationMetrics {
            operation_id: CvOperationId::MaskThresholdLuma,
            selected_path: CvPathKind::Native,
            selected_backend: CvBackendKind::X86Sse2,
            input_format: Some(FourCc::R8),
            output_format: Some(FourCc::R8),
            dimensions: Some(CvDimensions {
                width: 4,
                height: 2,
            }),
            roi_dimensions: None,
            elapsed_ns: Some(100),
            output_storage: CvOutputStorage::Allocated,
            counters: CvOperationCounters {
                input_pixels_read: 8,
                output_pixels_written: 8,
                input_bytes_read: 8,
                output_bytes_written: 8,
                output_bytes_allocated: 8,
                output_allocations: 1,
                ..CvOperationCounters::default()
            },
            stage_timings: vec![CvStageTiming {
                stage_id: 1,
                elapsed_ns: 10,
            }],
            events: vec![CvEvent {
                kind: CvEventKind::SelectedNativePath,
                a: 0,
                b: 0,
            }],
        };

        let encoded = serde_json::to_string(&metrics).expect("encode metrics");
        assert!(encoded.contains("\"operation_id\":1000"));
        assert!(encoded.contains("\"selected_path\":1"));
        assert!(encoded.contains("\"selected_backend\":3"));
        assert!(encoded.contains("\"output_storage\":2"));
        assert!(encoded.contains("\"kind\":1"));
        assert!(!encoded.contains("MaskThresholdLuma"));

        let decoded: CvOperationMetrics = serde_json::from_str(&encoded).expect("decode metrics");
        assert_eq!(decoded, metrics);
    }

    #[test]
    fn allocation_request_reports_checked_byte_count() {
        let request =
            AllocationRequest::new("eidos-scratch", "labels", "u32", 32, 4).expect("request");
        assert_eq!(request.bytes, 128);
        assert!(matches!(
            EidosError::from(request),
            EidosError::AllocationFailed { bytes: 128, .. }
        ));
    }

    #[test]
    fn wrapper_constructor_rejects_wrong_role_format() {
        let frame = test_frame(FourCc::RGBA);

        let err = match MaskFrame::try_from_frame(frame) {
            Ok(_) => panic!("RGBA is not a mask"),
            Err(err) => err,
        };

        assert!(matches!(
            err,
            EidosError::InvalidRasterRole {
                role: RasterRole::Mask,
                fourcc: FourCc::RGBA
            }
        ));
    }

    #[test]
    fn error_formatting_is_specific() {
        let err = EidosError::UnsupportedFormat {
            fourcc: FourCc::RGBA,
        };

        assert_eq!(err.to_string(), "unsupported frame format: RGBA");
    }
}
