use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// Stable crate/operation identity used to join catalog and benchmark coverage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OperationCoverageKey {
    pub crate_name: &'static str,
    pub operation: &'static str,
}

impl OperationCoverageKey {
    pub const fn new(crate_name: &'static str, operation: &'static str) -> Self {
        Self {
            crate_name,
            operation,
        }
    }
}

/// One configured Myra/OpenCV benchmark variant and its support-catalog target.
/// Multiple configured variants may intentionally cover one operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MyraOperationVariant {
    pub category: &'static str,
    pub benchmark_operation: &'static str,
    pub public_target: OperationCoverageKey,
    pub support_label: OperationCoverageKey,
    pub binding: MyraCoverageBindingKind,
    pub format_domain: MyraFormatDomain,
}

impl MyraOperationVariant {
    pub const fn new(
        category: &'static str,
        benchmark_operation: &'static str,
        public_crate: &'static str,
        public_operation: &'static str,
        support_crate: &'static str,
        support_operation: &'static str,
        binding: MyraCoverageBindingKind,
        format_domain: MyraFormatDomain,
    ) -> Self {
        Self {
            category,
            benchmark_operation,
            public_target: OperationCoverageKey::new(public_crate, public_operation),
            support_label: OperationCoverageKey::new(support_crate, support_operation),
            binding,
            format_domain,
        }
    }

    /// Exact input/output format cells emitted for this configured variant.
    pub const fn expected_format_cells(&self) -> &'static [MyraFormatCell] {
        self.format_domain.expected_format_cells()
    }

    pub const fn expected_cell_count(&self) -> usize {
        self.format_domain.expected_cell_count()
    }
}

/// One expected input/output format pair in the Myra/OpenCV matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MyraFormatCell {
    pub input_format: &'static str,
    pub output_format: &'static str,
}

impl MyraFormatCell {
    pub const fn new(input_format: &'static str, output_format: &'static str) -> Self {
        Self {
            input_format,
            output_format,
        }
    }
}

/// Exact cell identity shared by the Rust runner and external orchestrators.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MyraMatrixCell {
    pub category: &'static str,
    pub benchmark_operation: &'static str,
    pub input_format: &'static str,
    pub output_format: &'static str,
}

impl MyraMatrixCell {
    pub const fn new(
        category: &'static str,
        benchmark_operation: &'static str,
        input_format: &'static str,
        output_format: &'static str,
    ) -> Self {
        Self {
            category,
            benchmark_operation,
            input_format,
            output_format,
        }
    }
}

pub const MYRA_LUMA_INPUT_FORMATS: &[&str] = &[
    "R8", "GREY", "NV12", "YUYV", "RG24", "RGB3", "BGR3", "BG24", "RGBA", "BGRA",
];
pub const MYRA_LUMA_OUTPUT_FORMATS: &[&str] = &["R8", "GREY"];
pub const MYRA_PACKED_FORMATS: &[&str] = &["RG24", "RGB3", "BGR3", "BG24", "RGBA", "BGRA"];
pub const MYRA_DIRECT_FORMATS: &[&str] =
    &["R8", "GREY", "RG24", "RGB3", "BGR3", "BG24", "RGBA", "BGRA"];

const EMPTY_FORMAT_CELL: MyraFormatCell = MyraFormatCell::new("", "");

const fn cross_format_cells<const N: usize>(
    input_formats: &[&'static str],
    output_formats: &[&'static str],
) -> [MyraFormatCell; N] {
    let mut cells = [EMPTY_FORMAT_CELL; N];
    let mut input = 0;
    let mut index = 0;
    while input < input_formats.len() {
        let mut output = 0;
        while output < output_formats.len() {
            assert!(index < N, "Myra format-domain cell array is too small");
            cells[index] = MyraFormatCell::new(input_formats[input], output_formats[output]);
            index += 1;
            output += 1;
        }
        input += 1;
    }
    assert!(index == N, "Myra format-domain cell array is too large");
    cells
}

const fn same_format_cells<const N: usize>(formats: &[&'static str]) -> [MyraFormatCell; N] {
    let mut cells = [EMPTY_FORMAT_CELL; N];
    let mut index = 0;
    while index < formats.len() {
        assert!(index < N, "Myra same-format domain cell array is too small");
        cells[index] = MyraFormatCell::new(formats[index], formats[index]);
        index += 1;
    }
    assert!(
        index == N,
        "Myra same-format domain cell array is too large"
    );
    cells
}

const MYRA_LUMA_INPUT_TO_LUMA_OUTPUT_CELLS: [MyraFormatCell; 20] =
    cross_format_cells(MYRA_LUMA_INPUT_FORMATS, MYRA_LUMA_OUTPUT_FORMATS);
const MYRA_LUMA_SAME_FORMAT_CELLS: [MyraFormatCell; 2] =
    same_format_cells(MYRA_LUMA_OUTPUT_FORMATS);
const MYRA_LUMA_OUTPUT_TO_LUMA_OUTPUT_CELLS: [MyraFormatCell; 4] =
    cross_format_cells(MYRA_LUMA_OUTPUT_FORMATS, MYRA_LUMA_OUTPUT_FORMATS);
const MYRA_PACKED_SAME_FORMAT_CELLS: [MyraFormatCell; 6] = same_format_cells(MYRA_PACKED_FORMATS);
const MYRA_DIRECT_SAME_FORMAT_CELLS: [MyraFormatCell; 8] = same_format_cells(MYRA_DIRECT_FORMATS);
const MYRA_LUMA_INPUT_TO_R8_CELLS: [MyraFormatCell; 10] =
    cross_format_cells(MYRA_LUMA_INPUT_FORMATS, &["R8"]);
const MYRA_PACKED_TO_LUMA_OUTPUT_CELLS: [MyraFormatCell; 12] =
    cross_format_cells(MYRA_PACKED_FORMATS, MYRA_LUMA_OUTPUT_FORMATS);
const MYRA_PACKED_TO_PACKED_CELLS: [MyraFormatCell; 36] =
    cross_format_cells(MYRA_PACKED_FORMATS, MYRA_PACKED_FORMATS);

/// The eight exact format domains used by the formal 1,390-cell matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MyraFormatDomain {
    LumaInputToLumaOutput,
    LumaSameFormat,
    LumaOutputToLumaOutput,
    PackedSameFormat,
    DirectSameFormat,
    LumaInputToR8,
    PackedToLumaOutput,
    PackedToPacked,
}

impl MyraFormatDomain {
    pub const ALL: [Self; 8] = [
        Self::LumaInputToLumaOutput,
        Self::LumaSameFormat,
        Self::LumaOutputToLumaOutput,
        Self::PackedSameFormat,
        Self::DirectSameFormat,
        Self::LumaInputToR8,
        Self::PackedToLumaOutput,
        Self::PackedToPacked,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::LumaInputToLumaOutput => "luma_input_to_luma_output",
            Self::LumaSameFormat => "luma_same_format",
            Self::LumaOutputToLumaOutput => "luma_output_to_luma_output",
            Self::PackedSameFormat => "packed_same_format",
            Self::DirectSameFormat => "direct_same_format",
            Self::LumaInputToR8 => "luma_input_to_r8",
            Self::PackedToLumaOutput => "packed_to_luma_output",
            Self::PackedToPacked => "packed_to_packed",
        }
    }

    pub const fn expected_format_cells(self) -> &'static [MyraFormatCell] {
        match self {
            Self::LumaInputToLumaOutput => &MYRA_LUMA_INPUT_TO_LUMA_OUTPUT_CELLS,
            Self::LumaSameFormat => &MYRA_LUMA_SAME_FORMAT_CELLS,
            Self::LumaOutputToLumaOutput => &MYRA_LUMA_OUTPUT_TO_LUMA_OUTPUT_CELLS,
            Self::PackedSameFormat => &MYRA_PACKED_SAME_FORMAT_CELLS,
            Self::DirectSameFormat => &MYRA_DIRECT_SAME_FORMAT_CELLS,
            Self::LumaInputToR8 => &MYRA_LUMA_INPUT_TO_R8_CELLS,
            Self::PackedToLumaOutput => &MYRA_PACKED_TO_LUMA_OUTPUT_CELLS,
            Self::PackedToPacked => &MYRA_PACKED_TO_PACKED_CELLS,
        }
    }

    pub const fn expected_cell_count(self) -> usize {
        self.expected_format_cells().len()
    }
}

/// Formal full-matrix cardinality. Tests derive this independently from the
/// manifest and reject duplicate cell identities.
pub const MYRA_EXPECTED_MATRIX_CELL_COUNT: usize = 1_482;

/// How literally a configured benchmark variant binds to its support-catalog
/// operation label.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MyraCoverageBindingKind {
    /// The benchmark invokes the facade/configuration named by the support row.
    Direct,
    /// The support label is intentionally internal rather than a public summary
    /// operation (currently the Prewitt and Scharr EdgeLuma configurations).
    InternalAlias,
    /// The benchmark exercises the same algorithm family, but not the literal
    /// facade/support identity. This never grants catalog coverage by itself.
    FamilyRepresentative,
}

// Categories with one runner shape share a domain arm; the three mixed-shape
// categories name their exceptional variants before their category fallback.
// An unknown category has no fallback, so adding one requires an explicit
// matrix-domain decision.
macro_rules! myra_format_domain {
    ("channel_swap", $operation:tt) => {
        MyraFormatDomain::PackedToPacked
    };
    ("channel_swap_in_place", $operation:tt) => {
        MyraFormatDomain::PackedSameFormat
    };
    ("color_mask", $operation:tt) => {
        MyraFormatDomain::PackedToLumaOutput
    };
    ("color_adjust", $operation:tt) => {
        MyraFormatDomain::PackedSameFormat
    };
    ("color_to_luma", $operation:tt) => {
        MyraFormatDomain::PackedToLumaOutput
    };
    ("colorspace", $operation:tt) => {
        MyraFormatDomain::PackedToPacked
    };
    ("filter", "clahe_tile8x8_clip4") => {
        MyraFormatDomain::LumaSameFormat
    };
    ("filter", "clahe64_tile8x8_clip4_bitshift2") => {
        MyraFormatDomain::LumaSameFormat
    };
    ("filter", $operation:tt) => {
        MyraFormatDomain::LumaInputToLumaOutput
    };
    ("geometry", $operation:tt) => {
        MyraFormatDomain::DirectSameFormat
    };
    ("luma", $operation:tt) => {
        MyraFormatDomain::LumaInputToLumaOutput
    };
    ("luma_adjust", $operation:tt) => {
        MyraFormatDomain::LumaSameFormat
    };
    ("luma_arithmetic", $operation:tt) => {
        MyraFormatDomain::LumaInputToLumaOutput
    };
    ("mask", "mask_invert") => {
        MyraFormatDomain::LumaSameFormat
    };
    ("mask", $operation:tt) => {
        MyraFormatDomain::LumaOutputToLumaOutput
    };
    ("mask_cleanup", $operation:tt) => {
        MyraFormatDomain::LumaSameFormat
    };
    ("mask_merge", $operation:tt) => {
        MyraFormatDomain::LumaSameFormat
    };
    ("color_apply_mask", $operation:tt) => {
        MyraFormatDomain::PackedSameFormat
    };
    ("mask_topology", $operation:tt) => {
        MyraFormatDomain::LumaSameFormat
    };
    ("morphology", $operation:tt) => {
        MyraFormatDomain::LumaOutputToLumaOutput
    };
    ("motion", "heatmap_fade_decay8") => {
        MyraFormatDomain::LumaSameFormat
    };
    ("motion", "motion_trail_add32_decay4") => {
        MyraFormatDomain::LumaOutputToLumaOutput
    };
    ("motion", "motion_highlight_additive_red") => {
        MyraFormatDomain::PackedSameFormat
    };
    ("motion", "motion_highlight_replace_red") => {
        MyraFormatDomain::PackedSameFormat
    };
    ("motion", "motion_highlight_source_over_red") => {
        MyraFormatDomain::PackedSameFormat
    };
    ("motion", $operation:tt) => {
        MyraFormatDomain::LumaInputToLumaOutput
    };
    ("pyramid", $operation:tt) => {
        MyraFormatDomain::LumaInputToR8
    };
    ("sharpen", $operation:tt) => {
        MyraFormatDomain::LumaSameFormat
    };
}

macro_rules! myra_variant {
    ($category:tt, $variant:tt, $crate_name:literal, $operation:literal) => {
        MyraOperationVariant::new(
            $category,
            $variant,
            $crate_name,
            $operation,
            $crate_name,
            $operation,
            MyraCoverageBindingKind::Direct,
            myra_format_domain!($category, $variant),
        )
    };
}

macro_rules! myra_internal_alias {
    (
        $category:tt,
        $variant:tt,
        $public_crate:literal,
        $public_operation:literal,
        $support_crate:literal,
        $support_operation:literal
    ) => {
        MyraOperationVariant::new(
            $category,
            $variant,
            $public_crate,
            $public_operation,
            $support_crate,
            $support_operation,
            MyraCoverageBindingKind::InternalAlias,
            myra_format_domain!($category, $variant),
        )
    };
}

macro_rules! myra_family_representative {
    ($category:tt, $variant:tt, $crate_name:literal, $operation:literal) => {
        MyraOperationVariant::new(
            $category,
            $variant,
            $crate_name,
            $operation,
            $crate_name,
            $operation,
            MyraCoverageBindingKind::FamilyRepresentative,
            myra_format_domain!($category, $variant),
        )
    };
}

/// Checked-in join between all configured Myra benchmark variants and the
/// support catalog. This is deliberately independent from the support-harness
/// `benchmarkable` flag: the latter means a small synthetic runner exists,
/// while this manifest means an OpenCV-comparable Myra variant exists.
pub const MYRA_OPERATION_VARIANTS: &[MyraOperationVariant] = &[
    myra_variant!("channel_swap", "channel_swap", "color", "channel_swap"),
    myra_variant!(
        "channel_swap_in_place",
        "in_place_channel_swap",
        "color",
        "in_place_channel_swap"
    ),
    myra_variant!(
        "color_adjust",
        "color_adjust_brightness8_contrast1p05",
        "color",
        "adjust_color"
    ),
    myra_variant!(
        "color_apply_mask",
        "apply_mask_luma128",
        "color",
        "apply_mask"
    ),
    myra_variant!(
        "color_mask",
        "threshold_color_luma64_192",
        "color",
        "threshold_color"
    ),
    myra_variant!(
        "color_to_luma",
        "color_to_luma_rec601",
        "color",
        "convert_to_luma"
    ),
    myra_variant!("colorspace", "hsv_to_rgb", "color", "hsv_to_rgb"),
    myra_variant!("colorspace", "lab_to_rgb", "color", "lab_to_rgb"),
    myra_variant!("colorspace", "rgb_to_hsv", "color", "rgb_to_hsv"),
    myra_variant!("colorspace", "rgb_to_lab", "color", "rgb_to_lab"),
    myra_variant!("colorspace", "rgb_to_ycbcr", "color", "rgb_to_ycbcr"),
    myra_variant!("colorspace", "ycbcr_to_rgb", "color", "ycbcr_to_rgb"),
    myra_variant!(
        "filter",
        "clahe64_tile8x8_clip4_bitshift2",
        "filter",
        "clahe_64bin"
    ),
    myra_variant!("filter", "clahe_tile8x8_clip4", "filter", "clahe"),
    myra_variant!(
        "filter",
        "convolve_luma_f32_emboss3x3_offset128_clamp",
        "filter",
        "convolve_luma_f32"
    ),
    myra_variant!(
        "filter",
        "difference_of_gaussians_radius1_radius2_clamp",
        "filter",
        "difference_of_gaussians"
    ),
    myra_variant!(
        "filter",
        "laplacian_of_gaussian_radius1_clamp",
        "filter",
        "laplacian_of_gaussian"
    ),
    myra_variant!(
        "filter",
        "local_max_radius2_clamp",
        "filter",
        "filter_local"
    ),
    myra_variant!(
        "filter",
        "local_min_radius2_clamp",
        "filter",
        "filter_local"
    ),
    myra_variant!(
        "filter",
        "local_range_radius2_clamp",
        "filter",
        "filter_local_range_radius2"
    ),
    myra_variant!(
        "filter",
        "speckle_radius1_threshold16_clamp",
        "filter",
        "denoise_speckles"
    ),
    myra_variant!("geometry", "center_crop_half", "geometry", "crop"),
    myra_variant!("geometry", "flip_both", "geometry", "flip"),
    myra_variant!("geometry", "flip_horizontal", "geometry", "flip"),
    myra_variant!("geometry", "flip_vertical", "geometry", "flip"),
    myra_variant!(
        "geometry",
        "remap_checker_offset_linear_fixed_replicate",
        "geometry",
        "remap_linear"
    ),
    myra_variant!(
        "geometry",
        "remap_checker_offset_linear_replicate",
        "geometry",
        "remap_linear"
    ),
    myra_variant!(
        "geometry",
        "remap_checker_offset_nearest_replicate",
        "geometry",
        "remap_general_nearest"
    ),
    myra_variant!(
        "geometry",
        "resize_area_half_2x2",
        "geometry",
        "resize_area"
    ),
    myra_variant!(
        "geometry",
        "resize_area_quarter_4x4",
        "geometry",
        "resize_area"
    ),
    myra_variant!(
        "geometry",
        "resize_linear_double",
        "geometry",
        "resize_linear"
    ),
    myra_variant!(
        "geometry",
        "resize_linear_half",
        "geometry",
        "resize_linear"
    ),
    myra_variant!(
        "geometry",
        "resize_nearest_double",
        "geometry",
        "resize_nearest"
    ),
    myra_variant!(
        "geometry",
        "resize_nearest_half",
        "geometry",
        "resize_nearest"
    ),
    myra_variant!(
        "geometry",
        "resize_nearest_quarter",
        "geometry",
        "resize_nearest"
    ),
    myra_variant!("geometry", "rotate_180", "geometry", "rotate"),
    myra_variant!("geometry", "rotate_270", "geometry", "rotate"),
    myra_variant!("geometry", "rotate_90", "geometry", "rotate"),
    myra_variant!(
        "geometry",
        "warp_affine_shear_linear_fixed_replicate",
        "geometry",
        "warp_affine_linear"
    ),
    myra_variant!(
        "geometry",
        "warp_affine_shear_linear_replicate",
        "geometry",
        "warp_affine_linear"
    ),
    myra_family_representative!(
        "geometry",
        "warp_affine_shear_nearest_replicate",
        "geometry",
        "remap_general_nearest"
    ),
    myra_variant!(
        "geometry",
        "warp_affine_translate_linear_replicate",
        "geometry",
        "warp_affine_linear"
    ),
    myra_variant!(
        "geometry",
        "warp_affine_translate_nearest_replicate",
        "geometry",
        "warp_affine_translation_nearest"
    ),
    myra_family_representative!(
        "geometry",
        "warp_perspective_keystone_linear_fixed_replicate",
        "geometry",
        "warp_affine_linear"
    ),
    myra_family_representative!(
        "geometry",
        "warp_perspective_keystone_linear_replicate",
        "geometry",
        "warp_affine_linear"
    ),
    myra_family_representative!(
        "geometry",
        "warp_perspective_keystone_nearest_replicate",
        "geometry",
        "remap_general_nearest"
    ),
    myra_variant!(
        "luma",
        "bilateral_disc_3x3_sigma_space1p5_color16",
        "filter",
        "filter_bilateral"
    ),
    myra_variant!("luma", "box_blur_3x3", "filter", "blur_box"),
    myra_variant!("luma", "box_blur_5x5", "filter", "blur_box"),
    myra_variant!("luma", "box_blur_7x7", "filter", "blur_box"),
    myra_variant!("luma", "gaussian_binomial_3x3", "filter", "blur_gaussian"),
    myra_variant!("luma", "gaussian_binomial_5x5", "filter", "blur_gaussian"),
    myra_variant!("luma", "gaussian_binomial_7x7", "filter", "blur_gaussian"),
    myra_variant!("luma", "laplacian_cross_abs", "filter", "edge_luma"),
    myra_variant!("luma", "median_3x3_clamp", "filter", "blur_median"),
    myra_variant!("luma", "median_5x5_clamp", "filter", "blur_median_radius2"),
    myra_variant!("luma", "median_7x7_clamp", "filter", "blur_median"),
    myra_internal_alias!(
        "luma",
        "prewitt_l1_div3",
        "filter",
        "edge_luma",
        "filter",
        "prewitt_edges"
    ),
    myra_variant!("luma", "roberts_l1", "filter", "edge_luma"),
    myra_internal_alias!(
        "luma",
        "scharr_l1_div16",
        "filter",
        "edge_luma",
        "filter",
        "scharr_edges"
    ),
    myra_variant!("luma", "sharpen_cross_3x3_clamp", "filter", "convolve_luma"),
    myra_variant!("luma", "sobel_l1_div4", "filter", "sobel_edges"),
    myra_variant!(
        "luma",
        "threshold_adaptive_gaussian_block7_c5",
        "mask",
        "threshold_adaptive_gaussian"
    ),
    myra_variant!(
        "luma",
        "threshold_adaptive_mean_block7_c5",
        "mask",
        "threshold_adaptive_mean"
    ),
    myra_variant!(
        "luma",
        "threshold_adaptive_mean_radius8_c5",
        "mask",
        "threshold_adaptive_mean_radius8"
    ),
    myra_variant!("luma", "threshold_fixed_128", "mask", "threshold"),
    myra_variant!("luma", "threshold_fixed_192", "mask", "threshold"),
    myra_variant!("luma", "threshold_fixed_64", "mask", "threshold"),
    myra_variant!("luma", "threshold_otsu", "mask", "threshold_otsu"),
    myra_variant!("luma", "threshold_triangle", "mask", "threshold_triangle"),
    myra_variant!(
        "luma_adjust",
        "contrast_stretch_32_224",
        "filter",
        "contrast_stretch"
    ),
    myra_variant!(
        "luma_adjust",
        "equalize_histogram",
        "filter",
        "equalize_histogram"
    ),
    myra_variant!(
        "luma_adjust",
        "gamma_correction_0p5",
        "filter",
        "gamma_correction"
    ),
    myra_variant!(
        "luma_adjust",
        "gamma_correction_2p0",
        "filter",
        "gamma_correction"
    ),
    myra_variant!(
        "luma_adjust",
        "log_intensity_gain10",
        "filter",
        "log_intensity_correction"
    ),
    myra_variant!(
        "luma_adjust",
        "log_intensity_gain100",
        "filter",
        "log_intensity_correction"
    ),
    myra_variant!("luma_adjust", "lut_invert", "filter", "apply_lut"),
    myra_variant!(
        "luma_adjust",
        "minmax_normalize",
        "filter",
        "min_max_normalize"
    ),
    myra_variant!(
        "luma_arithmetic",
        "grayscale_absdiff_shifted_replicate_1px",
        "mask",
        "apply_luma_arithmetic"
    ),
    myra_variant!(
        "luma_arithmetic",
        "grayscale_add_saturating_shifted_replicate_1px",
        "mask",
        "apply_luma_arithmetic"
    ),
    myra_variant!(
        "luma_arithmetic",
        "grayscale_max_shifted_replicate_1px",
        "mask",
        "apply_luma_arithmetic"
    ),
    myra_variant!(
        "luma_arithmetic",
        "grayscale_min_shifted_replicate_1px",
        "mask",
        "apply_luma_arithmetic"
    ),
    myra_variant!(
        "luma_arithmetic",
        "grayscale_subtract_saturating_shifted_replicate_1px",
        "mask",
        "apply_luma_arithmetic"
    ),
    myra_family_representative!(
        "mask",
        "grayscale_morphology_dilate_3x3",
        "mask",
        "morphology"
    ),
    myra_family_representative!(
        "mask",
        "grayscale_morphology_erode_3x3",
        "mask",
        "morphology"
    ),
    myra_family_representative!(
        "mask",
        "grayscale_morphology_gradient_3x3",
        "mask",
        "morphology"
    ),
    myra_variant!("mask", "mask_and_shifted", "mask", "combine"),
    myra_variant!("mask", "mask_invert", "mask", "invert"),
    myra_variant!("mask", "mask_or_shifted", "mask", "combine"),
    myra_variant!("mask", "mask_subtract_shifted", "mask", "combine"),
    myra_variant!("mask", "mask_xor_shifted", "mask", "combine"),
    myra_variant!(
        "mask_cleanup",
        "mask_downscale_half_floor",
        "mask",
        "downscale"
    ),
    myra_variant!(
        "mask_cleanup",
        "remove_small_noise_area16",
        "mask",
        "remove_small_noise"
    ),
    myra_variant!("mask_merge", "merge_masks_shifted", "color", "merge_masks"),
    myra_variant!("mask_topology", "clear_border", "mask", "clear_border"),
    myra_variant!(
        "mask_topology",
        "distance_transform_chessboard",
        "mask",
        "distance_transform_chessboard"
    ),
    myra_variant!(
        "mask_topology",
        "distance_transform_cityblock",
        "mask",
        "distance_transform_cityblock"
    ),
    myra_variant!(
        "mask_topology",
        "distance_transform_l1",
        "mask",
        "distance_transform"
    ),
    myra_variant!(
        "mask_topology",
        "distance_transform_l2",
        "mask",
        "distance_transform_l2"
    ),
    myra_variant!("mask_topology", "fill_holes", "mask", "fill_holes"),
    myra_variant!(
        "mask_topology",
        "flood_fill_seeded_center",
        "mask",
        "flood_fill_seeded"
    ),
    myra_variant!(
        "mask_topology",
        "hit_or_miss_vertical_line3x3",
        "mask",
        "hit_or_miss"
    ),
    myra_variant!("mask_topology", "mask_copy", "mask", "copy"),
    myra_variant!(
        "morphology",
        "morphology_blackhat_binary_3x3",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_blackhat_binary_5x5",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_close_binary_3x3",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_close_binary_5x5",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_dilate_binary_3x3",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_dilate_binary_5x5",
        "mask",
        "morphology_dilate_rect_radius2"
    ),
    myra_variant!(
        "morphology",
        "morphology_erode_binary_3x3",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_erode_binary_5x5",
        "mask",
        "morphology_erode_rect_radius2"
    ),
    myra_variant!(
        "morphology",
        "morphology_gradient_binary_3x3",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_gradient_binary_5x5",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_open_binary_3x3",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_open_binary_5x5",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_tophat_binary_3x3",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "morphology",
        "morphology_tophat_binary_5x5",
        "mask",
        "morphology"
    ),
    myra_variant!(
        "motion",
        "absdiff_shifted_replicate_1px",
        "motion",
        "absolute_difference"
    ),
    myra_variant!(
        "motion",
        "frame_difference_threshold16_absolute",
        "motion",
        "difference"
    ),
    myra_variant!("motion", "heatmap_fade_decay8", "motion", "heat_map_fade"),
    myra_variant!(
        "motion",
        "motion_highlight_additive_red",
        "motion",
        "highlight_motion"
    ),
    myra_variant!(
        "motion",
        "motion_highlight_replace_red",
        "motion",
        "highlight_motion"
    ),
    myra_variant!(
        "motion",
        "motion_highlight_source_over_red",
        "motion",
        "highlight_motion"
    ),
    myra_variant!(
        "motion",
        "motion_trail_add32_decay4",
        "motion",
        "trail_motion"
    ),
    myra_variant!(
        "motion",
        "running_average_background_alpha0p05_threshold16",
        "motion",
        "running_average_background"
    ),
    myra_variant!(
        "motion",
        "running_variance_background_alpha0p05_variance0p05_sigma3_threshold16",
        "motion",
        "running_variance_background"
    ),
    myra_variant!(
        "motion",
        "threshold_difference_low16_high32_hysteresis3x3",
        "motion",
        "threshold_difference"
    ),
    myra_variant!("pyramid", "build_pyramid", "filter", "build_pyramid"),
    myra_variant!(
        "sharpen",
        "high_boost_sharpen",
        "filter",
        "high_boost_sharpen"
    ),
    myra_variant!("sharpen", "unsharp_mask", "filter", "unsharp_mask"),
];

/// Generated join of the public support catalog, support-benchmark whitelist,
/// and checked-in Myra/OpenCV variant manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MyraMatrixCoverageInventory {
    pub support_rows: usize,
    pub benchmarkable_support_rows: usize,
    pub manifest_variants: usize,
    pub internal_operations: Vec<OperationCoverageKey>,
    pub public_operations: Vec<OperationCoverageKey>,
    pub benchmark_eligible_operations: Vec<OperationCoverageKey>,
    pub benchmark_eligible_public_operations: Vec<OperationCoverageKey>,
    pub represented_operations: Vec<OperationCoverageKey>,
    pub directly_represented_operations: Vec<OperationCoverageKey>,
    pub represented_public_operations: Vec<OperationCoverageKey>,
    pub represented_internal_operations: Vec<OperationCoverageKey>,
    pub family_representative_variants: Vec<MyraOperationVariant>,
    pub eligible_missing_operations: Vec<OperationCoverageKey>,
    pub policy_excluded_public_operations: Vec<OperationCoverageKey>,
    pub unrepresented_public_operations: Vec<OperationCoverageKey>,
    pub unknown_manifest_targets: Vec<OperationCoverageKey>,
    pub unknown_public_targets: Vec<OperationCoverageKey>,
    pub ineligible_manifest_targets: Vec<OperationCoverageKey>,
    pub public_targets_without_direct_binding: Vec<OperationCoverageKey>,
}

pub fn myra_matrix_coverage_inventory() -> MyraMatrixCoverageInventory {
    let rows = support_matrix_rows();
    let internal_operations = rows
        .iter()
        .map(|row| OperationCoverageKey::new(row.crate_name, row.operation))
        .collect::<BTreeSet<_>>();
    let public_operations = operation_support_summary(&rows)
        .into_iter()
        .map(|summary| OperationCoverageKey::new(summary.crate_name, summary.operation))
        .collect::<BTreeSet<_>>();
    let benchmark_eligible_operations = rows
        .iter()
        .filter(|row| row.benchmarkable)
        .map(|row| OperationCoverageKey::new(row.crate_name, row.operation))
        .collect::<BTreeSet<_>>();
    let benchmark_eligible_public_operations = public_operations
        .intersection(&benchmark_eligible_operations)
        .copied()
        .collect::<BTreeSet<_>>();
    let represented_operations = MYRA_OPERATION_VARIANTS
        .iter()
        .map(|variant| variant.support_label)
        .collect::<BTreeSet<_>>();
    let directly_represented_operations = MYRA_OPERATION_VARIANTS
        .iter()
        .filter(|variant| variant.binding != MyraCoverageBindingKind::FamilyRepresentative)
        .map(|variant| variant.support_label)
        .collect::<BTreeSet<_>>();
    let represented_public_targets = MYRA_OPERATION_VARIANTS
        .iter()
        .map(|variant| variant.public_target)
        .collect::<BTreeSet<_>>();
    let directly_represented_public_targets = MYRA_OPERATION_VARIANTS
        .iter()
        .filter(|variant| variant.binding != MyraCoverageBindingKind::FamilyRepresentative)
        .map(|variant| variant.public_target)
        .collect::<BTreeSet<_>>();

    MyraMatrixCoverageInventory {
        support_rows: rows.len(),
        benchmarkable_support_rows: rows.iter().filter(|row| row.benchmarkable).count(),
        manifest_variants: MYRA_OPERATION_VARIANTS.len(),
        represented_public_operations: sorted_intersection(
            &directly_represented_public_targets,
            &public_operations,
        ),
        represented_internal_operations: sorted_difference(
            &directly_represented_operations,
            &public_operations,
        ),
        eligible_missing_operations: sorted_difference(
            &benchmark_eligible_public_operations,
            &directly_represented_public_targets,
        ),
        policy_excluded_public_operations: sorted_difference(
            &public_operations,
            &benchmark_eligible_public_operations,
        ),
        unrepresented_public_operations: sorted_difference(
            &public_operations,
            &directly_represented_public_targets,
        ),
        unknown_manifest_targets: sorted_difference(&represented_operations, &internal_operations),
        unknown_public_targets: sorted_difference(&represented_public_targets, &public_operations),
        ineligible_manifest_targets: sorted_difference(
            &represented_operations,
            &benchmark_eligible_operations,
        ),
        public_targets_without_direct_binding: sorted_difference(
            &represented_public_targets,
            &directly_represented_public_targets,
        ),
        internal_operations: internal_operations.into_iter().collect(),
        public_operations: public_operations.into_iter().collect(),
        benchmark_eligible_operations: benchmark_eligible_operations.into_iter().collect(),
        benchmark_eligible_public_operations: benchmark_eligible_public_operations
            .into_iter()
            .collect(),
        represented_operations: represented_operations.into_iter().collect(),
        directly_represented_operations: directly_represented_operations.into_iter().collect(),
        family_representative_variants: MYRA_OPERATION_VARIANTS
            .iter()
            .copied()
            .filter(|variant| variant.binding == MyraCoverageBindingKind::FamilyRepresentative)
            .collect(),
    }
}

pub fn myra_matrix_coverage_markdown() -> String {
    let inventory = myra_matrix_coverage_inventory();
    let mut out = String::new();
    out.push_str("# Eidos Myra/OpenCV Operation Coverage\n\n");
    out.push_str("Support-harness eligibility and Myra/OpenCV performance coverage are independent. A support benchmark is not an OpenCV comparison.\n\n");
    out.push_str("| Counter | Count |\n");
    out.push_str("| --- | ---: |\n");
    let counters = [
        ("Support format rows", inventory.support_rows),
        (
            "Support-benchmarkable format rows",
            inventory.benchmarkable_support_rows,
        ),
        (
            "Support/implementation operation labels",
            inventory.internal_operations.len(),
        ),
        (
            "Public catalog operation identities",
            inventory.public_operations.len(),
        ),
        (
            "Support-benchmarkable operation labels",
            inventory.benchmark_eligible_operations.len(),
        ),
        (
            "Benchmark-eligible public identities",
            inventory.benchmark_eligible_public_operations.len(),
        ),
        ("Configured Myra variants", inventory.manifest_variants),
        (
            "Myra-represented operation labels",
            inventory.directly_represented_operations.len(),
        ),
        (
            "Myra-represented public identities",
            inventory.represented_public_operations.len(),
        ),
        (
            "Myra-represented internal aliases",
            inventory.represented_internal_operations.len(),
        ),
        (
            "Algorithm-family representative variants",
            inventory.family_representative_variants.len(),
        ),
        (
            "Eligible public identities missing Myra coverage",
            inventory.eligible_missing_operations.len(),
        ),
        (
            "Provisionally excluded public identities",
            inventory.policy_excluded_public_operations.len(),
        ),
        (
            "Unrepresented public identities",
            inventory.unrepresented_public_operations.len(),
        ),
    ];
    for (label, count) in counters {
        let _ = writeln!(out, "| {label} | {count} |");
    }

    out.push_str("\n## Per-crate catalog identity coverage\n\n");
    out.push_str(
        "| Crate | Catalog identities | Represented | Eligible missing | Provisional exclusion | Unrepresented |\n",
    );
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: |\n");
    let mut crates = BTreeMap::<&str, [usize; 5]>::new();
    for operation in &inventory.public_operations {
        crates.entry(operation.crate_name).or_default()[0] += 1;
    }
    for operation in &inventory.represented_public_operations {
        crates.entry(operation.crate_name).or_default()[1] += 1;
    }
    for operation in &inventory.eligible_missing_operations {
        crates.entry(operation.crate_name).or_default()[2] += 1;
    }
    for operation in &inventory.policy_excluded_public_operations {
        crates.entry(operation.crate_name).or_default()[3] += 1;
    }
    for operation in &inventory.unrepresented_public_operations {
        crates.entry(operation.crate_name).or_default()[4] += 1;
    }
    for (crate_name, counts) in crates {
        let _ = writeln!(
            out,
            "| {crate_name} | {} | {} | {} | {} | {} |",
            counts[0], counts[1], counts[2], counts[3], counts[4]
        );
    }

    append_operation_list(
        &mut out,
        "Eligible catalog identities missing Myra/OpenCV coverage",
        &inventory.eligible_missing_operations,
    );
    append_operation_list(
        &mut out,
        "Provisional policy exclusions",
        &inventory.policy_excluded_public_operations,
    );
    append_operation_list(
        &mut out,
        "Represented internal aliases",
        &inventory.represented_internal_operations,
    );
    out.push_str("\n## Algorithm-family representative variants\n\n");
    for variant in &inventory.family_representative_variants {
        let _ = writeln!(
            out,
            "- `{}/{}` -> `{}/{}`",
            variant.category,
            variant.benchmark_operation,
            variant.support_label.crate_name,
            variant.support_label.operation
        );
    }
    out
}

/// Stable machine-readable form of the checked-in manifest for orchestration
/// scripts and cross-runner audits.
pub fn myra_operation_variants_csv() -> String {
    let mut out = String::from(
        "category,benchmark_operation,public_crate,public_operation,support_crate,support_operation,binding,format_domain,expected_cells\n",
    );
    for variant in MYRA_OPERATION_VARIANTS {
        let _ = writeln!(
            out,
            "{},{},{},{},{},{},{},{},{}",
            variant.category,
            variant.benchmark_operation,
            variant.public_target.crate_name,
            variant.public_target.operation,
            variant.support_label.crate_name,
            variant.support_label.operation,
            binding_label(variant.binding),
            variant.format_domain.label(),
            variant.expected_cell_count(),
        );
    }
    out
}

/// Expands all 130 configured variants into the exact deterministic format-cell
/// sequence expected from an unfiltered Myra runner invocation.
pub fn expected_myra_matrix_cells() -> Vec<MyraMatrixCell> {
    let mut cells = Vec::with_capacity(MYRA_EXPECTED_MATRIX_CELL_COUNT);
    for variant in MYRA_OPERATION_VARIANTS {
        for format_cell in variant.expected_format_cells() {
            cells.push(MyraMatrixCell::new(
                variant.category,
                variant.benchmark_operation,
                format_cell.input_format,
                format_cell.output_format,
            ));
        }
    }
    debug_assert_eq!(cells.len(), MYRA_EXPECTED_MATRIX_CELL_COUNT);
    cells
}

/// Stable machine-readable expansion used to audit Rust and OpenCV runner
/// output without duplicating the format-domain rules in orchestration code.
pub fn expected_myra_matrix_cells_csv() -> String {
    let mut out = String::from("category,benchmark_operation,input_format,output_format\n");
    for cell in expected_myra_matrix_cells() {
        let _ = writeln!(
            out,
            "{},{},{},{}",
            cell.category, cell.benchmark_operation, cell.input_format, cell.output_format,
        );
    }
    out
}

fn sorted_difference(
    left: &BTreeSet<OperationCoverageKey>,
    right: &BTreeSet<OperationCoverageKey>,
) -> Vec<OperationCoverageKey> {
    left.difference(right).copied().collect()
}

fn sorted_intersection(
    left: &BTreeSet<OperationCoverageKey>,
    right: &BTreeSet<OperationCoverageKey>,
) -> Vec<OperationCoverageKey> {
    left.intersection(right).copied().collect()
}

fn append_operation_list(out: &mut String, heading: &str, operations: &[OperationCoverageKey]) {
    let _ = write!(out, "\n## {heading}\n\n");
    for operation in operations {
        let _ = writeln!(out, "- `{}/{}`", operation.crate_name, operation.operation);
    }
}

const fn binding_label(binding: MyraCoverageBindingKind) -> &'static str {
    match binding {
        MyraCoverageBindingKind::Direct => "direct",
        MyraCoverageBindingKind::InternalAlias => "internal_alias",
        MyraCoverageBindingKind::FamilyRepresentative => "family_representative",
    }
}
