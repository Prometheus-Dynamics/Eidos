#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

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
    MotionSceneChange = 4_011,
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
    SamplingPatchExtractor = 7_001,
    SamplingRemapper = 7_002,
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
            4_011 => Ok(Self::MotionSceneChange),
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
            7_001 => Ok(Self::SamplingPatchExtractor),
            7_002 => Ok(Self::SamplingRemapper),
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
    PortableSimd = 8,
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
            Self::PortableSimd => "portable-simd",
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
            8 => Ok(Self::PortableSimd),
            value => Err(serde::de::Error::custom(format!(
                "unknown CvBackendKind id {value}"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CvParallelismKind {
    #[default]
    Unknown = 0,
    Serial = 1,
    Rayon = 2,
}

impl CvParallelismKind {
    #[cfg(feature = "labels")]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Serial => "serial",
            Self::Rayon => "rayon",
        }
    }
}

#[cfg(feature = "serde")]
impl Serialize for CvParallelismKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for CvParallelismKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u8::deserialize(deserializer)? {
            0 => Ok(Self::Unknown),
            1 => Ok(Self::Serial),
            2 => Ok(Self::Rayon),
            value => Err(serde::de::Error::custom(format!(
                "unknown CvParallelismKind id {value}"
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
