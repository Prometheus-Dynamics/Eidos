#include <algorithm>
#include <array>
#include <chrono>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <functional>
#include <iomanip>
#include <iostream>
#include <limits>
#include <sstream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <unordered_set>
#include <vector>

#include <opencv2/core.hpp>
#include <opencv2/core/ocl.hpp>
#include <opencv2/imgcodecs.hpp>
#include <opencv2/imgproc.hpp>

namespace {

using Clock = std::chrono::steady_clock;

constexpr std::uint64_t kFnvOffset = 14695981039346656037ULL;
constexpr std::uint64_t kFnvPrime = 1099511628211ULL;
constexpr double kAffineTranslateX = 7.0;
constexpr double kAffineTranslateY = -5.0;

struct Options {
    std::string input;
    std::string rgb_input;
    std::string luma_input;
    std::string csv_out;
    std::size_t samples = 20;
    std::size_t warmup = 3;
    double min_sample_ms = 100.0;
    std::size_t max_batch = 1'048'576;
    int threads = 1;
    std::unordered_set<std::string> operations;
};

struct Operation {
    std::string name;
    int input_width;
    int input_height;
    cv::Mat output;
    std::function<void(cv::Mat&)> apply;
};

[[noreturn]] void fail(const std::string& message) {
    throw std::runtime_error(message);
}

void print_usage(std::ostream& out, const char* program) {
    out << "Usage: " << program
        << " --input PATH --csv-out PATH [--samples N] [--warmup N]"
           " [--min-sample-ms MS] [--max-batch N] [--threads N]"
           " [--operations CSV] [--rgb-input PATH] [--luma-input PATH]\n";
}

std::string trim(std::string value);

std::unordered_set<std::string> parse_csv_set(const std::string& raw) {
    std::unordered_set<std::string> values;
    std::size_t start = 0;
    while (start <= raw.size()) {
        const std::size_t end = raw.find(',', start);
        std::string value = trim(raw.substr(
            start,
            end == std::string::npos ? std::string::npos : end - start));
        if (!value.empty()) {
            values.insert(std::move(value));
        }
        if (end == std::string::npos) {
            break;
        }
        start = end + 1;
    }
    return values;
}

std::string require_value(int argc, char** argv, int& index, std::string_view flag) {
    if (index + 1 >= argc) {
        fail("missing value for " + std::string(flag));
    }
    ++index;
    return argv[index];
}

template <typename T>
T parse_unsigned(const std::string& raw, std::string_view flag) {
    if (raw.empty() || raw.front() == '-') {
        fail("invalid value for " + std::string(flag) + ": " + raw);
    }
    std::size_t consumed = 0;
    unsigned long long value = 0;
    try {
        value = std::stoull(raw, &consumed);
    } catch (const std::exception&) {
        fail("invalid value for " + std::string(flag) + ": " + raw);
    }
    if (consumed != raw.size() || value > std::numeric_limits<T>::max()) {
        fail("invalid value for " + std::string(flag) + ": " + raw);
    }
    return static_cast<T>(value);
}

double parse_positive_double(const std::string& raw, std::string_view flag) {
    std::size_t consumed = 0;
    double value = 0.0;
    try {
        value = std::stod(raw, &consumed);
    } catch (const std::exception&) {
        fail("invalid value for " + std::string(flag) + ": " + raw);
    }
    if (consumed != raw.size() || !std::isfinite(value) || value <= 0.0) {
        fail("invalid value for " + std::string(flag) + ": " + raw);
    }
    return value;
}

Options parse_options(int argc, char** argv) {
    Options options;
    for (int index = 1; index < argc; ++index) {
        const std::string_view arg(argv[index]);
        if (arg == "--help" || arg == "-h") {
            print_usage(std::cout, argv[0]);
            std::exit(0);
        } else if (arg == "--input") {
            options.input = require_value(argc, argv, index, arg);
        } else if (arg == "--rgb-input") {
            options.rgb_input = require_value(argc, argv, index, arg);
        } else if (arg == "--luma-input") {
            options.luma_input = require_value(argc, argv, index, arg);
        } else if (arg == "--csv-out") {
            options.csv_out = require_value(argc, argv, index, arg);
        } else if (arg == "--samples") {
            options.samples = parse_unsigned<std::size_t>(
                require_value(argc, argv, index, arg), arg);
        } else if (arg == "--warmup") {
            options.warmup = parse_unsigned<std::size_t>(
                require_value(argc, argv, index, arg), arg);
        } else if (arg == "--min-sample-ms") {
            options.min_sample_ms = parse_positive_double(
                require_value(argc, argv, index, arg), arg);
        } else if (arg == "--max-batch") {
            options.max_batch = parse_unsigned<std::size_t>(
                require_value(argc, argv, index, arg), arg);
        } else if (arg == "--threads") {
            options.threads = parse_unsigned<int>(
                require_value(argc, argv, index, arg), arg);
        } else if (arg == "--operations") {
            options.operations = parse_csv_set(require_value(argc, argv, index, arg));
            if (options.operations.empty()) {
                fail("--operations must not be empty");
            }
        } else {
            fail("unknown argument: " + std::string(arg));
        }
    }
    if (options.input.empty()) {
        fail("--input is required");
    }
    if (options.csv_out.empty()) {
        fail("--csv-out is required");
    }
    if (options.samples == 0) {
        fail("--samples must be greater than zero");
    }
    if (options.max_batch == 0) {
        fail("--max-batch must be greater than zero");
    }
    if (options.threads <= 0) {
        fail("--threads must be greater than zero");
    }
    return options;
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

std::uint32_t rotate_right(std::uint32_t value, unsigned count) {
    return (value >> count) | (value << (32U - count));
}

void sha256_compress(std::array<std::uint32_t, 8>& state, const std::uint8_t* block) {
    static constexpr std::array<std::uint32_t, 64> constants = {
        0x428a2f98U, 0x71374491U, 0xb5c0fbcfU, 0xe9b5dba5U, 0x3956c25bU, 0x59f111f1U,
        0x923f82a4U, 0xab1c5ed5U, 0xd807aa98U, 0x12835b01U, 0x243185beU, 0x550c7dc3U,
        0x72be5d74U, 0x80deb1feU, 0x9bdc06a7U, 0xc19bf174U, 0xe49b69c1U, 0xefbe4786U,
        0x0fc19dc6U, 0x240ca1ccU, 0x2de92c6fU, 0x4a7484aaU, 0x5cb0a9dcU, 0x76f988daU,
        0x983e5152U, 0xa831c66dU, 0xb00327c8U, 0xbf597fc7U, 0xc6e00bf3U, 0xd5a79147U,
        0x06ca6351U, 0x14292967U, 0x27b70a85U, 0x2e1b2138U, 0x4d2c6dfcU, 0x53380d13U,
        0x650a7354U, 0x766a0abbU, 0x81c2c92eU, 0x92722c85U, 0xa2bfe8a1U, 0xa81a664bU,
        0xc24b8b70U, 0xc76c51a3U, 0xd192e819U, 0xd6990624U, 0xf40e3585U, 0x106aa070U,
        0x19a4c116U, 0x1e376c08U, 0x2748774cU, 0x34b0bcb5U, 0x391c0cb3U, 0x4ed8aa4aU,
        0x5b9cca4fU, 0x682e6ff3U, 0x748f82eeU, 0x78a5636fU, 0x84c87814U, 0x8cc70208U,
        0x90befffaU, 0xa4506cebU, 0xbef9a3f7U, 0xc67178f2U,
    };
    std::array<std::uint32_t, 64> words{};
    for (std::size_t i = 0; i < 16; ++i) {
        const std::size_t offset = i * 4;
        words[i] = (static_cast<std::uint32_t>(block[offset]) << 24U) |
                   (static_cast<std::uint32_t>(block[offset + 1]) << 16U) |
                   (static_cast<std::uint32_t>(block[offset + 2]) << 8U) |
                   static_cast<std::uint32_t>(block[offset + 3]);
    }
    for (std::size_t i = 16; i < words.size(); ++i) {
        const std::uint32_t x = words[i - 15];
        const std::uint32_t y = words[i - 2];
        const std::uint32_t sigma0 = rotate_right(x, 7) ^ rotate_right(x, 18) ^ (x >> 3U);
        const std::uint32_t sigma1 = rotate_right(y, 17) ^ rotate_right(y, 19) ^ (y >> 10U);
        words[i] = words[i - 16] + sigma0 + words[i - 7] + sigma1;
    }

    std::uint32_t a = state[0];
    std::uint32_t b = state[1];
    std::uint32_t c = state[2];
    std::uint32_t d = state[3];
    std::uint32_t e = state[4];
    std::uint32_t f = state[5];
    std::uint32_t g = state[6];
    std::uint32_t h = state[7];
    for (std::size_t i = 0; i < words.size(); ++i) {
        const std::uint32_t big_sigma1 = rotate_right(e, 6) ^ rotate_right(e, 11) ^ rotate_right(e, 25);
        const std::uint32_t choose = (e & f) ^ (~e & g);
        const std::uint32_t temp1 = h + big_sigma1 + choose + constants[i] + words[i];
        const std::uint32_t big_sigma0 = rotate_right(a, 2) ^ rotate_right(a, 13) ^ rotate_right(a, 22);
        const std::uint32_t majority = (a & b) ^ (a & c) ^ (b & c);
        const std::uint32_t temp2 = big_sigma0 + majority;
        h = g;
        g = f;
        f = e;
        e = d + temp1;
        d = c;
        c = b;
        b = a;
        a = temp1 + temp2;
    }
    state[0] += a;
    state[1] += b;
    state[2] += c;
    state[3] += d;
    state[4] += e;
    state[5] += f;
    state[6] += g;
    state[7] += h;
}

std::string sha256_file(const std::string& path) {
    std::ifstream input(path, std::ios::binary);
    if (!input) {
        return "unavailable";
    }
    std::array<std::uint32_t, 8> state = {
        0x6a09e667U, 0xbb67ae85U, 0x3c6ef372U, 0xa54ff53aU,
        0x510e527fU, 0x9b05688cU, 0x1f83d9abU, 0x5be0cd19U,
    };
    std::array<std::uint8_t, 64> block{};
    std::uint64_t total_bytes = 0;
    while (input) {
        input.read(reinterpret_cast<char*>(block.data()), static_cast<std::streamsize>(block.size()));
        const std::streamsize count = input.gcount();
        if (count == static_cast<std::streamsize>(block.size())) {
            sha256_compress(state, block.data());
            total_bytes += block.size();
            continue;
        }
        if (count < 0) {
            return "unavailable";
        }
        total_bytes += static_cast<std::uint64_t>(count);
        std::size_t used = static_cast<std::size_t>(count);
        block[used++] = 0x80U;
        if (used > 56) {
            std::fill(block.begin() + static_cast<std::ptrdiff_t>(used), block.end(), 0U);
            sha256_compress(state, block.data());
            block.fill(0U);
        } else {
            std::fill(block.begin() + static_cast<std::ptrdiff_t>(used), block.begin() + 56, 0U);
        }
        const std::uint64_t total_bits = total_bytes * 8U;
        for (unsigned i = 0; i < 8; ++i) {
            block[63U - i] = static_cast<std::uint8_t>(total_bits >> (i * 8U));
        }
        sha256_compress(state, block.data());
        break;
    }
    if (input.bad()) {
        return "unavailable";
    }
    std::ostringstream digest;
    digest << std::hex << std::setfill('0');
    for (const std::uint32_t word : state) {
        digest << std::setw(8) << word;
    }
    return digest.str();
}

std::string trim(std::string value) {
    const auto first = value.find_first_not_of(" \t\r");
    if (first == std::string::npos) {
        return {};
    }
    const auto last = value.find_last_not_of(" \t\r");
    return value.substr(first, last - first + 1);
}

std::string build_value(std::string_view label) {
    const std::string build = cv::getBuildInformation();
    std::size_t line_start = 0;
    while (line_start < build.size()) {
        const std::size_t line_end = build.find('\n', line_start);
        const std::string line = build.substr(
            line_start,
            line_end == std::string::npos ? std::string::npos : line_end - line_start);
        const std::size_t colon = line.find(':');
        if (colon != std::string::npos && trim(line.substr(0, colon)) == label) {
            return trim(line.substr(colon + 1));
        }
        if (line_end == std::string::npos) {
            break;
        }
        line_start = line_end + 1;
    }
    return "unknown";
}

std::int64_t elapsed_ns(Clock::time_point start, Clock::time_point end) {
    return std::chrono::duration_cast<std::chrono::nanoseconds>(end - start).count();
}

std::int64_t run_batch(Operation& operation, std::size_t batch) {
    const auto start = Clock::now();
    for (std::size_t iteration = 0; iteration < batch; ++iteration) {
        operation.apply(operation.output);
    }
    return elapsed_ns(start, Clock::now());
}

std::size_t calibrate(Operation& operation, double min_sample_ms, std::size_t max_batch) {
    const long double target_ns = static_cast<long double>(min_sample_ms) * 1'000'000.0L;
    std::size_t batch = 1;
    while (true) {
        const std::int64_t measured_ns = run_batch(operation, batch);
        if (static_cast<long double>(measured_ns) >= target_ns || batch >= max_batch) {
            return batch;
        }
        const long double denominator = static_cast<long double>(std::max<std::int64_t>(measured_ns, 1));
        const long double estimated = std::ceil(static_cast<long double>(batch) * target_ns / denominator);
        const std::size_t growth_cap = batch > max_batch / 8 ? max_batch : batch * 8;
        const std::size_t estimate = estimated >= static_cast<long double>(max_batch)
                                         ? max_batch
                                         : static_cast<std::size_t>(estimated);
        batch = std::min(
            max_batch,
            std::max(batch + 1, std::min(estimate, growth_cap)));
    }
}

void sobel_l1_div4(const cv::Mat& source, cv::Mat& gx, cv::Mat& gy, cv::Mat& destination) {
    cv::Sobel(source, gx, CV_16S, 1, 0, 3, 1.0, 0.0, cv::BORDER_REPLICATE);
    cv::Sobel(source, gy, CV_16S, 0, 1, 3, 1.0, 0.0, cv::BORDER_REPLICATE);
    for (int y = 0; y < source.rows; ++y) {
        const auto* gx_row = gx.ptr<std::int16_t>(y);
        const auto* gy_row = gy.ptr<std::int16_t>(y);
        auto* output_row = destination.ptr<std::uint8_t>(y);
        for (int x = 0; x < source.cols; ++x) {
            const unsigned magnitude =
                (static_cast<unsigned>(std::abs(static_cast<int>(gx_row[x]))) +
                 static_cast<unsigned>(std::abs(static_cast<int>(gy_row[x])))) /
                4U;
            output_row[x] = static_cast<std::uint8_t>(std::min(magnitude, 255U));
        }
    }
}

void write_provenance(
    std::ostream& out,
    const Options& options,
    const cv::Mat& bgr,
    const cv::Mat& rgb,
    const cv::Mat& luma,
    const cv::Mat& binary_mask) {
    out << "# format=eidos-myra-ops-bench-v2\n";
    out << "# implementation=opencv\n";
    out << "# runner=tools/myra_ops_opencv.cpp\n";
    out << "# opencv_version=" << CV_VERSION << "\n";
    out << "# opencv_optimized=" << (cv::useOptimized() ? "true" : "false") << "\n";
    out << "# opencv_threads_requested=" << options.threads << "\n";
    out << "# opencv_threads_effective=" << cv::getNumThreads() << "\n";
    out << "# opencv_parallel_framework=" << build_value("Parallel framework") << "\n";
    out << "# opencv_cpu_baseline=" << build_value("Baseline") << "\n";
    out << "# opencv_cpu_dispatch=" << build_value("Dispatched code generation") << "\n";
    out << "# opencv_cpu_features=" << cv::getCPUFeaturesLine() << "\n";
    out << "# logical_cpu_count=" << cv::getNumberOfCPUs() << "\n";
    out << "# opencl=false\n";
    out << "# input=" << options.input << "\n";
    out << "# input_sha256=" << sha256_file(options.input) << "\n";
    out << "# canonical_inputs="
        << (!options.rgb_input.empty() && !options.luma_input.empty() ? "true" : "false") << "\n";
    out << "# rgb_input=" << (options.rgb_input.empty() ? options.input : options.rgb_input) << "\n";
    out << "# rgb_input_sha256="
        << sha256_file(options.rgb_input.empty() ? options.input : options.rgb_input) << "\n";
    out << "# luma_input="
        << (options.luma_input.empty() ? "derived_from_rgb_input" : options.luma_input) << "\n";
    out << "# luma_input_sha256="
        << (options.luma_input.empty() ? "not_applicable" : sha256_file(options.luma_input)) << "\n";
    out << "# input_width=" << bgr.cols << "\n";
    out << "# input_height=" << bgr.rows << "\n";
    out << "# input_dimensions=" << bgr.cols << 'x' << bgr.rows << "\n";
    out << "# input_color_order=RGB\n";
    out << "# input_color_checksum=" << fnv1a(rgb) << "\n";
    out << "# input_luma_checksum=" << fnv1a(luma) << "\n";
    out << "# input_rgb_fnv1a64=" << fnv1a(rgb) << "\n";
    out << "# input_luma_fnv1a64=" << fnv1a(luma) << "\n";
    out << "# morphology_binary_input_fnv1a64=" << fnv1a(binary_mask) << "\n";
    out << "# checksum=fnv1a64-visible-output-row-major\n";
    out << "# decode_and_output_allocation_timed=false\n";
    out << "# non_color_operations_source=precomputed_luma\n";
    out << "# threshold_semantics=source_greater_than_or_equal_to_128\n";
    out << "# opencv_threshold_argument=127\n";
    out << "# resize_linear_mapping=opencv_pixel_centers\n";
    out << "# gaussian_kernel=GaussianBlur_3x3_sigma0_binomial_[1,2,1]/4\n";
    out << "# sobel_magnitude=min(255,(abs(gx)+abs(gy))/4_floor)\n";
    out << "# resize_area_half_2x2=round-nearest_nonoverlapping_2x2_mean\n";
    out << "# median_3x3_clamp=medianBlur_ksize3_internal_replicate_border\n";
    out << "# sharpen_cross_3x3_clamp=filter2D_[0,-1,0;-1,5,-1;0,-1,0]_replicate\n";
    out << "# center_crop_half=floor_half_dimensions_floor_leading_offset\n";
    out << "# binary_morphology_source=precomputed_luma_greater_than_or_equal_to_128\n";
    out << "# binary_morphology_border=constant_zero\n";
    out << "# warp_affine_mapping=destination_to_source_integer_translation_(+7,-5)\n";
    out << "# warp_affine_sampling=INTER_NEAREST|WARP_INVERSE_MAP,BORDER_REPLICATE\n";
    out << "# excluded.equalize_histogram=in_place_Eidos_repetition_changes_input; restore_copy_would_pollute_timing\n";
    out << "# samples=" << options.samples << "\n";
    out << "# warmup_iterations=" << options.warmup << "\n";
    out << "# min_sample_time_ns="
        << static_cast<std::uint64_t>(options.min_sample_ms * 1'000'000.0) << "\n";
    out << "# max_batch=" << options.max_batch << "\n";
}

bool wants_operation(const Options& options, const Operation& operation) {
    return options.operations.empty() ||
           options.operations.find(operation.name) != options.operations.end();
}

int run(const Options& options) {
    cv::setUseOptimized(true);
    cv::setNumThreads(options.threads);
    cv::ocl::setUseOpenCL(false);

    const std::string color_path = options.rgb_input.empty() ? options.input : options.rgb_input;
    const cv::Mat bgr = cv::imread(color_path, cv::IMREAD_COLOR);
    if (bgr.empty()) {
        fail("failed to decode RGB input image: " + color_path);
    }
    if (bgr.cols < 2 || bgr.rows < 2) {
        fail("input image must be at least 2x2");
    }
    const bool wants_area_half =
        options.operations.empty() ||
        options.operations.find("resize_area_half_2x2") != options.operations.end();
    if (wants_area_half && ((bgr.cols % 2) != 0 || (bgr.rows % 2) != 0)) {
        fail("resize_area_half_2x2 requires even input dimensions for an exact 2x2 block mapping");
    }

    cv::Mat rgb(bgr.rows, bgr.cols, CV_8UC3);
    cv::Mat luma(bgr.rows, bgr.cols, CV_8UC1);
    cv::cvtColor(bgr, rgb, cv::COLOR_BGR2RGB);
    if (options.luma_input.empty()) {
        cv::cvtColor(bgr, luma, cv::COLOR_BGR2GRAY);
    } else {
        const cv::Mat decoded_luma = cv::imread(options.luma_input, cv::IMREAD_GRAYSCALE);
        if (decoded_luma.empty()) {
            fail("failed to decode luma input image: " + options.luma_input);
        }
        if (decoded_luma.size() != bgr.size()) {
            fail("RGB and luma input dimensions differ");
        }
        decoded_luma.copyTo(luma);
    }

    const int half_width = bgr.cols / 2;
    const int half_height = bgr.rows / 2;
    const int crop_x = (bgr.cols - half_width) / 2;
    const int crop_y = (bgr.rows - half_height) / 2;
    cv::Mat sobel_gx(bgr.rows, bgr.cols, CV_16SC1);
    cv::Mat sobel_gy(bgr.rows, bgr.cols, CV_16SC1);
    cv::Mat binary_mask(bgr.rows, bgr.cols, CV_8UC1);
    cv::threshold(luma, binary_mask, 127.0, 255.0, cv::THRESH_BINARY);
    const cv::Mat morphology_kernel =
        cv::getStructuringElement(cv::MORPH_RECT, cv::Size(3, 3));
    const cv::Mat sharpen_kernel =
        (cv::Mat_<float>(3, 3) << 0.0F, -1.0F, 0.0F,
                                    -1.0F, 5.0F, -1.0F,
                                    0.0F, -1.0F, 0.0F);
    const cv::Mat affine_dst_to_src =
        (cv::Mat_<double>(2, 3) << 1.0, 0.0, kAffineTranslateX,
                                    0.0, 1.0, kAffineTranslateY);
    std::vector<Operation> operations;
    operations.reserve(17);
    operations.push_back(Operation{
        "rgb_to_luma",
        bgr.cols,
        bgr.rows,
        cv::Mat(bgr.rows, bgr.cols, CV_8UC1),
        [&](cv::Mat& output) { cv::cvtColor(bgr, output, cv::COLOR_BGR2GRAY); },
    });
    operations.push_back(Operation{
        "threshold_fixed_128",
        luma.cols,
        luma.rows,
        cv::Mat(luma.rows, luma.cols, CV_8UC1),
        [&](cv::Mat& output) {
            // THRESH_BINARY is strict greater-than; 127 exactly matches Eidos's >=128 contract.
            cv::threshold(luma, output, 127.0, 255.0, cv::THRESH_BINARY);
        },
    });
    operations.push_back(Operation{
        "resize_nearest_half",
        luma.cols,
        luma.rows,
        cv::Mat(half_height, half_width, CV_8UC1),
        [&](cv::Mat& output) {
            cv::resize(luma, output, cv::Size(half_width, half_height), 0.0, 0.0, cv::INTER_NEAREST);
        },
    });
    operations.push_back(Operation{
        "resize_linear_half_opencv_center",
        luma.cols,
        luma.rows,
        cv::Mat(half_height, half_width, CV_8UC1),
        [&](cv::Mat& output) {
            cv::resize(luma, output, cv::Size(half_width, half_height), 0.0, 0.0, cv::INTER_LINEAR);
        },
    });
    operations.push_back(Operation{
        "resize_area_half_2x2",
        luma.cols,
        luma.rows,
        cv::Mat(half_height, half_width, CV_8UC1),
        [&](cv::Mat& output) {
            cv::resize(luma, output, cv::Size(half_width, half_height), 0.0, 0.0, cv::INTER_AREA);
        },
    });
    operations.push_back(Operation{
        "box_blur_3x3",
        luma.cols,
        luma.rows,
        cv::Mat(luma.rows, luma.cols, CV_8UC1),
        [&](cv::Mat& output) {
            cv::blur(luma, output, cv::Size(3, 3), cv::Point(-1, -1), cv::BORDER_REPLICATE);
        },
    });
    operations.push_back(Operation{
        "gaussian_binomial_3x3",
        luma.cols,
        luma.rows,
        cv::Mat(luma.rows, luma.cols, CV_8UC1),
        [&](cv::Mat& output) {
            cv::GaussianBlur(
                luma,
                output,
                cv::Size(3, 3),
                0.0,
                0.0,
                cv::BORDER_REPLICATE);
        },
    });
    operations.push_back(Operation{
        "median_3x3_clamp",
        luma.cols,
        luma.rows,
        cv::Mat(luma.rows, luma.cols, CV_8UC1),
        [&](cv::Mat& output) { cv::medianBlur(luma, output, 3); },
    });
    operations.push_back(Operation{
        "sharpen_cross_3x3_clamp",
        luma.cols,
        luma.rows,
        cv::Mat(luma.rows, luma.cols, CV_8UC1),
        [&](cv::Mat& output) {
            cv::filter2D(
                luma,
                output,
                CV_8U,
                sharpen_kernel,
                cv::Point(-1, -1),
                0.0,
                cv::BORDER_REPLICATE);
        },
    });
    operations.push_back(Operation{
        "sobel_l1_div4",
        luma.cols,
        luma.rows,
        cv::Mat(luma.rows, luma.cols, CV_8UC1),
        [&](cv::Mat& output) { sobel_l1_div4(luma, sobel_gx, sobel_gy, output); },
    });
    operations.push_back(Operation{
        "flip_horizontal",
        luma.cols,
        luma.rows,
        cv::Mat(luma.rows, luma.cols, CV_8UC1),
        [&](cv::Mat& output) { cv::flip(luma, output, 1); },
    });
    operations.push_back(Operation{
        "rotate_180",
        luma.cols,
        luma.rows,
        cv::Mat(luma.rows, luma.cols, CV_8UC1),
        [&](cv::Mat& output) { cv::rotate(luma, output, cv::ROTATE_180); },
    });
    operations.push_back(Operation{
        "center_crop_half",
        luma.cols,
        luma.rows,
        cv::Mat(half_height, half_width, CV_8UC1),
        [&](cv::Mat& output) {
            luma(cv::Rect(crop_x, crop_y, half_width, half_height)).copyTo(output);
        },
    });
    operations.push_back(Operation{
        "morphology_erode_binary_3x3",
        binary_mask.cols,
        binary_mask.rows,
        cv::Mat(binary_mask.rows, binary_mask.cols, CV_8UC1),
        [&](cv::Mat& output) {
            cv::erode(
                binary_mask,
                output,
                morphology_kernel,
                cv::Point(-1, -1),
                1,
                cv::BORDER_CONSTANT,
                cv::Scalar(0));
        },
    });
    operations.push_back(Operation{
        "morphology_open_binary_3x3",
        binary_mask.cols,
        binary_mask.rows,
        cv::Mat(binary_mask.rows, binary_mask.cols, CV_8UC1),
        [&](cv::Mat& output) {
            cv::morphologyEx(
                binary_mask,
                output,
                cv::MORPH_OPEN,
                morphology_kernel,
                cv::Point(-1, -1),
                1,
                cv::BORDER_CONSTANT,
                cv::Scalar(0));
        },
    });
    operations.push_back(Operation{
        "warp_affine_translate_nearest_replicate",
        luma.cols,
        luma.rows,
        cv::Mat(luma.rows, luma.cols, CV_8UC1),
        [&](cv::Mat& output) {
            cv::warpAffine(
                luma,
                output,
                affine_dst_to_src,
                luma.size(),
                cv::INTER_NEAREST | cv::WARP_INVERSE_MAP,
                cv::BORDER_REPLICATE);
        },
    });

    const std::filesystem::path csv_path(options.csv_out);
    if (csv_path.has_parent_path()) {
        std::filesystem::create_directories(csv_path.parent_path());
    }
    std::ofstream csv(csv_path);
    if (!csv) {
        fail("failed to create CSV: " + options.csv_out);
    }
    write_provenance(csv, options, bgr, rgb, luma, binary_mask);
    csv << "implementation,operation,sample,batch,elapsed_ns,ns_per_iter,mpix_per_s,"
           "input_width,input_height,output_width,output_height,checksum\n";
    for (Operation& operation : operations) {
        if (!wants_operation(options, operation)) {
            continue;
        }
        for (std::size_t iteration = 0; iteration < options.warmup; ++iteration) {
            operation.apply(operation.output);
        }
        const std::size_t batch = calibrate(operation, options.min_sample_ms, options.max_batch);
        for (std::size_t sample = 0; sample < options.samples; ++sample) {
            const std::int64_t duration_ns = run_batch(operation, batch);
            const double ns_per_iter =
                static_cast<double>(duration_ns) / static_cast<double>(batch);
            const double output_pixels =
                static_cast<double>(operation.output.cols) * static_cast<double>(operation.output.rows);
            const double mpix_per_s = output_pixels * 1'000.0 / ns_per_iter;
            const std::uint64_t checksum = fnv1a(operation.output);
            csv << "opencv," << operation.name << ',' << sample << ',' << batch << ','
                << duration_ns << ',' << std::fixed << std::setprecision(3) << ns_per_iter << ','
                << std::setprecision(6) << mpix_per_s << ','
                << operation.input_width << ',' << operation.input_height << ','
                << operation.output.cols << ',' << operation.output.rows << ',' << checksum << '\n';
        }
    }
    if (!csv) {
        fail("failed while writing CSV: " + options.csv_out);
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
