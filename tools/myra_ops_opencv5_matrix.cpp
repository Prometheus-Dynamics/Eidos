#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <dlfcn.h>
#include <filesystem>
#include <fstream>
#include <functional>
#include <iomanip>
#include <iostream>
#include <limits>
#include <set>
#include <sstream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <tuple>
#include <unordered_set>
#include <utility>
#include <vector>

#include <opencv2/core.hpp>
#include <opencv2/core/ocl.hpp>
#include <opencv2/geometry/2d.hpp>
#include <opencv2/imgcodecs.hpp>
#include <opencv2/imgproc.hpp>

namespace {

using Clock = std::chrono::steady_clock;
constexpr std::uint64_t kFnvOffset = 14695981039346656037ULL;
constexpr std::uint64_t kFnvPrime = 1099511628211ULL;
constexpr double kTranslateX = 7.0;
constexpr double kTranslateY = -5.0;
constexpr std::size_t kFullMatrixNamedOperationVariants = 130;
constexpr std::size_t kFullMatrixCellCount = 1'482;
constexpr std::size_t kInPlaceResetBankCapacity = 4;
constexpr std::size_t kPyramidLevels = 4;
constexpr std::uint8_t kMotionMaskThreshold = 8;
constexpr const char* kReferenceKindVocabulary =
    "opencv_primitive|opencv_primitive_pipeline|opencv_conversion_plus_primitive|opencv_conversion_plus_pipeline|no_direct_equivalent";
std::size_t gExecutedCells = 0;
std::set<std::string> gExecutedCellKeys;

// Optional heap measurement through the tools/heap_counter LD_PRELOAD shim.
// Mirrors crates/benches/src/support/heap_counter.rs: the shim is looked up
// with dlsym(RTLD_DEFAULT, ...) and never linked; without it every probe is
// skipped and the memory columns stay empty.
constexpr std::uint64_t kHeapCounterAbiVersion = 1;
constexpr const char* kHeapCsvColumns =
    "heap_allocs,heap_alloc_bytes,heap_peak_extra_bytes,heap_retained_bytes,heap_setup_bytes";
constexpr const char* kHeapProbeDefinition =
    "one untimed call after the timed samples;"
    "heap_allocs and heap_alloc_bytes count allocation calls and requested bytes during it;"
    "heap_peak_extra_bytes=peak live minus live before it;"
    "heap_retained_bytes=live after minus live before it;"
    "heap_setup_bytes=live after warmup minus the low-water live since the previous cell or source checkpoint;"
    "live bytes use malloc_usable_size";

struct HeapCounterStats {
    std::uint64_t abi_version = 0;
    std::uint64_t allocs = 0;
    std::uint64_t alloc_bytes = 0;
    std::uint64_t frees = 0;
    std::uint64_t live_bytes = 0;
    std::uint64_t peak_live_bytes = 0;
    std::uint64_t low_live_bytes = 0;
};

struct HeapCellStats {
    std::uint64_t allocs = 0;
    std::uint64_t alloc_bytes = 0;
    std::uint64_t peak_extra_bytes = 0;
    std::int64_t retained_bytes = 0;
    std::uint64_t setup_bytes = 0;
};

class HeapCounter {
public:
    using SnapshotFn = void (*)(HeapCounterStats*);
    using ResetPeakFn = void (*)();

    static const HeapCounter& instance() {
        static const HeapCounter counter;
        return counter;
    }

    bool available() const { return snapshot_ != nullptr && reset_peak_ != nullptr; }

    HeapCounterStats snapshot() const {
        HeapCounterStats stats;
        snapshot_(&stats);
        return stats;
    }

    void reset_peak() const { reset_peak_(); }

    std::uint64_t setup_bytes() const {
        const HeapCounterStats stats = snapshot();
        return stats.live_bytes > stats.low_live_bytes ? stats.live_bytes - stats.low_live_bytes
                                                       : 0;
    }

    // Runs `call` once between two snapshots, then starts the next setup window.
    template <typename Call>
    HeapCellStats measure_call(std::uint64_t setup_bytes, Call&& call) const {
        reset_peak();
        const HeapCounterStats before = snapshot();
        call();
        const HeapCounterStats after = snapshot();
        reset_peak();
        HeapCellStats stats;
        stats.allocs = after.allocs - before.allocs;
        stats.alloc_bytes = after.alloc_bytes - before.alloc_bytes;
        stats.peak_extra_bytes = after.peak_live_bytes > before.live_bytes
                                     ? after.peak_live_bytes - before.live_bytes
                                     : 0;
        stats.retained_bytes = static_cast<std::int64_t>(after.live_bytes) -
                               static_cast<std::int64_t>(before.live_bytes);
        stats.setup_bytes = setup_bytes;
        return stats;
    }

private:
    HeapCounter() {
        auto snapshot = reinterpret_cast<SnapshotFn>(dlsym(RTLD_DEFAULT, "heap_counter_snapshot"));
        auto reset_peak =
            reinterpret_cast<ResetPeakFn>(dlsym(RTLD_DEFAULT, "heap_counter_reset_peak"));
        if (snapshot == nullptr || reset_peak == nullptr) {
            return;
        }
        HeapCounterStats probe;
        snapshot(&probe);
        if (probe.abi_version == kHeapCounterAbiVersion) {
            snapshot_ = snapshot;
            reset_peak_ = reset_peak;
        }
    }

    SnapshotFn snapshot_ = nullptr;
    ResetPeakFn reset_peak_ = nullptr;
};

// Starts a new setup window so shared fixtures stay out of the next cell's
// heap_setup_bytes. No-op without the shim.
void heap_setup_checkpoint() {
    const HeapCounter& heap = HeapCounter::instance();
    if (heap.available()) {
        heap.reset_peak();
    }
}

void write_heap_fields(std::ostream& csv, const HeapCellStats* stats) {
    if (stats == nullptr) {
        csv << ",,,,";
        return;
    }
    csv << stats->allocs << ',' << stats->alloc_bytes << ',' << stats->peak_extra_bytes << ','
        << stats->retained_bytes << ',' << stats->setup_bytes;
}

struct SampleResult {
    std::int64_t duration = 0;
    std::uint64_t checksum = 0;
};

struct Options {
    std::string input;
    std::string rgb_input;
    std::string luma_input;
    std::string csv_out;
    std::string expected_cells;
    std::size_t samples = 20;
    std::size_t warmup = 3;
    double min_sample_ms = 100.0;
    std::size_t max_batch = 1'048'576;
    // 1 is the canonical single-thread comparison; 0 keeps OpenCV's default pool.
    int threads = 1;
    std::string build_info_out;
    int expect_width = 0;
    int expect_height = 0;
    std::unordered_set<std::string> categories;
    std::unordered_set<std::string> operations;
    std::unordered_set<std::string> formats;
};

struct FormatSpec {
    const char* name;
    int channels;
    enum class Layout { Gray, Rgb, Bgr, Rgba, Bgra, Yuyv, Nv12 } layout;
};

constexpr FormatSpec kR8{"R8", 1, FormatSpec::Layout::Gray};
constexpr FormatSpec kGrey{"GREY", 1, FormatSpec::Layout::Gray};
constexpr FormatSpec kPacked[] = {
    {"RG24", 3, FormatSpec::Layout::Rgb},
    {"RGB3", 3, FormatSpec::Layout::Rgb},
    {"BGR3", 3, FormatSpec::Layout::Bgr},
    {"BG24", 3, FormatSpec::Layout::Bgr},
    {"RGBA", 4, FormatSpec::Layout::Rgba},
    {"BGRA", 4, FormatSpec::Layout::Bgra},
};
constexpr FormatSpec kLumaInputs[] = {
    kR8,
    kGrey,
    {"NV12", 1, FormatSpec::Layout::Nv12},
    {"YUYV", 2, FormatSpec::Layout::Yuyv},
    kPacked[0],
    kPacked[1],
    kPacked[2],
    kPacked[3],
    kPacked[4],
    kPacked[5],
};
constexpr FormatSpec kDirectFormats[] = {
    kR8, kGrey, kPacked[0], kPacked[1], kPacked[2], kPacked[3], kPacked[4], kPacked[5],
};
constexpr FormatSpec kLumaOutputs[] = {kR8, kGrey};

constexpr const char* kLumaOperations[] = {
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
};
constexpr const char* kGeometryOperations[] = {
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
};
constexpr const char* kLumaArithmeticOperations[] = {
    "grayscale_absdiff_shifted_replicate_1px",
    "grayscale_add_saturating_shifted_replicate_1px",
    "grayscale_subtract_saturating_shifted_replicate_1px",
    "grayscale_min_shifted_replicate_1px",
    "grayscale_max_shifted_replicate_1px",
};
constexpr const char* kLumaAdjustOperations[] = {
    "equalize_histogram",
    "lut_invert",
    "gamma_correction_0p5",
    "gamma_correction_2p0",
    "log_intensity_gain10",
    "log_intensity_gain100",
    "contrast_stretch_32_224",
    "minmax_normalize",
};
constexpr const char* kColorAdjustOperation = "color_adjust_brightness8_contrast1p05";
constexpr const char* kColorspaceOperations[] = {
    "rgb_to_hsv",
    "hsv_to_rgb",
    "rgb_to_ycbcr",
    "ycbcr_to_rgb",
    "rgb_to_lab",
    "lab_to_rgb",
};
constexpr const char* kPyramidOperation = "build_pyramid";
constexpr const char* kUnsharpOperation = "unsharp_mask";
constexpr const char* kHighBoostOperation = "high_boost_sharpen";
constexpr const char* kMorphologyOperations[] = {
    "morphology_erode_binary_3x3",
    "morphology_dilate_binary_3x3",
    "morphology_open_binary_3x3",
    "morphology_close_binary_3x3",
    "morphology_gradient_binary_3x3",
    "morphology_tophat_binary_3x3",
    "morphology_blackhat_binary_3x3",
    "morphology_erode_binary_5x5",
    "morphology_dilate_binary_5x5",
    "morphology_open_binary_5x5",
    "morphology_close_binary_5x5",
    "morphology_gradient_binary_5x5",
    "morphology_tophat_binary_5x5",
    "morphology_blackhat_binary_5x5",
};
constexpr const char* kMaskCombineOperations[] = {
    "mask_and_shifted",
    "mask_or_shifted",
    "mask_xor_shifted",
    "mask_subtract_shifted",
};
constexpr const char* kMotionOperation = "absdiff_shifted_replicate_1px";
constexpr const char* kFilterOperations[] = {
    "convolve_luma_f32_emboss3x3_offset128_clamp",
    "local_min_radius2_clamp",
    "local_max_radius2_clamp",
    "local_range_radius2_clamp",
    "speckle_radius1_threshold16_clamp",
    "difference_of_gaussians_radius1_radius2_clamp",
    "laplacian_of_gaussian_radius1_clamp",
};
constexpr const char* kClaheOperation = "clahe_tile8x8_clip4";
constexpr const char* kClahe64Operation = "clahe64_tile8x8_clip4_bitshift2";
constexpr const char* kGrayscaleMorphologyOperations[] = {
    "grayscale_morphology_erode_3x3",
    "grayscale_morphology_dilate_3x3",
    "grayscale_morphology_gradient_3x3",
};
constexpr const char* kFrameDifferenceOperation = "frame_difference_threshold16_absolute";
constexpr const char* kThresholdDifferenceOperation =
    "threshold_difference_low16_high32_hysteresis3x3";
constexpr const char* kRunningAverageBackgroundOperation =
    "running_average_background_alpha0p05_threshold16";
constexpr const char* kRunningVarianceBackgroundOperation =
    "running_variance_background_alpha0p05_variance0p05_sigma3_threshold16";
constexpr const char* kMotionTrailOperation = "motion_trail_add32_decay4";
constexpr const char* kHeatMapFadeOperation = "heatmap_fade_decay8";
constexpr const char* kMotionHighlightOperations[] = {
    "motion_highlight_replace_red",
    "motion_highlight_source_over_red",
    "motion_highlight_additive_red",
};

struct CellMetadata {
    const char* category;
    const char* operation;
    const char* input_format;
    const char* output_format;
    const char* semantic_status;
    const char* semantic_note;
};

[[noreturn]] void fail(const std::string& message) {
    throw std::runtime_error(message);
}

std::string cell_key(const CellMetadata& metadata) {
    std::string key;
    key.reserve(
        std::strlen(metadata.category) + std::strlen(metadata.operation) +
        std::strlen(metadata.input_format) + std::strlen(metadata.output_format) + 3);
    key.append(metadata.category)
        .push_back('\x1f');
    key.append(metadata.operation)
        .push_back('\x1f');
    key.append(metadata.input_format)
        .push_back('\x1f');
    key.append(metadata.output_format);
    return key;
}

void register_cell(const CellMetadata& metadata) {
    ++gExecutedCells;
    const std::string key = cell_key(metadata);
    if (!gExecutedCellKeys.insert(key).second) {
        fail("duplicate OpenCV matrix cell: " + key);
    }
}

std::string trim(std::string value) {
    const auto first = value.find_first_not_of(" \t\r\n");
    if (first == std::string::npos) {
        return {};
    }
    const auto last = value.find_last_not_of(" \t\r\n");
    return value.substr(first, last - first + 1);
}

std::vector<std::string> split_expected_cell_row(const std::string& line) {
    std::vector<std::string> fields;
    std::size_t start = 0;
    while (start <= line.size()) {
        const std::size_t end = line.find(',', start);
        fields.push_back(line.substr(
            start, end == std::string::npos ? std::string::npos : end - start));
        if (end == std::string::npos) {
            break;
        }
        start = end + 1;
    }
    return fields;
}

std::set<std::string> read_expected_cell_keys(const std::string& path) {
    std::ifstream input(path);
    if (!input) {
        fail("failed to read expected-cell manifest " + path);
    }
    std::string line;
    if (!std::getline(input, line)) {
        fail("empty expected-cell manifest " + path);
    }
    if (!line.empty() && line.back() == '\r') {
        line.pop_back();
    }
    if (line != "category,benchmark_operation,input_format,output_format") {
        fail("unexpected expected-cell manifest header in " + path + ": " + line);
    }

    std::set<std::string> cells;
    std::size_t row = 1;
    while (std::getline(input, line)) {
        ++row;
        if (!line.empty() && line.back() == '\r') {
            line.pop_back();
        }
        if (line.empty()) {
            continue;
        }
        const auto fields = split_expected_cell_row(line);
        if (fields.size() != 4 || std::any_of(fields.begin(), fields.end(), [](const auto& field) {
                return field.empty();
            })) {
            fail("invalid expected-cell manifest row " + std::to_string(row));
        }
        const CellMetadata metadata{
            fields[0].c_str(), fields[1].c_str(), fields[2].c_str(), fields[3].c_str(), "", ""};
        const std::string key = cell_key(metadata);
        if (!cells.insert(key).second) {
            fail("duplicate expected-cell manifest row " + std::to_string(row) + ": " + key);
        }
    }
    if (!input.eof()) {
        fail("failed while reading expected-cell manifest " + path);
    }
    return cells;
}

std::string csv_escape(std::string_view value) {
    if (value.find_first_of(",\"\r\n") == std::string_view::npos) {
        return std::string(value);
    }
    std::string escaped;
    escaped.reserve(value.size() + 2);
    escaped.push_back('"');
    for (const char character : value) {
        if (character == '"') {
            escaped.push_back('"');
        }
        escaped.push_back(character);
    }
    escaped.push_back('"');
    return escaped;
}

std::unordered_set<std::string> parse_csv_set(const std::string& raw) {
    std::unordered_set<std::string> result;
    std::size_t start = 0;
    while (start <= raw.size()) {
        const std::size_t end = raw.find(',', start);
        std::string value = trim(raw.substr(
            start, end == std::string::npos ? std::string::npos : end - start));
        if (!value.empty()) {
            result.insert(std::move(value));
        }
        if (end == std::string::npos) {
            break;
        }
        start = end + 1;
    }
    return result;
}

std::string require_value(int argc, char** argv, int& index, std::string_view flag) {
    if (++index >= argc) {
        fail("missing value for " + std::string(flag));
    }
    return argv[index];
}

template <typename T>
T parse_unsigned(const std::string& raw, std::string_view flag) {
    if (raw.empty() || raw.front() == '-') {
        fail("invalid value for " + std::string(flag));
    }
    std::size_t consumed = 0;
    unsigned long long value = 0;
    try {
        value = std::stoull(raw, &consumed);
    } catch (const std::exception&) {
        fail("invalid value for " + std::string(flag));
    }
    if (consumed != raw.size() || value > std::numeric_limits<T>::max()) {
        fail("invalid value for " + std::string(flag));
    }
    return static_cast<T>(value);
}

double parse_positive_double(const std::string& raw, std::string_view flag) {
    std::size_t consumed = 0;
    double value = 0.0;
    try {
        value = std::stod(raw, &consumed);
    } catch (const std::exception&) {
        fail("invalid value for " + std::string(flag));
    }
    if (consumed != raw.size() || !std::isfinite(value) || value <= 0.0) {
        fail("invalid value for " + std::string(flag));
    }
    return value;
}

std::pair<int, int> parse_size(const std::string& raw, std::string_view flag) {
    const auto separator = raw.find('x');
    if (separator == std::string::npos) {
        fail("invalid value for " + std::string(flag) + ": expected WIDTHxHEIGHT");
    }
    const auto width = parse_unsigned<unsigned>(raw.substr(0, separator), flag);
    const auto height = parse_unsigned<unsigned>(raw.substr(separator + 1), flag);
    if (width == 0 || height == 0 || width > 1u << 16 || height > 1u << 16) {
        fail("invalid value for " + std::string(flag));
    }
    return {static_cast<int>(width), static_cast<int>(height)};
}

void print_usage(const char* program) {
    std::cout << "Usage: " << program
              << " --input PATH --rgb-input PPM --luma-input PGM --csv-out PATH"
                 " --expected-cells CSV"
                 " [--samples N] [--warmup N] [--min-sample-ms MS] [--max-batch N]"
                 " [--categories CSV] [--operations CSV] [--formats CSV]"
                 " [--threads N (default 1; 0 = OpenCV default pool)]"
                 " [--expect-size WxH] [--build-info-out PATH]\n";
}

Options parse_options(int argc, char** argv) {
    Options options;
    for (int index = 1; index < argc; ++index) {
        const std::string_view arg(argv[index]);
        if (arg == "--help" || arg == "-h") {
            print_usage(argv[0]);
            std::exit(0);
        } else if (arg == "--input") {
            options.input = require_value(argc, argv, index, arg);
        } else if (arg == "--rgb-input") {
            options.rgb_input = require_value(argc, argv, index, arg);
        } else if (arg == "--luma-input") {
            options.luma_input = require_value(argc, argv, index, arg);
        } else if (arg == "--csv-out") {
            options.csv_out = require_value(argc, argv, index, arg);
        } else if (arg == "--expected-cells") {
            options.expected_cells = require_value(argc, argv, index, arg);
        } else if (arg == "--samples") {
            options.samples = parse_unsigned<std::size_t>(require_value(argc, argv, index, arg), arg);
        } else if (arg == "--warmup") {
            options.warmup = parse_unsigned<std::size_t>(require_value(argc, argv, index, arg), arg);
        } else if (arg == "--min-sample-ms") {
            options.min_sample_ms = parse_positive_double(require_value(argc, argv, index, arg), arg);
        } else if (arg == "--max-batch") {
            options.max_batch = parse_unsigned<std::size_t>(require_value(argc, argv, index, arg), arg);
        } else if (arg == "--categories") {
            options.categories = parse_csv_set(require_value(argc, argv, index, arg));
        } else if (arg == "--operations") {
            options.operations = parse_csv_set(require_value(argc, argv, index, arg));
        } else if (arg == "--formats") {
            options.formats = parse_csv_set(require_value(argc, argv, index, arg));
        } else if (arg == "--threads") {
            options.threads = parse_unsigned<int>(require_value(argc, argv, index, arg), arg);
        } else if (arg == "--expect-size") {
            std::tie(options.expect_width, options.expect_height) =
                parse_size(require_value(argc, argv, index, arg), arg);
        } else if (arg == "--build-info-out") {
            options.build_info_out = require_value(argc, argv, index, arg);
        } else {
            fail("unknown argument: " + std::string(arg));
        }
    }
    if (options.input.empty() || options.rgb_input.empty() || options.luma_input.empty() ||
        options.csv_out.empty() || options.expected_cells.empty()) {
        fail("--input --rgb-input --luma-input --csv-out and --expected-cells are required");
    }
    if (options.samples == 0 || options.max_batch == 0) {
        fail("--samples and --max-batch must be positive");
    }
    return options;
}

bool selected(const std::unordered_set<std::string>& values, std::string_view value) {
    return values.empty() || values.find(std::string(value)) != values.end();
}

bool is_packed_format_name(std::string_view format) {
    return format == "RG24" || format == "RGB3" || format == "BGR3" ||
           format == "BG24" || format == "RGBA" || format == "BGRA";
}

const char* luma_reference_kind(std::string_view input_format, bool pipeline) {
    const bool converted = input_format == "YUYV" || is_packed_format_name(input_format);
    if (converted) {
        return pipeline ? "opencv_conversion_plus_pipeline"
                        : "opencv_conversion_plus_primitive";
    }
    return pipeline ? "opencv_primitive_pipeline" : "opencv_primitive";
}

const char* colorspace_reference_kind(const CellMetadata& metadata) {
    const std::string_view operation(metadata.operation);
    const std::string_view input(metadata.input_format);
    const std::string_view output(metadata.output_format);
    const bool direct_rgb_input = input == "RG24" || input == "RGB3";
    const bool direct_rgb_output = output == "RG24" || output == "RGB3";
    const bool direct_three_channel_output =
        direct_rgb_output || output == "BGR3" || output == "BG24";
    if (operation == "rgb_to_ycbcr") return "opencv_primitive_pipeline";
    if (operation == "rgb_to_hsv" || operation == "rgb_to_lab") {
        return direct_rgb_output ? "opencv_primitive" : "opencv_primitive_pipeline";
    }
    if (operation == "ycbcr_to_rgb") {
        return direct_rgb_input ? "opencv_primitive_pipeline"
                                : "opencv_conversion_plus_pipeline";
    }
    if (direct_rgb_input) {
        return direct_three_channel_output ? "opencv_primitive"
                                           : "opencv_primitive_pipeline";
    }
    return direct_three_channel_output ? "opencv_conversion_plus_primitive"
                                       : "opencv_conversion_plus_pipeline";
}

const char* reference_kind(const CellMetadata& metadata) {
    const std::string_view category(metadata.category);
    const std::string_view operation(metadata.operation);
    if (category == "luma") {
        if (operation == "sobel_l1_div4" || operation == "prewitt_l1_div3" ||
            operation == "scharr_l1_div16" || operation == "laplacian_cross_abs" ||
            operation == "roberts_l1") {
            return "no_direct_equivalent";
        }
        return luma_reference_kind(metadata.input_format, false);
    }
    if (category == "filter") {
        const bool pipeline = operation == "speckle_radius1_threshold16_clamp" ||
                              operation == "difference_of_gaussians_radius1_radius2_clamp" ||
                              operation == "laplacian_of_gaussian_radius1_clamp";
        return luma_reference_kind(metadata.input_format, pipeline);
    }
    if (category == "luma_arithmetic") {
        return luma_reference_kind(metadata.input_format, false);
    }
    if (category == "pyramid") return luma_reference_kind(metadata.input_format, true);
    if (category == "sharpen") return "opencv_primitive_pipeline";
    if (category == "colorspace") return colorspace_reference_kind(metadata);
    if (category == "motion") {
        if (operation == kMotionOperation) {
            return luma_reference_kind(metadata.input_format, false);
        }
        if (operation == kFrameDifferenceOperation || operation == kThresholdDifferenceOperation) {
            return luma_reference_kind(metadata.input_format, true);
        }
        if (operation == kRunningAverageBackgroundOperation ||
            operation == kRunningVarianceBackgroundOperation) {
            return luma_reference_kind(metadata.input_format, true);
        }
        if (operation == kMotionTrailOperation ||
            operation == "motion_highlight_source_over_red" ||
            operation == "motion_highlight_additive_red") {
            return "opencv_primitive_pipeline";
        }
        if (operation == kHeatMapFadeOperation ||
            operation == "motion_highlight_replace_red") {
            return "opencv_primitive";
        }
        fail("missing reference-kind classification for motion operation " +
             std::string(operation));
    }
    if (category == "geometry" || category == "morphology" || category == "mask" ||
        category == "luma_adjust" || category == "color_adjust" ||
        category == "color_to_luma" || category == "channel_swap" ||
        category == "channel_swap_in_place" || category == "mask_topology" ||
        category == "mask_merge") {
        return "opencv_primitive";
    }
    if (category == "color_mask" || category == "color_apply_mask" ||
        category == "mask_cleanup") {
        return "opencv_primitive_pipeline";
    }
    fail("missing reference-kind classification for " + std::string(category) + "/" +
         std::string(operation));
}

std::uint64_t fnv1a(const cv::Mat& image) {
    std::uint64_t hash = kFnvOffset;
    const std::size_t row_bytes = static_cast<std::size_t>(image.cols) * image.elemSize();
    for (int y = 0; y < image.rows; ++y) {
        const auto* row = image.ptr<std::uint8_t>(y);
        for (std::size_t x = 0; x < row_bytes; ++x) {
            hash ^= row[x];
            hash *= kFnvPrime;
        }
    }
    return hash;
}

std::int64_t elapsed_ns(Clock::time_point start) {
    return std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now() - start).count();
}

std::int64_t run_batch(std::size_t batch, const std::function<void()>& apply) {
    const auto start = Clock::now();
    for (std::size_t iteration = 0; iteration < batch; ++iteration) {
        apply();
    }
    return elapsed_ns(start);
}

std::size_t calibrate(
    const Options& options,
    const std::function<void()>& apply) {
    const long double target_ns = options.min_sample_ms * 1'000'000.0L;
    std::size_t batch = 1;
    while (true) {
        const auto measured = run_batch(batch, apply);
        if (static_cast<long double>(measured) >= target_ns || batch >= options.max_batch) {
            return batch;
        }
        const long double estimate =
            std::ceil(static_cast<long double>(batch) * target_ns /
                      static_cast<long double>(std::max<std::int64_t>(measured, 1)));
        const std::size_t growth = batch > options.max_batch / 8 ? options.max_batch : batch * 8;
        const std::size_t estimated = estimate >= static_cast<long double>(options.max_batch)
                                          ? options.max_batch
                                          : static_cast<std::size_t>(estimate);
        batch = std::min(options.max_batch, std::max(batch + 1, std::min(growth, estimated)));
    }
}

// Registers the cell and returns the registry bytes it retained, so the
// harness's own bookkeeping never counts as the operation's setup.
std::uint64_t register_cell_heap_neutral(const CellMetadata& metadata) {
    const HeapCounter& heap = HeapCounter::instance();
    if (!heap.available()) {
        register_cell(metadata);
        return 0;
    }
    const std::uint64_t before = heap.snapshot().live_bytes;
    register_cell(metadata);
    const std::uint64_t after = heap.snapshot().live_bytes;
    return after > before ? after - before : 0;
}

std::uint64_t heap_setup_after_warmup(std::uint64_t registry_bytes) {
    const HeapCounter& heap = HeapCounter::instance();
    if (!heap.available()) {
        return 0;
    }
    const std::uint64_t setup = heap.setup_bytes();
    return setup > registry_bytes ? setup - registry_bytes : 0;
}

// Rows are written after the heap probe so every sample row can carry the
// cell's memory columns; timed batches and checksums are unchanged.
void write_sample_rows(
    std::ostream& csv,
    const CellMetadata& metadata,
    int input_width,
    int input_height,
    const cv::Mat& output,
    std::size_t batch,
    const std::vector<SampleResult>& samples,
    const HeapCellStats* heap_stats) {
    for (std::size_t sample = 0; sample < samples.size(); ++sample) {
        const std::int64_t duration = samples[sample].duration;
        const double ns_per_iter = static_cast<double>(duration) / static_cast<double>(batch);
        const double output_pixels = static_cast<double>(output.cols) * output.rows;
        const double mpix_per_s = output_pixels * 1'000.0 / ns_per_iter;
        csv << "opencv-5.0.0,"
            << csv_escape(metadata.category) << ',' << csv_escape(metadata.operation) << ','
            << csv_escape(metadata.input_format) << ',' << csv_escape(metadata.output_format) << ','
            << csv_escape(reference_kind(metadata)) << ','
            << csv_escape(metadata.semantic_status) << ',' << csv_escape(metadata.semantic_note) << ','
            << sample << ',' << batch << ',' << duration << ','
            << std::fixed << std::setprecision(3) << ns_per_iter << ',' << std::setprecision(6)
            << mpix_per_s << ',' << input_width << ',' << input_height << ',' << output.cols << ','
            << output.rows << ',' << samples[sample].checksum << ',';
        write_heap_fields(csv, heap_stats);
        csv << '\n';
    }
}

void benchmark_cell(
    const Options& options,
    std::ostream& csv,
    const CellMetadata& metadata,
    int input_width,
    int input_height,
    cv::Mat& output,
    const std::function<void()>& apply,
    const std::function<std::uint64_t()>& checksum = {}) {
    const HeapCounter& heap = HeapCounter::instance();
    const std::uint64_t registry_bytes = register_cell_heap_neutral(metadata);
    for (std::size_t i = 0; i < options.warmup; ++i) {
        apply();
    }
    const std::uint64_t setup_bytes = heap_setup_after_warmup(registry_bytes);
    const std::size_t batch = calibrate(options, apply);
    std::cerr << "benchmarking opencv5/" << metadata.category << '/' << metadata.operation << '/'
              << metadata.input_format << '/' << metadata.output_format << " batch=" << batch
              << '\n';
    std::vector<SampleResult> samples;
    samples.reserve(options.samples);
    for (std::size_t sample = 0; sample < options.samples; ++sample) {
        const std::int64_t duration = run_batch(batch, apply);
        samples.push_back({duration, checksum ? checksum() : fnv1a(output)});
    }
    HeapCellStats heap_stats;
    if (heap.available()) {
        heap_stats = heap.measure_call(setup_bytes, apply);
    }
    write_sample_rows(csv, metadata, input_width, input_height, output, batch, samples,
                      heap.available() ? &heap_stats : nullptr);
}

std::vector<cv::Mat> make_reset_bank(const cv::Mat& source) {
    std::vector<cv::Mat> bank;
    bank.reserve(kInPlaceResetBankCapacity);
    for (std::size_t index = 0; index < kInPlaceResetBankCapacity; ++index) {
        bank.push_back(source.clone());
    }
    return bank;
}

void reset_bank(const cv::Mat& source, std::vector<cv::Mat>& bank, std::size_t count) {
    if (count > bank.size() || count > kInPlaceResetBankCapacity) {
        fail("in-place reset-bank request exceeds capacity");
    }
    for (std::size_t index = 0; index < count; ++index) {
        source.copyTo(bank[index]);
    }
}

std::int64_t run_in_place_batch(
    std::size_t batch,
    const std::function<void(std::size_t)>& reset,
    const std::function<void(std::size_t)>& apply) {
    std::size_t remaining = batch;
    std::int64_t total_ns = 0;
    while (remaining != 0) {
        const std::size_t chunk = std::min(remaining, kInPlaceResetBankCapacity);
        reset(chunk);
        const auto start = Clock::now();
        for (std::size_t index = 0; index < chunk; ++index) {
            apply(index);
        }
        total_ns += elapsed_ns(start);
        remaining -= chunk;
    }
    return total_ns;
}

std::size_t calibrate_in_place(
    const Options& options,
    const std::function<void(std::size_t)>& reset,
    const std::function<void(std::size_t)>& apply) {
    const long double target_ns = options.min_sample_ms * 1'000'000.0L;
    std::size_t batch = 1;
    while (true) {
        const auto measured = run_in_place_batch(batch, reset, apply);
        if (static_cast<long double>(measured) >= target_ns || batch >= options.max_batch) {
            return batch;
        }
        const long double estimate =
            std::ceil(static_cast<long double>(batch) * target_ns /
                      static_cast<long double>(std::max<std::int64_t>(measured, 1)));
        const std::size_t growth = batch > options.max_batch / 8 ? options.max_batch : batch * 8;
        const std::size_t estimated = estimate >= static_cast<long double>(options.max_batch)
                                          ? options.max_batch
                                          : static_cast<std::size_t>(estimate);
        batch = std::min(options.max_batch, std::max(batch + 1, std::min(growth, estimated)));
    }
}

void benchmark_in_place_cell(
    const Options& options,
    std::ostream& csv,
    const CellMetadata& metadata,
    int input_width,
    int input_height,
    cv::Mat& output,
    const std::function<void(std::size_t)>& reset,
    const std::function<void(std::size_t)>& apply) {
    const HeapCounter& heap = HeapCounter::instance();
    const std::uint64_t registry_bytes = register_cell_heap_neutral(metadata);
    for (std::size_t i = 0; i < options.warmup; ++i) {
        reset(1);
        apply(0);
    }
    const std::uint64_t setup_bytes = heap_setup_after_warmup(registry_bytes);
    const std::size_t batch = calibrate_in_place(options, reset, apply);
    std::cerr << "benchmarking opencv5/" << metadata.category << '/' << metadata.operation << '/'
              << metadata.input_format << '/' << metadata.output_format << " batch=" << batch
              << " reset-bank=" << kInPlaceResetBankCapacity << '\n';
    std::vector<SampleResult> samples;
    samples.reserve(options.samples);
    for (std::size_t sample = 0; sample < options.samples; ++sample) {
        const std::int64_t duration = run_in_place_batch(batch, reset, apply);
        reset(1);
        apply(0);
        samples.push_back({duration, fnv1a(output)});
    }
    HeapCellStats heap_stats;
    if (heap.available()) {
        reset(1);
        heap_stats = heap.measure_call(setup_bytes, [&]() { apply(0); });
    }
    write_sample_rows(csv, metadata, input_width, input_height, output, batch, samples,
                      heap.available() ? &heap_stats : nullptr);
}

cv::Mat packed_source(const FormatSpec& format, const cv::Mat& rgb, const cv::Mat& luma) {
    cv::Mat output;
    switch (format.layout) {
        case FormatSpec::Layout::Gray:
        case FormatSpec::Layout::Nv12:
            luma.copyTo(output);
            break;
        case FormatSpec::Layout::Rgb:
            rgb.copyTo(output);
            break;
        case FormatSpec::Layout::Bgr:
            cv::cvtColor(rgb, output, cv::COLOR_RGB2BGR);
            break;
        case FormatSpec::Layout::Rgba:
            cv::cvtColor(rgb, output, cv::COLOR_RGB2RGBA);
            break;
        case FormatSpec::Layout::Bgra:
            cv::cvtColor(rgb, output, cv::COLOR_RGB2BGRA);
            break;
        case FormatSpec::Layout::Yuyv: {
            output.create(luma.rows, luma.cols, CV_8UC2);
            for (int y = 0; y < luma.rows; ++y) {
                const auto* source = luma.ptr<std::uint8_t>(y);
                auto* destination = output.ptr<cv::Vec2b>(y);
                for (int x = 0; x < luma.cols; ++x) {
                    destination[x][0] = source[x];
                    destination[x][1] = 128;
                }
            }
            break;
        }
    }
    // A source is shared by the cells that follow; keep it out of the next
    // cell's heap_setup_bytes (the Rust runner's source_frame mirrors this).
    heap_setup_checkpoint();
    return output;
}

cv::Mat shifted_replicate(const cv::Mat& source) {
    cv::Mat shifted(source.rows, source.cols, source.type());
    const std::size_t pixel_bytes = source.elemSize();
    for (int y = 0; y < source.rows; ++y) {
        const auto* source_row = source.ptr<std::uint8_t>(std::min(y + 1, source.rows - 1));
        auto* destination_row = shifted.ptr<std::uint8_t>(y);
        for (int x = 0; x < source.cols; ++x) {
            const int source_x = std::min(x + 1, source.cols - 1);
            std::memcpy(destination_row + static_cast<std::size_t>(x) * pixel_bytes,
                        source_row + static_cast<std::size_t>(source_x) * pixel_bytes,
                        pixel_bytes);
        }
    }
    return shifted;
}

int gray_conversion_code(FormatSpec::Layout layout) {
    switch (layout) {
        case FormatSpec::Layout::Rgb:
            return cv::COLOR_RGB2GRAY;
        case FormatSpec::Layout::Bgr:
            return cv::COLOR_BGR2GRAY;
        case FormatSpec::Layout::Rgba:
            return cv::COLOR_RGBA2GRAY;
        case FormatSpec::Layout::Bgra:
            return cv::COLOR_BGRA2GRAY;
        case FormatSpec::Layout::Yuyv:
            return cv::COLOR_YUV2GRAY_YUY2;
        case FormatSpec::Layout::Gray:
        case FormatSpec::Layout::Nv12:
            return -1;
    }
    return -1;
}

void gradient_magnitude(
    const cv::Mat& gx,
    const cv::Mat& gy,
    cv::Mat& output,
    unsigned divisor) {
    for (int y = 0; y < output.rows; ++y) {
        const auto* x_row = gx.ptr<std::int16_t>(y);
        const auto* y_row = gy.ptr<std::int16_t>(y);
        auto* destination = output.ptr<std::uint8_t>(y);
        for (int x = 0; x < output.cols; ++x) {
            const unsigned magnitude =
                (static_cast<unsigned>(std::abs(static_cast<int>(x_row[x]))) +
                 static_cast<unsigned>(std::abs(static_cast<int>(y_row[x])))) /
                divisor;
            destination[x] = static_cast<std::uint8_t>(std::min(magnitude, 255U));
        }
    }
}

void absolute_response(const cv::Mat& response, cv::Mat& output) {
    for (int y = 0; y < output.rows; ++y) {
        const auto* source = response.ptr<std::int16_t>(y);
        auto* destination = output.ptr<std::uint8_t>(y);
        for (int x = 0; x < output.cols; ++x) {
            destination[x] = static_cast<std::uint8_t>(
                std::min(std::abs(static_cast<int>(source[x])), 255));
        }
    }
}

void apply_edge(
    std::string_view operation,
    const cv::Mat& source,
    cv::Mat& output,
    cv::Mat& gx,
    cv::Mat& gy) {
    static const cv::Mat prewitt_x =
        (cv::Mat_<std::int16_t>(3, 3) << -1, 0, 1, -1, 0, 1, -1, 0, 1);
    static const cv::Mat prewitt_y =
        (cv::Mat_<std::int16_t>(3, 3) << -1, -1, -1, 0, 0, 0, 1, 1, 1);
    static const cv::Mat laplacian =
        (cv::Mat_<std::int16_t>(3, 3) << 0, -1, 0, -1, 4, -1, 0, -1, 0);
    static const cv::Mat roberts_x =
        (cv::Mat_<std::int16_t>(2, 2) << 1, 0, 0, -1);
    static const cv::Mat roberts_y =
        (cv::Mat_<std::int16_t>(2, 2) << 0, 1, -1, 0);
    if (operation == "sobel_l1_div4") {
        cv::Sobel(source, gx, CV_16S, 1, 0, 3, 1.0, 0.0, cv::BORDER_REPLICATE);
        cv::Sobel(source, gy, CV_16S, 0, 1, 3, 1.0, 0.0, cv::BORDER_REPLICATE);
        gradient_magnitude(gx, gy, output, 4);
    } else if (operation == "prewitt_l1_div3") {
        cv::filter2D(source, gx, CV_16S, prewitt_x, cv::Point(-1, -1), 0.0, cv::BORDER_REPLICATE);
        cv::filter2D(source, gy, CV_16S, prewitt_y, cv::Point(-1, -1), 0.0, cv::BORDER_REPLICATE);
        gradient_magnitude(gx, gy, output, 3);
    } else if (operation == "scharr_l1_div16") {
        cv::Scharr(source, gx, CV_16S, 1, 0, 1.0, 0.0, cv::BORDER_REPLICATE);
        cv::Scharr(source, gy, CV_16S, 0, 1, 1.0, 0.0, cv::BORDER_REPLICATE);
        gradient_magnitude(gx, gy, output, 16);
    } else if (operation == "laplacian_cross_abs") {
        cv::filter2D(source, gx, CV_16S, laplacian, cv::Point(-1, -1), 0.0, cv::BORDER_REPLICATE);
        absolute_response(gx, output);
    } else if (operation == "roberts_l1") {
        cv::filter2D(source, gx, CV_16S, roberts_x, cv::Point(0, 0), 0.0, cv::BORDER_REPLICATE);
        cv::filter2D(source, gy, CV_16S, roberts_y, cv::Point(0, 0), 0.0, cv::BORDER_REPLICATE);
        gradient_magnitude(gx, gy, output, 1);
    } else {
        fail("unknown edge operation " + std::string(operation));
    }
}

CellMetadata luma_metadata(
    const char* operation,
    const FormatSpec& input,
    const FormatSpec& output) {
    const bool packed = input.layout == FormatSpec::Layout::Rgb ||
                        input.layout == FormatSpec::Layout::Bgr ||
                        input.layout == FormatSpec::Layout::Rgba ||
                        input.layout == FormatSpec::Layout::Bgra;
    const std::string_view name(operation);
    const char* algorithm_note = nullptr;
    if (name == "threshold_triangle") {
        algorithm_note = "Triangle histogram selection and tie rules differ from OpenCV";
    } else if (name == "threshold_adaptive_mean_block7_c5" ||
               name == "threshold_adaptive_mean_radius8_c5") {
        algorithm_note =
            "Adaptive mean border, local-mean rounding, and comparison rules differ from OpenCV";
    } else if (name == "threshold_adaptive_gaussian_block7_c5") {
        algorithm_note =
            "Adaptive Gaussian kernel, border, rounding, and comparison rules differ from OpenCV";
    } else if (name == "gaussian_binomial_7x7") {
        algorithm_note =
            "Eidos integer binomial rounding and OpenCV separable filtering may differ";
    } else if (name == "bilateral_disc_3x3_sigma_space1p5_color16") {
        algorithm_note =
            "Eidos fixed-point bilateral weights and OpenCV floating-point accumulation may differ";
    } else if (name == kRunningAverageBackgroundOperation) {
        algorithm_note =
            "Both implementations compare against the initialized model before an alpha-0.05 update, but updated f32 model expression evaluation may differ; checksum covers only the output mask";
    } else if (name == kRunningVarianceBackgroundOperation) {
        algorithm_note =
            "Eidos and the OpenCV primitive pipeline use the same one-step mean/variance model, but floating-point expression evaluation may differ; checksum covers only the output mask";
    }
    if (packed && algorithm_note != nullptr) {
        return {"luma",
                operation,
                input.name,
                output.name,
                "conversion_and_algorithm_semantics_may_differ",
                "Both derived-luma conversion and declared operation algorithm details may differ from OpenCV"};
    }
    if (packed) {
        return {"luma",
                operation,
                input.name,
                output.name,
                "conversion_semantics_may_differ",
                "OpenCV cvtColor and Eidos derived-luma rounding may differ; checksum required"};
    }
    if (algorithm_note != nullptr) {
        return {"luma",
                operation,
                input.name,
                output.name,
                "algorithm_semantics_may_differ",
                algorithm_note};
    }
    if (input.layout == FormatSpec::Layout::Yuyv) {
        return {"luma",
                operation,
                input.name,
                output.name,
                "exact_candidate",
                "timed YUYV luma extraction; checksum decides equivalence"};
    }
    return {"luma",
            operation,
            input.name,
            output.name,
            "exact_candidate",
            "direct luma plane; checksum decides equivalence"};
}

void run_luma_cell(
    const Options& options,
    std::ostream& csv,
    const char* operation,
    const FormatSpec& input_format,
    const FormatSpec& output_format,
    const cv::Mat& source) {
    cv::Mat derived(source.rows, source.cols, CV_8UC1);
    cv::Mat output(source.rows, source.cols, CV_8UC1);
    cv::Mat gx(source.rows, source.cols, CV_16SC1);
    cv::Mat gy(source.rows, source.cols, CV_16SC1);
    const int conversion_code = gray_conversion_code(input_format.layout);
    const cv::Mat& direct = source;
    const cv::Mat* active = conversion_code < 0 ? &direct : &derived;
    static const cv::Mat sharpen =
        (cv::Mat_<std::int16_t>(3, 3) << 0, -1, 0, -1, 5, -1, 0, -1, 0);
    static const cv::Mat gaussian7 =
        (cv::Mat_<float>(1, 7) << 1.0F / 64.0F, 6.0F / 64.0F, 15.0F / 64.0F,
         20.0F / 64.0F, 15.0F / 64.0F, 6.0F / 64.0F, 1.0F / 64.0F);
    const CellMetadata metadata = luma_metadata(operation, input_format, output_format);
    auto apply = [&]() {
        if (conversion_code >= 0) {
            cv::cvtColor(source, derived, conversion_code);
        }
        const cv::Mat& luma = *active;
        const std::string_view name(operation);
        if (name == "threshold_fixed_64") {
            cv::threshold(luma, output, 63.0, 255.0, cv::THRESH_BINARY);
        } else if (name == "threshold_fixed_128") {
            cv::threshold(luma, output, 127.0, 255.0, cv::THRESH_BINARY);
        } else if (name == "threshold_fixed_192") {
            cv::threshold(luma, output, 191.0, 255.0, cv::THRESH_BINARY);
        } else if (name == "threshold_otsu") {
            cv::threshold(luma, output, 0.0, 255.0, cv::THRESH_BINARY | cv::THRESH_OTSU);
        } else if (name == "threshold_triangle") {
            cv::threshold(luma, output, 0.0, 255.0, cv::THRESH_BINARY | cv::THRESH_TRIANGLE);
        } else if (name == "threshold_adaptive_mean_block7_c5") {
            cv::adaptiveThreshold(luma, output, 255.0, cv::ADAPTIVE_THRESH_MEAN_C,
                                  cv::THRESH_BINARY, 7, 5.0);
        } else if (name == "threshold_adaptive_mean_radius8_c5") {
            cv::adaptiveThreshold(luma, output, 255.0, cv::ADAPTIVE_THRESH_MEAN_C,
                                  cv::THRESH_BINARY, 17, 5.0);
        } else if (name == "threshold_adaptive_gaussian_block7_c5") {
            cv::adaptiveThreshold(luma, output, 255.0, cv::ADAPTIVE_THRESH_GAUSSIAN_C,
                                  cv::THRESH_BINARY, 7, 5.0);
        } else if (name == "box_blur_3x3") {
            cv::blur(luma, output, cv::Size(3, 3), cv::Point(-1, -1), cv::BORDER_REPLICATE);
        } else if (name == "box_blur_5x5") {
            cv::blur(luma, output, cv::Size(5, 5), cv::Point(-1, -1), cv::BORDER_REPLICATE);
        } else if (name == "box_blur_7x7") {
            cv::blur(luma, output, cv::Size(7, 7), cv::Point(-1, -1), cv::BORDER_REPLICATE);
        } else if (name == "gaussian_binomial_3x3") {
            cv::GaussianBlur(
                luma, output, cv::Size(3, 3), 0.0, 0.0, cv::BORDER_REPLICATE);
        } else if (name == "gaussian_binomial_5x5") {
            cv::GaussianBlur(
                luma, output, cv::Size(5, 5), 0.0, 0.0, cv::BORDER_REPLICATE);
        } else if (name == "gaussian_binomial_7x7") {
            cv::sepFilter2D(luma, output, CV_8U, gaussian7, gaussian7, cv::Point(-1, -1),
                            0.0, cv::BORDER_REPLICATE);
        } else if (name == "median_3x3_clamp") {
            cv::medianBlur(luma, output, 3);
        } else if (name == "median_5x5_clamp") {
            cv::medianBlur(luma, output, 5);
        } else if (name == "median_7x7_clamp") {
            cv::medianBlur(luma, output, 7);
        } else if (name == "sharpen_cross_3x3_clamp") {
            cv::filter2D(luma, output, CV_8U, sharpen, cv::Point(-1, -1), 0.0,
                         cv::BORDER_REPLICATE);
        } else if (name == "bilateral_disc_3x3_sigma_space1p5_color16") {
            cv::bilateralFilter(
                luma, output, 3, 16.0, 1.5, cv::BORDER_REPLICATE);
        } else {
            apply_edge(name, luma, output, gx, gy);
        }
    };
    benchmark_cell(options, csv, metadata, source.cols, source.rows, output, apply);
}

void run_luma_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "luma")) {
        return;
    }
    for (const auto& input : kLumaInputs) {
        if (!selected(options.formats, input.name)) {
            continue;
        }
        const cv::Mat source = packed_source(input, rgb, luma);
        for (const auto& output : kLumaOutputs) {
            if (!selected(options.formats, output.name)) {
                continue;
            }
            for (const char* operation : kLumaOperations) {
                if (selected(options.operations, operation)) {
                    run_luma_cell(options, csv, operation, input, output, source);
                }
            }
        }
    }
}

CellMetadata expanded_filter_metadata(
    const char* operation,
    const FormatSpec& input,
    const FormatSpec& output) {
    const bool packed = input.layout == FormatSpec::Layout::Rgb ||
                        input.layout == FormatSpec::Layout::Bgr ||
                        input.layout == FormatSpec::Layout::Rgba ||
                        input.layout == FormatSpec::Layout::Bgra;
    const std::string_view name(operation);
    const bool algorithm_variant =
        name == "difference_of_gaussians_radius1_radius2_clamp" ||
        name == "laplacian_of_gaussian_radius1_clamp" || name == kClaheOperation ||
        name == kClahe64Operation;
    const char* status = "exact_candidate";
    const char* note = input.layout == FormatSpec::Layout::Yuyv
                           ? "Timed YUYV luma extraction; checksum decides equivalence"
                           : "Direct luma plane; checksum decides equivalence";
    if (packed && algorithm_variant) {
        status = "conversion_and_algorithm_semantics_may_differ";
        note = "Both derived-luma conversion and declared filter algorithm details may differ from OpenCV";
    } else if (packed) {
        status = "conversion_semantics_may_differ";
        note = "OpenCV cvtColor and Eidos derived-luma rounding may differ; checksum required";
    } else if (algorithm_variant) {
        status = "algorithm_semantics_may_differ";
        note = (name == kClaheOperation || name == kClahe64Operation)
                   ? "Eidos independent pixel-tile CLAHE and OpenCV interpolated grid CLAHE have different mapping semantics"
                   : "Gaussian accumulation, intermediate rounding, and final response conversion may differ from OpenCV";
    }
    return {"filter", operation, input.name, output.name, status, note};
}

void run_expanded_filter_cell(
    const Options& options,
    std::ostream& csv,
    const char* operation,
    const FormatSpec& input,
    const FormatSpec& output_format,
    const cv::Mat& source) {
    cv::Mat converted(source.rows, source.cols, CV_8UC1);
    cv::Mat output(source.rows, source.cols, CV_8UC1);
    cv::Mat first(source.rows, source.cols, CV_8UC1);
    cv::Mat second(source.rows, source.cols, CV_8UC1);
    cv::Mat difference(source.rows, source.cols, CV_8UC1);
    cv::Mat select(source.rows, source.cols, CV_8UC1);
    cv::Mat response(source.rows, source.cols, CV_16SC1);
    const int conversion_code = gray_conversion_code(input.layout);
    const cv::Mat* active = conversion_code < 0 ? &source : &converted;
    const cv::Mat kernel5 = cv::getStructuringElement(cv::MORPH_RECT, cv::Size(5, 5));
    const cv::Mat emboss =
        (cv::Mat_<float>(3, 3) << -2.0F, -1.0F, 0.0F,
         -1.0F, 0.0F, 1.0F,
         0.0F, 1.0F, 2.0F);
    const CellMetadata metadata = expanded_filter_metadata(operation, input, output_format);
    auto apply = [&]() {
        if (conversion_code >= 0) {
            cv::cvtColor(source, converted, conversion_code);
        }
        const std::string_view name(operation);
        if (name == "convolve_luma_f32_emboss3x3_offset128_clamp") {
            cv::filter2D(*active, output, CV_8U, emboss, cv::Point(1, 1), 128.0,
                         cv::BORDER_REPLICATE);
        } else if (name == "local_min_radius2_clamp") {
            cv::erode(*active, output, kernel5, cv::Point(-1, -1), 1, cv::BORDER_REPLICATE);
        } else if (name == "local_max_radius2_clamp") {
            cv::dilate(*active, output, kernel5, cv::Point(-1, -1), 1, cv::BORDER_REPLICATE);
        } else if (name == "local_range_radius2_clamp") {
            cv::morphologyEx(*active, output, cv::MORPH_GRADIENT, kernel5,
                             cv::Point(-1, -1), 1, cv::BORDER_REPLICATE);
        } else if (name == "speckle_radius1_threshold16_clamp") {
            cv::medianBlur(*active, first, 3);
            cv::absdiff(*active, first, difference);
            cv::compare(difference, cv::Scalar(16), select, cv::CMP_GE);
            active->copyTo(output);
            first.copyTo(output, select);
        } else if (name == "difference_of_gaussians_radius1_radius2_clamp") {
            cv::GaussianBlur(*active, first, cv::Size(3, 3), 0.0, 0.0,
                             cv::BORDER_REPLICATE);
            cv::GaussianBlur(*active, second, cv::Size(5, 5), 0.0, 0.0,
                             cv::BORDER_REPLICATE);
            cv::absdiff(first, second, output);
        } else if (name == "laplacian_of_gaussian_radius1_clamp") {
            cv::GaussianBlur(*active, first, cv::Size(3, 3), 0.0, 0.0,
                             cv::BORDER_REPLICATE);
            cv::Laplacian(first, response, CV_16S, 1, 1.0, 0.0, cv::BORDER_REPLICATE);
            cv::convertScaleAbs(response, output);
        } else {
            fail("unknown expanded filter operation " + std::string(name));
        }
    };
    benchmark_cell(options, csv, metadata, source.cols, source.rows, output, apply);
}

void run_filter_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "filter")) return;
    for (const auto& input : kLumaInputs) {
        if (!selected(options.formats, input.name)) continue;
        const cv::Mat source = packed_source(input, rgb, luma);
        for (const auto& output : kLumaOutputs) {
            if (!selected(options.formats, output.name)) continue;
            for (const char* operation : kFilterOperations) {
                if (selected(options.operations, operation)) {
                    run_expanded_filter_cell(
                        options, csv, operation, input, output, source);
                }
            }
        }
    }

    const cv::Size grid(std::max(1, (luma.cols + 7) / 8),
                        std::max(1, (luma.rows + 7) / 8));
    for (const auto& format : kLumaOutputs) {
        if (!selected(options.formats, format.name)) continue;
        for (const char* operation : {kClaheOperation, kClahe64Operation}) {
            if (!selected(options.operations, operation)) continue;
            const cv::Mat source = luma.clone();
            std::vector<cv::Mat> bank = make_reset_bank(source);
            const bool bins64 = std::string_view(operation) == kClahe64Operation;
            cv::Ptr<cv::CLAHE> clahe = cv::createCLAHE(bins64 ? 4.0 : 16.0, grid);
            if (bins64) clahe->setBitShift(2);
            const CellMetadata metadata = expanded_filter_metadata(operation, format, format);
            auto reset = [&](std::size_t count) { reset_bank(source, bank, count); };
            auto apply = [&](std::size_t index) { clahe->apply(bank[index], bank[index]); };
            benchmark_in_place_cell(
                options, csv, metadata, source.cols, source.rows, bank[0], reset, apply);
        }
    }
}

void apply_luma_arithmetic(
    std::string_view operation,
    const cv::Mat& lhs,
    const cv::Mat& rhs,
    cv::Mat& output) {
    if (operation == "grayscale_absdiff_shifted_replicate_1px") {
        cv::absdiff(lhs, rhs, output);
    } else if (operation == "grayscale_add_saturating_shifted_replicate_1px") {
        cv::add(lhs, rhs, output);
    } else if (operation == "grayscale_subtract_saturating_shifted_replicate_1px") {
        cv::subtract(lhs, rhs, output);
    } else if (operation == "grayscale_min_shifted_replicate_1px") {
        cv::min(lhs, rhs, output);
    } else if (operation == "grayscale_max_shifted_replicate_1px") {
        cv::max(lhs, rhs, output);
    } else {
        fail("unknown luma arithmetic operation " + std::string(operation));
    }
}

void run_luma_arithmetic_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma,
    const cv::Mat& shifted_rgb,
    const cv::Mat& shifted_luma) {
    if (!selected(options.categories, "luma_arithmetic")) {
        return;
    }
    for (const auto& input : kLumaInputs) {
        if (!selected(options.formats, input.name)) {
            continue;
        }
        const cv::Mat lhs = packed_source(input, rgb, luma);
        const cv::Mat rhs = packed_source(input, shifted_rgb, shifted_luma);
        cv::Mat lhs_luma(lhs.rows, lhs.cols, CV_8UC1);
        cv::Mat rhs_luma(rhs.rows, rhs.cols, CV_8UC1);
        const int conversion_code = gray_conversion_code(input.layout);
        const cv::Mat* active_lhs = conversion_code < 0 ? &lhs : &lhs_luma;
        const cv::Mat* active_rhs = conversion_code < 0 ? &rhs : &rhs_luma;
        for (const auto& output_format : kLumaOutputs) {
            if (!selected(options.formats, output_format.name)) {
                continue;
            }
            for (const char* operation : kLumaArithmeticOperations) {
                if (!selected(options.operations, operation)) {
                    continue;
                }
                cv::Mat output(lhs.rows, lhs.cols, CV_8UC1);
                CellMetadata metadata = luma_metadata(operation, input, output_format);
                metadata.category = "luma_arithmetic";
                auto apply = [&]() {
                    if (conversion_code >= 0) {
                        cv::cvtColor(lhs, lhs_luma, conversion_code);
                        cv::cvtColor(rhs, rhs_luma, conversion_code);
                    }
                    apply_luma_arithmetic(operation, *active_lhs, *active_rhs, output);
                };
                benchmark_cell(
                    options, csv, metadata, lhs.cols, lhs.rows, output, apply);
            }
        }
    }
}

CellMetadata luma_adjust_metadata(const char* operation, const FormatSpec& format) {
    const std::string_view name(operation);
    if (name == "equalize_histogram") {
        return {"luma_adjust",
                operation,
                format.name,
                format.name,
                "algorithm_semantics_may_differ",
                "Histogram equalization CDF rounding and degenerate-image rules may differ from OpenCV"};
    }
    if (name == "gamma_correction_0p5" || name == "gamma_correction_2p0") {
        return {"luma_adjust",
                operation,
                format.name,
                format.name,
                "algorithm_semantics_may_differ",
                "Gamma LUT floating-point evaluation and rounding may differ from OpenCV"};
    }
    if (name == "log_intensity_gain10" || name == "log_intensity_gain100") {
        return {"luma_adjust",
                operation,
                format.name,
                format.name,
                "algorithm_semantics_may_differ",
                "Log-intensity LUT floating-point evaluation and rounding may differ from OpenCV"};
    }
    if (name == "contrast_stretch_32_224") {
        return {"luma_adjust",
                operation,
                format.name,
                format.name,
                "algorithm_semantics_may_differ",
                "Contrast-stretch rounding may differ from OpenCV convertTo"};
    }
    if (name == "minmax_normalize") {
        return {"luma_adjust",
                operation,
                format.name,
                format.name,
                "algorithm_semantics_may_differ",
                "Min-max scan and normalization rounding may differ from OpenCV"};
    }
    return {"luma_adjust",
            operation,
            format.name,
            format.name,
            "exact_candidate",
            "checksum decides equivalence"};
}

std::uint8_t rounded_u8(float value) {
    return static_cast<std::uint8_t>(
        std::clamp(static_cast<int>(std::round(value)), 0, 255));
}

cv::Mat luma_adjust_lut(std::string_view operation) {
    cv::Mat table(1, 256, CV_8UC1);
    for (int index = 0; index < 256; ++index) {
        float mapped = static_cast<float>(index);
        if (operation == "lut_invert") {
            mapped = static_cast<float>(255 - index);
        } else if (operation == "gamma_correction_0p5" ||
                   operation == "gamma_correction_2p0") {
            const float gamma = operation == "gamma_correction_0p5" ? 0.5F : 2.0F;
            const float normalized = static_cast<float>(index) / 255.0F;
            mapped = std::pow(normalized, 1.0F / gamma) * 255.0F;
        } else if (operation == "log_intensity_gain10" ||
                   operation == "log_intensity_gain100") {
            const float gain = operation == "log_intensity_gain10" ? 10.0F : 100.0F;
            const float normalized = static_cast<float>(index) / 255.0F;
            mapped = (std::log(gain * normalized + 1.0F) / std::log1p(gain)) * 255.0F;
        }
        table.at<std::uint8_t>(0, index) = rounded_u8(mapped);
    }
    if (operation == "log_intensity_gain10" || operation == "log_intensity_gain100") {
        table.at<std::uint8_t>(0, 0) = 0;
        table.at<std::uint8_t>(0, 255) = 255;
    }
    return table;
}

void apply_luma_adjust(
    std::string_view operation,
    cv::Mat& frame,
    const cv::Mat& table) {
    if (operation == "equalize_histogram") {
        cv::equalizeHist(frame, frame);
    } else if (operation == "lut_invert" || operation == "gamma_correction_0p5" ||
               operation == "gamma_correction_2p0" ||
               operation == "log_intensity_gain10" ||
               operation == "log_intensity_gain100") {
        cv::LUT(frame, table, frame);
    } else if (operation == "contrast_stretch_32_224") {
        constexpr double alpha = 255.0 / (224.0 - 32.0);
        constexpr double beta = -32.0 * alpha;
        frame.convertTo(frame, CV_8U, alpha, beta);
    } else if (operation == "minmax_normalize") {
        cv::normalize(frame, frame, 0.0, 255.0, cv::NORM_MINMAX, CV_8U);
    } else {
        fail("unknown luma adjustment operation " + std::string(operation));
    }
}

void run_luma_adjust_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& luma) {
    if (!selected(options.categories, "luma_adjust")) {
        return;
    }
    for (const auto& format : kLumaOutputs) {
        if (!selected(options.formats, format.name)) {
            continue;
        }
        const cv::Mat source = luma.clone();
        for (const char* operation : kLumaAdjustOperations) {
            if (!selected(options.operations, operation)) {
                continue;
            }
            std::vector<cv::Mat> bank = make_reset_bank(source);
            const cv::Mat table = luma_adjust_lut(operation);
            const CellMetadata metadata = luma_adjust_metadata(operation, format);
            auto reset = [&](std::size_t count) { reset_bank(source, bank, count); };
            auto apply = [&](std::size_t index) {
                apply_luma_adjust(operation, bank[index], table);
            };
            benchmark_in_place_cell(
                options, csv, metadata, source.cols, source.rows, bank[0], reset, apply);
        }
    }
}

void run_color_adjust_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "color_adjust") ||
        !selected(options.operations, kColorAdjustOperation)) {
        return;
    }
    constexpr double contrast = 1.05;
    constexpr double brightness = 8.0;
    constexpr double beta = 128.0 * (1.0 - contrast) + brightness;
    for (const auto& format : kPacked) {
        if (!selected(options.formats, format.name)) {
            continue;
        }
        const cv::Mat source = packed_source(format, rgb, luma);
        std::vector<cv::Mat> bank = make_reset_bank(source);
        const CellMetadata metadata{
            "color_adjust",
            kColorAdjustOperation,
            format.name,
            format.name,
            "algorithm_semantics_may_differ",
            "Color-adjust floating-point evaluation and tie rounding may differ from OpenCV"};
        auto reset = [&](std::size_t count) { reset_bank(source, bank, count); };
        auto apply = [&](std::size_t index) {
            bank[index].convertTo(bank[index], -1, contrast, beta);
        };
        benchmark_in_place_cell(
            options, csv, metadata, source.cols, source.rows, bank[0], reset, apply);
    }
}

void run_color_to_luma_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "color_to_luma") ||
        !selected(options.operations, "color_to_luma_rec601")) {
        return;
    }
    for (const auto& input : kPacked) {
        if (!selected(options.formats, input.name)) {
            continue;
        }
        const cv::Mat source = packed_source(input, rgb, luma);
        const int code = gray_conversion_code(input.layout);
        for (const auto& output_format : kLumaOutputs) {
            if (!selected(options.formats, output_format.name)) {
                continue;
            }
            cv::Mat output(source.rows, source.cols, CV_8UC1);
            CellMetadata metadata{"color_to_luma",
                                  "color_to_luma_rec601",
                                  input.name,
                                  output_format.name,
                                  "conversion_semantics_may_differ",
                                  "Eidos integer Rec601 and OpenCV coefficients may differ; checksum required"};
            auto apply = [&]() { cv::cvtColor(source, output, code); };
            benchmark_cell(options, csv, metadata, source.cols, source.rows, output, apply);
        }
    }
}

bool is_rgb_triplet(const FormatSpec& format) {
    return format.layout == FormatSpec::Layout::Rgb && format.channels == 3;
}

bool is_bgr_triplet(const FormatSpec& format) {
    return format.layout == FormatSpec::Layout::Bgr && format.channels == 3;
}

void unpack_logical_triplet(
    const cv::Mat& source,
    const FormatSpec& format,
    cv::Mat& logical) {
    switch (format.layout) {
        case FormatSpec::Layout::Rgb:
            source.copyTo(logical);
            return;
        case FormatSpec::Layout::Bgr:
            cv::cvtColor(source, logical, cv::COLOR_BGR2RGB);
            return;
        case FormatSpec::Layout::Rgba:
            cv::cvtColor(source, logical, cv::COLOR_RGBA2RGB);
            return;
        case FormatSpec::Layout::Bgra:
            cv::cvtColor(source, logical, cv::COLOR_BGRA2RGB);
            return;
        default:
            fail("packed color-space input is not a packed RGB layout");
    }
}

void pack_logical_triplet(
    const cv::Mat& logical,
    const FormatSpec& format,
    cv::Mat& output) {
    switch (format.layout) {
        case FormatSpec::Layout::Rgb:
            logical.copyTo(output);
            return;
        case FormatSpec::Layout::Bgr:
            cv::cvtColor(logical, output, cv::COLOR_RGB2BGR);
            return;
        case FormatSpec::Layout::Rgba:
            cv::cvtColor(logical, output, cv::COLOR_RGB2RGBA);
            return;
        case FormatSpec::Layout::Bgra:
            cv::cvtColor(logical, output, cv::COLOR_RGB2BGRA);
            return;
        default:
            fail("packed color-space output is not a packed RGB layout");
    }
}

int forward_colorspace_code(
    std::string_view operation,
    FormatSpec::Layout input_layout) {
    const bool rgb_order = input_layout == FormatSpec::Layout::Rgb ||
                           input_layout == FormatSpec::Layout::Rgba;
    const bool bgr_order = input_layout == FormatSpec::Layout::Bgr ||
                           input_layout == FormatSpec::Layout::Bgra;
    if (!rgb_order && !bgr_order) {
        fail("forward color-space input is not RGB/BGR packed data");
    }
    if (operation == "rgb_to_hsv") {
        return rgb_order ? cv::COLOR_RGB2HSV_FULL : cv::COLOR_BGR2HSV_FULL;
    }
    if (operation == "rgb_to_ycbcr") {
        return rgb_order ? cv::COLOR_RGB2YCrCb : cv::COLOR_BGR2YCrCb;
    }
    if (operation == "rgb_to_lab") {
        return rgb_order ? cv::COLOR_RGB2Lab : cv::COLOR_BGR2Lab;
    }
    fail("unknown forward color-space operation " + std::string(operation));
}

int inverse_colorspace_code(std::string_view operation, bool bgr_output) {
    if (operation == "hsv_to_rgb") {
        return bgr_output ? cv::COLOR_HSV2BGR_FULL : cv::COLOR_HSV2RGB_FULL;
    }
    if (operation == "ycbcr_to_rgb") {
        return bgr_output ? cv::COLOR_YCrCb2BGR : cv::COLOR_YCrCb2RGB;
    }
    if (operation == "lab_to_rgb") {
        return bgr_output ? cv::COLOR_Lab2BGR : cv::COLOR_Lab2RGB;
    }
    fail("unknown inverse color-space operation " + std::string(operation));
}

void swap_ycbcr_crcb(const cv::Mat& source, cv::Mat& destination) {
    const int from_to[] = {0, 0, 1, 2, 2, 1};
    cv::mixChannels(&source, 1, &destination, 1, from_to, 3);
}

CellMetadata colorspace_metadata(
    const char* operation,
    const FormatSpec& input,
    const FormatSpec& output) {
    const std::string_view name(operation);
    const char* note = "Packed color-space arithmetic and rounding may differ from OpenCV";
    if (name == "rgb_to_hsv" || name == "hsv_to_rgb") {
        note = "Eidos byte-domain HSV and OpenCV HSV_FULL arithmetic and rounding may differ; same-FourCC paths are Native and cross-FourCC paths are Converted";
    } else if (name == "rgb_to_ycbcr" || name == "ycbcr_to_rgb") {
        note = "Eidos logical Y,Cb,Cr is explicitly reconciled with OpenCV Y,Cr,Cb; coefficient and rounding rules may differ; same-FourCC paths are Native and cross-FourCC paths are Converted";
    } else if (name == "rgb_to_lab" || name == "lab_to_rgb") {
        note = "Eidos encoded CIE Lab D65 and OpenCV byte Lab arithmetic and rounding may differ; same-FourCC paths are Native and cross-FourCC paths are Converted";
    }
    return {"colorspace",
            operation,
            input.name,
            output.name,
            "algorithm_semantics_may_differ",
            note};
}

void run_forward_colorspace_cell(
    const Options& options,
    std::ostream& csv,
    const char* operation,
    const FormatSpec& input_format,
    const FormatSpec& output_format,
    const cv::Mat& source) {
    cv::Mat output(
        source.rows, source.cols, CV_MAKETYPE(CV_8U, output_format.channels));
    cv::Mat converted(source.rows, source.cols, CV_8UC3);
    cv::Mat ycbcr_logical(source.rows, source.cols, CV_8UC3);
    const bool ycbcr = std::string_view(operation) == "rgb_to_ycbcr";
    const bool direct_output = is_rgb_triplet(output_format) && !ycbcr;
    const int code = forward_colorspace_code(operation, input_format.layout);
    auto apply = [&]() {
        cv::Mat& primary = direct_output ? output : converted;
        cv::cvtColor(source, primary, code);
        if (!direct_output) {
            const cv::Mat* logical = &converted;
            if (ycbcr) {
                swap_ycbcr_crcb(converted, ycbcr_logical);
                logical = &ycbcr_logical;
            }
            pack_logical_triplet(*logical, output_format, output);
        }
    };
    benchmark_cell(
        options,
        csv,
        colorspace_metadata(operation, input_format, output_format),
        source.cols,
        source.rows,
        output,
        apply);
}

void run_inverse_colorspace_cell(
    const Options& options,
    std::ostream& csv,
    const char* operation,
    const FormatSpec& input_format,
    const FormatSpec& output_format,
    const cv::Mat& source) {
    cv::Mat output(
        source.rows, source.cols, CV_MAKETYPE(CV_8U, output_format.channels));
    cv::Mat logical_input(source.rows, source.cols, CV_8UC3);
    cv::Mat opencv_ycrcb(source.rows, source.cols, CV_8UC3);
    cv::Mat converted_rgb(source.rows, source.cols, CV_8UC3);
    const bool ycbcr = std::string_view(operation) == "ycbcr_to_rgb";
    const bool direct_input = is_rgb_triplet(input_format);
    const bool direct_rgb_output = is_rgb_triplet(output_format);
    const bool direct_bgr_output = is_bgr_triplet(output_format);
    auto apply = [&]() {
        const cv::Mat* logical = &source;
        if (!direct_input) {
            unpack_logical_triplet(source, input_format, logical_input);
            logical = &logical_input;
        }
        const cv::Mat* encoded = logical;
        if (ycbcr) {
            swap_ycbcr_crcb(*logical, opencv_ycrcb);
            encoded = &opencv_ycrcb;
        }
        if (direct_rgb_output || direct_bgr_output) {
            cv::cvtColor(
                *encoded,
                output,
                inverse_colorspace_code(operation, direct_bgr_output));
        } else {
            cv::cvtColor(
                *encoded,
                converted_rgb,
                inverse_colorspace_code(operation, false));
            pack_logical_triplet(converted_rgb, output_format, output);
        }
    };
    benchmark_cell(
        options,
        csv,
        colorspace_metadata(operation, input_format, output_format),
        source.cols,
        source.rows,
        output,
        apply);
}

void run_colorspace_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "colorspace")) {
        return;
    }
    for (const char* operation : kColorspaceOperations) {
        if (!selected(options.operations, operation)) {
            continue;
        }
        const bool forward = std::string_view(operation).find("rgb_to_") == 0;
        for (const auto& input_format : kPacked) {
            if (!selected(options.formats, input_format.name)) {
                continue;
            }
            const cv::Mat source = packed_source(input_format, rgb, luma);
            for (const auto& output_format : kPacked) {
                if (!selected(options.formats, output_format.name)) {
                    continue;
                }
                if (forward) {
                    run_forward_colorspace_cell(
                        options,
                        csv,
                        operation,
                        input_format,
                        output_format,
                        source);
                } else {
                    run_inverse_colorspace_cell(
                        options,
                        csv,
                        operation,
                        input_format,
                        output_format,
                        source);
                }
            }
        }
    }
}

CellMetadata pyramid_metadata(const FormatSpec& input) {
    const bool packed = input.layout == FormatSpec::Layout::Rgb ||
                        input.layout == FormatSpec::Layout::Bgr ||
                        input.layout == FormatSpec::Layout::Rgba ||
                        input.layout == FormatSpec::Layout::Bgra;
    return {"pyramid",
            kPyramidOperation,
            input.name,
            kR8.name,
            packed ? "conversion_semantics_may_differ" : "exact_candidate",
            packed
                ? "Timed packed-to-luma conversion plus exact level-zero construction and three repeated 2x area reductions; luma conversion rounding may differ from OpenCV"
                : "Timed level-zero luma construction plus three repeated 2x area reductions; checksum decides equivalence"};
}

void run_pyramid_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "pyramid") ||
        !selected(options.operations, kPyramidOperation) ||
        !selected(options.formats, kR8.name)) {
        return;
    }
    for (const auto& input_format : kLumaInputs) {
        if (!selected(options.formats, input_format.name)) {
            continue;
        }
        const cv::Mat source = packed_source(input_format, rgb, luma);
        std::vector<cv::Mat> levels;
        levels.reserve(kPyramidLevels);
        int width = source.cols;
        int height = source.rows;
        levels.emplace_back(height, width, CV_8UC1);
        for (std::size_t level = 1; level < kPyramidLevels; ++level) {
            width = std::max(width / 2, 1);
            height = std::max(height / 2, 1);
            levels.emplace_back(height, width, CV_8UC1);
        }
        const int conversion_code = gray_conversion_code(input_format.layout);
        auto apply = [&]() {
            if (conversion_code < 0) {
                source.copyTo(levels[0]);
            } else {
                cv::cvtColor(source, levels[0], conversion_code);
            }
            for (std::size_t level = 1; level < levels.size(); ++level) {
                cv::resize(
                    levels[level - 1],
                    levels[level],
                    levels[level].size(),
                    0.0,
                    0.0,
                    cv::INTER_AREA);
            }
        };
        benchmark_cell(
            options,
            csv,
            pyramid_metadata(input_format),
            source.cols,
            source.rows,
            levels.back(),
            apply);
    }
}

void run_sharpen_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& luma) {
    if (!selected(options.categories, "sharpen")) {
        return;
    }
    for (const auto& format : kLumaOutputs) {
        if (!selected(options.formats, format.name)) {
            continue;
        }
        for (const char* operation : {kUnsharpOperation, kHighBoostOperation}) {
            if (!selected(options.operations, operation)) {
                continue;
            }
            std::vector<cv::Mat> bank = make_reset_bank(luma);
            std::vector<cv::Mat> blurred;
            blurred.reserve(kInPlaceResetBankCapacity);
            for (std::size_t index = 0; index < kInPlaceResetBankCapacity; ++index) {
                blurred.emplace_back(luma.rows, luma.cols, CV_8UC1);
            }
            const CellMetadata metadata{
                "sharpen",
                operation,
                format.name,
                format.name,
                "algorithm_semantics_may_differ",
                "Equivalent 3x3 binomial Gaussian plus weighted sharpening pipeline; intermediate and blend tie rounding may differ from OpenCV"};
            const double source_weight =
                std::string_view(operation) == kUnsharpOperation ? 1.75 : 1.5;
            const double blur_weight = 1.0 - source_weight;
            auto reset = [&](std::size_t count) { reset_bank(luma, bank, count); };
            auto apply = [&](std::size_t index) {
                cv::GaussianBlur(
                    bank[index],
                    blurred[index],
                    cv::Size(3, 3),
                    0.0,
                    0.0,
                    cv::BORDER_REPLICATE);
                cv::addWeighted(
                    bank[index],
                    source_weight,
                    blurred[index],
                    blur_weight,
                    0.0,
                    bank[index]);
            };
            benchmark_in_place_cell(
                options,
                csv,
                metadata,
                luma.cols,
                luma.rows,
                bank[0],
                reset,
                apply);
        }
    }
}

void run_geometry_cell(
    const Options& options,
    std::ostream& csv,
    const char* operation,
    const FormatSpec& format,
    const cv::Mat& source,
    const cv::Mat& dense_map_x,
    const cv::Mat& dense_map_y) {
    const std::string_view name(operation);
    const bool half = name == "resize_nearest_half" || name == "resize_area_half_2x2" ||
                      name == "resize_linear_half" || name == "center_crop_half";
    const bool quarter = name == "resize_nearest_quarter" ||
                         name == "resize_area_quarter_4x4";
    const bool doubled = name == "resize_nearest_double" || name == "resize_linear_double";
    const bool quarter_turn = name == "rotate_90" || name == "rotate_270";
    const int output_width = half      ? source.cols / 2
                             : quarter ? source.cols / 4
                             : doubled ? source.cols * 2
                             : quarter_turn ? source.rows
                                            : source.cols;
    const int output_height = half      ? source.rows / 2
                              : quarter ? source.rows / 4
                              : doubled ? source.rows * 2
                              : quarter_turn ? source.cols
                                             : source.rows;
    cv::Mat output(output_height, output_width, source.type());
    const int crop_x = (source.cols - output_width) / 2;
    const int crop_y = (source.rows - output_height) / 2;
    const cv::Mat affine =
        (cv::Mat_<double>(2, 3) << 1.0, 0.0, kTranslateX, 0.0, 1.0, kTranslateY);
    const cv::Mat affine_shear =
        (cv::Mat_<float>(2, 3) << 1.0F, 0.03125F, 7.25F,
         -0.015625F, 1.0F, -4.75F);
    const cv::Mat perspective_keystone =
        (cv::Mat_<float>(3, 3) << 1.0F, 0.03125F, 7.25F,
         -0.015625F, 1.0F, -4.75F,
         0.0001220703125F, -0.00006103515625F, 1.0F);
    CellMetadata metadata{"geometry",
                          operation,
                          format.name,
                          format.name,
                          "exact_candidate",
                          "checksum decides equivalence"};
    if (name == "resize_area_quarter_4x4") {
        metadata.semantic_status = "algorithm_semantics_may_differ";
        metadata.semantic_note =
            "Eidos and OpenCV integer area accumulation and rounding may differ";
    } else if (name == "warp_affine_shear_nearest_replicate" ||
               name == "warp_affine_shear_linear_replicate") {
        metadata.semantic_status = "algorithm_semantics_may_differ";
        metadata.semantic_note =
            "Affine coordinate evaluation, quantization, and interpolation may differ from OpenCV";
    } else if (name == "warp_perspective_keystone_nearest_replicate" ||
               name == "warp_perspective_keystone_linear_replicate") {
        metadata.semantic_status = "algorithm_semantics_may_differ";
        metadata.semantic_note =
            "Perspective division, coordinate quantization, and interpolation may differ from OpenCV";
    } else if (name == "remap_checker_offset_linear_replicate") {
        metadata.semantic_status = "algorithm_semantics_may_differ";
        metadata.semantic_note =
            "Linear interpolation weighting and rounding may differ from OpenCV";
    } else if (name == "warp_affine_shear_linear_fixed_replicate" ||
               name == "warp_perspective_keystone_linear_fixed_replicate" ||
               name == "remap_checker_offset_linear_fixed_replicate") {
        metadata.semantic_status = "algorithm_semantics_may_differ";
        metadata.semantic_note =
            "Eidos fixed-point bilinear (1/32-pixel coordinates, 15-bit weights); OpenCV 5 interpolates INTER_LINEAR in float";
    }
    auto apply = [&]() {
        const std::string_view name(operation);
        if (name == "resize_nearest_half") {
            cv::resize(source, output, output.size(), 0.0, 0.0, cv::INTER_NEAREST);
        } else if (name == "resize_area_half_2x2") {
            cv::resize(source, output, output.size(), 0.0, 0.0, cv::INTER_AREA);
        } else if (name == "resize_linear_half") {
            cv::resize(source, output, output.size(), 0.0, 0.0, cv::INTER_LINEAR);
        } else if (name == "resize_nearest_quarter") {
            cv::resize(source, output, output.size(), 0.0, 0.0, cv::INTER_NEAREST);
        } else if (name == "resize_area_quarter_4x4") {
            cv::resize(source, output, output.size(), 0.0, 0.0, cv::INTER_AREA);
        } else if (name == "resize_nearest_double") {
            cv::resize(source, output, output.size(), 0.0, 0.0, cv::INTER_NEAREST);
        } else if (name == "resize_linear_double") {
            cv::resize(source, output, output.size(), 0.0, 0.0, cv::INTER_LINEAR);
        } else if (name == "flip_horizontal") {
            cv::flip(source, output, 1);
        } else if (name == "flip_vertical") {
            cv::flip(source, output, 0);
        } else if (name == "flip_both") {
            cv::flip(source, output, -1);
        } else if (name == "rotate_90") {
            cv::rotate(source, output, cv::ROTATE_90_CLOCKWISE);
        } else if (name == "rotate_180") {
            cv::rotate(source, output, cv::ROTATE_180);
        } else if (name == "rotate_270") {
            cv::rotate(source, output, cv::ROTATE_90_COUNTERCLOCKWISE);
        } else if (name == "center_crop_half") {
            source(cv::Rect(crop_x, crop_y, output_width, output_height)).copyTo(output);
        } else if (name == "warp_affine_translate_nearest_replicate") {
            cv::warpAffine(source, output, affine, output.size(),
                           cv::INTER_NEAREST | cv::WARP_INVERSE_MAP, cv::BORDER_REPLICATE);
        } else if (name == "warp_affine_translate_linear_replicate") {
            cv::warpAffine(source, output, affine, output.size(),
                           cv::INTER_LINEAR | cv::WARP_INVERSE_MAP, cv::BORDER_REPLICATE);
        } else if (name == "warp_affine_shear_nearest_replicate") {
            cv::warpAffine(source, output, affine_shear, output.size(),
                           cv::INTER_NEAREST | cv::WARP_INVERSE_MAP, cv::BORDER_REPLICATE);
        } else if (name == "warp_affine_shear_linear_replicate" ||
                   name == "warp_affine_shear_linear_fixed_replicate") {
            cv::warpAffine(source, output, affine_shear, output.size(),
                           cv::INTER_LINEAR | cv::WARP_INVERSE_MAP, cv::BORDER_REPLICATE);
        } else if (name == "warp_perspective_keystone_nearest_replicate") {
            cv::warpPerspective(source, output, perspective_keystone, output.size(),
                                cv::INTER_NEAREST | cv::WARP_INVERSE_MAP,
                                cv::BORDER_REPLICATE);
        } else if (name == "warp_perspective_keystone_linear_replicate" ||
                   name == "warp_perspective_keystone_linear_fixed_replicate") {
            cv::warpPerspective(source, output, perspective_keystone, output.size(),
                                cv::INTER_LINEAR | cv::WARP_INVERSE_MAP,
                                cv::BORDER_REPLICATE);
        } else if (name == "remap_checker_offset_nearest_replicate") {
            cv::remap(source, output, dense_map_x, dense_map_y,
                      cv::INTER_NEAREST, cv::BORDER_REPLICATE);
        } else if (name == "remap_checker_offset_linear_replicate" ||
                   name == "remap_checker_offset_linear_fixed_replicate") {
            cv::remap(source, output, dense_map_x, dense_map_y,
                      cv::INTER_LINEAR, cv::BORDER_REPLICATE);
        } else {
            fail("unknown geometry operation " + std::string(name));
        }
    };
    benchmark_cell(options, csv, metadata, source.cols, source.rows, output, apply);
}

void build_dense_checker_remap(int width, int height, cv::Mat& map_x, cv::Mat& map_y) {
    map_x.create(height, width, CV_32FC1);
    map_y.create(height, width, CV_32FC1);
    for (int y = 0; y < height; ++y) {
        float* x_row = map_x.ptr<float>(y);
        float* y_row = map_y.ptr<float>(y);
        for (int x = 0; x < width; ++x) {
            const float dx = (((x >> 5) ^ (y >> 5)) & 1) == 0 ? -0.75F : 0.75F;
            const float dy = (((x >> 4) + (y >> 4)) & 1) == 0 ? -0.25F : 0.25F;
            x_row[x] = static_cast<float>(x) + dx;
            y_row[x] = static_cast<float>(y) + dy;
        }
    }
}

void run_geometry_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "geometry")) {
        return;
    }
    bool wants_dense_remap = false;
    for (const char* operation : kGeometryOperations) {
        if (std::string_view(operation).find("remap_checker_offset_") == 0 &&
            selected(options.operations, operation)) {
            wants_dense_remap = true;
        }
    }
    cv::Mat dense_map_x;
    cv::Mat dense_map_y;
    if (wants_dense_remap) {
        build_dense_checker_remap(luma.cols, luma.rows, dense_map_x, dense_map_y);
    }
    for (const auto& format : kDirectFormats) {
        if (!selected(options.formats, format.name)) {
            continue;
        }
        const cv::Mat source = packed_source(format, rgb, luma);
        for (const char* operation : kGeometryOperations) {
            if (selected(options.operations, operation)) {
                run_geometry_cell(
                    options, csv, operation, format, source, dense_map_x, dense_map_y);
            }
        }
    }
}

int morphology_code(std::string_view operation) {
    if (operation.find("morphology_erode_binary_") == 0) {
        return cv::MORPH_ERODE;
    }
    if (operation.find("morphology_dilate_binary_") == 0) {
        return cv::MORPH_DILATE;
    }
    if (operation.find("morphology_open_binary_") == 0) {
        return cv::MORPH_OPEN;
    }
    if (operation.find("morphology_close_binary_") == 0) {
        return cv::MORPH_CLOSE;
    }
    if (operation.find("morphology_gradient_binary_") == 0) {
        return cv::MORPH_GRADIENT;
    }
    if (operation.find("morphology_tophat_binary_") == 0) return cv::MORPH_TOPHAT;
    if (operation.find("morphology_blackhat_binary_") == 0) return cv::MORPH_BLACKHAT;
    fail("unknown morphology operation " + std::string(operation));
}

void run_morphology_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& luma) {
    if (!selected(options.categories, "morphology")) {
        return;
    }
    cv::Mat binary(luma.rows, luma.cols, CV_8UC1);
    cv::threshold(luma, binary, 127.0, 255.0, cv::THRESH_BINARY);
    const cv::Mat kernel3 = cv::getStructuringElement(cv::MORPH_RECT, cv::Size(3, 3));
    const cv::Mat kernel5 = cv::getStructuringElement(cv::MORPH_RECT, cv::Size(5, 5));
    for (const auto& input : kLumaOutputs) {
        if (!selected(options.formats, input.name)) {
            continue;
        }
        for (const auto& output_format : kLumaOutputs) {
            if (!selected(options.formats, output_format.name)) {
                continue;
            }
            for (const char* operation : kMorphologyOperations) {
                if (!selected(options.operations, operation)) {
                    continue;
                }
                cv::Mat output(binary.rows, binary.cols, CV_8UC1);
                CellMetadata metadata{"morphology",
                                      operation,
                                      input.name,
                                      output_format.name,
                                      "exact_candidate",
                                      "checksum decides equivalence"};
                const int code = morphology_code(operation);
                const cv::Mat& kernel =
                    std::string_view(operation).find("_5x5") == std::string_view::npos
                        ? kernel3
                        : kernel5;
                auto apply = [&]() {
                    if (code == cv::MORPH_ERODE) {
                        cv::erode(binary, output, kernel, cv::Point(-1, -1), 1,
                                  cv::BORDER_CONSTANT, cv::Scalar(0));
                    } else if (code == cv::MORPH_DILATE) {
                        cv::dilate(binary, output, kernel, cv::Point(-1, -1), 1,
                                   cv::BORDER_CONSTANT, cv::Scalar(0));
                    } else {
                        cv::morphologyEx(binary, output, code, kernel, cv::Point(-1, -1), 1,
                                         cv::BORDER_CONSTANT, cv::Scalar(0));
                    }
                };
                benchmark_cell(options, csv, metadata, binary.cols, binary.rows, output, apply);
            }
        }
    }
}

void apply_mask_combine(
    std::string_view operation,
    const cv::Mat& lhs,
    const cv::Mat& rhs,
    cv::Mat& output) {
    if (operation == "mask_and_shifted") {
        cv::bitwise_and(lhs, rhs, output);
    } else if (operation == "mask_or_shifted") {
        cv::bitwise_or(lhs, rhs, output);
    } else if (operation == "mask_xor_shifted") {
        cv::bitwise_xor(lhs, rhs, output);
    } else if (operation == "mask_subtract_shifted") {
        cv::subtract(lhs, rhs, output);
    } else {
        fail("unknown mask operation " + std::string(operation));
    }
}

void run_mask_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& luma,
    const cv::Mat& shifted_luma) {
    if (!selected(options.categories, "mask")) {
        return;
    }
    cv::Mat lhs(luma.rows, luma.cols, CV_8UC1);
    cv::Mat rhs(luma.rows, luma.cols, CV_8UC1);
    cv::threshold(luma, lhs, 127.0, 255.0, cv::THRESH_BINARY);
    cv::threshold(shifted_luma, rhs, 127.0, 255.0, cv::THRESH_BINARY);
    const cv::Mat grayscale_kernel =
        cv::getStructuringElement(cv::MORPH_RECT, cv::Size(3, 3));

    for (const auto& input : kLumaOutputs) {
        if (!selected(options.formats, input.name)) {
            continue;
        }
        if (selected(options.operations, "mask_invert")) {
            std::vector<cv::Mat> bank = make_reset_bank(lhs);
            CellMetadata metadata{"mask",
                                  "mask_invert",
                                  input.name,
                                  input.name,
                                  "exact_candidate",
                                  "checksum decides equivalence"};
            auto reset = [&](std::size_t count) { reset_bank(lhs, bank, count); };
            auto apply = [&](std::size_t index) {
                cv::bitwise_not(bank[index], bank[index]);
            };
            benchmark_in_place_cell(
                options, csv, metadata, lhs.cols, lhs.rows, bank[0], reset, apply);
        }

        for (const auto& output_format : kLumaOutputs) {
            if (!selected(options.formats, output_format.name)) {
                continue;
            }
            for (const char* operation : kGrayscaleMorphologyOperations) {
                if (!selected(options.operations, operation)) continue;
                cv::Mat output(luma.rows, luma.cols, CV_8UC1);
                CellMetadata metadata{"mask",
                                      operation,
                                      input.name,
                                      output_format.name,
                                      "exact_candidate",
                                      "checksum decides equivalence"};
                auto apply = [&]() {
                    const std::string_view name(operation);
                    if (name == "grayscale_morphology_erode_3x3") {
                        cv::erode(luma, output, grayscale_kernel, cv::Point(-1, -1), 1,
                                  cv::BORDER_CONSTANT, cv::Scalar(0));
                    } else if (name == "grayscale_morphology_dilate_3x3") {
                        cv::dilate(luma, output, grayscale_kernel, cv::Point(-1, -1), 1,
                                   cv::BORDER_CONSTANT, cv::Scalar(0));
                    } else {
                        cv::morphologyEx(luma, output, cv::MORPH_GRADIENT,
                                         grayscale_kernel, cv::Point(-1, -1), 1,
                                         cv::BORDER_CONSTANT, cv::Scalar(0));
                    }
                };
                benchmark_cell(options, csv, metadata, luma.cols, luma.rows, output, apply);
            }
            for (const char* operation : kMaskCombineOperations) {
                if (!selected(options.operations, operation)) {
                    continue;
                }
                cv::Mat output(lhs.rows, lhs.cols, CV_8UC1);
                CellMetadata metadata{"mask",
                                      operation,
                                      input.name,
                                      output_format.name,
                                      "exact_candidate",
                                      "checksum decides equivalence"};
                auto apply = [&]() { apply_mask_combine(operation, lhs, rhs, output); };
                benchmark_cell(options, csv, metadata, lhs.cols, lhs.rows, output, apply);
            }
        }
    }
}

void run_motion_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma,
    const cv::Mat& shifted_rgb,
    const cv::Mat& shifted_luma,
    const cv::Mat& motion_mask) {
    if (!selected(options.categories, "motion")) return;
    const cv::Mat hysteresis_kernel =
        cv::getStructuringElement(cv::MORPH_RECT, cv::Size(3, 3));
    for (const auto& input : kLumaInputs) {
        if (!selected(options.formats, input.name)) continue;
        const cv::Mat prev = packed_source(input, rgb, luma);
        const cv::Mat current = packed_source(input, shifted_rgb, shifted_luma);
        cv::Mat prev_luma(prev.rows, prev.cols, CV_8UC1);
        cv::Mat current_luma(current.rows, current.cols, CV_8UC1);
        cv::Mat difference(prev.rows, prev.cols, CV_8UC1);
        cv::Mat low(prev.rows, prev.cols, CV_8UC1);
        cv::Mat strong(prev.rows, prev.cols, CV_8UC1);
        cv::Mat dilated(prev.rows, prev.cols, CV_8UC1);
        const int conversion_code = gray_conversion_code(input.layout);
        const cv::Mat* active_prev = conversion_code < 0 ? &prev : &prev_luma;
        const cv::Mat* active_current = conversion_code < 0 ? &current : &current_luma;
        for (const auto& output_format : kLumaOutputs) {
            if (!selected(options.formats, output_format.name)) continue;
            for (const char* operation : {
                     kMotionOperation,
                     kFrameDifferenceOperation,
                     kThresholdDifferenceOperation,
                 }) {
                if (!selected(options.operations, operation)) continue;
                cv::Mat output(prev.rows, prev.cols, CV_8UC1);
                CellMetadata metadata = luma_metadata(operation, input, output_format);
                metadata.category = "motion";
                auto apply = [&]() {
                    if (conversion_code >= 0) {
                        cv::cvtColor(prev, prev_luma, conversion_code);
                        cv::cvtColor(current, current_luma, conversion_code);
                    }
                    const std::string_view name(operation);
                    if (name == kMotionOperation) {
                        cv::absdiff(*active_prev, *active_current, output);
                        return;
                    }
                    cv::absdiff(*active_prev, *active_current, difference);
                    if (name == kFrameDifferenceOperation) {
                        cv::compare(difference, cv::Scalar(16), output, cv::CMP_GT);
                    } else {
                        cv::compare(difference, cv::Scalar(16), low, cv::CMP_GE);
                        cv::compare(difference, cv::Scalar(32), strong, cv::CMP_GE);
                        cv::dilate(strong, dilated, hysteresis_kernel, cv::Point(-1, -1), 1,
                                   cv::BORDER_CONSTANT, cv::Scalar(0));
                        cv::bitwise_and(low, dilated, output);
                    }
                };
                benchmark_cell(options, csv, metadata, prev.cols, prev.rows, output, apply);
            }

            if (selected(options.operations, kRunningAverageBackgroundOperation)) {
                std::vector<cv::Mat> outputs;
                std::vector<cv::Mat> means;
                outputs.reserve(kInPlaceResetBankCapacity);
                means.reserve(kInPlaceResetBankCapacity);
                for (std::size_t index = 0; index < kInPlaceResetBankCapacity; ++index) {
                    outputs.emplace_back(prev.rows, prev.cols, CV_8UC1);
                    means.emplace_back(prev.rows, prev.cols, CV_32FC1);
                }
                cv::Mat initial(prev.rows, prev.cols, CV_32FC1);
                cv::Mat current_float(prev.rows, prev.cols, CV_32FC1);
                cv::Mat absolute_difference(prev.rows, prev.cols, CV_32FC1);
                CellMetadata metadata =
                    luma_metadata(kRunningAverageBackgroundOperation, input, output_format);
                metadata.category = "motion";
                auto reset = [&](std::size_t count) {
                    if (conversion_code >= 0) {
                        cv::cvtColor(prev, prev_luma, conversion_code);
                    }
                    active_prev->convertTo(initial, CV_32F);
                    for (std::size_t index = 0; index < count; ++index) {
                        initial.copyTo(means[index]);
                        outputs[index].setTo(cv::Scalar(0));
                    }
                };
                auto apply = [&](std::size_t index) {
                    if (conversion_code >= 0) {
                        cv::cvtColor(current, current_luma, conversion_code);
                    }
                    active_current->convertTo(current_float, CV_32F);
                    cv::absdiff(current_float, means[index], absolute_difference);
                    cv::compare(
                        absolute_difference, cv::Scalar(16.0), outputs[index], cv::CMP_GT);
                    cv::accumulateWeighted(current_float, means[index], 0.05);
                };
                benchmark_in_place_cell(
                    options, csv, metadata, prev.cols, prev.rows, outputs[0], reset, apply);
            }

            if (selected(options.operations, kRunningVarianceBackgroundOperation)) {
                std::vector<cv::Mat> outputs;
                std::vector<cv::Mat> means;
                std::vector<cv::Mat> variances;
                outputs.reserve(kInPlaceResetBankCapacity);
                means.reserve(kInPlaceResetBankCapacity);
                variances.reserve(kInPlaceResetBankCapacity);
                for (std::size_t index = 0; index < kInPlaceResetBankCapacity; ++index) {
                    outputs.emplace_back(prev.rows, prev.cols, CV_8UC1);
                    means.emplace_back(prev.rows, prev.cols, CV_32FC1);
                    variances.emplace_back(prev.rows, prev.cols, CV_32FC1);
                }
                cv::Mat initial(prev.rows, prev.cols, CV_32FC1);
                cv::Mat current_float(prev.rows, prev.cols, CV_32FC1);
                cv::Mat difference_float(prev.rows, prev.cols, CV_32FC1);
                cv::Mat absolute_difference(prev.rows, prev.cols, CV_32FC1);
                cv::Mat sigma_gate(prev.rows, prev.cols, CV_32FC1);
                cv::Mat gate(prev.rows, prev.cols, CV_32FC1);
                cv::Mat updated_difference(prev.rows, prev.cols, CV_32FC1);
                cv::Mat squared_difference(prev.rows, prev.cols, CV_32FC1);
                CellMetadata metadata =
                    luma_metadata(kRunningVarianceBackgroundOperation, input, output_format);
                metadata.category = "motion";
                auto reset = [&](std::size_t count) {
                    if (conversion_code >= 0) {
                        cv::cvtColor(prev, prev_luma, conversion_code);
                    }
                    active_prev->convertTo(initial, CV_32F);
                    for (std::size_t index = 0; index < count; ++index) {
                        initial.copyTo(means[index]);
                        variances[index].setTo(cv::Scalar(16.0));
                        outputs[index].setTo(cv::Scalar(0));
                    }
                };
                auto apply = [&](std::size_t index) {
                    if (conversion_code >= 0) {
                        cv::cvtColor(current, current_luma, conversion_code);
                    }
                    active_current->convertTo(current_float, CV_32F);
                    cv::subtract(current_float, means[index], difference_float);
                    cv::absdiff(difference_float, cv::Scalar(0.0), absolute_difference);
                    cv::sqrt(variances[index], sigma_gate);
                    sigma_gate *= 3.0;
                    cv::max(sigma_gate, 16.0, gate);
                    cv::compare(absolute_difference, gate, outputs[index], cv::CMP_GT);
                    cv::addWeighted(
                        means[index], 0.95, current_float, 0.05, 0.0, means[index]);
                    cv::subtract(current_float, means[index], updated_difference);
                    cv::multiply(updated_difference, updated_difference, squared_difference);
                    cv::addWeighted(
                        variances[index], 0.95, squared_difference, 0.05, 0.0,
                        variances[index]);
                    cv::max(variances[index], 0.0, variances[index]);
                };
                benchmark_in_place_cell(
                    options, csv, metadata, prev.cols, prev.rows, outputs[0], reset, apply);
            }
        }
    }

    if (selected(options.operations, kMotionTrailOperation)) {
        for (const auto& mask_format : kLumaOutputs) {
            if (!selected(options.formats, mask_format.name)) continue;
            for (const auto& heat_format : kLumaOutputs) {
                if (!selected(options.formats, heat_format.name)) continue;
                const cv::Mat source = luma.clone();
                std::vector<cv::Mat> bank = make_reset_bank(source);
                std::vector<cv::Mat> increased;
                std::vector<cv::Mat> decreased;
                for (std::size_t index = 0; index < kInPlaceResetBankCapacity; ++index) {
                    increased.emplace_back(source.rows, source.cols, CV_8UC1);
                    decreased.emplace_back(source.rows, source.cols, CV_8UC1);
                }
                CellMetadata metadata{"motion",
                                      kMotionTrailOperation,
                                      mask_format.name,
                                      heat_format.name,
                                      "exact_candidate",
                                      "checksum decides equivalence"};
                auto reset = [&](std::size_t count) { reset_bank(source, bank, count); };
                auto apply = [&](std::size_t index) {
                    cv::add(bank[index], cv::Scalar(32), increased[index]);
                    cv::subtract(bank[index], cv::Scalar(4), decreased[index]);
                    decreased[index].copyTo(bank[index]);
                    increased[index].copyTo(bank[index], motion_mask);
                };
                benchmark_in_place_cell(
                    options, csv, metadata, source.cols, source.rows, bank[0], reset, apply);
            }
        }
    }

    if (selected(options.operations, kHeatMapFadeOperation)) {
        for (const auto& format : kLumaOutputs) {
            if (!selected(options.formats, format.name)) continue;
            const cv::Mat source = luma.clone();
            std::vector<cv::Mat> bank = make_reset_bank(source);
            CellMetadata metadata{"motion",
                                  kHeatMapFadeOperation,
                                  format.name,
                                  format.name,
                                  "exact_candidate",
                                  "checksum decides equivalence"};
            auto reset = [&](std::size_t count) { reset_bank(source, bank, count); };
            auto apply = [&](std::size_t index) {
                cv::subtract(bank[index], cv::Scalar(8), bank[index]);
            };
            benchmark_in_place_cell(
                options, csv, metadata, source.cols, source.rows, bank[0], reset, apply);
        }
    }

    for (const auto& format : kPacked) {
        if (!selected(options.formats, format.name)) continue;
        const cv::Mat source = packed_source(format, rgb, luma);
        const bool red_first = format.layout == FormatSpec::Layout::Rgb ||
                               format.layout == FormatSpec::Layout::Rgba;
        const cv::Scalar red = red_first ? cv::Scalar(255, 0, 0, 0)
                                         : cv::Scalar(0, 0, 255, 0);
        cv::Mat replace_overlay(source.size(), source.type(), red);
        cv::Mat additive_overlay(source.size(), source.type(), red);
        if (format.channels == 4) {
            const int from_to[] = {3, 3};
            cv::mixChannels(&source, 1, &replace_overlay, 1, from_to, 1);
        }
        for (const char* operation : kMotionHighlightOperations) {
            if (!selected(options.operations, operation)) continue;
            std::vector<cv::Mat> bank = make_reset_bank(source);
            std::vector<cv::Mat> blended;
            for (std::size_t index = 0; index < kInPlaceResetBankCapacity; ++index) {
                blended.emplace_back(source.rows, source.cols, source.type());
            }
            const bool source_over =
                std::string_view(operation) == "motion_highlight_source_over_red";
            CellMetadata metadata{
                "motion",
                operation,
                format.name,
                format.name,
                source_over ? "algorithm_semantics_may_differ" : "exact_candidate",
                source_over
                    ? "Eidos uses floor((source+red)/2) while OpenCV addWeighted uses its own tie rounding; alpha is preserved"
                    : "checksum decides equivalence"};
            auto reset = [&](std::size_t count) { reset_bank(source, bank, count); };
            auto apply = [&](std::size_t index) {
                const std::string_view name(operation);
                if (name == "motion_highlight_replace_red") {
                    replace_overlay.copyTo(bank[index], motion_mask);
                } else if (name == "motion_highlight_source_over_red") {
                    cv::addWeighted(
                        bank[index], 0.5, replace_overlay, 0.5, 0.0, blended[index]);
                    blended[index].copyTo(bank[index], motion_mask);
                } else {
                    cv::add(bank[index], additive_overlay, blended[index]);
                    blended[index].copyTo(bank[index], motion_mask);
                }
            };
            benchmark_in_place_cell(
                options, csv, metadata, source.cols, source.rows, bank[0], reset, apply);
            if (format.channels == 4) {
                std::vector<cv::Mat> source_channels;
                std::vector<cv::Mat> output_channels;
                cv::split(source, source_channels);
                cv::split(bank[0], output_channels);
                cv::Mat alpha_difference;
                cv::compare(source_channels[3], output_channels[3], alpha_difference, cv::CMP_NE);
                if (cv::countNonZero(alpha_difference) != 0) {
                    fail("OpenCV motion highlighter reference modified packed alpha");
                }
            }
        }
    }
}

bool same_layout(FormatSpec::Layout lhs, FormatSpec::Layout rhs) {
    return lhs == rhs;
}

int color_conversion_code(FormatSpec::Layout src, FormatSpec::Layout dst) {
    using Layout = FormatSpec::Layout;
    if (src == Layout::Rgb && dst == Layout::Bgr) return cv::COLOR_RGB2BGR;
    if (src == Layout::Rgb && dst == Layout::Rgba) return cv::COLOR_RGB2RGBA;
    if (src == Layout::Rgb && dst == Layout::Bgra) return cv::COLOR_RGB2BGRA;
    if (src == Layout::Bgr && dst == Layout::Rgb) return cv::COLOR_BGR2RGB;
    if (src == Layout::Bgr && dst == Layout::Rgba) return cv::COLOR_BGR2RGBA;
    if (src == Layout::Bgr && dst == Layout::Bgra) return cv::COLOR_BGR2BGRA;
    if (src == Layout::Rgba && dst == Layout::Rgb) return cv::COLOR_RGBA2RGB;
    if (src == Layout::Rgba && dst == Layout::Bgr) return cv::COLOR_RGBA2BGR;
    if (src == Layout::Rgba && dst == Layout::Bgra) return cv::COLOR_RGBA2BGRA;
    if (src == Layout::Bgra && dst == Layout::Rgb) return cv::COLOR_BGRA2RGB;
    if (src == Layout::Bgra && dst == Layout::Bgr) return cv::COLOR_BGRA2BGR;
    if (src == Layout::Bgra && dst == Layout::Rgba) return cv::COLOR_BGRA2RGBA;
    fail("unsupported packed channel conversion");
}

FormatSpec::Layout swapped_red_blue(FormatSpec::Layout layout) {
    using Layout = FormatSpec::Layout;
    switch (layout) {
        case Layout::Rgb: return Layout::Bgr;
        case Layout::Bgr: return Layout::Rgb;
        case Layout::Rgba: return Layout::Bgra;
        case Layout::Bgra: return Layout::Rgba;
        default: fail("red/blue swap requires a packed color layout");
    }
}

// Eidos swaps bytes zero and two of every packed pixel in place; the matching
// OpenCV call converts each layout to its red/blue-swapped twin in place.
void run_in_place_channel_swap_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "channel_swap_in_place") ||
        !selected(options.operations, "in_place_channel_swap")) {
        return;
    }
    for (const auto& format : kPacked) {
        if (!selected(options.formats, format.name)) {
            continue;
        }
        const cv::Mat source = packed_source(format, rgb, luma);
        std::vector<cv::Mat> bank = make_reset_bank(source);
        const int code = color_conversion_code(format.layout, swapped_red_blue(format.layout));
        const CellMetadata metadata{"channel_swap_in_place",
                                    "in_place_channel_swap",
                                    format.name,
                                    format.name,
                                    "exact_candidate",
                                    "checksum decides equivalence"};
        auto reset = [&](std::size_t count) { reset_bank(source, bank, count); };
        auto apply = [&](std::size_t index) { cv::cvtColor(bank[index], bank[index], code); };
        benchmark_in_place_cell(
            options, csv, metadata, source.cols, source.rows, bank[0], reset, apply);
    }
}

// Luma-range color mask: packed color to luma, then an inclusive 64..=192
// range test producing a 0/255 mask.
void run_color_mask_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "color_mask") ||
        !selected(options.operations, "threshold_color_luma64_192")) {
        return;
    }
    for (const auto& input : kPacked) {
        if (!selected(options.formats, input.name)) {
            continue;
        }
        const cv::Mat source = packed_source(input, rgb, luma);
        const int code = gray_conversion_code(input.layout);
        for (const auto& output_format : kLumaOutputs) {
            if (!selected(options.formats, output_format.name)) {
                continue;
            }
            cv::Mat gray(source.rows, source.cols, CV_8UC1);
            cv::Mat output(source.rows, source.cols, CV_8UC1);
            CellMetadata metadata{"color_mask",
                                  "threshold_color_luma64_192",
                                  input.name,
                                  output_format.name,
                                  "conversion_semantics_may_differ",
                                  "Eidos integer Rec601 and OpenCV coefficients may differ; checksum required"};
            auto apply = [&]() {
                cv::cvtColor(source, gray, code);
                cv::inRange(gray, cv::Scalar(64), cv::Scalar(192), output);
            };
            benchmark_cell(options, csv, metadata, source.cols, source.rows, output, apply);
        }
    }
}

// Binary-mask topology cells over the thresholded Myra mask. Each OpenCV
// recipe reproduces the Eidos semantics exactly:
// - Eidos treats pixels outside the image as background for hit-or-miss and
//   as neither side for flood/clear/fill, so the recipes pad explicitly.
// - Distance transforms use OpenCV's 8-bit L1 path, or float output saturated
//   by convertTo for chessboard and precise L2.
void run_mask_topology_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& luma) {
    if (!selected(options.categories, "mask_topology")) {
        return;
    }
    cv::Mat binary(luma.rows, luma.cols, CV_8UC1);
    cv::threshold(luma, binary, 127.0, 255.0, cv::THRESH_BINARY);
    const int width = binary.cols;
    const int height = binary.rows;
    const cv::Rect inner(1, 1, width, height);
    const cv::Mat hit_or_miss_kernel = (cv::Mat_<int>(3, 3) << 0, 1, 0, -1, 1, -1, 0, 1, 0);
    const cv::Point seed(width / 2, height / 2);
    const bool seed_on = binary.at<std::uint8_t>(seed) != 0;
    const cv::Scalar seed_lo(seed_on ? 254 : 0);
    const cv::Scalar seed_up(0);
    const char* operations[] = {
        "mask_copy",
        "distance_transform_l1",
        "distance_transform_cityblock",
        "distance_transform_chessboard",
        "distance_transform_l2",
        "hit_or_miss_vertical_line3x3",
        "flood_fill_seeded_center",
        "clear_border",
        "fill_holes",
    };
    for (const auto& format : kLumaOutputs) {
        if (!selected(options.formats, format.name)) {
            continue;
        }
        for (const char* operation : operations) {
            if (!selected(options.operations, operation)) {
                continue;
            }
            const std::string_view op(operation);
            const CellMetadata metadata{"mask_topology",
                                        operation,
                                        format.name,
                                        format.name,
                                        "exact_candidate",
                                        "checksum decides equivalence"};
            cv::Mat padded(height + 2, width + 2, CV_8UC1);
            if (op == "clear_border" || op == "fill_holes") {
                std::vector<cv::Mat> bank = make_reset_bank(binary);
                cv::Mat holes(height, width, CV_8UC1);
                auto reset = [&](std::size_t count) { reset_bank(binary, bank, count); };
                auto apply = [&](std::size_t index) {
                    cv::Mat& mask = bank[index];
                    if (op == "clear_border") {
                        cv::copyMakeBorder(mask, padded, 1, 1, 1, 1, cv::BORDER_CONSTANT,
                                           cv::Scalar(255));
                        cv::floodFill(padded, cv::Point(0, 0), cv::Scalar(0), nullptr,
                                      cv::Scalar(254), cv::Scalar(0),
                                      4 | cv::FLOODFILL_FIXED_RANGE);
                        padded(inner).copyTo(mask);
                    } else {
                        cv::copyMakeBorder(mask, padded, 1, 1, 1, 1, cv::BORDER_CONSTANT,
                                           cv::Scalar(0));
                        cv::floodFill(padded, cv::Point(0, 0), cv::Scalar(255), nullptr,
                                      cv::Scalar(0), cv::Scalar(0),
                                      4 | cv::FLOODFILL_FIXED_RANGE);
                        cv::compare(padded(inner), cv::Scalar(0), holes, cv::CMP_EQ);
                        cv::bitwise_or(mask, holes, mask);
                    }
                };
                benchmark_in_place_cell(
                    options, csv, metadata, width, height, bank[0], reset, apply);
                continue;
            }

            cv::Mat output(height, width, CV_8UC1);
            cv::Mat distance(height, width, CV_32FC1);
            cv::Mat flood_image = binary.clone();
            cv::Mat bordered(height + 2, width + 2, CV_8UC1);
            cv::Mat* checksum_target = &output;
            cv::Mat padded_view = padded(inner);
            if (op == "hit_or_miss_vertical_line3x3" || op == "flood_fill_seeded_center") {
                checksum_target = &padded_view;
            }
            auto apply = [&]() {
                if (op == "mask_copy") {
                    binary.copyTo(output);
                } else if (op == "distance_transform_l1" || op == "distance_transform_cityblock") {
                    cv::distanceTransform(binary, output, cv::DIST_L1, 3, CV_8U);
                } else if (op == "distance_transform_chessboard") {
                    cv::distanceTransform(binary, distance, cv::DIST_C, 3, CV_32F);
                    distance.convertTo(output, CV_8U);
                } else if (op == "distance_transform_l2") {
                    cv::distanceTransform(binary, distance, cv::DIST_L2, cv::DIST_MASK_PRECISE,
                                          CV_32F);
                    distance.convertTo(output, CV_8U);
                } else if (op == "hit_or_miss_vertical_line3x3") {
                    cv::copyMakeBorder(binary, bordered, 1, 1, 1, 1, cv::BORDER_CONSTANT,
                                       cv::Scalar(0));
                    cv::morphologyEx(bordered, padded, cv::MORPH_HITMISS, hit_or_miss_kernel);
                } else if (op == "flood_fill_seeded_center") {
                    padded.setTo(0);
                    cv::floodFill(flood_image, padded, seed, cv::Scalar(255), nullptr, seed_lo,
                                  seed_up,
                                  4 | cv::FLOODFILL_MASK_ONLY | cv::FLOODFILL_FIXED_RANGE |
                                      (255 << 8));
                } else {
                    fail("unknown mask topology operation " + std::string(op));
                }
            };
            benchmark_cell(options, csv, metadata, width, height, *checksum_target, apply);
        }
    }
}

// Mask cleanup cells over the thresholded Myra mask.
// - Eidos downscales 2x by the floor of each 2x2 mean. INTER_AREA rounds, so
//   the recipe resizes a x4 16-bit copy (whose 2x2 mean is the exact block
//   sum) and maps sum/4 to its floor with a -0.375 bias before rounding.
// - Small-noise removal clears 4-connected foreground components of area at
//   most 16 through connectedComponentsWithStats and a per-label keep table.
void run_mask_cleanup_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& luma) {
    if (!selected(options.categories, "mask_cleanup")) {
        return;
    }
    cv::Mat binary;
    cv::threshold(luma, binary, 127.0, 255.0, cv::THRESH_BINARY);
    const int width = binary.cols;
    const int height = binary.rows;
    for (const auto& format : kLumaOutputs) {
        if (!selected(options.formats, format.name)) {
            continue;
        }
        if (selected(options.operations, "mask_downscale_half_floor")) {
            cv::Mat widened;
            cv::Mat block_sums;
            cv::Mat output(height / 2, width / 2, CV_8UC1);
            const CellMetadata metadata{"mask_cleanup",
                                        "mask_downscale_half_floor",
                                        format.name,
                                        format.name,
                                        "exact_candidate",
                                        "checksum decides equivalence"};
            auto apply = [&]() {
                binary.convertTo(widened, CV_16U, 4.0);
                cv::resize(widened, block_sums, output.size(), 0.0, 0.0, cv::INTER_AREA);
                block_sums.convertTo(output, CV_8U, 0.25, -0.375);
            };
            benchmark_cell(options, csv, metadata, width, height, output, apply);
        }
        if (selected(options.operations, "remove_small_noise_area16")) {
            std::vector<cv::Mat> bank = make_reset_bank(binary);
            cv::Mat labels;
            cv::Mat stats;
            cv::Mat centroids;
            std::vector<std::uint8_t> keep;
            const CellMetadata metadata{"mask_cleanup",
                                        "remove_small_noise_area16",
                                        format.name,
                                        format.name,
                                        "exact_candidate",
                                        "checksum decides equivalence"};
            auto reset = [&](std::size_t count) { reset_bank(binary, bank, count); };
            auto apply = [&](std::size_t index) {
                cv::Mat& mask = bank[index];
                const int count = cv::connectedComponentsWithStats(
                    mask, labels, stats, centroids, 4, CV_32S);
                keep.assign(static_cast<std::size_t>(count), 0xFF);
                for (int label = 1; label < count; ++label) {
                    if (stats.at<int>(label, cv::CC_STAT_AREA) <= 16) {
                        keep[static_cast<std::size_t>(label)] = 0;
                    }
                }
                for (int y = 0; y < height; ++y) {
                    auto* row = mask.ptr<std::uint8_t>(y);
                    const auto* label_row = labels.ptr<int>(y);
                    for (int x = 0; x < width; ++x) {
                        row[x] &= keep[static_cast<std::size_t>(label_row[x])];
                    }
                }
            };
            benchmark_in_place_cell(options, csv, metadata, width, height, bank[0], reset, apply);
        }
    }
}

// Bytewise OR of the thresholded Myra mask and its shifted counterpart.
void run_mask_merge_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& luma,
    const cv::Mat& shifted_luma) {
    if (!selected(options.categories, "mask_merge") ||
        !selected(options.operations, "merge_masks_shifted")) {
        return;
    }
    cv::Mat lhs;
    cv::Mat rhs;
    cv::threshold(luma, lhs, 127.0, 255.0, cv::THRESH_BINARY);
    cv::threshold(shifted_luma, rhs, 127.0, 255.0, cv::THRESH_BINARY);
    for (const auto& format : kLumaOutputs) {
        if (!selected(options.formats, format.name)) {
            continue;
        }
        cv::Mat output(lhs.rows, lhs.cols, CV_8UC1);
        const CellMetadata metadata{"mask_merge",
                                    "merge_masks_shifted",
                                    format.name,
                                    format.name,
                                    "exact_candidate",
                                    "checksum decides equivalence"};
        auto apply = [&]() { cv::bitwise_or(lhs, rhs, output); };
        benchmark_cell(options, csv, metadata, lhs.cols, lhs.rows, output, apply);
    }
}

// Eidos zeroes the color channels where the mask is zero and keeps alpha:
// invert the mask, then AND the frame with (0, 0, 0[, 255]) under it.
void run_color_apply_mask_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "color_apply_mask") ||
        !selected(options.operations, "apply_mask_luma128")) {
        return;
    }
    cv::Mat mask;
    cv::threshold(luma, mask, 127.0, 255.0, cv::THRESH_BINARY);
    cv::Mat inverted(mask.rows, mask.cols, CV_8UC1);
    for (const auto& format : kPacked) {
        if (!selected(options.formats, format.name)) {
            continue;
        }
        const cv::Mat source = packed_source(format, rgb, luma);
        std::vector<cv::Mat> bank = make_reset_bank(source);
        const cv::Scalar keep_alpha =
            format.channels == 4 ? cv::Scalar(0, 0, 0, 255) : cv::Scalar(0, 0, 0);
        const CellMetadata metadata{"color_apply_mask",
                                    "apply_mask_luma128",
                                    format.name,
                                    format.name,
                                    "exact_candidate",
                                    "checksum decides equivalence"};
        auto reset = [&](std::size_t count) { reset_bank(source, bank, count); };
        auto apply = [&](std::size_t index) {
            cv::compare(mask, cv::Scalar(0), inverted, cv::CMP_EQ);
            cv::bitwise_and(bank[index], keep_alpha, bank[index], inverted);
        };
        benchmark_in_place_cell(
            options, csv, metadata, source.cols, source.rows, bank[0], reset, apply);
    }
}

void run_channel_swap_matrix(
    const Options& options,
    std::ostream& csv,
    const cv::Mat& rgb,
    const cv::Mat& luma) {
    if (!selected(options.categories, "channel_swap") ||
        !selected(options.operations, "channel_swap")) {
        return;
    }
    for (const auto& input : kPacked) {
        if (!selected(options.formats, input.name)) {
            continue;
        }
        const cv::Mat source = packed_source(input, rgb, luma);
        for (const auto& output_format : kPacked) {
            if (!selected(options.formats, output_format.name)) {
                continue;
            }
            cv::Mat output(source.rows, source.cols, CV_MAKETYPE(CV_8U, output_format.channels));
            CellMetadata metadata{"channel_swap",
                                  "channel_swap",
                                  input.name,
                                  output_format.name,
                                  "exact_candidate",
                                  "checksum decides equivalence"};
            auto apply = [&]() {
                if (same_layout(input.layout, output_format.layout)) {
                    source.copyTo(output);
                } else {
                    cv::cvtColor(source, output,
                                 color_conversion_code(input.layout, output_format.layout));
                }
            };
            benchmark_cell(options, csv, metadata, source.cols, source.rows, output, apply);
        }
    }
}

std::string build_value(std::string_view key) {
    std::istringstream lines(cv::getBuildInformation());
    std::string line;
    while (std::getline(lines, line)) {
        const std::string trimmed = trim(line);
        if (trimmed.rfind(std::string(key), 0) == 0) {
            const auto colon = trimmed.find(':');
            return colon == std::string::npos ? trimmed : trim(trimmed.substr(colon + 1));
        }
    }
    return "unknown";
}

void write_provenance(
    std::ostream& csv,
    const Options& options,
    const cv::Mat& rgb,
    const cv::Mat& luma,
    const cv::Mat& motion_mask) {
    csv << "# format=eidos-myra-opencv5-matrix-v2\n";
    csv << "# csv_schema_version=3\n";
    csv << "# reference_kind_vocabulary=" << kReferenceKindVocabulary << "\n";
    csv << "# implementation=opencv-5.0.0\n";
    csv << "# runner=tools/myra_ops_opencv5_matrix.cpp\n";
    csv << "# opencv_version=" << CV_VERSION << "\n";
    csv << "# opencv_optimized=" << (cv::useOptimized() ? "true" : "false") << "\n";
    csv << "# opencv_threads_requested=" << options.threads << "\n";
    csv << "# opencv_threads_effective=" << cv::getNumThreads() << "\n";
    csv << "# opencl=" << (cv::ocl::useOpenCL() ? "true" : "false") << "\n";
    csv << "# with_ipp=" << (cv::ipp::useIPP() ? "true" : "false") << "\n";
    csv << "# opencv_ipp=" << build_value("Intel IPP") << "\n";
    csv << "# opencv_parallel_framework=" << build_value("Parallel framework") << "\n";
    csv << "# opencv_cpu_baseline=" << build_value("Baseline") << "\n";
    csv << "# opencv_cpu_dispatch=" << build_value("Dispatched code generation") << "\n";
    csv << "# opencv_cpu_features=" << cv::getCPUFeaturesLine() << "\n";
    csv << "# input=" << options.input << "\n";
    csv << "# canonical_rgb=" << options.rgb_input << "\n";
    csv << "# canonical_luma=" << options.luma_input << "\n";
    csv << "# expected_cells=" << options.expected_cells << "\n";
    csv << "# input_dimensions=" << rgb.cols << 'x' << rgb.rows << "\n";
    csv << "# input_rgb_fnv1a64=" << fnv1a(rgb) << "\n";
    csv << "# input_luma_fnv1a64=" << fnv1a(luma) << "\n";
    csv << "# samples=" << options.samples << "\n";
    csv << "# warmup_iterations=" << options.warmup << "\n";
    csv << "# min_sample_time_ns="
        << static_cast<std::uint64_t>(options.min_sample_ms * 1'000'000.0) << "\n";
    csv << "# max_batch=" << options.max_batch << "\n";
    csv << "# decode_source_construction_allocation_timed=false\n";
    csv << "# in_place_reset_bank_capacity=" << kInPlaceResetBankCapacity << "\n";
    csv << "# in_place_batch_timing=logical batch split into reset-bank chunks; reset copies excluded and timed chunk durations summed\n";
    csv << "# in_place_checksum=independent reset plus one apply plus hash\n";
    csv << "# packed_and_yuyv_luma_conversion_timed=true\n";
    csv << "# r8_grey_nv12_luma_conversion_timed=false\n";
    csv << "# checksum=fnv1a64-visible-output-row-major\n";
    csv << "# colorspace_same_fourcc_path=Native\n";
    csv << "# colorspace_cross_fourcc_path=Converted\n";
    csv << "# colorspace_hsv_encoding=full_byte_range_0_255\n";
    csv << "# colorspace_ycbcr_logical_order=Y,Cb,Cr\n";
    csv << "# colorspace_synthesized_alpha=255\n";
    csv << "# pyramid_levels=" << kPyramidLevels << "\n";
    csv << "# pyramid_reference_shape=level_zero_plus_three_repeated_2x_area_reductions\n";
    csv << "# pyramid_checksum=final_level_only_all_levels_timed\n";
    csv << "# unsharp_config=radius1,amount0.75,border_clamp\n";
    csv << "# high_boost_config=radius1,boost1.5,border_clamp\n";
    csv << "# expanded_filter_config=emboss3x3_offset128;local_radius2;speckle_radius1_threshold16;dog_radius1_radius2;log_radius1;all_border_clamp\n";
    csv << "# clahe_config=pixel_tiles8x8,clip_limit4\n";
    csv << "# clahe64_bit_shift=2\n";
    csv << "# motion_mask_predicate=absdiff(myra_luma,shifted_replicate_x1_y1)>"
        << static_cast<unsigned>(kMotionMaskThreshold) << "\n";
    csv << "# motion_mask_active_pixels=" << cv::countNonZero(motion_mask) << "\n";
    csv << "# motion_mask_fnv1a64=" << fnv1a(motion_mask) << "\n";
    csv << "# motion_stateless_config=frame_threshold16_absolute;hysteresis_low16_high32;trail_add32_decay4;fade_decay8;highlight_red\n";
    csv << "# motion_background_config=one initialized Myra model plus one shifted-frame update;average_alpha0.05_threshold16;variance_alpha0.05_mean_alpha0.05_initial16_sigma3_threshold16;luma_prefer_native;update_adapt_always;shadow_disabled\n";
    csv << "# motion_background_reset=initial model construction excluded;shifted-frame conversion, model update, and output mask timed\n";
    csv << "# motion_background_checksum=output mask after one update;updated floating-point model state is not hashed\n";
    csv << "# motion_highlighter_alpha=preserved\n";
    csv << "# full_matrix_named_operation_variants=" << kFullMatrixNamedOperationVariants << "\n";
    csv << "# full_matrix_cell_count=" << kFullMatrixCellCount << "\n";
    csv << "# heap_counter=" << (HeapCounter::instance().available() ? "preloaded" : "absent")
        << "\n";
    csv << "# heap_probe=" << kHeapProbeDefinition << "\n";
}

int run(const Options& options) {
    gExecutedCells = 0;
    gExecutedCellKeys.clear();
    if (std::string(CV_VERSION) != "5.0.0") {
        fail("runner requires OpenCV 5.0.0 exactly; found " + std::string(CV_VERSION));
    }
    cv::setUseOptimized(true);
    // setNumThreads(-1) restores OpenCV's default thread-pool size.
    cv::setNumThreads(options.threads == 0 ? -1 : options.threads);
    cv::ocl::setUseOpenCL(false);
    cv::ipp::setUseIPP(true);
    if (!cv::useOptimized() || cv::ocl::useOpenCL() ||
        (options.threads != 0 && cv::getNumThreads() != options.threads)) {
        fail("failed to establish optimized OpenCV with the requested threads and OpenCL disabled");
    }
#if defined(__x86_64__) || defined(_M_X64)
    // IPP ships with a stock x86_64 OpenCV; aarch64 has no IPP.
    if (!cv::ipp::useIPP()) {
        fail("OpenCV 5 reference must have Intel IPP enabled");
    }
#endif
    if (!options.build_info_out.empty()) {
        std::ofstream build_info(options.build_info_out);
        build_info << cv::getBuildInformation();
        if (!build_info) {
            fail("failed to write " + options.build_info_out);
        }
    }
    const auto expected_cell_keys = read_expected_cell_keys(options.expected_cells);
    if (expected_cell_keys.empty()) {
        fail("expected-cell manifest selects no matrix cells");
    }

    const cv::Mat decoded_rgb = cv::imread(options.rgb_input, cv::IMREAD_COLOR);
    const cv::Mat luma = cv::imread(options.luma_input, cv::IMREAD_GRAYSCALE);
    if (decoded_rgb.empty() || luma.empty() || decoded_rgb.size() != luma.size()) {
        fail("failed to read matching canonical RGB/luma sidecars");
    }
    if (decoded_rgb.cols < 4 || decoded_rgb.rows < 4 || decoded_rgb.cols % 4 != 0 ||
        decoded_rgb.rows % 4 != 0) {
        fail("matrix input dimensions must be at least 4x4 and divisible by four");
    }
    if (options.expect_width != 0 &&
        (decoded_rgb.cols != options.expect_width || decoded_rgb.rows != options.expect_height)) {
        fail("input is " + std::to_string(decoded_rgb.cols) + "x" +
             std::to_string(decoded_rgb.rows) + ", expected " +
             std::to_string(options.expect_width) + "x" + std::to_string(options.expect_height));
    }
    cv::Mat rgb;
    cv::cvtColor(decoded_rgb, rgb, cv::COLOR_BGR2RGB);
    const cv::Mat shifted_rgb = shifted_replicate(rgb);
    const cv::Mat shifted_luma = shifted_replicate(luma);
    cv::Mat motion_difference;
    cv::Mat motion_mask;
    cv::absdiff(luma, shifted_luma, motion_difference);
    cv::compare(
        motion_difference, cv::Scalar(kMotionMaskThreshold), motion_mask, cv::CMP_GT);

    const std::filesystem::path csv_path(options.csv_out);
    if (csv_path.has_parent_path()) {
        std::filesystem::create_directories(csv_path.parent_path());
    }
    std::ofstream csv(csv_path);
    if (!csv) {
        fail("failed to create CSV " + options.csv_out);
    }
    write_provenance(csv, options, rgb, luma, motion_mask);
    csv << "implementation,category,operation,input_format,output_format,reference_kind,semantic_status,semantic_note,"
           "sample,batch,elapsed_ns,ns_per_iter,mpix_per_s,input_width,input_height,output_width,"
           "output_height,checksum,"
        << kHeapCsvColumns << "\n";
    // Fixtures above are shared by every cell; start the first setup window.
    heap_setup_checkpoint();
    run_luma_matrix(options, csv, rgb, luma);
    run_filter_matrix(options, csv, rgb, luma);
    run_luma_arithmetic_matrix(
        options, csv, rgb, luma, shifted_rgb, shifted_luma);
    run_luma_adjust_matrix(options, csv, luma);
    run_color_adjust_matrix(options, csv, rgb, luma);
    run_color_to_luma_matrix(options, csv, rgb, luma);
    run_colorspace_matrix(options, csv, rgb, luma);
    run_pyramid_matrix(options, csv, rgb, luma);
    run_sharpen_matrix(options, csv, luma);
    run_geometry_matrix(options, csv, rgb, luma);
    run_morphology_matrix(options, csv, luma);
    run_mask_matrix(options, csv, luma, shifted_luma);
    run_motion_matrix(options, csv, rgb, luma, shifted_rgb, shifted_luma, motion_mask);
    run_channel_swap_matrix(options, csv, rgb, luma);
    run_in_place_channel_swap_matrix(options, csv, rgb, luma);
    run_color_mask_matrix(options, csv, rgb, luma);
    run_mask_topology_matrix(options, csv, luma);
    run_mask_merge_matrix(options, csv, luma, shifted_luma);
    run_color_apply_mask_matrix(options, csv, rgb, luma);
    run_mask_cleanup_matrix(options, csv, luma);
    if (gExecutedCellKeys != expected_cell_keys) {
        const std::size_t missing = static_cast<std::size_t>(std::count_if(
            expected_cell_keys.begin(), expected_cell_keys.end(), [](const auto& key) {
                return gExecutedCellKeys.find(key) == gExecutedCellKeys.end();
            }));
        const std::size_t unexpected = static_cast<std::size_t>(std::count_if(
            gExecutedCellKeys.begin(), gExecutedCellKeys.end(), [&](const auto& key) {
                return expected_cell_keys.find(key) == expected_cell_keys.end();
            }));
        fail(
            "OpenCV emitted-cell set differs from expected manifest: missing=" +
            std::to_string(missing) + ", unexpected=" + std::to_string(unexpected));
    }
    csv << "# executed_matrix_cell_count=" << gExecutedCells << "\n";
    csv << "# selected_expected_cell_count=" << expected_cell_keys.size() << "\n";
    csv << "# exact_expected_cell_set_validated=true\n";
    if (!csv) {
        fail("failed while writing CSV " + options.csv_out);
    }
    return 0;
}

}  // namespace

int main(int argc, char** argv) {
    try {
        return run(parse_options(argc, argv));
    } catch (const cv::Exception& error) {
        std::cerr << "OpenCV error: " << error.what() << '\n';
    } catch (const std::exception& error) {
        std::cerr << "error: " << error.what() << '\n';
    }
    return 1;
}
