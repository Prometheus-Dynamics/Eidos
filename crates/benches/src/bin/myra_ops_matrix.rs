//! Expanded scalar image-operation/format matrix used by the OpenCV 5 reference suite.
//!
//! Decode, source conversion, facade construction, destination allocation, and
//! checksum traversal are outside timed regions. Every timed cell reuses one
//! facade and destination after warmup. The companion OpenCV runner includes
//! packed/YUYV-to-luma conversion inside its timed derived-luma cells because
//! Eidos performs that derivation inside the operation call.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::hint::black_box;
use std::io::{self, Write as _};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eidos_benches::{
    CompiledRouteProfile, HEAP_CSV_COLUMNS, HEAP_PROBE_DEFINITION, HeapCellStats,
    MATRIX_SIZE_MANIFEST_HEADER, MYRA_EXPECTED_MATRIX_CELL_COUNT, MYRA_OPERATION_VARIANTS,
    MatrixInputSize, MatrixSizeRequest, MyraMatrixCell, RouteSidecarCollector, backend_probe_csv,
    backend_probe_enabled, derive_matrix_input, enable_backend_probe, expected_myra_matrix_cells,
    heap_counter, heap_setup_checkpoint, matrix_size_manifest_row, parse_matrix_size_requests,
    probe_cell_backend, registered_myra_route_sidecar_declarations, resolve_matrix_sizes,
};
use eidos_color::{ApplyMaskArgs, MaskApplicator, MergeMasks, MergeMasksArgs};
use eidos_color::{
    ChannelSwap, ColorAdjust, ColorAdjustArgs, ColorAdjustConfig, ColorConvertArgs, ColorMask,
    ColorMaskArgs, ColorMaskConfig, ColorToLuma, ColorToLumaArgs, HsvToRgbFrame,
    InPlaceChannelSwap, LabToRgbFrame, RgbToHsvFrame, RgbToLabFrame, RgbToYcbcrFrame,
    YcbcrToRgbFrame,
};
use eidos_core::{
    CvInstrumentedOp, CvOperationMetrics, EdgeFrame, FourCc, FrameLease, FrameLeaseCompat as _,
    HeatMapFrame, LumaFrame, MaskFrame, MotionMask,
};
use eidos_filter::{
    ApplyLut, BilateralConfig, BilateralFilter, BilateralSpatialSupport, BlurConfig, BorderMode,
    BoxBlur, Clahe, Clahe64, ClaheConfig, ContrastStretch, ContrastStretchConfig,
    ConvolutionConfig, ConvolveLuma, ConvolveLumaF32, DifferenceOfGaussians,
    DifferenceOfGaussiansConfig, EdgeArgs, EdgeConfig, EdgeKernel, EdgeLuma, EqualizeHistogram,
    F32KernelConfig, F32KernelPlan, FrameToFrameArgs, FrameToOwnedPyramidArgs, GammaConfig,
    GammaCorrection, GaussianBlur, HighBoostConfig, HighBoostSharpen, ImagePyramid,
    ImagePyramidConfig, ImagePyramidOutput, KernelNormalization, LaplacianOfGaussian,
    LaplacianOfGaussianConfig, LocalFilter, LocalFilterConfig, LocalFilterMode, LogIntensityConfig,
    LogIntensityCorrection, LumaInPlaceArgs, LutArgs, MedianBlur, MinMaxNormalize, SobelEdges,
    SpeckleDenoise, SpeckleDenoiseConfig, UnsharpMask, UnsharpMaskConfig,
};
use eidos_geometry::{
    AffineTransform, CropArgs, FlipArgs, FlipAxis, FrameCropper, FrameFlipper, FrameRotator,
    FrameWarper, Interpolation, NearestResizer, PerspectiveTransform, PointF, RectI, RemapArgs,
    Remapper, ResizeArgs, RotateArgs, Rotation, WarpAffineArgs, WarpPerspectiveArgs,
};
use eidos_mask::{
    AdaptiveGaussianThreshold, AdaptiveMeanThreshold, AdaptiveThresholdConfig, GrayscaleArithmetic,
    GrayscaleArithmeticArgs, GrayscaleArithmeticConfig, GrayscaleArithmeticOp,
    GrayscaleMorphology3x3, GrayscaleMorphology3x3Args, GrayscaleMorphology3x3Config,
    GrayscaleMorphology3x3Op, InvertMask, InvertMaskArgs, MaskCombine, MaskCombineArgs,
    MaskCombineOp, Morphology, MorphologyArgs, MorphologyConfig, MorphologyOp, OtsuThreshold,
    OtsuThresholdArgs, ThresholdArgs, ThresholdConfig, ThresholdLuma, TriangleThreshold,
};
use eidos_mask::{
    AreaCleanupConfig, MaskDownscale, MaskDownscaleArgs, MaskDownscaleConfig, RemoveSmallNoise,
};
use eidos_mask::{
    BorderClear, DistanceMetric, DistanceTransform, DistanceTransformArgs, FloodFillOutputArgs,
    FloodFillOutputMode, HitOrMiss, HitOrMissArgs, HitOrMissKernel, HitOrMissValue, HoleFill,
    MaskCopy, MaskCopyArgs, MaskInPlaceArgs, SeededFloodFill, SeededFloodFillConfig,
};
use eidos_motion::{
    AbsoluteDifference, AbsoluteDifferenceArgs, BackgroundShadowPolicy, BackgroundUpdatePolicy,
    DifferenceMode, FrameDifference, FrameDifferenceArgs, FrameDifferenceConfig, HeatMapFade,
    HeatMapFadeArgs, HeatMapFadeConfig, HighlightColor, HighlightMotionArgs, HighlightMotionConfig,
    MotionHighlightBlendMode, MotionHighlighter, MotionTrail, MotionTrailArgs, MotionTrailConfig,
    RunningAverageBackground, RunningAverageBackgroundArgs, RunningAverageBackgroundConfig,
    RunningVarianceBackground, RunningVarianceBackgroundArgs, RunningVarianceBackgroundConfig,
    ThresholdDifference, ThresholdDifferenceConfig,
};
use image::{GrayImage, RgbImage};
use sha2::{Digest, Sha256};

type AnyError = Box<dyn Error>;
type BenchResult<T> = Result<T, AnyError>;

const FNV_OFFSET: u64 = 14_695_981_039_346_656_037;
const FNV_PRIME: u64 = 1_099_511_628_211;
const IMPLEMENTATION: &str = match (
    cfg!(feature = "simd"),
    cfg!(feature = "x86"),
    cfg!(feature = "neon"),
    cfg!(feature = "rayon"),
) {
    (false, false, false, false) => "eidos-scalar",
    (false, false, false, true) => "eidos-rayon",
    (false, false, true, false) => "eidos-neon",
    (false, false, true, true) => "eidos-neon+rayon",
    (false, true, false, false) => "eidos-x86",
    (false, true, false, true) => "eidos-x86+rayon",
    (false, true, true, false) => "eidos-x86+neon",
    (false, true, true, true) => "eidos-x86+neon+rayon",
    (true, false, false, false) => "eidos-simd",
    (true, false, false, true) => "eidos-simd+rayon",
    (true, false, true, false) => "eidos-simd+neon",
    (true, false, true, true) => "eidos-simd+neon+rayon",
    (true, true, false, false) => "eidos-x86+simd",
    (true, true, false, true) => "eidos-x86+simd+rayon",
    (true, true, true, false) => "eidos-x86+simd+neon",
    (true, true, true, true) => "eidos-x86+simd+neon+rayon",
};
const AFFINE_TRANSLATE_X: f32 = 7.0;
const AFFINE_TRANSLATE_Y: f32 = -5.0;
const AFFINE_SHEAR: AffineTransform = AffineTransform {
    m: [[1.0, 0.03125, 7.25], [-0.015625, 1.0, -4.75]],
};
const PERSPECTIVE_KEYSTONE: PerspectiveTransform = PerspectiveTransform {
    m: [
        [1.0, 0.03125, 7.25],
        [-0.015625, 1.0, -4.75],
        [0.000_122_070_31, -0.000_061_035_156, 1.0],
    ],
};
const SHARPEN_KERNEL: &[i16; 9] = &[0, -1, 0, -1, 5, -1, 0, -1, 0];
const FULL_MATRIX_NAMED_OPERATION_VARIANTS: usize = MYRA_OPERATION_VARIANTS.len();
const FULL_MATRIX_CELL_COUNT: usize = MYRA_EXPECTED_MATRIX_CELL_COUNT;
const IN_PLACE_RESET_BANK_CAPACITY: usize = 4;
const PYRAMID_LEVELS: usize = 4;
const MOTION_MASK_THRESHOLD: u8 = 8;
const REFERENCE_KIND_VOCABULARY: &str = "opencv_primitive|opencv_primitive_pipeline|opencv_conversion_plus_primitive|opencv_conversion_plus_pipeline|no_direct_equivalent";

const LUMA_OPERATIONS: &[&str] = &[
    "threshold_fixed_64",
    "threshold_fixed_128",
    "threshold_fixed_192",
    "threshold_otsu",
    "threshold_triangle",
    "threshold_adaptive_mean_block7_c5",
    "threshold_adaptive_mean_radius8_c5",
    "threshold_adaptive_gaussian_block7_c5",
    "box_blur_3x3",
    "box_blur_5x5",
    "box_blur_7x7",
    "gaussian_binomial_3x3",
    "gaussian_binomial_5x5",
    "gaussian_binomial_7x7",
    "median_3x3_clamp",
    "median_5x5_clamp",
    "median_7x7_clamp",
    "sharpen_cross_3x3_clamp",
    "sobel_l1_div4",
    "prewitt_l1_div3",
    "scharr_l1_div16",
    "laplacian_cross_abs",
    "roberts_l1",
    "bilateral_disc_3x3_sigma_space1p5_color16",
];
const GEOMETRY_OPERATIONS: &[&str] = &[
    "resize_nearest_half",
    "resize_area_half_2x2",
    "resize_linear_half",
    "resize_nearest_quarter",
    "resize_area_quarter_4x4",
    "resize_nearest_double",
    "resize_linear_double",
    "flip_horizontal",
    "flip_vertical",
    "flip_both",
    "rotate_90",
    "rotate_180",
    "rotate_270",
    "center_crop_half",
    "warp_affine_translate_nearest_replicate",
    "warp_affine_translate_linear_replicate",
    "warp_affine_shear_nearest_replicate",
    "warp_affine_shear_linear_replicate",
    "warp_perspective_keystone_nearest_replicate",
    "warp_perspective_keystone_linear_replicate",
    "remap_checker_offset_nearest_replicate",
    "remap_checker_offset_linear_replicate",
    "warp_affine_shear_linear_fixed_replicate",
    "warp_perspective_keystone_linear_fixed_replicate",
    "remap_checker_offset_linear_fixed_replicate",
];

const LUMA_ARITHMETIC_OPERATIONS: &[(GrayscaleArithmeticOp, &str)] = &[
    (
        GrayscaleArithmeticOp::AbsDiff,
        "grayscale_absdiff_shifted_replicate_1px",
    ),
    (
        GrayscaleArithmeticOp::SaturatingAdd,
        "grayscale_add_saturating_shifted_replicate_1px",
    ),
    (
        GrayscaleArithmeticOp::SaturatingSubtract,
        "grayscale_subtract_saturating_shifted_replicate_1px",
    ),
    (
        GrayscaleArithmeticOp::Min,
        "grayscale_min_shifted_replicate_1px",
    ),
    (
        GrayscaleArithmeticOp::Max,
        "grayscale_max_shifted_replicate_1px",
    ),
];
const LUMA_ADJUST_OPERATIONS: &[&str] = &[
    "equalize_histogram",
    "lut_invert",
    "gamma_correction_0p5",
    "gamma_correction_2p0",
    "log_intensity_gain10",
    "log_intensity_gain100",
    "contrast_stretch_32_224",
    "minmax_normalize",
];
const COLOR_ADJUST_OPERATION: &str = "color_adjust_brightness8_contrast1p05";
const COLOR_TO_LUMA_OPERATION: &str = "color_to_luma_rec601";
const COLORSPACE_OPERATIONS: &[(PackedColorspaceOperation, &str)] = &[
    (PackedColorspaceOperation::RgbToHsv, "rgb_to_hsv"),
    (PackedColorspaceOperation::HsvToRgb, "hsv_to_rgb"),
    (PackedColorspaceOperation::RgbToYcbcr, "rgb_to_ycbcr"),
    (PackedColorspaceOperation::YcbcrToRgb, "ycbcr_to_rgb"),
    (PackedColorspaceOperation::RgbToLab, "rgb_to_lab"),
    (PackedColorspaceOperation::LabToRgb, "lab_to_rgb"),
];
const PYRAMID_OPERATION: &str = "build_pyramid";
const UNSHARP_OPERATION: &str = "unsharp_mask";
const HIGH_BOOST_OPERATION: &str = "high_boost_sharpen";
const MORPHOLOGY_OPERATIONS: &[MorphologySpec] = &[
    MorphologySpec::new(MorphologyOp::Erode, 1, "morphology_erode_binary_3x3"),
    MorphologySpec::new(MorphologyOp::Dilate, 1, "morphology_dilate_binary_3x3"),
    MorphologySpec::new(MorphologyOp::Open, 1, "morphology_open_binary_3x3"),
    MorphologySpec::new(MorphologyOp::Close, 1, "morphology_close_binary_3x3"),
    MorphologySpec::new(MorphologyOp::Gradient, 1, "morphology_gradient_binary_3x3"),
    MorphologySpec::new(MorphologyOp::TopHat, 1, "morphology_tophat_binary_3x3"),
    MorphologySpec::new(MorphologyOp::BlackHat, 1, "morphology_blackhat_binary_3x3"),
    MorphologySpec::new(MorphologyOp::Erode, 2, "morphology_erode_binary_5x5"),
    MorphologySpec::new(MorphologyOp::Dilate, 2, "morphology_dilate_binary_5x5"),
    MorphologySpec::new(MorphologyOp::Open, 2, "morphology_open_binary_5x5"),
    MorphologySpec::new(MorphologyOp::Close, 2, "morphology_close_binary_5x5"),
    MorphologySpec::new(MorphologyOp::Gradient, 2, "morphology_gradient_binary_5x5"),
    MorphologySpec::new(MorphologyOp::TopHat, 2, "morphology_tophat_binary_5x5"),
    MorphologySpec::new(MorphologyOp::BlackHat, 2, "morphology_blackhat_binary_5x5"),
];

const MASK_COMBINE_OPERATIONS: &[(MaskCombineOp, &str)] = &[
    (MaskCombineOp::And, "mask_and_shifted"),
    (MaskCombineOp::Or, "mask_or_shifted"),
    (MaskCombineOp::Xor, "mask_xor_shifted"),
    (MaskCombineOp::Subtract, "mask_subtract_shifted"),
];

const MOTION_OPERATION: &str = "absdiff_shifted_replicate_1px";
const FILTER_OPERATIONS: &[&str] = &[
    "convolve_luma_f32_emboss3x3_offset128_clamp",
    "local_min_radius2_clamp",
    "local_max_radius2_clamp",
    "local_range_radius2_clamp",
    "speckle_radius1_threshold16_clamp",
    "difference_of_gaussians_radius1_radius2_clamp",
    "laplacian_of_gaussian_radius1_clamp",
];
const CLAHE_OPERATION: &str = "clahe_tile8x8_clip4";
const CLAHE64_OPERATION: &str = "clahe64_tile8x8_clip4_bitshift2";
const GRAYSCALE_MORPHOLOGY_OPERATIONS: &[(GrayscaleMorphology3x3Op, &str)] = &[
    (
        GrayscaleMorphology3x3Op::Erode,
        "grayscale_morphology_erode_3x3",
    ),
    (
        GrayscaleMorphology3x3Op::Dilate,
        "grayscale_morphology_dilate_3x3",
    ),
    (
        GrayscaleMorphology3x3Op::Gradient,
        "grayscale_morphology_gradient_3x3",
    ),
];
const MASK_INVERT_OPERATION: &str = "mask_invert";
const FRAME_DIFFERENCE_OPERATION: &str = "frame_difference_threshold16_absolute";
const THRESHOLD_DIFFERENCE_OPERATION: &str = "threshold_difference_low16_high32_hysteresis3x3";
const RUNNING_AVERAGE_BACKGROUND_OPERATION: &str =
    "running_average_background_alpha0p05_threshold16";
const RUNNING_VARIANCE_BACKGROUND_OPERATION: &str =
    "running_variance_background_alpha0p05_variance0p05_sigma3_threshold16";
const MOTION_TRAIL_OPERATION: &str = "motion_trail_add32_decay4";
const HEATMAP_FADE_OPERATION: &str = "heatmap_fade_decay8";
const MOTION_HIGHLIGHT_OPERATIONS: &[(MotionHighlightBlendMode, &str)] = &[
    (
        MotionHighlightBlendMode::Replace,
        "motion_highlight_replace_red",
    ),
    (
        MotionHighlightBlendMode::SourceOver,
        "motion_highlight_source_over_red",
    ),
    (
        MotionHighlightBlendMode::Additive,
        "motion_highlight_additive_red",
    ),
];
const CHANNEL_SWAP_OPERATION: &str = "channel_swap";
const IN_PLACE_CHANNEL_SWAP_OPERATION: &str = "in_place_channel_swap";
const COLOR_MASK_LUMA_OPERATION: &str = "threshold_color_luma64_192";
const MERGE_MASKS_OPERATION: &str = "merge_masks_shifted";
const APPLY_MASK_OPERATION: &str = "apply_mask_luma128";
const MASK_DOWNSCALE_OPERATION: &str = "mask_downscale_half_floor";
const REMOVE_SMALL_NOISE_OPERATION: &str = "remove_small_noise_area16";
/// Binary-mask topology variants over the thresholded Myra mask. Every cell is
/// same-format R8 or GREY; the last two run in place from a reset bank.
const MASK_TOPOLOGY_OPERATIONS: &[&str] = &[
    "mask_copy",
    "distance_transform_l1",
    "distance_transform_cityblock",
    "distance_transform_chessboard",
    "distance_transform_l2",
    "hit_or_miss_vertical_line3x3",
    "flood_fill_seeded_center",
    "clear_border",
    "fill_holes",
];

#[derive(Clone, Copy, Debug)]
enum PackedColorspaceOperation {
    RgbToHsv,
    HsvToRgb,
    RgbToYcbcr,
    YcbcrToRgb,
    RgbToLab,
    LabToRgb,
}

enum PackedColorspaceFacade {
    RgbToHsv(RgbToHsvFrame),
    HsvToRgb(HsvToRgbFrame),
    RgbToYcbcr(RgbToYcbcrFrame),
    YcbcrToRgb(YcbcrToRgbFrame),
    RgbToLab(RgbToLabFrame),
    LabToRgb(LabToRgbFrame),
}

enum SharpenFacade {
    Unsharp(UnsharpMask),
    HighBoost(HighBoostSharpen),
}

impl SharpenFacade {
    fn new(operation: &str) -> BenchResult<Self> {
        match operation {
            UNSHARP_OPERATION => Ok(Self::Unsharp(UnsharpMask::new(UnsharpMaskConfig {
                radius: 1,
                amount: 0.75,
                border: BorderMode::Clamp,
            }))),
            HIGH_BOOST_OPERATION => Ok(Self::HighBoost(HighBoostSharpen::new(HighBoostConfig {
                radius: 1,
                boost: 1.5,
                border: BorderMode::Clamp,
            }))),
            _ => Err(invalid_input(format!("unknown sharpen operation {operation}")).into()),
        }
    }

    fn apply(&mut self, frame: &mut LumaFrame) -> eidos_filter::EidosResult<()> {
        match self {
            Self::Unsharp(op) => op.apply(LumaInPlaceArgs { frame }),
            Self::HighBoost(op) => op.apply(LumaInPlaceArgs { frame }),
        }
    }
}

#[allow(clippy::large_enum_variant)]
enum ExpandedFilterFacade {
    ConvolveF32(ConvolveLumaF32),
    Local(LocalFilter),
    Speckle(SpeckleDenoise),
    DifferenceOfGaussians(DifferenceOfGaussians),
}

impl ExpandedFilterFacade {
    fn new(operation: &str) -> BenchResult<Self> {
        match operation {
            "convolve_luma_f32_emboss3x3_offset128_clamp" => {
                let plan = F32KernelPlan::new(F32KernelConfig {
                    kernel: vec![-2.0, -1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 2.0],
                    width: 3,
                    height: 3,
                    anchor_x: 1,
                    anchor_y: 1,
                    scale: 1.0,
                    offset: 128.0,
                    border: BorderMode::Clamp,
                })?;
                Ok(Self::ConvolveF32(ConvolveLumaF32::new(plan)))
            }
            "local_min_radius2_clamp" => Ok(Self::Local(LocalFilter::new(LocalFilterConfig {
                radius: 2,
                mode: LocalFilterMode::Min,
                border: BorderMode::Clamp,
            }))),
            "local_max_radius2_clamp" => Ok(Self::Local(LocalFilter::new(LocalFilterConfig {
                radius: 2,
                mode: LocalFilterMode::Max,
                border: BorderMode::Clamp,
            }))),
            "local_range_radius2_clamp" => Ok(Self::Local(LocalFilter::new(LocalFilterConfig {
                radius: 2,
                mode: LocalFilterMode::Range,
                border: BorderMode::Clamp,
            }))),
            "speckle_radius1_threshold16_clamp" => {
                Ok(Self::Speckle(SpeckleDenoise::new(SpeckleDenoiseConfig {
                    radius: 1,
                    threshold: 16,
                    border: BorderMode::Clamp,
                })))
            }
            "difference_of_gaussians_radius1_radius2_clamp" => Ok(Self::DifferenceOfGaussians(
                DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
                    small_radius: 1,
                    large_radius: 2,
                    border: BorderMode::Clamp,
                }),
            )),
            _ => {
                Err(invalid_input(format!("unknown expanded filter operation {operation}")).into())
            }
        }
    }

    fn apply(&mut self, src: &FrameLease, dst: &mut LumaFrame) -> eidos_filter::EidosResult<()> {
        let args = FrameToFrameArgs {
            src: src.into(),
            dst,
        };
        match self {
            Self::ConvolveF32(op) => op.apply(args),
            Self::Local(op) => op.apply(args),
            Self::Speckle(op) => op.apply(args),
            Self::DifferenceOfGaussians(op) => op.apply(args),
        }
    }

    fn route_metrics(&self) -> Option<&CvOperationMetrics> {
        match self {
            Self::Speckle(op) => Some(op.metrics()),
            Self::ConvolveF32(_) | Self::Local(_) | Self::DifferenceOfGaussians(_) => None,
        }
    }
}

#[allow(clippy::large_enum_variant)]
enum ClaheFacade {
    Standard(Clahe),
    Bins64(Clahe64),
}

impl ClaheFacade {
    fn new(operation: &str) -> BenchResult<Self> {
        let config = ClaheConfig::pixel_tiles(8, 8, 4);
        match operation {
            CLAHE_OPERATION => Ok(Self::Standard(Clahe::new(config))),
            CLAHE64_OPERATION => Ok(Self::Bins64(Clahe64::new(config))),
            _ => Err(invalid_input(format!("unknown CLAHE operation {operation}")).into()),
        }
    }

    fn apply(&mut self, frame: &mut LumaFrame) -> eidos_filter::EidosResult<()> {
        match self {
            Self::Standard(op) => op.apply(LumaInPlaceArgs { frame }),
            Self::Bins64(op) => op.apply(LumaInPlaceArgs { frame }),
        }
    }
}

impl PackedColorspaceFacade {
    fn new(operation: PackedColorspaceOperation) -> Self {
        match operation {
            PackedColorspaceOperation::RgbToHsv => Self::RgbToHsv(RgbToHsvFrame::new()),
            PackedColorspaceOperation::HsvToRgb => Self::HsvToRgb(HsvToRgbFrame::new()),
            PackedColorspaceOperation::RgbToYcbcr => Self::RgbToYcbcr(RgbToYcbcrFrame::new()),
            PackedColorspaceOperation::YcbcrToRgb => Self::YcbcrToRgb(YcbcrToRgbFrame::new()),
            PackedColorspaceOperation::RgbToLab => Self::RgbToLab(RgbToLabFrame::new()),
            PackedColorspaceOperation::LabToRgb => Self::LabToRgb(LabToRgbFrame::new()),
        }
    }

    fn apply(&mut self, src: &FrameLease, dst: &mut FrameLease) -> eidos_color::EidosResult<()> {
        let args = ColorConvertArgs {
            src: src.into(),
            dst,
        };
        match self {
            Self::RgbToHsv(op) => op.apply(args),
            Self::HsvToRgb(op) => op.apply(args),
            Self::RgbToYcbcr(op) => op.apply(args),
            Self::YcbcrToRgb(op) => op.apply(args),
            Self::RgbToLab(op) => op.apply(args),
            Self::LabToRgb(op) => op.apply(args),
        }
    }
}

#[derive(Clone, Copy)]
struct MorphologySpec {
    op: MorphologyOp,
    radius: usize,
    name: &'static str,
}

impl MorphologySpec {
    const fn new(op: MorphologyOp, radius: usize, name: &'static str) -> Self {
        Self { op, radius, name }
    }
}

#[derive(Clone, Copy, Debug)]
struct FormatSpec {
    name: &'static str,
    fourcc: FourCc,
    bytes_per_pixel: usize,
}

const R8_FORMAT: FormatSpec = FormatSpec {
    name: "R8",
    fourcc: FourCc::R8,
    bytes_per_pixel: 1,
};
const GREY_FORMAT: FormatSpec = FormatSpec {
    name: "GREY",
    fourcc: FourCc::GREY,
    bytes_per_pixel: 1,
};
const PACKED_FORMATS: &[FormatSpec] = &[
    FormatSpec {
        name: "RG24",
        fourcc: FourCc::RG24,
        bytes_per_pixel: 3,
    },
    FormatSpec {
        name: "RGB3",
        fourcc: FourCc::RGB3,
        bytes_per_pixel: 3,
    },
    FormatSpec {
        name: "BGR3",
        fourcc: FourCc::BGR3,
        bytes_per_pixel: 3,
    },
    FormatSpec {
        name: "BG24",
        fourcc: FourCc::BG24,
        bytes_per_pixel: 3,
    },
    FormatSpec {
        name: "RGBA",
        fourcc: FourCc::RGBA,
        bytes_per_pixel: 4,
    },
    FormatSpec {
        name: "BGRA",
        fourcc: FourCc::BGRA,
        bytes_per_pixel: 4,
    },
];
const LUMA_INPUT_FORMATS: &[FormatSpec] = &[
    R8_FORMAT,
    GREY_FORMAT,
    FormatSpec {
        name: "NV12",
        fourcc: FourCc::NV12,
        bytes_per_pixel: 1,
    },
    FormatSpec {
        name: "YUYV",
        fourcc: FourCc::YUYV,
        bytes_per_pixel: 2,
    },
    PACKED_FORMATS[0],
    PACKED_FORMATS[1],
    PACKED_FORMATS[2],
    PACKED_FORMATS[3],
    PACKED_FORMATS[4],
    PACKED_FORMATS[5],
];
const DIRECT_FORMATS: &[FormatSpec] = &[
    R8_FORMAT,
    GREY_FORMAT,
    PACKED_FORMATS[0],
    PACKED_FORMATS[1],
    PACKED_FORMATS[2],
    PACKED_FORMATS[3],
    PACKED_FORMATS[4],
    PACKED_FORMATS[5],
];
const LUMA_OUTPUT_FORMATS: &[FormatSpec] = &[R8_FORMAT, GREY_FORMAT];

#[derive(Debug)]
struct Args {
    input: PathBuf,
    csv_out: Option<PathBuf>,
    expected_cells_out: Option<PathBuf>,
    route_sidecar_out: Option<PathBuf>,
    canonical_rgb_out: Option<PathBuf>,
    canonical_luma_out: Option<PathBuf>,
    backend_sidecar_out: Option<PathBuf>,
    luma_input: Option<PathBuf>,
    expect_size: Option<MatrixInputSize>,
    derive_sizes: Option<Vec<MatrixSizeRequest>>,
    derive_dir: Option<PathBuf>,
    variants_out: Option<PathBuf>,
    samples: usize,
    warmup: u64,
    min_sample_time: Duration,
    max_batch: u64,
    categories: Option<BTreeSet<String>>,
    operations: Option<BTreeSet<String>>,
    formats: Option<BTreeSet<String>>,
}

#[derive(Clone, Copy, Debug)]
struct Dimensions {
    input_width: u32,
    input_height: u32,
    output_width: u32,
    output_height: u32,
}

impl Dimensions {
    const fn full(width: u32, height: u32) -> Self {
        Self {
            input_width: width,
            input_height: height,
            output_width: width,
            output_height: height,
        }
    }

    const fn output(width: u32, height: u32, output_width: u32, output_height: u32) -> Self {
        Self {
            input_width: width,
            input_height: height,
            output_width,
            output_height,
        }
    }

    fn output_pixels(self) -> u128 {
        u128::from(self.output_width) * u128::from(self.output_height)
    }
}

#[derive(Clone, Copy, Debug)]
enum BenchAction {
    Run,
    Checksum,
}

#[derive(Clone, Copy, Debug)]
enum InPlaceBenchAction {
    ResetBatch(usize),
    Run(usize),
    Checksum,
}

#[derive(Debug)]
struct SampleRow {
    implementation: &'static str,
    category: &'static str,
    operation: &'static str,
    input_format: &'static str,
    output_format: &'static str,
    reference_kind: &'static str,
    semantic_status: &'static str,
    semantic_note: &'static str,
    sample: usize,
    batch: u64,
    elapsed_ns: u128,
    ns_per_iter: f64,
    mpix_per_s: f64,
    dimensions: Dimensions,
    checksum: u64,
    heap: Option<HeapCellStats>,
}

fn main() -> BenchResult<()> {
    validate_runner_manifest()?;
    let args = parse_args()?;
    if let Some(path) = args.variants_out.as_deref() {
        write_text_file(path, &operation_variants_csv())?;
    }
    if let (Some(sizes), Some(dir)) = (&args.derive_sizes, &args.derive_dir) {
        return derive_size_inputs(&args.input, sizes, dir);
    }
    validate_selected_filters(&args)?;
    if args.backend_sidecar_out.is_some() {
        enable_backend_probe();
    }
    let expected_cells = selected_expected_cells(&args);
    if expected_cells.is_empty() {
        return Err(invalid_input("the selected filters match no registered Myra cells").into());
    }
    let expected_cells_csv = expected_cells_csv(&expected_cells);
    let expected_cells_sha256 = sha256_hex(expected_cells_csv.as_bytes());
    let mut route_sidecar = args
        .route_sidecar_out
        .as_ref()
        .map(|_| {
            let declarations = registered_myra_route_sidecar_declarations()?;
            RouteSidecarCollector::new(
                CompiledRouteProfile::current(),
                &expected_cells,
                &declarations,
            )
        })
        .transpose()?;
    if let Some(path) = args.expected_cells_out.as_deref() {
        write_text_file(path, &expected_cells_csv)?;
    }
    let input_bytes = fs::read(&args.input)?;
    let input_sha256 = sha256_hex(&input_bytes);
    let decoded = image::load_from_memory(&input_bytes)?;
    let rgb = decoded.to_rgb8();
    // A precomputed luma sidecar makes both runners read identical bytes on
    // every platform; image-rs luma conversion is not bit-stable across targets.
    let luma = match args.luma_input.as_deref() {
        Some(path) => image::load_from_memory(&fs::read(path)?)?.to_luma8(),
        None => decoded.to_luma8(),
    };
    drop(decoded);
    let (width, height) = rgb.dimensions();
    if luma.dimensions() != (width, height) || width < 2 || height < 2 {
        return Err(
            invalid_input("input must decode to matching RGB/luma images at least 2x2").into(),
        );
    }
    if !width.is_multiple_of(4) || !height.is_multiple_of(4) {
        return Err(invalid_input(
            "exact quarter resize matrix requires dimensions divisible by four",
        )
        .into());
    }
    if let Some(expected) = args.expect_size
        && (expected.width, expected.height) != (width, height)
    {
        return Err(
            invalid_input(format!("input is {width}x{height}, expected {expected}")).into(),
        );
    }
    if let Some(path) = args.canonical_rgb_out.as_deref() {
        write_binary_pnm(path, b"P6", width, height, rgb.as_raw())?;
    }
    if let Some(path) = args.canonical_luma_out.as_deref() {
        write_binary_pnm(path, b"P5", width, height, luma.as_raw())?;
    }
    let shifted_rgb = shifted_rgb_replicate(&rgb);
    let shifted_luma = shifted_luma_replicate(&luma);
    let motion_mask = motion_mask_fixture(&luma, &shifted_luma)?;
    let motion_mask_active_pixels = motion_mask
        .as_raw()
        .iter()
        .filter(|&&value| value != 0)
        .count();
    let motion_mask_checksum = checksum_bytes(motion_mask.as_raw());

    let mut rows = Vec::new();
    // Fixtures above are shared by every cell; start the first setup window.
    heap_setup_checkpoint();
    if wants_category(&args, "luma") {
        run_luma_matrix(&args, &rgb, &luma, &mut rows, route_sidecar.as_mut())?;
    }
    if wants_category(&args, "filter") {
        run_filter_matrix(&args, &rgb, &luma, &mut rows, route_sidecar.as_mut())?;
    }
    if wants_category(&args, "luma_arithmetic") {
        run_luma_arithmetic_matrix(&args, &rgb, &luma, &shifted_rgb, &shifted_luma, &mut rows)?;
    }
    if wants_category(&args, "luma_adjust") {
        run_luma_adjust_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "color_adjust") {
        run_color_adjust_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "color_to_luma") {
        run_color_to_luma_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "colorspace") {
        run_colorspace_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "pyramid") {
        run_pyramid_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "sharpen") {
        run_sharpen_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "geometry") {
        run_geometry_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "morphology") {
        run_morphology_matrix(&args, &luma, &mut rows)?;
    }
    if wants_category(&args, "mask") {
        run_mask_matrix(&args, &rgb, &luma, &shifted_luma, &mut rows)?;
    }
    if wants_category(&args, "motion") {
        run_motion_matrix(
            &args,
            &rgb,
            &luma,
            &shifted_rgb,
            &shifted_luma,
            &motion_mask,
            &mut rows,
            route_sidecar.as_mut(),
        )?;
    }
    if wants_category(&args, "channel_swap") {
        run_channel_swap_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "channel_swap_in_place") {
        run_in_place_channel_swap_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "color_mask") {
        run_color_mask_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "mask_topology") {
        run_mask_topology_matrix(&args, &luma, &mut rows)?;
    }
    if wants_category(&args, "mask_merge") {
        run_mask_merge_matrix(&args, &luma, &shifted_luma, &mut rows)?;
    }
    if wants_category(&args, "color_apply_mask") {
        run_apply_mask_matrix(&args, &rgb, &luma, &mut rows)?;
    }
    if wants_category(&args, "mask_cleanup") {
        run_mask_cleanup_matrix(&args, &luma, &mut rows)?;
    }
    validate_emitted_matrix(&args, &rows, &expected_cells)?;
    let route_sidecar_csv = route_sidecar
        .as_ref()
        .map(RouteSidecarCollector::finish_csv)
        .transpose()?;
    if let (Some(path), Some(sidecar)) = (
        args.route_sidecar_out.as_deref(),
        route_sidecar_csv.as_deref(),
    ) {
        write_text_file(path, sidecar)?;
    }
    if let Some(path) = args.backend_sidecar_out.as_deref() {
        write_text_file(path, &backend_probe_csv())?;
    }

    let mut output = String::new();
    write_provenance(
        &mut output,
        &args,
        width,
        height,
        &input_sha256,
        rows.len(),
        expected_cells.len(),
        &expected_cells_sha256,
        route_sidecar
            .as_ref()
            .map_or(0, RouteSidecarCollector::observed_count),
        motion_mask_active_pixels,
        motion_mask_checksum,
    )?;
    write_csv(&mut output, &rows)?;
    match args.csv_out.as_deref() {
        Some(path) => fs::write(path, output)?,
        None => print!("{output}"),
    }
    Ok(())
}

fn run_luma_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
    mut route_sidecar: Option<&mut RouteSidecarCollector>,
) -> BenchResult<()> {
    let (width, height) = rgb.dimensions();
    for &input_format in LUMA_INPUT_FORMATS {
        if !wants_format(args, input_format.name) {
            continue;
        }
        let src = source_frame(input_format, rgb, luma)?;
        for &output_format in LUMA_OUTPUT_FORMATS {
            if !wants_format(args, output_format.name) {
                continue;
            }
            for &operation in LUMA_OPERATIONS {
                if !wants_operation(args, operation) {
                    continue;
                }
                run_luma_cell(
                    args,
                    operation,
                    input_format,
                    output_format,
                    &src,
                    width,
                    height,
                    rows,
                    route_sidecar.as_deref_mut(),
                )?;
            }
        }
    }
    Ok(())
}

fn run_luma_cell(
    args: &Args,
    operation: &'static str,
    input_format: FormatSpec,
    output_format: FormatSpec,
    src: &FrameLease,
    width: u32,
    height: u32,
    rows: &mut Vec<SampleRow>,
    route_sidecar: Option<&mut RouteSidecarCollector>,
) -> BenchResult<()> {
    let metadata = CellMetadata::luma(operation, input_format.name, output_format.name);
    match operation {
        "threshold_fixed_64" | "threshold_fixed_128" | "threshold_fixed_192" => {
            let level = match operation {
                "threshold_fixed_64" => 64,
                "threshold_fixed_128" => 128,
                "threshold_fixed_192" => 192,
                _ => unreachable!(),
            };
            let mut op = ThresholdLuma::new(ThresholdConfig { level });
            let mut dst = allocate_mask(width, height, output_format.fourcc)?;
            measure_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    BenchAction::Run => {
                        op.apply(ThresholdArgs {
                            src: src.into(),
                            dst: &mut dst,
                        })?;
                        black_box(dst.as_frame());
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(dst.as_frame()),
                },
                rows,
            )
        }
        "threshold_otsu" => {
            let mut op = OtsuThreshold::new();
            let mut dst = allocate_mask(width, height, output_format.fourcc)?;
            measure_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    BenchAction::Run => {
                        let _ = op.apply(OtsuThresholdArgs {
                            src: src.into(),
                            dst: &mut dst,
                        })?;
                        black_box(dst.as_frame());
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(dst.as_frame()),
                },
                rows,
            )
        }
        "threshold_triangle" => {
            let mut op = TriangleThreshold::new();
            let mut dst = allocate_mask(width, height, output_format.fourcc)?;
            measure_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    BenchAction::Run => {
                        let _ = op.apply(OtsuThresholdArgs {
                            src: src.into(),
                            dst: &mut dst,
                        })?;
                        black_box(dst.as_frame());
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(dst.as_frame()),
                },
                rows,
            )
        }
        "threshold_adaptive_mean_block7_c5"
        | "threshold_adaptive_mean_radius8_c5"
        | "threshold_adaptive_gaussian_block7_c5" => {
            let block_size = if operation == "threshold_adaptive_mean_radius8_c5" {
                17
            } else {
                7
            };
            let config = AdaptiveThresholdConfig::from_opencv_block_size(block_size, 5)
                .ok_or_else(|| invalid_input("invalid adaptive threshold matrix config"))?;
            let mut mean = AdaptiveMeanThreshold::new(config);
            let mut gaussian = AdaptiveGaussianThreshold::new(config);
            let mut dst = allocate_mask(width, height, output_format.fourcc)?;
            measure_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    BenchAction::Run => {
                        let threshold_args = ThresholdArgs {
                            src: src.into(),
                            dst: &mut dst,
                        };
                        if operation.starts_with("threshold_adaptive_mean") {
                            mean.apply(threshold_args)?;
                        } else {
                            gaussian.apply(threshold_args)?;
                        }
                        black_box(dst.as_frame());
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(dst.as_frame()),
                },
                rows,
            )
        }
        "box_blur_3x3" | "box_blur_5x5" | "box_blur_7x7" => {
            let mut op = BoxBlur::new(BlurConfig {
                radius: match operation {
                    "box_blur_3x3" => 1,
                    "box_blur_5x5" => 2,
                    "box_blur_7x7" => 3,
                    _ => unreachable!(),
                },
                border: BorderMode::Clamp,
            });
            let mut dst = allocate_luma(width, height, output_format.fourcc)?;
            measure_luma_filter(args, metadata, src, &mut dst, rows, |src, dst| {
                op.apply(FrameToFrameArgs {
                    src: src.into(),
                    dst,
                })
            })
        }
        "gaussian_binomial_3x3" | "gaussian_binomial_5x5" | "gaussian_binomial_7x7" => {
            let mut op = GaussianBlur::new(BlurConfig {
                radius: match operation {
                    "gaussian_binomial_3x3" => 1,
                    "gaussian_binomial_5x5" => 2,
                    "gaussian_binomial_7x7" => 3,
                    _ => unreachable!(),
                },
                border: BorderMode::Clamp,
            });
            let mut dst = allocate_luma(width, height, output_format.fourcc)?;
            measure_luma_filter(args, metadata, src, &mut dst, rows, |src, dst| {
                op.apply(FrameToFrameArgs {
                    src: src.into(),
                    dst,
                })
            })
        }
        "median_3x3_clamp" | "median_5x5_clamp" | "median_7x7_clamp" => {
            let mut op = MedianBlur::new(BlurConfig {
                radius: match operation {
                    "median_3x3_clamp" => 1,
                    "median_5x5_clamp" => 2,
                    "median_7x7_clamp" => 3,
                    _ => unreachable!(),
                },
                border: BorderMode::Clamp,
            });
            let mut dst = allocate_luma(width, height, output_format.fourcc)?;
            measure_luma_filter(args, metadata, src, &mut dst, rows, |src, dst| {
                op.apply(FrameToFrameArgs {
                    src: src.into(),
                    dst,
                })
            })?;
            if operation == "median_5x5_clamp" {
                record_post_sample_route_metrics(route_sidecar, metadata, op.metrics())?;
            }
            Ok(())
        }
        "sharpen_cross_3x3_clamp" => {
            let mut op = ConvolveLuma::new(ConvolutionConfig {
                kernel: SHARPEN_KERNEL,
                width: 3,
                height: 3,
                divisor: 1,
                offset: 0,
                border: BorderMode::Clamp,
                normalization: KernelNormalization::None,
            });
            let mut dst = allocate_luma(width, height, output_format.fourcc)?;
            measure_luma_filter(args, metadata, src, &mut dst, rows, |src, dst| {
                op.apply(FrameToFrameArgs {
                    src: src.into(),
                    dst,
                })
            })
        }
        "sobel_l1_div4" => {
            let mut op = SobelEdges::new();
            let mut dst = allocate_edge(width, height, output_format.fourcc)?;
            measure_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    BenchAction::Run => {
                        op.apply(EdgeArgs {
                            src: src.into(),
                            dst: &mut dst,
                        })?;
                        black_box(dst.as_frame());
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(dst.as_frame()),
                },
                rows,
            )
        }
        "prewitt_l1_div3" | "scharr_l1_div16" | "laplacian_cross_abs" | "roberts_l1" => {
            let kernel = match operation {
                "prewitt_l1_div3" => EdgeKernel::Prewitt,
                "scharr_l1_div16" => EdgeKernel::Scharr,
                "laplacian_cross_abs" => EdgeKernel::Laplacian,
                "roberts_l1" => EdgeKernel::Roberts,
                _ => unreachable!(),
            };
            let mut op = EdgeLuma::new(EdgeConfig {
                kernel,
                border: BorderMode::Clamp,
            });
            let mut dst = allocate_edge(width, height, output_format.fourcc)?;
            measure_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    BenchAction::Run => {
                        op.apply(EdgeArgs {
                            src: src.into(),
                            dst: &mut dst,
                        })?;
                        black_box(dst.as_frame());
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(dst.as_frame()),
                },
                rows,
            )
        }
        "bilateral_disc_3x3_sigma_space1p5_color16" => {
            let mut op = BilateralFilter::new(BilateralConfig {
                radius: 1,
                spatial_sigma: 1.5,
                range_sigma: 16.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Disc,
            });
            let mut dst = allocate_luma(width, height, output_format.fourcc)?;
            measure_luma_filter(args, metadata, src, &mut dst, rows, |src, dst| {
                op.apply(FrameToFrameArgs {
                    src: src.into(),
                    dst,
                })
            })
        }
        _ => Err(invalid_input(format!("unknown luma operation {operation}")).into()),
    }
}

fn expanded_filter_metadata(
    operation: &'static str,
    input_format: &'static str,
    output_format: &'static str,
) -> CellMetadata {
    let packed = is_packed_format_name(input_format);
    let algorithm_variant = matches!(
        operation,
        "difference_of_gaussians_radius1_radius2_clamp"
            | "laplacian_of_gaussian_radius1_clamp"
            | CLAHE_OPERATION
            | CLAHE64_OPERATION
    );
    let note = match (packed, algorithm_variant) {
        (true, true) => {
            "Both derived-luma conversion and declared filter algorithm details may differ from OpenCV"
        }
        (true, false) => {
            "OpenCV cvtColor and Eidos derived-luma rounding may differ; checksum required"
        }
        (false, true) if operation == CLAHE_OPERATION || operation == CLAHE64_OPERATION => {
            "Eidos independent pixel-tile CLAHE and OpenCV interpolated grid CLAHE have different mapping semantics"
        }
        (false, true) => {
            "Gaussian accumulation, intermediate rounding, and final response conversion may differ from OpenCV"
        }
        (false, false) if input_format == "YUYV" => {
            "Timed YUYV luma extraction; checksum decides equivalence"
        }
        (false, false) => "Direct luma plane; checksum decides equivalence",
    };
    CellMetadata {
        category: "filter",
        operation,
        input_format,
        output_format,
        semantic_status: match (packed, algorithm_variant) {
            (true, true) => "conversion_and_algorithm_semantics_may_differ",
            (true, false) => "conversion_semantics_may_differ",
            (false, true) => "algorithm_semantics_may_differ",
            (false, false) => "exact_candidate",
        },
        semantic_note: note,
    }
}

fn run_filter_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
    mut route_sidecar: Option<&mut RouteSidecarCollector>,
) -> BenchResult<()> {
    let (width, height) = luma.dimensions();
    for &input_format in LUMA_INPUT_FORMATS {
        if !wants_format(args, input_format.name) {
            continue;
        }
        let src = source_frame(input_format, rgb, luma)?;
        for &output_format in LUMA_OUTPUT_FORMATS {
            if !wants_format(args, output_format.name) {
                continue;
            }
            for &operation in FILTER_OPERATIONS {
                if !wants_operation(args, operation) {
                    continue;
                }
                let metadata =
                    expanded_filter_metadata(operation, input_format.name, output_format.name);
                if operation == "laplacian_of_gaussian_radius1_clamp" {
                    let mut op = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
                        radius: 1,
                        border: BorderMode::Clamp,
                    });
                    let mut dst = allocate_edge(width, height, output_format.fourcc)?;
                    measure_cell(
                        args,
                        metadata,
                        Dimensions::full(width, height),
                        |action| match action {
                            BenchAction::Run => {
                                op.apply(EdgeArgs {
                                    src: (&src).into(),
                                    dst: &mut dst,
                                })?;
                                black_box(dst.as_frame());
                                Ok(0)
                            }
                            BenchAction::Checksum => checksum_frame(dst.as_frame()),
                        },
                        rows,
                    )?;
                } else {
                    let mut op = ExpandedFilterFacade::new(operation)?;
                    let mut dst = allocate_luma(width, height, output_format.fourcc)?;
                    measure_luma_filter(args, metadata, &src, &mut dst, rows, |src, dst| {
                        op.apply(src, dst)
                    })?;
                    if operation == "speckle_radius1_threshold16_clamp" {
                        let metrics = op.route_metrics().ok_or_else(|| {
                            invalid_input(
                                "Speckle route telemetry requested from a different filter facade",
                            )
                        })?;
                        record_post_sample_route_metrics(
                            route_sidecar.as_deref_mut(),
                            metadata,
                            metrics,
                        )?;
                    }
                }
            }
        }
    }

    for &format in LUMA_OUTPUT_FORMATS {
        if !wants_format(args, format.name) {
            continue;
        }
        let template = LumaFrame::try_from_frame(source_frame(format, rgb, luma)?)?;
        for &operation in &[CLAHE_OPERATION, CLAHE64_OPERATION] {
            if !wants_operation(args, operation) {
                continue;
            }
            let mut op = ClaheFacade::new(operation)?;
            let mut bank = allocate_luma_reset_bank(width, height, format.fourcc, &template)?;
            let metadata = expanded_filter_metadata(operation, format.name, format.name);
            measure_in_place_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    InPlaceBenchAction::ResetBatch(count) => {
                        reset_luma_bank(&template, &mut bank, count)?;
                        Ok(0)
                    }
                    InPlaceBenchAction::Run(index) => {
                        let frame = bank.get_mut(index).ok_or_else(|| {
                            invalid_input("CLAHE reset-bank index is out of range")
                        })?;
                        op.apply(frame)?;
                        black_box(frame.as_frame());
                        Ok(0)
                    }
                    InPlaceBenchAction::Checksum => {
                        reset_luma_bank(&template, &mut bank, 1)?;
                        op.apply(&mut bank[0])?;
                        checksum_frame(bank[0].as_frame())
                    }
                },
                rows,
            )?;
        }
    }
    Ok(())
}

fn run_luma_arithmetic_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    shifted_rgb: &RgbImage,
    shifted_luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = rgb.dimensions();
    for &input_format in LUMA_INPUT_FORMATS {
        if !wants_format(args, input_format.name) {
            continue;
        }
        let lhs = source_frame(input_format, rgb, luma)?;
        let rhs = source_frame(input_format, shifted_rgb, shifted_luma)?;
        for &output_format in LUMA_OUTPUT_FORMATS {
            if !wants_format(args, output_format.name) {
                continue;
            }
            for &(arithmetic_op, operation) in LUMA_ARITHMETIC_OPERATIONS {
                if !wants_operation(args, operation) {
                    continue;
                }
                let mut op = GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
                    op: arithmetic_op,
                    threshold: None,
                });
                let mut dst = allocate_mask(width, height, output_format.fourcc)?;
                let metadata = CellMetadata::luma_input(
                    "luma_arithmetic",
                    operation,
                    input_format.name,
                    output_format.name,
                );
                measure_cell(
                    args,
                    metadata,
                    Dimensions::full(width, height),
                    |action| match action {
                        BenchAction::Run => {
                            op.apply(GrayscaleArithmeticArgs {
                                lhs: (&lhs).into(),
                                rhs: (&rhs).into(),
                                dst: &mut dst,
                            })?;
                            black_box(dst.as_frame());
                            Ok(0)
                        }
                        BenchAction::Checksum => checksum_frame(dst.as_frame()),
                    },
                    rows,
                )?;
            }
        }
    }
    Ok(())
}

#[allow(clippy::large_enum_variant)]
enum LumaAdjustment {
    Equalize(EqualizeHistogram),
    Lut(ApplyLut),
    Gamma(GammaCorrection),
    LogIntensity(LogIntensityCorrection),
    ContrastStretch(ContrastStretch),
    MinMax(MinMaxNormalize),
}

impl LumaAdjustment {
    fn new(operation: &str) -> BenchResult<Self> {
        Ok(match operation {
            "equalize_histogram" => Self::Equalize(EqualizeHistogram::new()),
            "lut_invert" => Self::Lut(ApplyLut::new(std::array::from_fn(|index| {
                255 - index as u8
            }))),
            "gamma_correction_0p5" => Self::Gamma(GammaCorrection::new(GammaConfig { gamma: 0.5 })),
            "gamma_correction_2p0" => Self::Gamma(GammaCorrection::new(GammaConfig { gamma: 2.0 })),
            "log_intensity_gain10" => {
                Self::LogIntensity(LogIntensityCorrection::new(LogIntensityConfig {
                    gain: 10.0,
                }))
            }
            "log_intensity_gain100" => {
                Self::LogIntensity(LogIntensityCorrection::new(LogIntensityConfig {
                    gain: 100.0,
                }))
            }
            "contrast_stretch_32_224" => {
                Self::ContrastStretch(ContrastStretch::new(ContrastStretchConfig {
                    low: 32,
                    high: 224,
                }))
            }
            "minmax_normalize" => Self::MinMax(MinMaxNormalize::new()),
            _ => {
                return Err(invalid_input(format!(
                    "unknown luma adjustment operation {operation}"
                ))
                .into());
            }
        })
    }

    fn apply(&mut self, frame: &mut LumaFrame) -> eidos_filter::EidosResult<()> {
        match self {
            Self::Equalize(op) => op.apply(LumaInPlaceArgs { frame }),
            Self::Lut(op) => op.apply(LutArgs { frame }),
            Self::Gamma(op) => op.apply(LumaInPlaceArgs { frame }),
            Self::LogIntensity(op) => op.apply(LumaInPlaceArgs { frame }),
            Self::ContrastStretch(op) => op.apply(LumaInPlaceArgs { frame }),
            Self::MinMax(op) => op.apply(LumaInPlaceArgs { frame }).map(|_| ()),
        }
    }
}

fn luma_adjust_metadata(operation: &'static str, format: &'static str) -> CellMetadata {
    let note = match operation {
        "equalize_histogram" => Some(
            "Histogram equalization CDF rounding and degenerate-image rules may differ from OpenCV",
        ),
        "gamma_correction_0p5" | "gamma_correction_2p0" => {
            Some("Gamma LUT floating-point evaluation and rounding may differ from OpenCV")
        }
        "log_intensity_gain10" | "log_intensity_gain100" => {
            Some("Log-intensity LUT floating-point evaluation and rounding may differ from OpenCV")
        }
        "contrast_stretch_32_224" => {
            Some("Contrast-stretch rounding may differ from OpenCV convertTo")
        }
        "minmax_normalize" => {
            Some("Min-max scan and normalization rounding may differ from OpenCV")
        }
        _ => None,
    };
    if let Some(note) = note {
        CellMetadata::algorithm_variant("luma_adjust", operation, format, format, note)
    } else {
        CellMetadata::exact("luma_adjust", operation, format, format)
    }
}

fn run_luma_adjust_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = luma.dimensions();
    for &format in LUMA_OUTPUT_FORMATS {
        if !wants_format(args, format.name) {
            continue;
        }
        let template = LumaFrame::try_from_frame(source_frame(format, rgb, luma)?)?;
        for &operation in LUMA_ADJUST_OPERATIONS {
            if !wants_operation(args, operation) {
                continue;
            }
            let mut adjustment = LumaAdjustment::new(operation)?;
            let mut bank = allocate_luma_reset_bank(width, height, format.fourcc, &template)?;
            let metadata = luma_adjust_metadata(operation, format.name);
            measure_in_place_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    InPlaceBenchAction::ResetBatch(count) => {
                        reset_luma_bank(&template, &mut bank, count)?;
                        Ok(0)
                    }
                    InPlaceBenchAction::Run(index) => {
                        let frame = bank.get_mut(index).ok_or_else(|| {
                            invalid_input("luma reset-bank index is out of range")
                        })?;
                        adjustment.apply(frame)?;
                        black_box(frame.as_frame());
                        Ok(0)
                    }
                    InPlaceBenchAction::Checksum => {
                        reset_luma_bank(&template, &mut bank, 1)?;
                        adjustment.apply(&mut bank[0])?;
                        checksum_frame(bank[0].as_frame())
                    }
                },
                rows,
            )?;
        }
    }
    Ok(())
}

fn run_color_adjust_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    if !wants_operation(args, COLOR_ADJUST_OPERATION) {
        return Ok(());
    }
    let (width, height) = rgb.dimensions();
    for &format in PACKED_FORMATS {
        if !wants_format(args, format.name) {
            continue;
        }
        let template = source_frame(format, rgb, luma)?;
        let mut bank = allocate_frame_reset_bank(width, height, format.fourcc, &template)?;
        let mut adjustment = ColorAdjust::new(ColorAdjustConfig {
            brightness: 8.0,
            contrast: 1.05,
            saturation: 1.0,
            hue_degrees: 0.0,
        });
        let metadata = CellMetadata::algorithm_variant(
            "color_adjust",
            COLOR_ADJUST_OPERATION,
            format.name,
            format.name,
            "Color-adjust floating-point evaluation and tie rounding may differ from OpenCV",
        );
        measure_in_place_cell(
            args,
            metadata,
            Dimensions::full(width, height),
            |action| match action {
                InPlaceBenchAction::ResetBatch(count) => {
                    reset_frame_bank(&template, &mut bank, count)?;
                    Ok(0)
                }
                InPlaceBenchAction::Run(index) => {
                    let frame = bank
                        .get_mut(index)
                        .ok_or_else(|| invalid_input("color reset-bank index is out of range"))?;
                    adjustment.apply(ColorAdjustArgs { frame })?;
                    black_box(&*frame);
                    Ok(0)
                }
                InPlaceBenchAction::Checksum => {
                    reset_frame_bank(&template, &mut bank, 1)?;
                    adjustment.apply(ColorAdjustArgs {
                        frame: &mut bank[0],
                    })?;
                    checksum_frame(&bank[0])
                }
            },
            rows,
        )?;
    }
    Ok(())
}

fn measure_luma_filter<Apply>(
    args: &Args,
    metadata: CellMetadata,
    src: &FrameLease,
    dst: &mut LumaFrame,
    rows: &mut Vec<SampleRow>,
    mut apply: Apply,
) -> BenchResult<()>
where
    Apply: FnMut(&FrameLease, &mut LumaFrame) -> eidos_filter::EidosResult<()>,
{
    let descriptor = src.descriptor();
    measure_cell(
        args,
        metadata,
        Dimensions::full(descriptor.width, descriptor.height),
        |action| match action {
            BenchAction::Run => {
                apply(src, dst)?;
                black_box(dst.as_frame());
                Ok(0)
            }
            BenchAction::Checksum => checksum_frame(dst.as_frame()),
        },
        rows,
    )
}

/// Captures exactly one metrics snapshot after a cell's samples have
/// completed. This helper never calls the operation and owns no timer.
fn record_post_sample_route_metrics(
    route_sidecar: Option<&mut RouteSidecarCollector>,
    metadata: CellMetadata,
    metrics: &CvOperationMetrics,
) -> BenchResult<()> {
    if let Some(sidecar) = route_sidecar {
        sidecar.record_metrics(
            MyraMatrixCell::new(
                metadata.category,
                metadata.operation,
                metadata.input_format,
                metadata.output_format,
            ),
            metrics,
        )?;
    }
    Ok(())
}

fn run_color_to_luma_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    if !wants_operation(args, COLOR_TO_LUMA_OPERATION) {
        return Ok(());
    }
    let (width, height) = rgb.dimensions();
    for &input_format in PACKED_FORMATS {
        if !wants_format(args, input_format.name) {
            continue;
        }
        let src = source_frame(input_format, rgb, luma)?;
        for &output_format in LUMA_OUTPUT_FORMATS {
            if !wants_format(args, output_format.name) {
                continue;
            }
            let mut op = ColorToLuma::new();
            let mut dst = allocate_luma(width, height, output_format.fourcc)?;
            let metadata = CellMetadata {
                category: "color_to_luma",
                operation: COLOR_TO_LUMA_OPERATION,
                input_format: input_format.name,
                output_format: output_format.name,
                semantic_status: "conversion_semantics_may_differ",
                semantic_note: "Eidos integer Rec601 and OpenCV coefficients may differ; checksum required",
            };
            measure_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    BenchAction::Run => {
                        op.apply(ColorToLumaArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                        })?;
                        black_box(dst.as_frame());
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(dst.as_frame()),
                },
                rows,
            )?;
        }
    }
    Ok(())
}

fn colorspace_metadata(
    operation: &'static str,
    input_format: &'static str,
    output_format: &'static str,
) -> CellMetadata {
    let note = match operation {
        "rgb_to_hsv" | "hsv_to_rgb" => {
            "Eidos byte-domain HSV and OpenCV HSV_FULL arithmetic and rounding may differ; same-FourCC paths are Native and cross-FourCC paths are Converted"
        }
        "rgb_to_ycbcr" | "ycbcr_to_rgb" => {
            "Eidos logical Y,Cb,Cr is explicitly reconciled with OpenCV Y,Cr,Cb; coefficient and rounding rules may differ; same-FourCC paths are Native and cross-FourCC paths are Converted"
        }
        "rgb_to_lab" | "lab_to_rgb" => {
            "Eidos encoded CIE Lab D65 and OpenCV byte Lab arithmetic and rounding may differ; same-FourCC paths are Native and cross-FourCC paths are Converted"
        }
        _ => "Packed color-space arithmetic and rounding may differ from OpenCV",
    };
    CellMetadata::algorithm_variant("colorspace", operation, input_format, output_format, note)
}

fn run_colorspace_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = rgb.dimensions();
    for &(operation_kind, operation) in COLORSPACE_OPERATIONS {
        if !wants_operation(args, operation) {
            continue;
        }
        for &input_format in PACKED_FORMATS {
            if !wants_format(args, input_format.name) {
                continue;
            }
            let src = source_frame(input_format, rgb, luma)?;
            for &output_format in PACKED_FORMATS {
                if !wants_format(args, output_format.name) {
                    continue;
                }
                let mut op = PackedColorspaceFacade::new(operation_kind);
                let mut dst = eidos_frame::allocate(output_format.fourcc, width, height)?;
                let metadata =
                    colorspace_metadata(operation, input_format.name, output_format.name);
                measure_cell(
                    args,
                    metadata,
                    Dimensions::full(width, height),
                    |action| match action {
                        BenchAction::Run => {
                            op.apply(&src, &mut dst)?;
                            black_box(&dst);
                            Ok(0)
                        }
                        BenchAction::Checksum => checksum_frame(&dst),
                    },
                    rows,
                )?;
            }
        }
    }
    Ok(())
}

fn pyramid_final_dimensions(mut width: u32, mut height: u32) -> (u32, u32) {
    for _ in 1..PYRAMID_LEVELS {
        width = (width / 2).max(1);
        height = (height / 2).max(1);
    }
    (width, height)
}

fn pyramid_metadata(input_format: &'static str) -> CellMetadata {
    let packed = matches!(
        input_format,
        "RG24" | "RGB3" | "BGR3" | "BG24" | "RGBA" | "BGRA"
    );
    CellMetadata {
        category: "pyramid",
        operation: PYRAMID_OPERATION,
        input_format,
        output_format: R8_FORMAT.name,
        semantic_status: if packed {
            "conversion_semantics_may_differ"
        } else {
            "exact_candidate"
        },
        semantic_note: if packed {
            "Timed packed-to-luma conversion plus exact level-zero construction and three repeated 2x area reductions; luma conversion rounding may differ from OpenCV"
        } else {
            "Timed level-zero luma construction plus three repeated 2x area reductions; checksum decides equivalence"
        },
    }
}

fn run_pyramid_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    if !wants_operation(args, PYRAMID_OPERATION) || !wants_format(args, R8_FORMAT.name) {
        return Ok(());
    }
    let (width, height) = rgb.dimensions();
    let (output_width, output_height) = pyramid_final_dimensions(width, height);
    for &input_format in LUMA_INPUT_FORMATS {
        if !wants_format(args, input_format.name) {
            continue;
        }
        let src = source_frame(input_format, rgb, luma)?;
        let mut op = ImagePyramid::new(ImagePyramidConfig {
            levels: PYRAMID_LEVELS,
            border: BorderMode::Clamp,
        });
        let mut output = ImagePyramidOutput::default();
        measure_cell(
            args,
            pyramid_metadata(input_format.name),
            Dimensions::output(width, height, output_width, output_height),
            |action| match action {
                BenchAction::Run => {
                    op.apply_into(FrameToOwnedPyramidArgs { src: (&src).into() }, &mut output)?;
                    black_box(output.levels.last().map(|level| level.as_frame()));
                    Ok(0)
                }
                BenchAction::Checksum => {
                    let level = output
                        .levels
                        .last()
                        .ok_or_else(|| invalid_input("image pyramid produced no levels"))?;
                    checksum_frame(level.as_frame())
                }
            },
            rows,
        )?;
    }
    Ok(())
}

fn run_sharpen_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = luma.dimensions();
    for &format in LUMA_OUTPUT_FORMATS {
        if !wants_format(args, format.name) {
            continue;
        }
        let template = LumaFrame::try_from_frame(source_frame(format, rgb, luma)?)?;
        for &operation in &[UNSHARP_OPERATION, HIGH_BOOST_OPERATION] {
            if !wants_operation(args, operation) {
                continue;
            }
            let mut op = SharpenFacade::new(operation)?;
            let mut bank = allocate_luma_reset_bank(width, height, format.fourcc, &template)?;
            let metadata = CellMetadata::exact("sharpen", operation, format.name, format.name);
            measure_in_place_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    InPlaceBenchAction::ResetBatch(count) => {
                        reset_luma_bank(&template, &mut bank, count)?;
                        Ok(0)
                    }
                    InPlaceBenchAction::Run(index) => {
                        let frame = bank.get_mut(index).ok_or_else(|| {
                            invalid_input("sharpen reset-bank index is out of range")
                        })?;
                        op.apply(frame)?;
                        black_box(frame.as_frame());
                        Ok(0)
                    }
                    InPlaceBenchAction::Checksum => {
                        reset_luma_bank(&template, &mut bank, 1)?;
                        op.apply(&mut bank[0])?;
                        checksum_frame(bank[0].as_frame())
                    }
                },
                rows,
            )?;
        }
    }
    Ok(())
}

fn run_geometry_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = rgb.dimensions();
    let wants_dense_remap = GEOMETRY_OPERATIONS.iter().any(|operation| {
        operation.starts_with("remap_checker_offset_") && wants_operation(args, operation)
    });
    let dense_remap = wants_dense_remap.then(|| dense_checker_remap(width, height));
    for &format in DIRECT_FORMATS {
        if !wants_format(args, format.name) {
            continue;
        }
        let src = source_frame(format, rgb, luma)?;
        for &operation in GEOMETRY_OPERATIONS {
            if wants_operation(args, operation) {
                run_geometry_cell(
                    args,
                    operation,
                    format,
                    &src,
                    width,
                    height,
                    dense_remap.as_deref(),
                    rows,
                )?;
            }
        }
    }
    Ok(())
}

fn run_geometry_cell(
    args: &Args,
    operation: &'static str,
    format: FormatSpec,
    src: &FrameLease,
    width: u32,
    height: u32,
    dense_remap: Option<&[PointF]>,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let half_width = width / 2;
    let half_height = height / 2;
    let quarter_width = width / 4;
    let quarter_height = height / 4;
    let double_width = width.saturating_mul(2);
    let double_height = height.saturating_mul(2);
    let (output_width, output_height) = match operation {
        "resize_nearest_half"
        | "resize_area_half_2x2"
        | "resize_linear_half"
        | "center_crop_half" => (half_width, half_height),
        "resize_nearest_quarter" | "resize_area_quarter_4x4" => (quarter_width, quarter_height),
        "resize_nearest_double" | "resize_linear_double" => (double_width, double_height),
        "rotate_90" | "rotate_270" => (height, width),
        _ => (width, height),
    };
    let dimensions = Dimensions::output(width, height, output_width, output_height);
    let metadata = match operation {
        "resize_area_quarter_4x4" => CellMetadata::algorithm_variant(
            "geometry",
            operation,
            format.name,
            format.name,
            "Eidos and OpenCV integer area accumulation and rounding may differ",
        ),
        "warp_affine_shear_nearest_replicate" | "warp_affine_shear_linear_replicate" => {
            CellMetadata::algorithm_variant(
                "geometry",
                operation,
                format.name,
                format.name,
                "Affine coordinate evaluation, quantization, and interpolation may differ from OpenCV",
            )
        }
        "warp_perspective_keystone_nearest_replicate"
        | "warp_perspective_keystone_linear_replicate" => CellMetadata::algorithm_variant(
            "geometry",
            operation,
            format.name,
            format.name,
            "Perspective division, coordinate quantization, and interpolation may differ from OpenCV",
        ),
        "remap_checker_offset_linear_replicate" => CellMetadata::algorithm_variant(
            "geometry",
            operation,
            format.name,
            format.name,
            "Linear interpolation weighting and rounding may differ from OpenCV",
        ),
        "warp_affine_shear_linear_fixed_replicate"
        | "warp_perspective_keystone_linear_fixed_replicate"
        | "remap_checker_offset_linear_fixed_replicate" => CellMetadata::algorithm_variant(
            "geometry",
            operation,
            format.name,
            format.name,
            "Eidos fixed-point bilinear (1/32-pixel coordinates, 15-bit weights); OpenCV 5 interpolates INTER_LINEAR in float",
        ),
        _ => CellMetadata::exact("geometry", operation, format.name, format.name),
    };
    match operation {
        "resize_nearest_half"
        | "resize_area_half_2x2"
        | "resize_linear_half"
        | "resize_nearest_quarter"
        | "resize_area_quarter_4x4"
        | "resize_nearest_double"
        | "resize_linear_double" => {
            let interpolation = match operation {
                "resize_nearest_half" | "resize_nearest_quarter" | "resize_nearest_double" => {
                    Interpolation::Nearest
                }
                "resize_area_half_2x2" | "resize_area_quarter_4x4" => Interpolation::Area,
                "resize_linear_half" | "resize_linear_double" => Interpolation::Linear,
                _ => unreachable!(),
            };
            let mut op = NearestResizer::new();
            let mut dst = eidos_frame::allocate(format.fourcc, output_width, output_height)?;
            measure_frame_geometry(args, metadata, dimensions, &mut dst, rows, |dst| {
                op.apply(ResizeArgs {
                    src: src.into(),
                    dst,
                    interpolation,
                })
            })
        }
        "flip_horizontal" | "flip_vertical" | "flip_both" => {
            let axis = match operation {
                "flip_horizontal" => FlipAxis::Horizontal,
                "flip_vertical" => FlipAxis::Vertical,
                "flip_both" => FlipAxis::Both,
                _ => unreachable!(),
            };
            let mut op = FrameFlipper::new();
            let mut dst = eidos_frame::allocate(format.fourcc, width, height)?;
            measure_frame_geometry(args, metadata, dimensions, &mut dst, rows, |dst| {
                op.apply(FlipArgs {
                    src: src.into(),
                    dst,
                    axis,
                })
            })
        }
        "rotate_90" | "rotate_180" | "rotate_270" => {
            let rotation = match operation {
                "rotate_90" => Rotation::Rotate90,
                "rotate_180" => Rotation::Rotate180,
                "rotate_270" => Rotation::Rotate270,
                _ => unreachable!(),
            };
            let mut op = FrameRotator::new();
            let mut dst = FrameRotator::allocate_output(src, rotation)?;
            measure_frame_geometry(args, metadata, dimensions, &mut dst, rows, |dst| {
                op.apply(RotateArgs {
                    src: src.into(),
                    dst,
                    rotation,
                })
            })
        }
        "center_crop_half" => {
            let rect = center_half_rect(width, height);
            let mut op = FrameCropper::new();
            let mut dst = eidos_frame::allocate(format.fourcc, output_width, output_height)?;
            measure_frame_geometry(args, metadata, dimensions, &mut dst, rows, |dst| {
                op.apply(CropArgs {
                    src: src.into(),
                    dst,
                    rect,
                })
            })
        }
        "warp_affine_translate_nearest_replicate"
        | "warp_affine_translate_linear_replicate"
        | "warp_affine_shear_nearest_replicate"
        | "warp_affine_shear_linear_replicate"
        | "warp_affine_shear_linear_fixed_replicate" => {
            let mut op = FrameWarper::new();
            let mut dst = eidos_frame::allocate(format.fourcc, width, height)?;
            let dst_to_src = if operation.starts_with("warp_affine_translate_") {
                AffineTransform::translation(AFFINE_TRANSLATE_X, AFFINE_TRANSLATE_Y)
            } else {
                AFFINE_SHEAR
            };
            let interpolation = warp_interpolation(operation);
            measure_frame_geometry(args, metadata, dimensions, &mut dst, rows, |dst| {
                op.warp_affine(WarpAffineArgs {
                    src: src.into(),
                    dst,
                    dst_to_src,
                    interpolation,
                    border: BorderMode::Clamp,
                })
            })
        }
        "warp_perspective_keystone_nearest_replicate"
        | "warp_perspective_keystone_linear_replicate"
        | "warp_perspective_keystone_linear_fixed_replicate" => {
            let mut op = FrameWarper::new();
            let mut dst = eidos_frame::allocate(format.fourcc, width, height)?;
            let interpolation = warp_interpolation(operation);
            measure_frame_geometry(args, metadata, dimensions, &mut dst, rows, |dst| {
                op.warp_perspective(WarpPerspectiveArgs {
                    src: src.into(),
                    dst,
                    dst_to_src: PERSPECTIVE_KEYSTONE,
                    interpolation,
                    border: BorderMode::Clamp,
                })
            })
        }
        "remap_checker_offset_nearest_replicate"
        | "remap_checker_offset_linear_replicate"
        | "remap_checker_offset_linear_fixed_replicate" => {
            let map = dense_remap.ok_or_else(|| invalid_input("dense remap was not prepared"))?;
            let mut op = Remapper::new();
            let mut dst = eidos_frame::allocate(format.fourcc, width, height)?;
            let interpolation = warp_interpolation(operation);
            measure_frame_geometry(args, metadata, dimensions, &mut dst, rows, |dst| {
                op.apply(RemapArgs {
                    src: src.into(),
                    dst,
                    map,
                    interpolation,
                    border: BorderMode::Clamp,
                })
            })
        }
        _ => Err(invalid_input(format!("unknown geometry operation {operation}")).into()),
    }
}

/// The interpolation a warp or remap cell names: `_nearest_`,
/// `_linear_fixed_` (the opt-in fixed-point bilinear) or `_linear_`.
fn warp_interpolation(operation: &str) -> Interpolation {
    if operation.contains("_nearest_") {
        Interpolation::Nearest
    } else if operation.contains("_linear_fixed_") {
        Interpolation::LinearFixedPoint
    } else {
        Interpolation::Linear
    }
}

fn dense_checker_remap(width: u32, height: u32) -> Vec<PointF> {
    let mut map = Vec::with_capacity(width as usize * height as usize);
    for y in 0..height {
        for x in 0..width {
            let dx = if ((x >> 5) ^ (y >> 5)) & 1 == 0 {
                -0.75
            } else {
                0.75
            };
            let dy = if ((x >> 4) + (y >> 4)) & 1 == 0 {
                -0.25
            } else {
                0.25
            };
            map.push(PointF {
                x: x as f32 + dx,
                y: y as f32 + dy,
            });
        }
    }
    map
}

fn measure_frame_geometry<Apply>(
    args: &Args,
    metadata: CellMetadata,
    dimensions: Dimensions,
    dst: &mut FrameLease,
    rows: &mut Vec<SampleRow>,
    mut apply: Apply,
) -> BenchResult<()>
where
    Apply: FnMut(&mut FrameLease) -> eidos_geometry::EidosResult<()>,
{
    measure_cell(
        args,
        metadata,
        dimensions,
        |action| match action {
            BenchAction::Run => {
                apply(dst)?;
                black_box(&*dst);
                Ok(0)
            }
            BenchAction::Checksum => checksum_frame(dst),
        },
        rows,
    )
}

fn run_morphology_matrix(
    args: &Args,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = luma.dimensions();
    for &input_format in LUMA_OUTPUT_FORMATS {
        if !wants_format(args, input_format.name) {
            continue;
        }
        let mut src_frame = eidos_frame::allocate(input_format.fourcc, width, height)?;
        fill_binary_mask(
            &mut src_frame,
            luma.as_raw(),
            width as usize,
            height as usize,
        )?;
        let src = MaskFrame::try_from_frame(src_frame)?;
        for &output_format in LUMA_OUTPUT_FORMATS {
            if !wants_format(args, output_format.name) {
                continue;
            }
            for &spec in MORPHOLOGY_OPERATIONS {
                if !wants_operation(args, spec.name) {
                    continue;
                }
                let mut op = Morphology::new(MorphologyConfig {
                    op: spec.op,
                    radius: spec.radius,
                });
                let mut dst = allocate_mask(width, height, output_format.fourcc)?;
                let metadata = CellMetadata::exact(
                    "morphology",
                    spec.name,
                    input_format.name,
                    output_format.name,
                );
                measure_cell(
                    args,
                    metadata,
                    Dimensions::full(width, height),
                    |action| match action {
                        BenchAction::Run => {
                            op.apply(MorphologyArgs {
                                src: &src,
                                dst: &mut dst,
                            })?;
                            black_box(dst.as_frame());
                            Ok(0)
                        }
                        BenchAction::Checksum => checksum_frame(dst.as_frame()),
                    },
                    rows,
                )?;
            }
        }
    }
    Ok(())
}

fn run_mask_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    shifted_luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = luma.dimensions();
    for &input_format in LUMA_OUTPUT_FORMATS {
        if !wants_format(args, input_format.name) {
            continue;
        }
        let grayscale_src = source_frame(input_format, rgb, luma)?;
        let lhs = binary_mask_from_luma(input_format, luma)?;
        let rhs = binary_mask_from_luma(input_format, shifted_luma)?;

        if wants_operation(args, MASK_INVERT_OPERATION) {
            let mut bank = allocate_mask_reset_bank(width, height, input_format.fourcc, &lhs)?;
            let mut op = InvertMask::new();
            let metadata = CellMetadata::exact(
                "mask",
                MASK_INVERT_OPERATION,
                input_format.name,
                input_format.name,
            );
            measure_in_place_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    InPlaceBenchAction::ResetBatch(count) => {
                        reset_mask_bank(&lhs, &mut bank, count)?;
                        Ok(0)
                    }
                    InPlaceBenchAction::Run(index) => {
                        let mask = bank.get_mut(index).ok_or_else(|| {
                            invalid_input("mask reset-bank index is out of range")
                        })?;
                        op.apply(InvertMaskArgs { mask })?;
                        black_box(mask.as_frame());
                        Ok(0)
                    }
                    InPlaceBenchAction::Checksum => {
                        reset_mask_bank(&lhs, &mut bank, 1)?;
                        op.apply(InvertMaskArgs { mask: &mut bank[0] })?;
                        checksum_frame(bank[0].as_frame())
                    }
                },
                rows,
            )?;
        }

        for &output_format in LUMA_OUTPUT_FORMATS {
            if !wants_format(args, output_format.name) {
                continue;
            }
            for &(morphology_op, operation) in GRAYSCALE_MORPHOLOGY_OPERATIONS {
                if !wants_operation(args, operation) {
                    continue;
                }
                let mut op =
                    GrayscaleMorphology3x3::new(GrayscaleMorphology3x3Config { op: morphology_op });
                let mut dst = eidos_frame::allocate(output_format.fourcc, width, height)?;
                let metadata =
                    CellMetadata::exact("mask", operation, input_format.name, output_format.name);
                measure_cell(
                    args,
                    metadata,
                    Dimensions::full(width, height),
                    |action| match action {
                        BenchAction::Run => {
                            op.apply(GrayscaleMorphology3x3Args {
                                src: (&grayscale_src).into(),
                                dst: &mut dst,
                            })?;
                            black_box(&dst);
                            Ok(0)
                        }
                        BenchAction::Checksum => checksum_frame(&dst),
                    },
                    rows,
                )?;
            }
            for &(combine_op, operation) in MASK_COMBINE_OPERATIONS {
                if !wants_operation(args, operation) {
                    continue;
                }
                let mut op = MaskCombine::new(combine_op);
                let mut dst = allocate_mask(width, height, output_format.fourcc)?;
                let metadata =
                    CellMetadata::exact("mask", operation, input_format.name, output_format.name);
                measure_cell(
                    args,
                    metadata,
                    Dimensions::full(width, height),
                    |action| match action {
                        BenchAction::Run => {
                            op.apply(MaskCombineArgs {
                                lhs: &lhs,
                                rhs: &rhs,
                                dst: &mut dst,
                            })?;
                            black_box(dst.as_frame());
                            Ok(0)
                        }
                        BenchAction::Checksum => checksum_frame(dst.as_frame()),
                    },
                    rows,
                )?;
            }
        }
    }
    Ok(())
}

fn run_motion_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    shifted_rgb: &RgbImage,
    shifted_luma: &GrayImage,
    motion_mask: &GrayImage,
    rows: &mut Vec<SampleRow>,
    mut route_sidecar: Option<&mut RouteSidecarCollector>,
) -> BenchResult<()> {
    let (width, height) = luma.dimensions();
    if wants_operation(args, MOTION_OPERATION)
        || wants_operation(args, FRAME_DIFFERENCE_OPERATION)
        || wants_operation(args, THRESHOLD_DIFFERENCE_OPERATION)
        || wants_operation(args, RUNNING_AVERAGE_BACKGROUND_OPERATION)
        || wants_operation(args, RUNNING_VARIANCE_BACKGROUND_OPERATION)
    {
        for &input_format in LUMA_INPUT_FORMATS {
            if !wants_format(args, input_format.name) {
                continue;
            }
            let prev = source_frame(input_format, rgb, luma)?;
            let current = source_frame(input_format, shifted_rgb, shifted_luma)?;
            for &output_format in LUMA_OUTPUT_FORMATS {
                if !wants_format(args, output_format.name) {
                    continue;
                }
                if wants_operation(args, MOTION_OPERATION) {
                    let mut op = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative);
                    let mut dst = allocate_heatmap(width, height, output_format.fourcc)?;
                    let metadata = CellMetadata::luma_input(
                        "motion",
                        MOTION_OPERATION,
                        input_format.name,
                        output_format.name,
                    );
                    measure_cell(
                        args,
                        metadata,
                        Dimensions::full(width, height),
                        |action| match action {
                            BenchAction::Run => {
                                op.apply(AbsoluteDifferenceArgs {
                                    prev: (&prev).into(),
                                    current: (&current).into(),
                                    dst: &mut dst,
                                })?;
                                black_box(dst.as_frame());
                                Ok(0)
                            }
                            BenchAction::Checksum => checksum_frame(dst.as_frame()),
                        },
                        rows,
                    )?;
                }
                if wants_operation(args, FRAME_DIFFERENCE_OPERATION) {
                    let mut op = FrameDifference::new(FrameDifferenceConfig {
                        threshold: 16,
                        luma_policy: eidos_frame::LumaPolicy::PreferNative,
                        mode: DifferenceMode::Absolute,
                        cleanup: None,
                    });
                    let mut dst = allocate_motion_mask(width, height, output_format.fourcc)?;
                    let metadata = CellMetadata::luma_input(
                        "motion",
                        FRAME_DIFFERENCE_OPERATION,
                        input_format.name,
                        output_format.name,
                    );
                    measure_cell(
                        args,
                        metadata,
                        Dimensions::full(width, height),
                        |action| match action {
                            BenchAction::Run => {
                                op.apply(FrameDifferenceArgs {
                                    prev: (&prev).into(),
                                    current: (&current).into(),
                                    dst: &mut dst,
                                })?;
                                black_box(dst.as_frame());
                                Ok(0)
                            }
                            BenchAction::Checksum => checksum_frame(dst.as_frame()),
                        },
                        rows,
                    )?;
                }
                if wants_operation(args, THRESHOLD_DIFFERENCE_OPERATION) {
                    let mut op = ThresholdDifference::new(ThresholdDifferenceConfig {
                        low: 16,
                        high: 32,
                        luma_policy: eidos_frame::LumaPolicy::PreferNative,
                    });
                    let mut dst = allocate_motion_mask(width, height, output_format.fourcc)?;
                    let metadata = CellMetadata::luma_input(
                        "motion",
                        THRESHOLD_DIFFERENCE_OPERATION,
                        input_format.name,
                        output_format.name,
                    );
                    measure_cell(
                        args,
                        metadata,
                        Dimensions::full(width, height),
                        |action| match action {
                            BenchAction::Run => {
                                op.apply(FrameDifferenceArgs {
                                    prev: (&prev).into(),
                                    current: (&current).into(),
                                    dst: &mut dst,
                                })?;
                                black_box(dst.as_frame());
                                Ok(0)
                            }
                            BenchAction::Checksum => checksum_frame(dst.as_frame()),
                        },
                        rows,
                    )?;
                    if let Some(sidecar) = route_sidecar.as_deref_mut() {
                        sidecar.record_metrics(
                            MyraMatrixCell::new(
                                metadata.category,
                                metadata.operation,
                                metadata.input_format,
                                metadata.output_format,
                            ),
                            op.metrics(),
                        )?;
                    }
                }
                if wants_operation(args, RUNNING_AVERAGE_BACKGROUND_OPERATION) {
                    let config = RunningAverageBackgroundConfig {
                        alpha: 0.05,
                        threshold: 16,
                        luma_policy: eidos_frame::LumaPolicy::PreferNative,
                        update_policy: BackgroundUpdatePolicy::AdaptAlways,
                        shadow_policy: BackgroundShadowPolicy::Disabled,
                    };
                    let mut models = (0..IN_PLACE_RESET_BANK_CAPACITY)
                        .map(|_| RunningAverageBackground::new(config))
                        .collect::<Vec<_>>();
                    let mut outputs =
                        allocate_motion_mask_reset_bank(width, height, output_format.fourcc)?;
                    let metadata = CellMetadata::luma_input(
                        "motion",
                        RUNNING_AVERAGE_BACKGROUND_OPERATION,
                        input_format.name,
                        output_format.name,
                    );
                    measure_in_place_cell(
                        args,
                        metadata,
                        Dimensions::full(width, height),
                        |action| match action {
                            InPlaceBenchAction::ResetBatch(count) => {
                                reset_running_average_bank(
                                    &prev,
                                    &mut models,
                                    &mut outputs,
                                    count,
                                )?;
                                Ok(0)
                            }
                            InPlaceBenchAction::Run(index) => {
                                let model = models.get_mut(index).ok_or_else(|| {
                                    invalid_input(
                                        "running-average reset-bank index is out of range",
                                    )
                                })?;
                                let output = outputs.get_mut(index).ok_or_else(|| {
                                    invalid_input(
                                        "running-average output-bank index is out of range",
                                    )
                                })?;
                                model.apply(RunningAverageBackgroundArgs {
                                    frame: (&current).into(),
                                    dst: output,
                                })?;
                                black_box(&*model);
                                black_box(output.as_frame());
                                Ok(0)
                            }
                            InPlaceBenchAction::Checksum => {
                                reset_running_average_bank(&prev, &mut models, &mut outputs, 1)?;
                                models[0].apply(RunningAverageBackgroundArgs {
                                    frame: (&current).into(),
                                    dst: &mut outputs[0],
                                })?;
                                black_box(&models[0]);
                                checksum_frame(outputs[0].as_frame())
                            }
                        },
                        rows,
                    )?;
                }
                if wants_operation(args, RUNNING_VARIANCE_BACKGROUND_OPERATION) {
                    let config = RunningVarianceBackgroundConfig {
                        alpha: 0.05,
                        variance_alpha: 0.05,
                        threshold: 16,
                        sigma_threshold: 3.0,
                        initial_variance: 16.0,
                        luma_policy: eidos_frame::LumaPolicy::PreferNative,
                        update_policy: BackgroundUpdatePolicy::AdaptAlways,
                        shadow_policy: BackgroundShadowPolicy::Disabled,
                    };
                    let mut models = (0..IN_PLACE_RESET_BANK_CAPACITY)
                        .map(|_| RunningVarianceBackground::new(config))
                        .collect::<Vec<_>>();
                    let mut outputs =
                        allocate_motion_mask_reset_bank(width, height, output_format.fourcc)?;
                    let metadata = CellMetadata::luma_input(
                        "motion",
                        RUNNING_VARIANCE_BACKGROUND_OPERATION,
                        input_format.name,
                        output_format.name,
                    );
                    measure_in_place_cell(
                        args,
                        metadata,
                        Dimensions::full(width, height),
                        |action| match action {
                            InPlaceBenchAction::ResetBatch(count) => {
                                reset_running_variance_bank(
                                    &prev,
                                    &mut models,
                                    &mut outputs,
                                    count,
                                )?;
                                Ok(0)
                            }
                            InPlaceBenchAction::Run(index) => {
                                let model = models.get_mut(index).ok_or_else(|| {
                                    invalid_input(
                                        "running-variance reset-bank index is out of range",
                                    )
                                })?;
                                let output = outputs.get_mut(index).ok_or_else(|| {
                                    invalid_input(
                                        "running-variance output-bank index is out of range",
                                    )
                                })?;
                                model.apply(RunningVarianceBackgroundArgs {
                                    frame: (&current).into(),
                                    dst: output,
                                })?;
                                black_box(&*model);
                                black_box(output.as_frame());
                                Ok(0)
                            }
                            InPlaceBenchAction::Checksum => {
                                reset_running_variance_bank(&prev, &mut models, &mut outputs, 1)?;
                                models[0].apply(RunningVarianceBackgroundArgs {
                                    frame: (&current).into(),
                                    dst: &mut outputs[0],
                                })?;
                                black_box(&models[0]);
                                checksum_frame(outputs[0].as_frame())
                            }
                        },
                        rows,
                    )?;
                }
            }
        }
    }

    if wants_operation(args, MOTION_TRAIL_OPERATION) {
        for &mask_format in LUMA_OUTPUT_FORMATS {
            if !wants_format(args, mask_format.name) {
                continue;
            }
            let mask = MotionMask::try_from_frame(source_frame(mask_format, rgb, motion_mask)?)?;
            for &heat_format in LUMA_OUTPUT_FORMATS {
                if !wants_format(args, heat_format.name) {
                    continue;
                }
                let template = HeatMapFrame::try_from_frame(source_frame(heat_format, rgb, luma)?)?;
                let mut bank =
                    allocate_heatmap_reset_bank(width, height, heat_format.fourcc, &template)?;
                let mut op = MotionTrail::new(MotionTrailConfig {
                    active_increment: 32,
                    inactive_decay: 4,
                });
                let metadata = CellMetadata::exact(
                    "motion",
                    MOTION_TRAIL_OPERATION,
                    mask_format.name,
                    heat_format.name,
                );
                measure_in_place_cell(
                    args,
                    metadata,
                    Dimensions::full(width, height),
                    |action| match action {
                        InPlaceBenchAction::ResetBatch(count) => {
                            reset_heatmap_bank(&template, &mut bank, count)?;
                            Ok(0)
                        }
                        InPlaceBenchAction::Run(index) => {
                            let heatmap = bank.get_mut(index).ok_or_else(|| {
                                invalid_input("motion-trail reset-bank index is out of range")
                            })?;
                            op.apply(MotionTrailArgs {
                                mask: &mask,
                                heatmap,
                            })?;
                            black_box(heatmap.as_frame());
                            Ok(0)
                        }
                        InPlaceBenchAction::Checksum => {
                            reset_heatmap_bank(&template, &mut bank, 1)?;
                            op.apply(MotionTrailArgs {
                                mask: &mask,
                                heatmap: &mut bank[0],
                            })?;
                            checksum_frame(bank[0].as_frame())
                        }
                    },
                    rows,
                )?;
            }
        }
    }

    if wants_operation(args, HEATMAP_FADE_OPERATION) {
        for &format in LUMA_OUTPUT_FORMATS {
            if !wants_format(args, format.name) {
                continue;
            }
            let template = HeatMapFrame::try_from_frame(source_frame(format, rgb, luma)?)?;
            let mut bank = allocate_heatmap_reset_bank(width, height, format.fourcc, &template)?;
            let mut op = HeatMapFade::new(HeatMapFadeConfig { decay: 8 });
            let metadata =
                CellMetadata::exact("motion", HEATMAP_FADE_OPERATION, format.name, format.name);
            measure_in_place_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    InPlaceBenchAction::ResetBatch(count) => {
                        reset_heatmap_bank(&template, &mut bank, count)?;
                        Ok(0)
                    }
                    InPlaceBenchAction::Run(index) => {
                        let heatmap = bank.get_mut(index).ok_or_else(|| {
                            invalid_input("heatmap-fade reset-bank index is out of range")
                        })?;
                        op.apply(HeatMapFadeArgs { heatmap })?;
                        black_box(heatmap.as_frame());
                        Ok(0)
                    }
                    InPlaceBenchAction::Checksum => {
                        reset_heatmap_bank(&template, &mut bank, 1)?;
                        op.apply(HeatMapFadeArgs {
                            heatmap: &mut bank[0],
                        })?;
                        checksum_frame(bank[0].as_frame())
                    }
                },
                rows,
            )?;
        }
    }

    if MOTION_HIGHLIGHT_OPERATIONS
        .iter()
        .any(|&(_, operation)| wants_operation(args, operation))
    {
        let mask = MaskFrame::try_from_frame(source_frame(R8_FORMAT, rgb, motion_mask)?)?;
        for &format in PACKED_FORMATS {
            if !wants_format(args, format.name) {
                continue;
            }
            let template = source_frame(format, rgb, luma)?;
            for &(blend, operation) in MOTION_HIGHLIGHT_OPERATIONS {
                if !wants_operation(args, operation) {
                    continue;
                }
                let mut bank = allocate_frame_reset_bank(width, height, format.fourcc, &template)?;
                let mut op = MotionHighlighter::new(HighlightMotionConfig {
                    color: HighlightColor::RED,
                });
                let metadata = if blend == MotionHighlightBlendMode::SourceOver {
                    CellMetadata::algorithm_variant(
                        "motion",
                        operation,
                        format.name,
                        format.name,
                        "Eidos uses floor((source+red)/2) while OpenCV addWeighted uses its own tie rounding; alpha is preserved",
                    )
                } else {
                    CellMetadata::exact("motion", operation, format.name, format.name)
                };
                measure_in_place_cell(
                    args,
                    metadata,
                    Dimensions::full(width, height),
                    |action| match action {
                        InPlaceBenchAction::ResetBatch(count) => {
                            reset_frame_bank(&template, &mut bank, count)?;
                            Ok(0)
                        }
                        InPlaceBenchAction::Run(index) => {
                            let frame = bank.get_mut(index).ok_or_else(|| {
                                invalid_input("motion-highlighter reset-bank index is out of range")
                            })?;
                            op.apply_with_blend(HighlightMotionArgs { frame, mask: &mask }, blend)?;
                            black_box(frame);
                            Ok(0)
                        }
                        InPlaceBenchAction::Checksum => {
                            reset_frame_bank(&template, &mut bank, 1)?;
                            op.apply_with_blend(
                                HighlightMotionArgs {
                                    frame: &mut bank[0],
                                    mask: &mask,
                                },
                                blend,
                            )?;
                            verify_alpha_preserved(&template, &bank[0])?;
                            checksum_frame(&bank[0])
                        }
                    },
                    rows,
                )?;
            }
        }
    }
    Ok(())
}

fn run_in_place_channel_swap_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    if !wants_operation(args, IN_PLACE_CHANNEL_SWAP_OPERATION) {
        return Ok(());
    }
    let (width, height) = rgb.dimensions();
    for &format in PACKED_FORMATS {
        if !wants_format(args, format.name) {
            continue;
        }
        let template = source_frame(format, rgb, luma)?;
        let mut bank = allocate_frame_reset_bank(width, height, format.fourcc, &template)?;
        let mut swap = InPlaceChannelSwap::new();
        let metadata = CellMetadata::exact(
            "channel_swap_in_place",
            IN_PLACE_CHANNEL_SWAP_OPERATION,
            format.name,
            format.name,
        );
        measure_in_place_cell(
            args,
            metadata,
            Dimensions::full(width, height),
            |action| match action {
                InPlaceBenchAction::ResetBatch(count) => {
                    reset_frame_bank(&template, &mut bank, count)?;
                    Ok(0)
                }
                InPlaceBenchAction::Run(index) => {
                    let frame = bank.get_mut(index).ok_or_else(|| {
                        invalid_input("channel-swap reset-bank index is out of range")
                    })?;
                    swap.apply(ColorAdjustArgs { frame })?;
                    black_box(&*frame);
                    Ok(0)
                }
                InPlaceBenchAction::Checksum => {
                    reset_frame_bank(&template, &mut bank, 1)?;
                    swap.apply(ColorAdjustArgs {
                        frame: &mut bank[0],
                    })?;
                    checksum_frame(&bank[0])
                }
            },
            rows,
        )?;
    }
    Ok(())
}

fn run_color_mask_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    if !wants_operation(args, COLOR_MASK_LUMA_OPERATION) {
        return Ok(());
    }
    let (width, height) = rgb.dimensions();
    for &input_format in PACKED_FORMATS {
        if !wants_format(args, input_format.name) {
            continue;
        }
        let src = source_frame(input_format, rgb, luma)?;
        for &output_format in LUMA_OUTPUT_FORMATS {
            if !wants_format(args, output_format.name) {
                continue;
            }
            let mut op = ColorMask::new(ColorMaskConfig::LumaRange { min: 64, max: 192 });
            let mut dst = allocate_mask(width, height, output_format.fourcc)?;
            let metadata = CellMetadata {
                category: "color_mask",
                operation: COLOR_MASK_LUMA_OPERATION,
                input_format: input_format.name,
                output_format: output_format.name,
                semantic_status: "conversion_semantics_may_differ",
                semantic_note: "Eidos integer Rec601 and OpenCV coefficients may differ; checksum required",
            };
            measure_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    BenchAction::Run => {
                        op.apply(ColorMaskArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                        })?;
                        black_box(dst.as_frame());
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(dst.as_frame()),
                },
                rows,
            )?;
        }
    }
    Ok(())
}

fn run_mask_cleanup_matrix(
    args: &Args,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = luma.dimensions();
    for &format in LUMA_OUTPUT_FORMATS {
        if !wants_format(args, format.name) {
            continue;
        }
        let src = binary_mask_from_luma(format, luma)?;
        if wants_operation(args, MASK_DOWNSCALE_OPERATION) {
            let (out_width, out_height) = (width / 2, height / 2);
            let mut dst = allocate_mask(out_width, out_height, format.fourcc)?;
            let mut op = MaskDownscale::new(MaskDownscaleConfig { factor: 2 });
            let metadata = CellMetadata::exact(
                "mask_cleanup",
                MASK_DOWNSCALE_OPERATION,
                format.name,
                format.name,
            );
            measure_cell(
                args,
                metadata,
                Dimensions::output(width, height, out_width, out_height),
                |action| match action {
                    BenchAction::Run => {
                        op.apply(MaskDownscaleArgs {
                            src: &src,
                            dst: &mut dst,
                        })?;
                        black_box(dst.as_frame());
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(dst.as_frame()),
                },
                rows,
            )?;
        }
        if wants_operation(args, REMOVE_SMALL_NOISE_OPERATION) {
            let mut bank = allocate_mask_reset_bank(width, height, format.fourcc, &src)?;
            let mut op = RemoveSmallNoise::new(AreaCleanupConfig { max_area: 16 });
            let metadata = CellMetadata::exact(
                "mask_cleanup",
                REMOVE_SMALL_NOISE_OPERATION,
                format.name,
                format.name,
            );
            measure_in_place_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    InPlaceBenchAction::ResetBatch(count) => {
                        reset_mask_bank(&src, &mut bank, count)?;
                        Ok(0)
                    }
                    InPlaceBenchAction::Run(index) => {
                        let mask = bank.get_mut(index).ok_or_else(|| {
                            invalid_input("mask cleanup reset-bank index is out of range")
                        })?;
                        op.apply(MaskInPlaceArgs { mask })?;
                        black_box(mask.as_frame());
                        Ok(0)
                    }
                    InPlaceBenchAction::Checksum => {
                        reset_mask_bank(&src, &mut bank, 1)?;
                        op.apply(MaskInPlaceArgs { mask: &mut bank[0] })?;
                        checksum_frame(bank[0].as_frame())
                    }
                },
                rows,
            )?;
        }
    }
    Ok(())
}

fn run_mask_merge_matrix(
    args: &Args,
    luma: &GrayImage,
    shifted_luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    if !wants_operation(args, MERGE_MASKS_OPERATION) {
        return Ok(());
    }
    let (width, height) = luma.dimensions();
    for &format in LUMA_OUTPUT_FORMATS {
        if !wants_format(args, format.name) {
            continue;
        }
        let lhs = binary_mask_from_luma(format, luma)?;
        let rhs = binary_mask_from_luma(format, shifted_luma)?;
        let mut dst = allocate_mask(width, height, format.fourcc)?;
        let mut op = MergeMasks::new();
        let metadata = CellMetadata::exact(
            "mask_merge",
            MERGE_MASKS_OPERATION,
            format.name,
            format.name,
        );
        measure_cell(
            args,
            metadata,
            Dimensions::full(width, height),
            |action| match action {
                BenchAction::Run => {
                    op.apply(MergeMasksArgs {
                        masks: &[&lhs, &rhs],
                        dst: &mut dst,
                    })?;
                    black_box(dst.as_frame());
                    Ok(0)
                }
                BenchAction::Checksum => checksum_frame(dst.as_frame()),
            },
            rows,
        )?;
    }
    Ok(())
}

fn run_apply_mask_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    if !wants_operation(args, APPLY_MASK_OPERATION) {
        return Ok(());
    }
    let (width, height) = rgb.dimensions();
    let mask = binary_mask_from_luma(R8_FORMAT, luma)?;
    for &format in PACKED_FORMATS {
        if !wants_format(args, format.name) {
            continue;
        }
        let template = source_frame(format, rgb, luma)?;
        let mut bank = allocate_frame_reset_bank(width, height, format.fourcc, &template)?;
        let mut op = MaskApplicator::new();
        let metadata = CellMetadata::exact(
            "color_apply_mask",
            APPLY_MASK_OPERATION,
            format.name,
            format.name,
        );
        measure_in_place_cell(
            args,
            metadata,
            Dimensions::full(width, height),
            |action| match action {
                InPlaceBenchAction::ResetBatch(count) => {
                    reset_frame_bank(&template, &mut bank, count)?;
                    Ok(0)
                }
                InPlaceBenchAction::Run(index) => {
                    let frame = bank.get_mut(index).ok_or_else(|| {
                        invalid_input("apply-mask reset-bank index is out of range")
                    })?;
                    op.apply(ApplyMaskArgs { frame, mask: &mask })?;
                    black_box(&*frame);
                    Ok(0)
                }
                InPlaceBenchAction::Checksum => {
                    reset_frame_bank(&template, &mut bank, 1)?;
                    op.apply(ApplyMaskArgs {
                        frame: &mut bank[0],
                        mask: &mask,
                    })?;
                    checksum_frame(&bank[0])
                }
            },
            rows,
        )?;
    }
    Ok(())
}

fn run_mask_topology_matrix(
    args: &Args,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    let (width, height) = luma.dimensions();
    for &format in LUMA_OUTPUT_FORMATS {
        if !wants_format(args, format.name) {
            continue;
        }
        let src = binary_mask_from_luma(format, luma)?;
        for &operation in MASK_TOPOLOGY_OPERATIONS {
            if !wants_operation(args, operation) {
                continue;
            }
            let metadata =
                CellMetadata::exact("mask_topology", operation, format.name, format.name);
            let dimensions = Dimensions::full(width, height);
            if matches!(operation, "clear_border" | "fill_holes") {
                let mut bank = allocate_mask_reset_bank(width, height, format.fourcc, &src)?;
                let mut clear = BorderClear::new();
                let mut holes = HoleFill::new();
                let mut run = |mask: &mut MaskFrame| -> BenchResult<()> {
                    if operation == "clear_border" {
                        clear.apply(MaskInPlaceArgs { mask })?;
                    } else {
                        holes.apply(MaskInPlaceArgs { mask })?;
                    }
                    Ok(())
                };
                measure_in_place_cell(
                    args,
                    metadata,
                    dimensions,
                    |action| match action {
                        InPlaceBenchAction::ResetBatch(count) => {
                            reset_mask_bank(&src, &mut bank, count)?;
                            Ok(0)
                        }
                        InPlaceBenchAction::Run(index) => {
                            let mask = bank.get_mut(index).ok_or_else(|| {
                                invalid_input("mask topology reset-bank index is out of range")
                            })?;
                            run(mask)?;
                            black_box(mask.as_frame());
                            Ok(0)
                        }
                        InPlaceBenchAction::Checksum => {
                            reset_mask_bank(&src, &mut bank, 1)?;
                            run(&mut bank[0])?;
                            checksum_frame(bank[0].as_frame())
                        }
                    },
                    rows,
                )?;
                continue;
            }

            let mut dst = allocate_mask(width, height, format.fourcc)?;
            let mut copy = MaskCopy::new();
            let mut distance = DistanceTransform::new();
            let mut hit_or_miss = HitOrMiss::new(vertical_line_hit_or_miss_kernel());
            let mut flood = SeededFloodFill::new(SeededFloodFillConfig { fill: 255 });
            let metric = match operation {
                "distance_transform_l1" | "distance_transform_cityblock" => {
                    Some(DistanceMetric::L1)
                }
                "distance_transform_chessboard" => Some(DistanceMetric::Chessboard),
                "distance_transform_l2" => Some(DistanceMetric::L2),
                _ => None,
            };
            measure_cell(
                args,
                metadata,
                dimensions,
                |action| match action {
                    BenchAction::Run => {
                        match (operation, metric) {
                            (_, Some(metric)) => distance.apply_metric(
                                metric,
                                DistanceTransformArgs {
                                    src: &src,
                                    dst: &mut dst,
                                },
                            )?,
                            ("mask_copy", None) => copy.apply(MaskCopyArgs {
                                src: &src,
                                dst: &mut dst,
                                roi: None,
                            })?,
                            ("hit_or_miss_vertical_line3x3", None) => {
                                hit_or_miss.apply(HitOrMissArgs {
                                    src: &src,
                                    dst: &mut dst,
                                })?
                            }
                            ("flood_fill_seeded_center", None) => {
                                flood.apply_output(
                                    FloodFillOutputMode::Mask,
                                    FloodFillOutputArgs {
                                        src: &src,
                                        dst: &mut dst,
                                        seed_x: width / 2,
                                        seed_y: height / 2,
                                    },
                                )?;
                            }
                            _ => {
                                return Err(invalid_input(format!(
                                    "unknown mask topology operation {operation}"
                                ))
                                .into());
                            }
                        }
                        black_box(dst.as_frame());
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(dst.as_frame()),
                },
                rows,
            )?;
        }
    }
    Ok(())
}

/// Foreground centre column with background left/right neighbours: a
/// one-pixel-wide vertical line detector.
fn vertical_line_hit_or_miss_kernel() -> HitOrMissKernel {
    use HitOrMissValue::{Any, Background, Foreground};

    HitOrMissKernel::new(
        3,
        3,
        1,
        1,
        vec![
            Any, Foreground, Any, Background, Foreground, Background, Any, Foreground, Any,
        ],
    )
}

fn run_channel_swap_matrix(
    args: &Args,
    rgb: &RgbImage,
    luma: &GrayImage,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()> {
    if !wants_operation(args, CHANNEL_SWAP_OPERATION) {
        return Ok(());
    }
    let (width, height) = rgb.dimensions();
    for &input_format in PACKED_FORMATS {
        if !wants_format(args, input_format.name) {
            continue;
        }
        let src = source_frame(input_format, rgb, luma)?;
        for &output_format in PACKED_FORMATS {
            if !wants_format(args, output_format.name) {
                continue;
            }
            let mut op = ChannelSwap::new();
            let mut dst = eidos_frame::allocate(output_format.fourcc, width, height)?;
            let metadata = CellMetadata::exact(
                CHANNEL_SWAP_OPERATION,
                CHANNEL_SWAP_OPERATION,
                input_format.name,
                output_format.name,
            );
            measure_cell(
                args,
                metadata,
                Dimensions::full(width, height),
                |action| match action {
                    BenchAction::Run => {
                        op.apply(ColorConvertArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                        })?;
                        black_box(&dst);
                        Ok(0)
                    }
                    BenchAction::Checksum => checksum_frame(&dst),
                },
                rows,
            )?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct CellMetadata {
    category: &'static str,
    operation: &'static str,
    input_format: &'static str,
    output_format: &'static str,
    semantic_status: &'static str,
    semantic_note: &'static str,
}

impl CellMetadata {
    const fn cell(&self) -> [&'static str; 4] {
        [
            self.category,
            self.operation,
            self.input_format,
            self.output_format,
        ]
    }

    const fn exact(
        category: &'static str,
        operation: &'static str,
        input_format: &'static str,
        output_format: &'static str,
    ) -> Self {
        Self {
            category,
            operation,
            input_format,
            output_format,
            semantic_status: "exact_candidate",
            semantic_note: "checksum decides equivalence",
        }
    }

    const fn algorithm_variant(
        category: &'static str,
        operation: &'static str,
        input_format: &'static str,
        output_format: &'static str,
        semantic_note: &'static str,
    ) -> Self {
        Self {
            category,
            operation,
            input_format,
            output_format,
            semantic_status: "algorithm_semantics_may_differ",
            semantic_note,
        }
    }

    fn luma(
        operation: &'static str,
        input_format: &'static str,
        output_format: &'static str,
    ) -> Self {
        Self::luma_input("luma", operation, input_format, output_format)
    }

    fn luma_input(
        category: &'static str,
        operation: &'static str,
        input_format: &'static str,
        output_format: &'static str,
    ) -> Self {
        let packed = matches!(
            input_format,
            "RG24" | "RGB3" | "BGR3" | "BG24" | "RGBA" | "BGRA"
        );
        let algorithm_note = match operation {
            "threshold_triangle" => {
                Some("Triangle histogram selection and tie rules differ from OpenCV")
            }
            "threshold_adaptive_mean_block7_c5" | "threshold_adaptive_mean_radius8_c5" => Some(
                "Adaptive mean border, local-mean rounding, and comparison rules differ from OpenCV",
            ),
            "threshold_adaptive_gaussian_block7_c5" => Some(
                "Adaptive Gaussian kernel, border, rounding, and comparison rules differ from OpenCV",
            ),
            "gaussian_binomial_7x7" => {
                Some("Eidos integer binomial rounding and OpenCV separable filtering may differ")
            }
            "bilateral_disc_3x3_sigma_space1p5_color16" => Some(
                "Eidos fixed-point bilateral weights and OpenCV floating-point accumulation may differ",
            ),
            RUNNING_AVERAGE_BACKGROUND_OPERATION => Some(
                "Both implementations compare against the initialized model before an alpha-0.05 update, but updated f32 model expression evaluation may differ; checksum covers only the output mask",
            ),
            RUNNING_VARIANCE_BACKGROUND_OPERATION => Some(
                "Eidos and the OpenCV primitive pipeline use the same one-step mean/variance model, but floating-point expression evaluation may differ; checksum covers only the output mask",
            ),
            _ => None,
        };
        Self {
            category,
            operation,
            input_format,
            output_format,
            semantic_status: if packed && algorithm_note.is_some() {
                "conversion_and_algorithm_semantics_may_differ"
            } else if packed {
                "conversion_semantics_may_differ"
            } else if algorithm_note.is_some() {
                "algorithm_semantics_may_differ"
            } else {
                "exact_candidate"
            },
            semantic_note: if packed && algorithm_note.is_some() {
                "Both derived-luma conversion and declared operation algorithm details may differ from OpenCV"
            } else if packed {
                "OpenCV cvtColor and Eidos derived-luma rounding may differ; checksum required"
            } else if let Some(note) = algorithm_note {
                note
            } else if input_format == "YUYV" {
                "timed YUYV luma extraction; checksum decides equivalence"
            } else {
                "direct luma plane; checksum decides equivalence"
            },
        }
    }
}

fn is_packed_format_name(format: &str) -> bool {
    matches!(format, "RG24" | "RGB3" | "BGR3" | "BG24" | "RGBA" | "BGRA")
}

fn luma_reference_kind(input_format: &str, pipeline: bool) -> &'static str {
    let converted = input_format == "YUYV" || is_packed_format_name(input_format);
    match (converted, pipeline) {
        (false, false) => "opencv_primitive",
        (false, true) => "opencv_primitive_pipeline",
        (true, false) => "opencv_conversion_plus_primitive",
        (true, true) => "opencv_conversion_plus_pipeline",
    }
}

fn colorspace_reference_kind(metadata: &CellMetadata) -> &'static str {
    let operation = metadata.operation;
    let direct_rgb_input = matches!(metadata.input_format, "RG24" | "RGB3");
    let direct_rgb_output = matches!(metadata.output_format, "RG24" | "RGB3");
    let direct_three_channel_output =
        matches!(metadata.output_format, "RG24" | "RGB3" | "BGR3" | "BG24");
    if matches!(operation, "rgb_to_ycbcr") {
        return "opencv_primitive_pipeline";
    }
    if matches!(operation, "rgb_to_hsv" | "rgb_to_lab") {
        return if direct_rgb_output {
            "opencv_primitive"
        } else {
            "opencv_primitive_pipeline"
        };
    }
    if operation == "ycbcr_to_rgb" {
        return if direct_rgb_input {
            "opencv_primitive_pipeline"
        } else {
            "opencv_conversion_plus_pipeline"
        };
    }
    match (direct_rgb_input, direct_three_channel_output) {
        (true, true) => "opencv_primitive",
        (true, false) => "opencv_primitive_pipeline",
        (false, true) => "opencv_conversion_plus_primitive",
        (false, false) => "opencv_conversion_plus_pipeline",
    }
}

fn reference_kind(metadata: &CellMetadata) -> BenchResult<&'static str> {
    let kind = match metadata.category {
        "luma" => {
            if matches!(
                metadata.operation,
                "sobel_l1_div4"
                    | "prewitt_l1_div3"
                    | "scharr_l1_div16"
                    | "laplacian_cross_abs"
                    | "roberts_l1"
            ) {
                "no_direct_equivalent"
            } else {
                luma_reference_kind(metadata.input_format, false)
            }
        }
        "filter" => {
            let pipeline = matches!(
                metadata.operation,
                "speckle_radius1_threshold16_clamp"
                    | "difference_of_gaussians_radius1_radius2_clamp"
                    | "laplacian_of_gaussian_radius1_clamp"
            );
            luma_reference_kind(metadata.input_format, pipeline)
        }
        "luma_arithmetic" => luma_reference_kind(metadata.input_format, false),
        "pyramid" => luma_reference_kind(metadata.input_format, true),
        "sharpen" => "opencv_primitive_pipeline",
        "colorspace" => colorspace_reference_kind(metadata),
        "motion" => match metadata.operation {
            MOTION_OPERATION => luma_reference_kind(metadata.input_format, false),
            FRAME_DIFFERENCE_OPERATION | THRESHOLD_DIFFERENCE_OPERATION => {
                luma_reference_kind(metadata.input_format, true)
            }
            RUNNING_AVERAGE_BACKGROUND_OPERATION | RUNNING_VARIANCE_BACKGROUND_OPERATION => {
                luma_reference_kind(metadata.input_format, true)
            }
            MOTION_TRAIL_OPERATION
            | "motion_highlight_source_over_red"
            | "motion_highlight_additive_red" => "opencv_primitive_pipeline",
            HEATMAP_FADE_OPERATION | "motion_highlight_replace_red" => "opencv_primitive",
            _ => {
                return Err(invalid_input(format!(
                    "missing reference-kind classification for motion operation {}",
                    metadata.operation
                ))
                .into());
            }
        },
        "geometry"
        | "morphology"
        | "mask"
        | "luma_adjust"
        | "color_adjust"
        | "color_to_luma"
        | "channel_swap"
        | "channel_swap_in_place"
        | "mask_topology"
        | "mask_merge" => "opencv_primitive",
        "mask_cleanup" => "opencv_primitive_pipeline",
        "color_apply_mask" => "opencv_primitive_pipeline",
        "color_mask" => "opencv_primitive_pipeline",
        _ => {
            return Err(invalid_input(format!(
                "missing reference-kind classification for {}/{}",
                metadata.category, metadata.operation
            ))
            .into());
        }
    };
    Ok(kind)
}

fn measure_cell<Run>(
    args: &Args,
    metadata: CellMetadata,
    dimensions: Dimensions,
    mut action: Run,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()>
where
    Run: FnMut(BenchAction) -> BenchResult<u64>,
{
    let reference_kind = reference_kind(&metadata)?;
    let heap = heap_counter();
    for _ in 0..args.warmup {
        let _ = action(BenchAction::Run)?;
    }
    let setup_bytes = heap.map(|counter| counter.setup_bytes());
    let first_row = rows.len();
    let batch = calibrate_batch(args, &mut action)?;
    eprintln!(
        "benchmarking {IMPLEMENTATION}/{}/{}/{}/{} batch={batch}",
        metadata.category, metadata.operation, metadata.input_format, metadata.output_format,
    );
    for sample in 0..args.samples {
        let start = Instant::now();
        for _ in 0..batch {
            let _ = action(BenchAction::Run)?;
        }
        let elapsed_ns = start.elapsed().as_nanos();
        let ns_per_iter = elapsed_ns as f64 / batch as f64;
        let mpix_per_s = if ns_per_iter > 0.0 {
            dimensions.output_pixels() as f64 * 1_000.0 / ns_per_iter
        } else {
            0.0
        };
        rows.push(SampleRow {
            implementation: IMPLEMENTATION,
            category: metadata.category,
            operation: metadata.operation,
            input_format: metadata.input_format,
            output_format: metadata.output_format,
            reference_kind,
            semantic_status: metadata.semantic_status,
            semantic_note: metadata.semantic_note,
            sample,
            batch,
            elapsed_ns,
            ns_per_iter,
            mpix_per_s,
            dimensions,
            checksum: action(BenchAction::Checksum)?,
            heap: None,
        });
    }
    if let (Some(counter), Some(setup_bytes)) = (heap, setup_bytes) {
        let (result, call) = counter.measure_call(|| action(BenchAction::Run));
        let _ = result?;
        attach_heap_stats(&mut rows[first_row..], HeapCellStats { setup_bytes, call });
    }
    if backend_probe_enabled() {
        probe_cell_backend(metadata.cell(), || action(BenchAction::Run))?;
    }
    Ok(())
}

fn measure_in_place_cell<Run>(
    args: &Args,
    metadata: CellMetadata,
    dimensions: Dimensions,
    mut action: Run,
    rows: &mut Vec<SampleRow>,
) -> BenchResult<()>
where
    Run: FnMut(InPlaceBenchAction) -> BenchResult<u64>,
{
    let reference_kind = reference_kind(&metadata)?;
    let heap = heap_counter();
    for _ in 0..args.warmup {
        let _ = action(InPlaceBenchAction::ResetBatch(1))?;
        let _ = action(InPlaceBenchAction::Run(0))?;
    }
    let setup_bytes = heap.map(|counter| counter.setup_bytes());
    let first_row = rows.len();
    let batch = calibrate_in_place_batch(args, &mut action)?;
    eprintln!(
        "benchmarking {IMPLEMENTATION}/{}/{}/{}/{} batch={batch} reset-bank={IN_PLACE_RESET_BANK_CAPACITY}",
        metadata.category, metadata.operation, metadata.input_format, metadata.output_format,
    );
    for sample in 0..args.samples {
        let elapsed_ns = run_in_place_batch(batch, &mut action)?;
        let ns_per_iter = elapsed_ns as f64 / batch as f64;
        let mpix_per_s = if ns_per_iter > 0.0 {
            dimensions.output_pixels() as f64 * 1_000.0 / ns_per_iter
        } else {
            0.0
        };
        rows.push(SampleRow {
            implementation: IMPLEMENTATION,
            category: metadata.category,
            operation: metadata.operation,
            input_format: metadata.input_format,
            output_format: metadata.output_format,
            reference_kind,
            semantic_status: metadata.semantic_status,
            semantic_note: metadata.semantic_note,
            sample,
            batch,
            elapsed_ns,
            ns_per_iter,
            mpix_per_s,
            dimensions,
            checksum: action(InPlaceBenchAction::Checksum)?,
            heap: None,
        });
    }
    if let (Some(counter), Some(setup_bytes)) = (heap, setup_bytes) {
        let _ = action(InPlaceBenchAction::ResetBatch(1))?;
        let (result, call) = counter.measure_call(|| action(InPlaceBenchAction::Run(0)));
        let _ = result?;
        attach_heap_stats(&mut rows[first_row..], HeapCellStats { setup_bytes, call });
    }
    if backend_probe_enabled() {
        let _ = action(InPlaceBenchAction::ResetBatch(1))?;
        probe_cell_backend(metadata.cell(), || action(InPlaceBenchAction::Run(0)))?;
    }
    Ok(())
}

/// Copies one cell's heap result onto each of its sample rows. The probe call
/// ran after every timed sample, so the timed rows are unaffected by it.
fn attach_heap_stats(rows: &mut [SampleRow], stats: HeapCellStats) {
    for row in rows {
        row.heap = Some(stats);
    }
}

fn run_in_place_batch<Run>(batch: u64, action: &mut Run) -> BenchResult<u128>
where
    Run: FnMut(InPlaceBenchAction) -> BenchResult<u64>,
{
    let mut remaining = batch;
    let mut elapsed_ns = 0u128;
    while remaining != 0 {
        let chunk = remaining.min(IN_PLACE_RESET_BANK_CAPACITY as u64) as usize;
        let _ = action(InPlaceBenchAction::ResetBatch(chunk))?;
        let start = Instant::now();
        for index in 0..chunk {
            let _ = action(InPlaceBenchAction::Run(index))?;
        }
        elapsed_ns = elapsed_ns.saturating_add(start.elapsed().as_nanos());
        remaining -= chunk as u64;
    }
    Ok(elapsed_ns)
}

fn calibrate_in_place_batch<Run>(args: &Args, action: &mut Run) -> BenchResult<u64>
where
    Run: FnMut(InPlaceBenchAction) -> BenchResult<u64>,
{
    let target_ns = args.min_sample_time.as_nanos().max(1);
    let mut batch = 1u64;
    loop {
        let elapsed_ns = run_in_place_batch(batch, action)?;
        if elapsed_ns >= target_ns || batch >= args.max_batch {
            return Ok(batch);
        }
        let estimated = if elapsed_ns == 0 {
            batch.saturating_mul(8)
        } else {
            u64::try_from(
                target_ns
                    .saturating_mul(u128::from(batch))
                    .div_ceil(elapsed_ns),
            )
            .unwrap_or(u64::MAX)
        };
        batch = estimated
            .max(batch.saturating_add(1))
            .min(batch.saturating_mul(8))
            .min(args.max_batch);
    }
}

fn calibrate_batch<Run>(args: &Args, action: &mut Run) -> BenchResult<u64>
where
    Run: FnMut(BenchAction) -> BenchResult<u64>,
{
    let target_ns = args.min_sample_time.as_nanos().max(1);
    let mut batch = 1u64;
    loop {
        let start = Instant::now();
        for _ in 0..batch {
            let _ = action(BenchAction::Run)?;
        }
        let elapsed_ns = start.elapsed().as_nanos();
        if elapsed_ns >= target_ns || batch >= args.max_batch {
            return Ok(batch);
        }
        let estimated = if elapsed_ns == 0 {
            batch.saturating_mul(8)
        } else {
            u64::try_from(
                target_ns
                    .saturating_mul(u128::from(batch))
                    .div_ceil(elapsed_ns),
            )
            .unwrap_or(u64::MAX)
        };
        batch = estimated
            .max(batch.saturating_add(1))
            .min(batch.saturating_mul(8))
            .min(args.max_batch);
    }
}

fn source_frame(spec: FormatSpec, rgb: &RgbImage, luma: &GrayImage) -> BenchResult<FrameLease> {
    let (width, height) = rgb.dimensions();
    let mut frame = eidos_frame::allocate(spec.fourcc, width, height)?;
    match spec.fourcc {
        FourCc::R8 | FourCc::GREY => {
            fill_plane_rows(
                &mut frame,
                0,
                luma.as_raw(),
                width as usize,
                height as usize,
            )?;
        }
        FourCc::NV12 => {
            fill_plane_rows(
                &mut frame,
                0,
                luma.as_raw(),
                width as usize,
                height as usize,
            )?;
            let mut uv = frame.visible_rows_mut(1)?;
            uv.for_each_row_mut(|_, mut row| row.data().fill(128));
        }
        FourCc::YUYV => {
            let width = width as usize;
            let source = luma.as_raw();
            let mut rows = frame.visible_rows_mut(0)?;
            rows.for_each_row_mut(|y, mut row| {
                let source = &source[y * width..(y + 1) * width];
                for (x, value) in source.iter().copied().enumerate() {
                    row.data()[x * 2] = value;
                    row.data()[x * 2 + 1] = 128;
                }
            });
        }
        FourCc::RG24 | FourCc::RGB3 | FourCc::BGR3 | FourCc::BG24 | FourCc::RGBA | FourCc::BGRA => {
            fill_packed_rows(&mut frame, spec, rgb)?
        }
        _ => return Err(invalid_input(format!("unsupported matrix source {}", spec.name)).into()),
    }
    // A source frame is shared by the cells that follow; keep it out of the
    // next cell's heap_setup_bytes (the OpenCV runner mirrors this).
    heap_setup_checkpoint();
    Ok(frame)
}

fn shifted_rgb_replicate(source: &RgbImage) -> RgbImage {
    let (width, height) = source.dimensions();
    RgbImage::from_fn(width, height, |x, y| {
        *source.get_pixel((x + 1).min(width - 1), (y + 1).min(height - 1))
    })
}

fn shifted_luma_replicate(source: &GrayImage) -> GrayImage {
    let (width, height) = source.dimensions();
    GrayImage::from_fn(width, height, |x, y| {
        *source.get_pixel((x + 1).min(width - 1), (y + 1).min(height - 1))
    })
}

fn motion_mask_fixture(luma: &GrayImage, shifted_luma: &GrayImage) -> BenchResult<GrayImage> {
    if luma.dimensions() != shifted_luma.dimensions() {
        return Err(invalid_input("motion-mask fixture dimensions differ").into());
    }
    let data = luma
        .as_raw()
        .iter()
        .copied()
        .zip(shifted_luma.as_raw().iter().copied())
        .map(|(prev, current)| {
            if prev.abs_diff(current) > MOTION_MASK_THRESHOLD {
                255
            } else {
                0
            }
        })
        .collect();
    GrayImage::from_raw(luma.width(), luma.height(), data)
        .ok_or_else(|| invalid_input("failed to construct motion-mask fixture").into())
}

fn binary_mask_from_luma(format: FormatSpec, luma: &GrayImage) -> BenchResult<MaskFrame> {
    let (width, height) = luma.dimensions();
    let mut frame = eidos_frame::allocate(format.fourcc, width, height)?;
    fill_binary_mask(&mut frame, luma.as_raw(), width as usize, height as usize)?;
    Ok(MaskFrame::try_from_frame(frame)?)
}

fn copy_first_plane_storage(src: &FrameLease, dst: &mut FrameLease) -> BenchResult<()> {
    let source = src
        .read()
        .ok_or_else(|| invalid_input("source frame is not readable"))?;
    let source_plane = source
        .plane(0)
        .ok_or_else(|| invalid_input("source frame has no first plane"))?;
    let mut destination = dst
        .write()
        .ok_or_else(|| invalid_input("destination frame is not writable"))?;
    let destination_plane = destination
        .plane(0)
        .ok_or_else(|| invalid_input("destination frame has no first plane"))?;
    if source_plane.data.len() != destination_plane.data.len() {
        return Err(invalid_input("frame storage lengths differ").into());
    }
    destination_plane.data.copy_from_slice(source_plane.data);
    Ok(())
}

fn verify_alpha_preserved(template: &FrameLease, output: &FrameLease) -> BenchResult<()> {
    if !matches!(template.descriptor().fourcc, FourCc::RGBA | FourCc::BGRA) {
        return Ok(());
    }
    let template_rows = template.visible_rows(0)?;
    let output_rows = output.visible_rows(0)?;
    if template_rows.len() != output_rows.len()
        || template_rows.row_bytes() != output_rows.row_bytes()
    {
        return Err(invalid_input("alpha verification frame shapes differ").into());
    }
    for y in 0..template_rows.len() {
        let expected = template_rows
            .row(y)
            .ok_or_else(|| invalid_input("missing alpha template row"))?;
        let actual = output_rows
            .row(y)
            .ok_or_else(|| invalid_input("missing alpha output row"))?;
        for x in 0..(template_rows.row_bytes() / 4) {
            if expected.data()[x * 4 + 3] != actual.data()[x * 4 + 3] {
                return Err(invalid_input("motion highlighter modified packed alpha").into());
            }
        }
    }
    Ok(())
}

fn allocate_frame_reset_bank(
    width: u32,
    height: u32,
    fourcc: FourCc,
    template: &FrameLease,
) -> BenchResult<Vec<FrameLease>> {
    let mut bank = Vec::with_capacity(IN_PLACE_RESET_BANK_CAPACITY);
    for _ in 0..IN_PLACE_RESET_BANK_CAPACITY {
        let mut frame = eidos_frame::allocate(fourcc, width, height)?;
        copy_first_plane_storage(template, &mut frame)?;
        bank.push(frame);
    }
    Ok(bank)
}

fn reset_frame_bank(
    template: &FrameLease,
    bank: &mut [FrameLease],
    count: usize,
) -> BenchResult<()> {
    if count > bank.len() || count > IN_PLACE_RESET_BANK_CAPACITY {
        return Err(invalid_input("frame reset-bank request exceeds capacity").into());
    }
    for frame in &mut bank[..count] {
        copy_first_plane_storage(template, frame)?;
    }
    Ok(())
}

fn allocate_luma_reset_bank(
    width: u32,
    height: u32,
    fourcc: FourCc,
    template: &LumaFrame,
) -> BenchResult<Vec<LumaFrame>> {
    let mut bank = Vec::with_capacity(IN_PLACE_RESET_BANK_CAPACITY);
    for _ in 0..IN_PLACE_RESET_BANK_CAPACITY {
        let mut frame = allocate_luma(width, height, fourcc)?;
        copy_first_plane_storage(template.as_frame(), frame.as_frame_mut())?;
        bank.push(frame);
    }
    Ok(bank)
}

fn reset_luma_bank(template: &LumaFrame, bank: &mut [LumaFrame], count: usize) -> BenchResult<()> {
    if count > bank.len() || count > IN_PLACE_RESET_BANK_CAPACITY {
        return Err(invalid_input("luma reset-bank request exceeds capacity").into());
    }
    for frame in &mut bank[..count] {
        copy_first_plane_storage(template.as_frame(), frame.as_frame_mut())?;
    }
    Ok(())
}

fn allocate_heatmap_reset_bank(
    width: u32,
    height: u32,
    fourcc: FourCc,
    template: &HeatMapFrame,
) -> BenchResult<Vec<HeatMapFrame>> {
    let mut bank = Vec::with_capacity(IN_PLACE_RESET_BANK_CAPACITY);
    for _ in 0..IN_PLACE_RESET_BANK_CAPACITY {
        let mut frame = allocate_heatmap(width, height, fourcc)?;
        copy_first_plane_storage(template.as_frame(), frame.as_frame_mut())?;
        bank.push(frame);
    }
    Ok(bank)
}

fn reset_heatmap_bank(
    template: &HeatMapFrame,
    bank: &mut [HeatMapFrame],
    count: usize,
) -> BenchResult<()> {
    if count > bank.len() || count > IN_PLACE_RESET_BANK_CAPACITY {
        return Err(invalid_input("heatmap reset-bank request exceeds capacity").into());
    }
    for frame in &mut bank[..count] {
        copy_first_plane_storage(template.as_frame(), frame.as_frame_mut())?;
    }
    Ok(())
}

fn allocate_mask_reset_bank(
    width: u32,
    height: u32,
    fourcc: FourCc,
    template: &MaskFrame,
) -> BenchResult<Vec<MaskFrame>> {
    let mut bank = Vec::with_capacity(IN_PLACE_RESET_BANK_CAPACITY);
    for _ in 0..IN_PLACE_RESET_BANK_CAPACITY {
        let mut frame = allocate_mask(width, height, fourcc)?;
        copy_first_plane_storage(template.as_frame(), frame.as_frame_mut())?;
        bank.push(frame);
    }
    Ok(bank)
}

fn reset_mask_bank(template: &MaskFrame, bank: &mut [MaskFrame], count: usize) -> BenchResult<()> {
    if count > bank.len() || count > IN_PLACE_RESET_BANK_CAPACITY {
        return Err(invalid_input("mask reset-bank request exceeds capacity").into());
    }
    for frame in &mut bank[..count] {
        copy_first_plane_storage(template.as_frame(), frame.as_frame_mut())?;
    }
    Ok(())
}

fn allocate_motion_mask_reset_bank(
    width: u32,
    height: u32,
    fourcc: FourCc,
) -> BenchResult<Vec<MotionMask>> {
    (0..IN_PLACE_RESET_BANK_CAPACITY)
        .map(|_| allocate_motion_mask(width, height, fourcc))
        .collect()
}

fn reset_running_average_bank(
    initial_frame: &FrameLease,
    models: &mut [RunningAverageBackground],
    outputs: &mut [MotionMask],
    count: usize,
) -> BenchResult<()> {
    if count > models.len() || count > outputs.len() || count > IN_PLACE_RESET_BANK_CAPACITY {
        return Err(invalid_input("running-average reset-bank request exceeds capacity").into());
    }
    for (model, output) in models[..count].iter_mut().zip(&mut outputs[..count]) {
        model.reset();
        model.apply(RunningAverageBackgroundArgs {
            frame: initial_frame.into(),
            dst: output,
        })?;
    }
    Ok(())
}

fn reset_running_variance_bank(
    initial_frame: &FrameLease,
    models: &mut [RunningVarianceBackground],
    outputs: &mut [MotionMask],
    count: usize,
) -> BenchResult<()> {
    if count > models.len() || count > outputs.len() || count > IN_PLACE_RESET_BANK_CAPACITY {
        return Err(invalid_input("running-variance reset-bank request exceeds capacity").into());
    }
    for (model, output) in models[..count].iter_mut().zip(&mut outputs[..count]) {
        model.reset();
        model.apply(RunningVarianceBackgroundArgs {
            frame: initial_frame.into(),
            dst: output,
        })?;
    }
    Ok(())
}

fn fill_packed_rows(frame: &mut FrameLease, spec: FormatSpec, rgb: &RgbImage) -> BenchResult<()> {
    let (width, height) = rgb.dimensions();
    let width = width as usize;
    let source = rgb.as_raw();
    let bgr = matches!(spec.fourcc, FourCc::BGR3 | FourCc::BG24 | FourCc::BGRA);
    let mut rows = frame.visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            let src = (y * width + x) * 3;
            let dst = x * spec.bytes_per_pixel;
            let r = source[src];
            let g = source[src + 1];
            let b = source[src + 2];
            if bgr {
                row.data()[dst..dst + 3].copy_from_slice(&[b, g, r]);
            } else {
                row.data()[dst..dst + 3].copy_from_slice(&[r, g, b]);
            }
            if spec.bytes_per_pixel == 4 {
                row.data()[dst + 3] = 255;
            }
        }
    });
    debug_assert_eq!(rows.len(), height as usize);
    Ok(())
}

fn fill_plane_rows(
    frame: &mut FrameLease,
    plane: usize,
    source: &[u8],
    row_bytes: usize,
    height: usize,
) -> BenchResult<()> {
    let mut rows = frame.visible_rows_mut(plane)?;
    if rows.len() != height || rows.row_bytes() < row_bytes || source.len() < row_bytes * height {
        return Err(invalid_input("source bytes do not match destination plane").into());
    }
    rows.for_each_row_mut(|y, mut row| {
        let start = y * row_bytes;
        row.data()[..row_bytes].copy_from_slice(&source[start..start + row_bytes]);
    });
    Ok(())
}

fn fill_binary_mask(
    frame: &mut FrameLease,
    luma: &[u8],
    width: usize,
    height: usize,
) -> BenchResult<()> {
    let mut rows = frame.visible_rows_mut(0)?;
    if rows.len() != height || luma.len() < width * height {
        return Err(invalid_input("binary mask source dimensions differ").into());
    }
    rows.for_each_row_mut(|y, mut row| {
        for (src, dst) in luma[y * width..(y + 1) * width]
            .iter()
            .zip(&mut row.data()[..width])
        {
            *dst = 0u8.wrapping_sub((*src >= 128) as u8);
        }
    });
    Ok(())
}

fn allocate_luma(width: u32, height: u32, fourcc: FourCc) -> BenchResult<LumaFrame> {
    Ok(LumaFrame::try_from_frame(eidos_frame::allocate(
        fourcc, width, height,
    )?)?)
}

fn allocate_edge(width: u32, height: u32, fourcc: FourCc) -> BenchResult<EdgeFrame> {
    Ok(EdgeFrame::try_from_frame(eidos_frame::allocate(
        fourcc, width, height,
    )?)?)
}

fn allocate_mask(width: u32, height: u32, fourcc: FourCc) -> BenchResult<MaskFrame> {
    Ok(MaskFrame::try_from_frame(eidos_frame::allocate(
        fourcc, width, height,
    )?)?)
}

fn allocate_heatmap(width: u32, height: u32, fourcc: FourCc) -> BenchResult<HeatMapFrame> {
    Ok(HeatMapFrame::try_from_frame(eidos_frame::allocate(
        fourcc, width, height,
    )?)?)
}

fn allocate_motion_mask(width: u32, height: u32, fourcc: FourCc) -> BenchResult<MotionMask> {
    Ok(MotionMask::try_from_frame(eidos_frame::allocate(
        fourcc, width, height,
    )?)?)
}

fn checksum_frame(frame: &FrameLease) -> BenchResult<u64> {
    let rows = frame.visible_rows(0)?;
    let mut hash = FNV_OFFSET;
    for row in rows.iter() {
        for &byte in row.data().iter().take(rows.row_bytes()) {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(FNV_PRIME);
        }
    }
    Ok(hash)
}

fn checksum_bytes(bytes: &[u8]) -> u64 {
    bytes.iter().fold(FNV_OFFSET, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    })
}

fn center_half_rect(width: u32, height: u32) -> RectI {
    let crop_width = width / 2;
    let crop_height = height / 2;
    RectI {
        x: ((width - crop_width) / 2) as i32,
        y: ((height - crop_height) / 2) as i32,
        width: crop_width,
        height: crop_height,
    }
}

fn runner_declared_variants() -> BTreeSet<(&'static str, &'static str)> {
    let mut variants = BTreeSet::new();
    variants.extend(
        LUMA_OPERATIONS
            .iter()
            .copied()
            .map(|operation| ("luma", operation)),
    );
    variants.extend(
        FILTER_OPERATIONS
            .iter()
            .copied()
            .map(|operation| ("filter", operation)),
    );
    variants.insert(("filter", CLAHE_OPERATION));
    variants.insert(("filter", CLAHE64_OPERATION));
    variants.extend(
        LUMA_ARITHMETIC_OPERATIONS
            .iter()
            .map(|(_, operation)| ("luma_arithmetic", *operation)),
    );
    variants.extend(
        LUMA_ADJUST_OPERATIONS
            .iter()
            .copied()
            .map(|operation| ("luma_adjust", operation)),
    );
    variants.insert(("color_adjust", COLOR_ADJUST_OPERATION));
    variants.insert(("color_to_luma", COLOR_TO_LUMA_OPERATION));
    variants.extend(
        COLORSPACE_OPERATIONS
            .iter()
            .map(|(_, operation)| ("colorspace", *operation)),
    );
    variants.insert(("pyramid", PYRAMID_OPERATION));
    variants.insert(("sharpen", UNSHARP_OPERATION));
    variants.insert(("sharpen", HIGH_BOOST_OPERATION));
    variants.extend(
        GEOMETRY_OPERATIONS
            .iter()
            .copied()
            .map(|operation| ("geometry", operation)),
    );
    variants.extend(
        MORPHOLOGY_OPERATIONS
            .iter()
            .map(|spec| ("morphology", spec.name)),
    );
    variants.insert(("mask", MASK_INVERT_OPERATION));
    variants.extend(
        MASK_COMBINE_OPERATIONS
            .iter()
            .map(|(_, operation)| ("mask", *operation)),
    );
    variants.extend(
        GRAYSCALE_MORPHOLOGY_OPERATIONS
            .iter()
            .map(|(_, operation)| ("mask", *operation)),
    );
    variants.insert(("motion", MOTION_OPERATION));
    variants.insert(("motion", FRAME_DIFFERENCE_OPERATION));
    variants.insert(("motion", THRESHOLD_DIFFERENCE_OPERATION));
    variants.insert(("motion", RUNNING_AVERAGE_BACKGROUND_OPERATION));
    variants.insert(("motion", RUNNING_VARIANCE_BACKGROUND_OPERATION));
    variants.insert(("motion", MOTION_TRAIL_OPERATION));
    variants.insert(("motion", HEATMAP_FADE_OPERATION));
    variants.extend(
        MOTION_HIGHLIGHT_OPERATIONS
            .iter()
            .map(|(_, operation)| ("motion", *operation)),
    );
    variants.insert(("channel_swap", CHANNEL_SWAP_OPERATION));
    variants.insert(("channel_swap_in_place", IN_PLACE_CHANNEL_SWAP_OPERATION));
    variants.insert(("color_mask", COLOR_MASK_LUMA_OPERATION));
    variants.insert(("mask_merge", MERGE_MASKS_OPERATION));
    variants.insert(("color_apply_mask", APPLY_MASK_OPERATION));
    variants.insert(("mask_cleanup", MASK_DOWNSCALE_OPERATION));
    variants.insert(("mask_cleanup", REMOVE_SMALL_NOISE_OPERATION));
    variants.extend(
        MASK_TOPOLOGY_OPERATIONS
            .iter()
            .map(|operation| ("mask_topology", *operation)),
    );
    variants
}

fn runner_declared_variant_count() -> usize {
    LUMA_OPERATIONS.len()
        + FILTER_OPERATIONS.len()
        + 2 // CLAHE variants
        + LUMA_ARITHMETIC_OPERATIONS.len()
        + LUMA_ADJUST_OPERATIONS.len()
        + 2 // color adjustment and color-to-luma
        + COLORSPACE_OPERATIONS.len()
        + 1 // pyramid
        + 2 // sharpen variants
        + GEOMETRY_OPERATIONS.len()
        + MORPHOLOGY_OPERATIONS.len()
        + 1 // mask invert
        + MASK_COMBINE_OPERATIONS.len()
        + GRAYSCALE_MORPHOLOGY_OPERATIONS.len()
        + 7 // stateless/stateful motion variants outside highlighting
        + MOTION_HIGHLIGHT_OPERATIONS.len()
        + 1 // channel swap
        + 1 // in-place channel swap
        + 1 // luma-range color mask
        + MASK_TOPOLOGY_OPERATIONS.len()
        + 1 // merge masks
        + 1 // apply mask
        + 2 // mask downscale and small-noise removal
}

fn manifest_variant_keys() -> BTreeSet<(&'static str, &'static str)> {
    MYRA_OPERATION_VARIANTS
        .iter()
        .map(|variant| (variant.category, variant.benchmark_operation))
        .collect()
}

fn validate_runner_manifest() -> BenchResult<()> {
    let declared = runner_declared_variants();
    let declaration_count = runner_declared_variant_count();
    let manifest = manifest_variant_keys();
    if declared == manifest
        && declaration_count == declared.len()
        && declared.len() == FULL_MATRIX_NAMED_OPERATION_VARIANTS
    {
        return Ok(());
    }

    let missing = manifest.difference(&declared).copied().collect::<Vec<_>>();
    let unregistered = declared.difference(&manifest).copied().collect::<Vec<_>>();
    Err(invalid_input(format!(
        "Myra variant manifest drift: {declaration_count} declarations collapsed to {} unique variants; missing runner variants {missing:?}; unregistered runner variants {unregistered:?}",
        declared.len()
    ))
    .into())
}

fn validate_selected_filters(args: &Args) -> BenchResult<()> {
    let known_categories = MYRA_OPERATION_VARIANTS
        .iter()
        .map(|variant| variant.category)
        .collect::<BTreeSet<_>>();
    let known_operations = MYRA_OPERATION_VARIANTS
        .iter()
        .map(|variant| variant.benchmark_operation)
        .collect::<BTreeSet<_>>();
    let known_formats = LUMA_INPUT_FORMATS
        .iter()
        .map(|format| format.name)
        .collect::<BTreeSet<_>>();

    for (flag, selected, known) in [
        ("--categories", args.categories.as_ref(), &known_categories),
        ("--operations", args.operations.as_ref(), &known_operations),
        ("--formats", args.formats.as_ref(), &known_formats),
    ] {
        let Some(selected) = selected else {
            continue;
        };
        let unknown = selected
            .iter()
            .filter(|value| !known.contains(value.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        if !unknown.is_empty() {
            return Err(invalid_input(format!(
                "{flag} contains values absent from the Myra manifest: {unknown:?}"
            ))
            .into());
        }
    }
    Ok(())
}

fn selected_expected_cells(args: &Args) -> Vec<MyraMatrixCell> {
    expected_myra_matrix_cells()
        .into_iter()
        .filter(|cell| {
            wants_category(args, cell.category)
                && wants_operation(args, cell.benchmark_operation)
                && wants_format(args, cell.input_format)
                && wants_format(args, cell.output_format)
        })
        .collect()
}

fn expected_cells_csv(cells: &[MyraMatrixCell]) -> String {
    let mut output = String::from("category,benchmark_operation,input_format,output_format\n");
    for cell in cells {
        let _ = writeln!(
            output,
            "{},{},{},{}",
            cell.category, cell.benchmark_operation, cell.input_format, cell.output_format,
        );
    }
    output
}

fn validate_emitted_matrix(
    args: &Args,
    rows: &[SampleRow],
    expected_cells: &[MyraMatrixCell],
) -> BenchResult<()> {
    let expected = expected_cells.iter().copied().collect::<BTreeSet<_>>();
    if expected.len() != expected_cells.len() {
        return Err(invalid_input("the expected Myra manifest contains duplicate cells").into());
    }

    let mut sample_counts = BTreeMap::<MyraMatrixCell, usize>::new();
    for row in rows {
        *sample_counts
            .entry(MyraMatrixCell::new(
                row.category,
                row.operation,
                row.input_format,
                row.output_format,
            ))
            .or_default() += 1;
    }
    let emitted = sample_counts.keys().copied().collect::<BTreeSet<_>>();
    if emitted != expected {
        let missing = expected.difference(&emitted).copied().collect::<Vec<_>>();
        let unexpected = emitted.difference(&expected).copied().collect::<Vec<_>>();
        return Err(invalid_input(format!(
            "Myra emitted-cell set differs from the selected manifest: missing {missing:?}; unexpected {unexpected:?}"
        ))
        .into());
    }

    let invalid_sample_counts = sample_counts
        .into_iter()
        .filter(|(_, count)| *count != args.samples)
        .collect::<Vec<_>>();
    if !invalid_sample_counts.is_empty() {
        return Err(invalid_input(format!(
            "Myra cells emitted the wrong sample count (expected {}): {invalid_sample_counts:?}",
            args.samples
        ))
        .into());
    }

    let full_matrix =
        args.categories.is_none() && args.operations.is_none() && args.formats.is_none();
    if full_matrix && expected.len() != FULL_MATRIX_CELL_COUNT {
        return Err(invalid_input(format!(
            "full Myra manifest contains {} unique cells; expected {FULL_MATRIX_CELL_COUNT}",
            expected.len()
        ))
        .into());
    }
    Ok(())
}

fn wants_category(args: &Args, category: &str) -> bool {
    args.categories
        .as_ref()
        .is_none_or(|selected| selected.contains(category))
}

fn wants_operation(args: &Args, operation: &str) -> bool {
    args.operations
        .as_ref()
        .is_none_or(|selected| selected.contains(operation))
}

fn wants_format(args: &Args, format: &str) -> bool {
    args.formats
        .as_ref()
        .is_none_or(|selected| selected.contains(format))
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\r', '\n']) {
        let escaped = value.replace('"', "\"\"");
        format!("\"{escaped}\"")
    } else {
        value.to_owned()
    }
}

fn write_csv(output: &mut String, rows: &[SampleRow]) -> std::fmt::Result {
    writeln!(
        output,
        "implementation,category,operation,input_format,output_format,reference_kind,semantic_status,semantic_note,sample,batch,elapsed_ns,ns_per_iter,mpix_per_s,input_width,input_height,output_width,output_height,checksum,{HEAP_CSV_COLUMNS}"
    )?;
    for row in rows {
        writeln!(
            output,
            "{},{},{},{},{},{},{},{},{},{},{},{:.3},{:.6},{},{},{},{},{},{}",
            csv_field(row.implementation),
            csv_field(row.category),
            csv_field(row.operation),
            csv_field(row.input_format),
            csv_field(row.output_format),
            csv_field(row.reference_kind),
            csv_field(row.semantic_status),
            csv_field(row.semantic_note),
            row.sample,
            row.batch,
            row.elapsed_ns,
            row.ns_per_iter,
            row.mpix_per_s,
            row.dimensions.input_width,
            row.dimensions.input_height,
            row.dimensions.output_width,
            row.dimensions.output_height,
            row.checksum,
            HeapCellStats::csv_fields(row.heap.as_ref()),
        )?;
    }
    Ok(())
}

fn write_provenance(
    output: &mut String,
    args: &Args,
    width: u32,
    height: u32,
    input_sha256: &str,
    row_count: usize,
    expected_cell_count: usize,
    expected_cells_sha256: &str,
    route_sidecar_rows: usize,
    motion_mask_active_pixels: usize,
    motion_mask_checksum: u64,
) -> std::fmt::Result {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    writeln!(output, "# format=eidos-myra-opencv5-matrix-v2")?;
    writeln!(output, "# csv_schema_version=3")?;
    writeln!(
        output,
        "# reference_kind_vocabulary={REFERENCE_KIND_VOCABULARY}"
    )?;
    writeln!(output, "# implementation={IMPLEMENTATION}")?;
    writeln!(output, "# runner=crates/benches/src/bin/myra_ops_matrix.rs")?;
    writeln!(output, "# unix_timestamp={timestamp}")?;
    writeln!(output, "# input={}", args.input.display())?;
    writeln!(output, "# input_sha256={input_sha256}")?;
    writeln!(output, "# input_dimensions={width}x{height}")?;
    writeln!(
        output,
        "# luma_input={}",
        args.luma_input.as_deref().map_or_else(
            || "converted_from_input".to_owned(),
            |path| path.display().to_string()
        )
    )?;
    writeln!(output, "# samples={}", args.samples)?;
    writeln!(output, "# warmup_iterations={}", args.warmup)?;
    writeln!(
        output,
        "# min_sample_time_ns={}",
        args.min_sample_time.as_nanos()
    )?;
    writeln!(output, "# max_batch={}", args.max_batch)?;
    writeln!(
        output,
        "# decode_source_construction_allocation_timed=false"
    )?;
    writeln!(
        output,
        "# in_place_reset_bank_capacity={IN_PLACE_RESET_BANK_CAPACITY}"
    )?;
    writeln!(
        output,
        "# in_place_batch_timing=logical batch split into reset-bank chunks; reset copies excluded and timed chunk durations summed"
    )?;
    writeln!(
        output,
        "# in_place_checksum=independent reset plus one apply plus hash"
    )?;
    writeln!(output, "# checksum=fnv1a64-visible-plane0-row-major")?;
    writeln!(output, "# packed_alpha=255")?;
    writeln!(output, "# colorspace_same_fourcc_path=Native")?;
    writeln!(output, "# colorspace_cross_fourcc_path=Converted")?;
    writeln!(output, "# colorspace_hsv_encoding=full_byte_range_0_255")?;
    writeln!(output, "# colorspace_ycbcr_logical_order=Y,Cb,Cr")?;
    writeln!(output, "# colorspace_synthesized_alpha=255")?;
    writeln!(output, "# pyramid_levels={PYRAMID_LEVELS}")?;
    writeln!(
        output,
        "# pyramid_reference_shape=level_zero_plus_three_repeated_2x_area_reductions"
    )?;
    writeln!(
        output,
        "# pyramid_checksum=final_level_only_all_levels_timed"
    )?;
    writeln!(output, "# unsharp_config=radius1,amount0.75,border_clamp")?;
    writeln!(output, "# high_boost_config=radius1,boost1.5,border_clamp")?;
    writeln!(
        output,
        "# expanded_filter_config=emboss3x3_offset128;local_radius2;speckle_radius1_threshold16;dog_radius1_radius2;log_radius1;all_border_clamp"
    )?;
    writeln!(output, "# clahe_config=pixel_tiles8x8,clip_limit4")?;
    writeln!(output, "# clahe64_bit_shift=2")?;
    writeln!(
        output,
        "# motion_mask_predicate=absdiff(myra_luma,shifted_replicate_x1_y1)>{MOTION_MASK_THRESHOLD}"
    )?;
    writeln!(
        output,
        "# motion_mask_active_pixels={motion_mask_active_pixels}"
    )?;
    writeln!(output, "# motion_mask_fnv1a64={motion_mask_checksum}")?;
    writeln!(
        output,
        "# motion_stateless_config=frame_threshold16_absolute;hysteresis_low16_high32;trail_add32_decay4;fade_decay8;highlight_red"
    )?;
    writeln!(
        output,
        "# motion_background_config=one initialized Myra model plus one shifted-frame update;average_alpha0.05_threshold16;variance_alpha0.05_mean_alpha0.05_initial16_sigma3_threshold16;luma_prefer_native;update_adapt_always;shadow_disabled"
    )?;
    writeln!(
        output,
        "# motion_background_reset=initial model construction excluded;shifted-frame conversion, model update, and output mask timed"
    )?;
    writeln!(
        output,
        "# motion_background_checksum=output mask after one update;updated floating-point model state is not hashed"
    )?;
    writeln!(output, "# motion_highlighter_alpha=preserved")?;
    writeln!(output, "# yuyv_chroma=128")?;
    writeln!(output, "# nv12_chroma=128")?;
    writeln!(output, "# source_luma=image-rs decoded Myra luma")?;
    writeln!(output, "# packed_source=image-rs decoded Myra RGB")?;
    writeln!(
        output,
        "# full_matrix_named_operation_variants={FULL_MATRIX_NAMED_OPERATION_VARIANTS}"
    )?;
    writeln!(output, "# full_matrix_cell_count={FULL_MATRIX_CELL_COUNT}")?;
    writeln!(
        output,
        "# selected_expected_cell_count={expected_cell_count}"
    )?;
    writeln!(
        output,
        "# selected_expected_cells_sha256={expected_cells_sha256}"
    )?;
    writeln!(output, "# exact_expected_cell_set_validated=true")?;
    writeln!(
        output,
        "# route_sidecar_enabled={}",
        args.route_sidecar_out.is_some()
    )?;
    writeln!(output, "# route_sidecar_schema_version=1")?;
    writeln!(
        output,
        "# route_sidecar_out={}",
        args.route_sidecar_out.as_deref().map_or_else(
            || "not_requested".to_owned(),
            |path| path.display().to_string()
        )
    )?;
    writeln!(output, "# route_sidecar_rows={route_sidecar_rows}")?;
    writeln!(
        output,
        "# route_telemetry_capture=one post-samples metrics snapshot per selected cell"
    )?;
    writeln!(output, "# route_telemetry_timed=false")?;
    writeln!(
        output,
        "# backend_probe={}",
        if args.backend_sidecar_out.is_some() {
            "one untimed backend_tally call per cell after samples"
        } else {
            "not_requested"
        }
    )?;
    writeln!(output, "# eidos_worker_threads={}", worker_threads())?;
    writeln!(
        output,
        "# heap_counter={}",
        if heap_counter().is_some() {
            "preloaded"
        } else {
            "absent"
        }
    )?;
    writeln!(output, "# heap_probe={HEAP_PROBE_DEFINITION}")?;
    writeln!(output, "# result_rows={row_count}")?;
    Ok(())
}

fn parse_args() -> BenchResult<Args> {
    let mut args = Args {
        input: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../Myra.jpg"),
        csv_out: None,
        expected_cells_out: None,
        route_sidecar_out: None,
        canonical_rgb_out: None,
        canonical_luma_out: None,
        backend_sidecar_out: None,
        luma_input: None,
        expect_size: None,
        derive_sizes: None,
        derive_dir: None,
        variants_out: None,
        samples: 20,
        warmup: 3,
        min_sample_time: Duration::from_millis(100),
        max_batch: 1_048_576,
        categories: None,
        operations: None,
        formats: None,
    };
    let raw = std::env::args().skip(1).collect::<Vec<_>>();
    let mut index = 0usize;
    while index < raw.len() {
        let name = raw[index].as_str();
        match name {
            "--input" => args.input = PathBuf::from(value_after(&raw, &mut index, name)?),
            "--csv-out" => {
                let value = value_after(&raw, &mut index, name)?;
                args.csv_out = (value != "-").then(|| PathBuf::from(value));
            }
            "--expected-cells-out" => {
                args.expected_cells_out = Some(PathBuf::from(value_after(&raw, &mut index, name)?));
            }
            "--route-sidecar-out" => {
                args.route_sidecar_out = Some(PathBuf::from(value_after(&raw, &mut index, name)?));
            }
            "--canonical-rgb-out" => {
                args.canonical_rgb_out = Some(PathBuf::from(value_after(&raw, &mut index, name)?));
            }
            "--canonical-luma-out" => {
                args.canonical_luma_out = Some(PathBuf::from(value_after(&raw, &mut index, name)?));
            }
            "--backend-sidecar-out" => {
                args.backend_sidecar_out =
                    Some(PathBuf::from(value_after(&raw, &mut index, name)?));
            }
            "--luma-input" => {
                args.luma_input = Some(PathBuf::from(value_after(&raw, &mut index, name)?));
            }
            "--expect-size" => {
                args.expect_size = Some(
                    value_after(&raw, &mut index, name)?
                        .parse()
                        .map_err(invalid_input)?,
                );
            }
            "--derive-sizes" => {
                args.derive_sizes = Some(
                    parse_matrix_size_requests(value_after(&raw, &mut index, name)?)
                        .map_err(invalid_input)?,
                );
            }
            "--derive-dir" => {
                args.derive_dir = Some(PathBuf::from(value_after(&raw, &mut index, name)?));
            }
            "--variants-out" => {
                args.variants_out = Some(PathBuf::from(value_after(&raw, &mut index, name)?));
            }
            "--samples" => args.samples = parse_value(value_after(&raw, &mut index, name)?, name)?,
            "--warmup" => args.warmup = parse_value(value_after(&raw, &mut index, name)?, name)?,
            "--min-sample-ms" => {
                let milliseconds: f64 = parse_value(value_after(&raw, &mut index, name)?, name)?;
                if !milliseconds.is_finite() || milliseconds <= 0.0 {
                    return Err(invalid_input("--min-sample-ms must be finite and > 0").into());
                }
                args.min_sample_time = Duration::from_secs_f64(milliseconds / 1_000.0);
            }
            "--max-batch" => {
                args.max_batch = parse_value(value_after(&raw, &mut index, name)?, name)?;
            }
            "--categories" => {
                args.categories = Some(csv_set(value_after(&raw, &mut index, name)?));
            }
            "--operations" => {
                args.operations = Some(csv_set(value_after(&raw, &mut index, name)?));
            }
            "--formats" => {
                args.formats = Some(csv_set(value_after(&raw, &mut index, name)?));
            }
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            _ => return Err(invalid_input(format!("unknown argument `{name}`")).into()),
        }
        index += 1;
    }
    if args.samples == 0 || args.max_batch == 0 {
        return Err(invalid_input("--samples and --max-batch must be > 0").into());
    }
    if args.derive_sizes.is_some() != args.derive_dir.is_some() {
        return Err(invalid_input("--derive-sizes and --derive-dir go together").into());
    }
    if args.categories.as_ref().is_some_and(BTreeSet::is_empty)
        || args.operations.as_ref().is_some_and(BTreeSet::is_empty)
        || args.formats.as_ref().is_some_and(BTreeSet::is_empty)
    {
        return Err(invalid_input("CSV filters must not be empty").into());
    }
    Ok(args)
}

fn value_after<'a>(raw: &'a [String], index: &mut usize, name: &str) -> BenchResult<&'a str> {
    *index += 1;
    raw.get(*index)
        .map(String::as_str)
        .ok_or_else(|| invalid_input(format!("{name} requires a value")).into())
}

fn parse_value<T>(value: &str, name: &str) -> BenchResult<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    value
        .parse()
        .map_err(|error| invalid_input(format!("invalid {name} value `{value}`: {error}")).into())
}

fn csv_set(value: &str) -> BTreeSet<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

fn print_help() {
    eprintln!(
        "usage: myra_ops_matrix [options]\n\
         --input PATH             Myra input (default repository Myra.jpg)\n\
         --csv-out PATH|-         Output CSV with provenance comments\n\
         --expected-cells-out PATH Write the exact selected cell manifest\n\
         --route-sidecar-out PATH Write strict post-sample route telemetry (registered cells only)\n\
         --canonical-rgb-out PATH Write canonical binary PPM sidecar\n\
         --canonical-luma-out PATH Write canonical binary PGM sidecar\n\
         --backend-sidecar-out PATH Probe each cell once more in a backend tally and write the backends\n\
         --luma-input PGM         Use this luma instead of converting the input (same bytes as OpenCV)\n\
         --expect-size WxH        Fail unless the decoded input has exactly this size\n\
         --derive-sizes CSV       canonical and/or WxH; with --derive-dir writes DIR/WxH.ppm,\n\
                                  DIR/WxH.pgm and DIR/sizes.csv, then exits\n\
         --derive-dir DIR         Output directory of --derive-sizes\n\
         --variants-out PATH      Write the operation-variant to support-catalog map as CSV\n\
         --samples N              Samples per cell (default 20)\n\
         --warmup N               Untimed calls per cell (default 3)\n\
         --min-sample-ms MS       Calibrated window target (default 100)\n\
         --max-batch N            Calibration cap (default 1048576)\n\
         --categories CSV         luma,filter,luma_arithmetic,luma_adjust,color_adjust,color_to_luma,colorspace,pyramid,sharpen,geometry,morphology,mask,motion,channel_swap,channel_swap_in_place,color_mask,mask_topology,mask_merge,color_apply_mask,mask_cleanup\n\
         --operations CSV         Exact operation IDs\n\
         --formats CSV            Exact format labels"
    );
}

fn write_binary_pnm(
    path: &std::path::Path,
    magic: &[u8; 2],
    width: u32,
    height: u32,
    pixels: &[u8],
) -> BenchResult<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let file = fs::File::create(path)?;
    let mut writer = io::BufWriter::new(file);
    writeln!(writer, "{}", std::str::from_utf8(magic)?)?;
    writeln!(writer, "{width} {height}")?;
    writeln!(writer, "255")?;
    writer.write_all(pixels)?;
    writer.flush()?;
    Ok(())
}

/// Writes the RGB PPM and luma PGM of every requested size, derived from
/// `input`, plus the `sizes.csv` manifest.
fn derive_size_inputs(
    input: &std::path::Path,
    requests: &[MatrixSizeRequest],
    dir: &std::path::Path,
) -> BenchResult<()> {
    let canonical = image::load_from_memory(&fs::read(input)?)?.to_rgb8();
    let (width, height) = canonical.dimensions();
    let sizes = resolve_matrix_sizes(requests, width, height).map_err(invalid_input)?;
    let mut manifest = format!("{MATRIX_SIZE_MANIFEST_HEADER}\n");
    for (size, is_canonical) in sizes {
        let (rgb, luma) = derive_matrix_input(&canonical, size);
        let (width, height) = (size.width, size.height);
        write_binary_pnm(
            &dir.join(format!("{size}.ppm")),
            b"P6",
            width,
            height,
            rgb.as_raw(),
        )?;
        write_binary_pnm(
            &dir.join(format!("{size}.pgm")),
            b"P5",
            width,
            height,
            luma.as_raw(),
        )?;
        manifest.push_str(&matrix_size_manifest_row(size, is_canonical));
        manifest.push('\n');
    }
    write_text_file(&dir.join("sizes.csv"), &manifest)
}

/// The configured operation variants with their public and support-catalog
/// identities, so reports can join matrix cells to the coverage ledger.
fn operation_variants_csv() -> String {
    let mut output = String::from(
        "category,benchmark_operation,public_crate,public_operation,support_crate,support_operation\n",
    );
    for variant in MYRA_OPERATION_VARIANTS {
        let _ = writeln!(
            output,
            "{},{},{},{},{},{}",
            variant.category,
            variant.benchmark_operation,
            variant.public_target.crate_name,
            variant.public_target.operation,
            variant.support_label.crate_name,
            variant.support_label.operation,
        );
    }
    output
}

#[cfg(feature = "rayon")]
fn worker_threads() -> usize {
    rayon::current_num_threads()
}

#[cfg(not(feature = "rayon"))]
fn worker_threads() -> usize {
    1
}

fn write_text_file(path: &std::path::Path, contents: &str) -> BenchResult<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, contents)?;
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    // sha2 0.11 digests are `hybrid_array::Array`s, which have no `LowerHex`.
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            use std::fmt::Write as _;
            let _ = write!(out, "{byte:02x}");
            out
        })
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_args() -> Args {
        Args {
            input: PathBuf::new(),
            csv_out: None,
            expected_cells_out: None,
            route_sidecar_out: None,
            canonical_rgb_out: None,
            canonical_luma_out: None,
            backend_sidecar_out: None,
            luma_input: None,
            expect_size: None,
            derive_sizes: None,
            derive_dir: None,
            variants_out: None,
            samples: 1,
            warmup: 0,
            min_sample_time: Duration::from_millis(1),
            max_batch: 1,
            categories: None,
            operations: None,
            formats: None,
        }
    }

    #[test]
    fn runner_and_filters_are_locked_to_the_myra_manifest() {
        validate_runner_manifest().expect("runner declarations match manifest");
        assert_eq!(runner_declared_variant_count(), 130);

        let mut args = test_args();
        args.operations = Some(BTreeSet::from(["not_a_real_operation".to_owned()]));
        let error = validate_selected_filters(&args).expect_err("unknown operation must fail");
        assert!(error.to_string().contains("not_a_real_operation"));

        args.operations = Some(BTreeSet::from(["threshold_fixed_128".to_owned()]));
        args.categories = Some(BTreeSet::from(["luma".to_owned()]));
        args.formats = Some(BTreeSet::from(["NV12".to_owned(), "R8".to_owned()]));
        validate_selected_filters(&args).expect("registered filters");
    }

    #[test]
    fn median_and_speckle_route_hooks_only_capture_post_sample_metrics() {
        let declarations =
            registered_myra_route_sidecar_declarations().expect("registered declarations");
        let selected_declarations =
            ["median_5x5_clamp", "speckle_radius1_threshold16_clamp"].map(|configured_variant| {
                declarations
                    .iter()
                    .copied()
                    .find(|declaration| {
                        declaration.key.configured_variant == configured_variant
                            && declaration.key.input_format == "R8"
                            && declaration.key.output_format == "R8"
                    })
                    .expect("configured R8-to-R8 declaration")
            });
        let selected_cells = selected_declarations.map(|declaration| {
            MyraMatrixCell::new(
                declaration.key.category,
                declaration.key.configured_variant,
                declaration.key.input_format,
                declaration.key.output_format,
            )
        });
        let mut collector = RouteSidecarCollector::new(
            CompiledRouteProfile::current(),
            &selected_cells,
            &declarations,
        )
        .expect("two-cell route collector");
        let operation_calls = 0usize;

        for declaration in selected_declarations {
            let metadata = CellMetadata::exact(
                declaration.key.category,
                declaration.key.configured_variant,
                declaration.key.input_format,
                declaration.key.output_format,
            );
            let metrics = CvOperationMetrics {
                operation_id: declaration.operation_id,
                input_format: Some(declaration.input_fourcc),
                output_format: Some(declaration.output_fourcc),
                selected_path: declaration.path_kind,
                selected_backend: eidos_core::CvBackendKind::ScalarSpecialized,
                selected_parallelism: eidos_core::CvParallelismKind::Serial,
                worker_threads: 1,
                ..CvOperationMetrics::default()
            };
            record_post_sample_route_metrics(Some(&mut collector), metadata, &metrics)
                .expect("post-sample route hook");
        }

        assert_eq!(operation_calls, 0);
        assert_eq!(collector.observed_count(), 2);
        let csv = collector.finish_csv().expect("complete route sidecar");
        assert_eq!(csv.lines().count(), 3);
        assert_eq!(
            csv.matches(",post-samples-metrics-snapshot,1,false,")
                .count(),
            2
        );
    }

    #[test]
    fn in_place_batch_resets_every_frame_before_each_single_apply() {
        let mut mutated = [false; IN_PLACE_RESET_BANK_CAPACITY];
        let mut reset_chunks = Vec::new();
        let mut applies = 0usize;
        let _elapsed = run_in_place_batch(11, &mut |action| -> BenchResult<u64> {
            match action {
                InPlaceBenchAction::ResetBatch(count) => {
                    reset_chunks.push(count);
                    mutated[..count].fill(false);
                }
                InPlaceBenchAction::Run(index) => {
                    assert!(
                        !mutated[index],
                        "bank frame was applied while still mutated"
                    );
                    mutated[index] = true;
                    applies += 1;
                }
                InPlaceBenchAction::Checksum => panic!("timed batch requested a checksum"),
            }
            Ok(0)
        })
        .expect("in-place batch");

        assert_eq!(reset_chunks, [4, 4, 3]);
        assert_eq!(applies, 11);
    }

    #[test]
    fn stateless_expansion_adds_exactly_19_variants_and_230_cells() {
        let filter_cells =
            FILTER_OPERATIONS.len() * LUMA_INPUT_FORMATS.len() * LUMA_OUTPUT_FORMATS.len()
                + 2 * LUMA_OUTPUT_FORMATS.len();
        let mask_cells = GRAYSCALE_MORPHOLOGY_OPERATIONS.len() * LUMA_OUTPUT_FORMATS.len().pow(2);
        let motion_cells = LUMA_INPUT_FORMATS.len()
            + 2 * LUMA_INPUT_FORMATS.len() * LUMA_OUTPUT_FORMATS.len()
            + LUMA_OUTPUT_FORMATS.len().pow(2)
            + LUMA_OUTPUT_FORMATS.len()
            + MOTION_HIGHLIGHT_OPERATIONS.len() * PACKED_FORMATS.len();
        let variants = FILTER_OPERATIONS.len()
            + 2
            + GRAYSCALE_MORPHOLOGY_OPERATIONS.len()
            + 2
            + 1
            + 1
            + MOTION_HIGHLIGHT_OPERATIONS.len();

        assert_eq!(variants, 19);
        assert_eq!(filter_cells, 144);
        assert_eq!(mask_cells, 12);
        assert_eq!(motion_cells, 74);
        assert_eq!(filter_cells + mask_cells + motion_cells, 230);
        // Totals before the stateful-background and first color expansions.
        assert_eq!(
            FULL_MATRIX_NAMED_OPERATION_VARIANTS
                - 2
                - FIRST_COLOR_EXPANSION_VARIANTS
                - LATER_EXPANSION_VARIANTS,
            109
        );
        assert_eq!(
            FULL_MATRIX_CELL_COUNT - 40 - FIRST_COLOR_EXPANSION_CELLS - LATER_EXPANSION_CELLS,
            1_350
        );
    }

    #[test]
    fn stateful_background_expansion_adds_exactly_two_variants_and_40_cells() {
        let variants = [
            RUNNING_AVERAGE_BACKGROUND_OPERATION,
            RUNNING_VARIANCE_BACKGROUND_OPERATION,
        ];
        let cells = variants.len() * LUMA_INPUT_FORMATS.len() * LUMA_OUTPUT_FORMATS.len();

        assert_eq!(variants.len(), 2);
        assert_eq!(cells, 40);
        assert_eq!(
            RunningAverageBackground::supported_paths().len(),
            LUMA_INPUT_FORMATS.len() * LUMA_OUTPUT_FORMATS.len()
        );
        assert_eq!(
            RunningVarianceBackground::supported_paths().len(),
            LUMA_INPUT_FORMATS.len() * LUMA_OUTPUT_FORMATS.len()
        );
        assert_eq!(
            FULL_MATRIX_NAMED_OPERATION_VARIANTS
                - FIRST_COLOR_EXPANSION_VARIANTS
                - LATER_EXPANSION_VARIANTS,
            111
        );
        assert_eq!(
            FULL_MATRIX_CELL_COUNT - FIRST_COLOR_EXPANSION_CELLS - LATER_EXPANSION_CELLS,
            1_390
        );
    }

    /// In-place channel swap (6 packed same-format cells) and the luma-range
    /// color mask (6 packed inputs x 2 luma outputs).
    const FIRST_COLOR_EXPANSION_VARIANTS: usize = 2;
    const FIRST_COLOR_EXPANSION_CELLS: usize = 6 + 12;
    /// Nine binary-mask topology variants, each R8->R8 and GREY->GREY.
    const MASK_TOPOLOGY_EXPANSION_VARIANTS: usize = 9;
    const MASK_TOPOLOGY_EXPANSION_CELLS: usize = 9 * 2;
    /// Adaptive mean radius 8 (20 luma cells), merge masks (2) and apply
    /// mask (6 packed).
    const THIRD_EXPANSION_VARIANTS: usize = 3;
    const THIRD_EXPANSION_CELLS: usize = 20 + 2 + 6;
    /// Mask downscale and small-noise removal, each R8 and GREY.
    const FOURTH_EXPANSION_VARIANTS: usize = 2;
    const FOURTH_EXPANSION_CELLS: usize = 4;
    /// Fixed-point bilinear shear, keystone and checker remap, each in the
    /// eight direct formats.
    const FIFTH_EXPANSION_VARIANTS: usize = 3;
    const FIFTH_EXPANSION_CELLS: usize = 3 * 8;
    const LATER_EXPANSION_VARIANTS: usize = MASK_TOPOLOGY_EXPANSION_VARIANTS
        + THIRD_EXPANSION_VARIANTS
        + FOURTH_EXPANSION_VARIANTS
        + FIFTH_EXPANSION_VARIANTS;
    const LATER_EXPANSION_CELLS: usize = MASK_TOPOLOGY_EXPANSION_CELLS
        + THIRD_EXPANSION_CELLS
        + FOURTH_EXPANSION_CELLS
        + FIFTH_EXPANSION_CELLS;

    #[test]
    fn mask_topology_expansion_adds_exactly_nine_variants_and_18_cells() {
        assert_eq!(
            MASK_TOPOLOGY_OPERATIONS.len(),
            MASK_TOPOLOGY_EXPANSION_VARIANTS
        );
        assert_eq!(
            MASK_TOPOLOGY_OPERATIONS.len() * LUMA_OUTPUT_FORMATS.len(),
            MASK_TOPOLOGY_EXPANSION_CELLS
        );
        assert_eq!(
            FULL_MATRIX_NAMED_OPERATION_VARIANTS
                - THIRD_EXPANSION_VARIANTS
                - FOURTH_EXPANSION_VARIANTS
                - FIFTH_EXPANSION_VARIANTS,
            122
        );
        assert_eq!(
            FULL_MATRIX_CELL_COUNT
                - THIRD_EXPANSION_CELLS
                - FOURTH_EXPANSION_CELLS
                - FIFTH_EXPANSION_CELLS,
            1_426
        );
    }

    #[test]
    fn third_expansion_adds_exactly_three_variants_and_28_cells() {
        assert_eq!(
            FULL_MATRIX_NAMED_OPERATION_VARIANTS
                - FOURTH_EXPANSION_VARIANTS
                - FIFTH_EXPANSION_VARIANTS,
            125
        );
        assert_eq!(
            FULL_MATRIX_CELL_COUNT - FOURTH_EXPANSION_CELLS - FIFTH_EXPANSION_CELLS,
            1_454
        );
        assert_eq!(
            LUMA_INPUT_FORMATS.len() * LUMA_OUTPUT_FORMATS.len()
                + LUMA_OUTPUT_FORMATS.len()
                + PACKED_FORMATS.len(),
            THIRD_EXPANSION_CELLS
        );
    }

    #[test]
    fn fixed_point_bilinear_expansion_adds_exactly_three_variants_and_24_cells() {
        let fixed: Vec<_> = GEOMETRY_OPERATIONS
            .iter()
            .filter(|operation| operation.contains("_linear_fixed_"))
            .collect();
        assert_eq!(fixed.len(), FIFTH_EXPANSION_VARIANTS);
        assert_eq!(fixed.len() * DIRECT_FORMATS.len(), FIFTH_EXPANSION_CELLS);
        assert_eq!(FULL_MATRIX_NAMED_OPERATION_VARIANTS, 130);
        assert_eq!(FULL_MATRIX_CELL_COUNT, 1_482);
        for operation in fixed {
            assert_eq!(
                warp_interpolation(operation),
                Interpolation::LinearFixedPoint
            );
        }
        assert_eq!(
            warp_interpolation("warp_affine_shear_linear_replicate"),
            Interpolation::Linear
        );
    }

    #[test]
    fn first_color_expansion_adds_exactly_two_variants_and_18_cells() {
        assert_eq!(
            FULL_MATRIX_NAMED_OPERATION_VARIANTS - LATER_EXPANSION_VARIANTS,
            113
        );
        assert_eq!(FULL_MATRIX_CELL_COUNT - LATER_EXPANSION_CELLS, 1_408);
        assert_eq!(
            PACKED_FORMATS.len() + PACKED_FORMATS.len() * LUMA_OUTPUT_FORMATS.len(),
            18
        );
    }

    #[test]
    fn implementation_label_tracks_every_backend_feature() {
        let implementation_features = IMPLEMENTATION
            .strip_prefix("eidos-")
            .expect("Eidos implementation labels have a stable prefix");
        for (feature, enabled) in [
            ("simd", cfg!(feature = "simd")),
            ("x86", cfg!(feature = "x86")),
            ("neon", cfg!(feature = "neon")),
            ("rayon", cfg!(feature = "rayon")),
        ] {
            assert_eq!(
                implementation_features
                    .split('+')
                    .any(|part| part == feature),
                enabled,
                "{IMPLEMENTATION} does not truthfully label feature {feature}",
            );
        }
        let enabled_features = if implementation_features == "scalar" {
            Vec::new()
        } else {
            implementation_features.split('+').collect::<Vec<_>>()
        };
        let canonical_features = ["x86", "simd", "neon", "rayon"]
            .into_iter()
            .filter(|feature| enabled_features.contains(feature))
            .collect::<Vec<_>>();
        assert_eq!(
            enabled_features, canonical_features,
            "{IMPLEMENTATION} does not use the matrix profile's canonical feature order",
        );
        assert_eq!(
            IMPLEMENTATION == "eidos-scalar",
            !cfg!(any(
                feature = "simd",
                feature = "x86",
                feature = "neon",
                feature = "rayon"
            ))
        );
    }

    #[test]
    fn four_level_pyramid_reports_the_final_repeated_half_size() {
        assert_eq!(pyramid_final_dimensions(64, 40), (8, 5));
        assert_eq!(pyramid_final_dimensions(7, 5), (1, 1));
    }

    fn csv_row(heap: Option<HeapCellStats>) -> SampleRow {
        SampleRow {
            implementation: IMPLEMENTATION,
            category: "luma",
            operation: "box_blur_3x3",
            input_format: "R8",
            output_format: "R8",
            reference_kind: "opencv_primitive",
            semantic_status: "exact_candidate",
            semantic_note: "fixture",
            sample: 0,
            batch: 1,
            elapsed_ns: 10,
            ns_per_iter: 10.0,
            mpix_per_s: 1.0,
            dimensions: Dimensions::full(2, 2),
            checksum: 7,
            heap,
        }
    }

    #[test]
    fn csv_memory_columns_are_empty_without_the_shim_and_filled_with_it() {
        let stats = HeapCellStats {
            setup_bytes: 4096,
            call: eidos_benches::HeapCallStats {
                allocs: 2,
                alloc_bytes: 48,
                peak_extra_bytes: 48,
                retained_bytes: 0,
            },
        };
        let mut output = String::new();
        write_csv(&mut output, &[csv_row(None), csv_row(Some(stats))]).expect("csv");
        let lines = output.lines().collect::<Vec<_>>();
        assert!(lines[0].ends_with(&format!(",checksum,{HEAP_CSV_COLUMNS}")));
        let columns = lines[0].split(',').count();
        assert!(lines[1].ends_with(",7,,,,,"), "{}", lines[1]);
        assert!(lines[2].ends_with(",7,2,48,48,0,4096"), "{}", lines[2]);
        assert!(
            lines[1..]
                .iter()
                .all(|line| line.split(',').count() == columns)
        );
    }
}
