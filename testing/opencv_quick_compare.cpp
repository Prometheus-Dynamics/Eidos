#include <opencv2/imgproc.hpp>
#include <opencv2/core.hpp>

#include <algorithm>
#include <chrono>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <cmath>
#include <cstdlib>
#include <numeric>
#include <string>
#include <vector>

namespace {

using Clock = std::chrono::steady_clock;

struct Result {
    std::string crate_name;
    std::string operation;
    std::string fixture;
    std::string mode;
    double ms;
};

std::uint32_t noise_u32(std::uint32_t seed, int x, int y) {
    std::uint32_t value = seed ^ static_cast<std::uint32_t>(x) * 0x45d9f3bu
        ^ static_cast<std::uint32_t>(y) * 0x119de1f3u;
    value ^= value >> 16;
    value *= 0x7feb352du;
    value ^= value >> 15;
    value *= 0x846ca68bu;
    return value ^ (value >> 16);
}

std::uint8_t fixture_value(const std::string& fixture, int width, int height, int x, int y) {
    if (fixture == "gradient") {
        return static_cast<std::uint8_t>(
            static_cast<std::uint8_t>(17)
            + static_cast<std::uint8_t>(x) * static_cast<std::uint8_t>(3)
            + static_cast<std::uint8_t>(y) * static_cast<std::uint8_t>(5));
    }
    if (fixture == "random") {
        return static_cast<std::uint8_t>(noise_u32(0xE1D02026u, x, y) & 0xffu);
    }
    if (fixture == "sparse") {
        const int x0 = width / 4;
        const int y0 = height / 4;
        const int w = std::max(width / 6, 1);
        const int h = std::max(height / 6, 1);
        return (x >= x0 && x < x0 + w && y >= y0 && y < y0 + h) ? 255 : 0;
    }
    if (fixture == "dense") {
        return (((x / 8) + (y / 8)) % 2 == 0) ? 16 : 240;
    }
    if (fixture == "equal_rows") {
        return static_cast<std::uint8_t>(
            static_cast<std::uint8_t>(31)
            + static_cast<std::uint8_t>(y) * static_cast<std::uint8_t>(7));
    }
    if (fixture == "flat") {
        return 127;
    }
    if (fixture == "camera_frame") {
        const float cx = static_cast<float>(width) * 0.42f;
        const float cy = static_cast<float>(height) * 0.38f;
        const float radius = static_cast<float>(std::max(std::min(width, height), 1)) * 0.45f;
        const float dx = static_cast<float>(x) - cx;
        const float dy = static_cast<float>(y) - cy;
        const float distance = std::sqrt(dx * dx + dy * dy);
        if (distance >= std::max(radius, 0.001f)) {
            return 24;
        }
        const float t = 1.0f - distance / std::max(radius, 0.001f);
        return static_cast<std::uint8_t>(24 + static_cast<int>(200.0f * t));
    }
    return fixture_value("gradient", width, height, x, y);
}

void fill_fixture_bytes(cv::Mat& mat, const std::string& fixture) {
    const int visible_cols = mat.cols * mat.channels();
    for (int y = 0; y < mat.rows; ++y) {
        auto* row = mat.ptr<std::uint8_t>(y);
        for (int x = 0; x < visible_cols; ++x) {
            row[x] = fixture_value(fixture, mat.cols, mat.rows, x, y);
        }
    }
}

void fill_fixture_gray(cv::Mat& mat, const std::string& fixture) {
    for (int y = 0; y < mat.rows; ++y) {
        auto* row = mat.ptr<std::uint8_t>(y);
        for (int x = 0; x < mat.cols; ++x) {
            row[x] = fixture_value(fixture, mat.cols, mat.rows, x, y);
        }
    }
}

template <typename F>
double time_ms(int warmup, int iterations, F&& f) {
    for (int i = 0; i < warmup; ++i) {
        f();
    }
    const auto start = Clock::now();
    for (int i = 0; i < iterations; ++i) {
        f();
    }
    const auto end = Clock::now();
    return std::chrono::duration<double, std::milli>(end - start).count() / iterations;
}

void add_bayer_compare_rows(
    const std::string& mode,
    const std::string& fixture,
    cv::Mat& bayer,
    cv::Mat& out3,
    cv::Mat& out4,
    int iterations,
    std::vector<Result>& out) {
    struct BayerCase {
        const char* input;
        const char* output;
        int code;
    };
    const BayerCase cases[] = {
        {"RGGB", "BGR3", cv::COLOR_BayerRGGB2BGR},
        {"RGGB", "RGB3", cv::COLOR_BayerRGGB2RGB},
        {"RGGB", "BG24", cv::COLOR_BayerRGGB2BGR},
        {"RGGB", "RG24", cv::COLOR_BayerRGGB2RGB},
        {"RGGB", "BGRA", cv::COLOR_BayerRGGB2BGRA},
        {"RGGB", "RGBA", cv::COLOR_BayerRGGB2RGBA},
        {"BGGR", "BGR3", cv::COLOR_BayerBGGR2BGR},
        {"BGGR", "RGB3", cv::COLOR_BayerBGGR2RGB},
        {"BGGR", "BG24", cv::COLOR_BayerBGGR2BGR},
        {"BGGR", "RG24", cv::COLOR_BayerBGGR2RGB},
        {"BGGR", "BGRA", cv::COLOR_BayerBGGR2BGRA},
        {"BGGR", "RGBA", cv::COLOR_BayerBGGR2RGBA},
        {"GBRG", "BGR3", cv::COLOR_BayerGBRG2BGR},
        {"GBRG", "RGB3", cv::COLOR_BayerGBRG2RGB},
        {"GBRG", "BG24", cv::COLOR_BayerGBRG2BGR},
        {"GBRG", "RG24", cv::COLOR_BayerGBRG2RGB},
        {"GBRG", "BGRA", cv::COLOR_BayerGBRG2BGRA},
        {"GBRG", "RGBA", cv::COLOR_BayerGBRG2RGBA},
        {"GRBG", "BGR3", cv::COLOR_BayerGRBG2BGR},
        {"GRBG", "RGB3", cv::COLOR_BayerGRBG2RGB},
        {"GRBG", "BG24", cv::COLOR_BayerGRBG2BGR},
        {"GRBG", "RG24", cv::COLOR_BayerGRBG2RGB},
        {"GRBG", "BGRA", cv::COLOR_BayerGRBG2BGRA},
        {"GRBG", "RGBA", cv::COLOR_BayerGRBG2RGBA},
    };
    for (const auto& item : cases) {
        cv::Mat& dst = std::string(item.output).find('A') == std::string::npos ? out3 : out4;
        const std::string operation = std::string("bayer_demosaic_bilinear_3x3_to_rgb:")
            + item.input + "->" + item.output;
        out.push_back({"color", operation, fixture, mode, time_ms(2, iterations, [&] {
            cv::cvtColor(bayer, dst, item.code);
        })});
    }
}

void run_mode(
    const std::string& mode,
    bool optimized,
    int width,
    int height,
    int iterations,
    const std::vector<std::string>& fixtures,
    std::vector<Result>& out) {
    cv::setUseOptimized(optimized);
    cv::setNumThreads(1);

    cv::Mat map_x(height, width, CV_32FC1);
    cv::Mat map_y(height, width, CV_32FC1);
    for (int y = 0; y < height; ++y) {
        float* mx = map_x.ptr<float>(y);
        float* my = map_y.ptr<float>(y);
        for (int x = 0; x < width; ++x) {
            mx[x] = static_cast<float>(x);
            my[x] = static_cast<float>(y);
        }
    }
    const cv::Mat affine_identity = (cv::Mat_<double>(2, 3) << 1.0, 0.0, 0.0, 0.0, 1.0, 0.0);
    const cv::Mat affine_translation = (cv::Mat_<double>(2, 3) << 1.0, 0.0, 1.0, 0.0, 1.0, 1.0);

    for (const auto& fixture : fixtures) {
        cv::Mat gray(height, width, CV_8UC1);
        cv::Mat gray2(height, width, CV_8UC1);
        cv::Mat mask(height, width, CV_8UC1);
        cv::Mat bgr(height, width, CV_8UC3);
        cv::Mat lab(height, width, CV_8UC3);
        cv::Mat bayer(height, width, CV_8UC1);
        cv::Mat out8(height, width, CV_8UC1);
        cv::Mat out3(height, width, CV_8UC3);
        cv::Mat out4(height, width, CV_8UC4);
        cv::Mat tmp(height, width, CV_8UC1);
        cv::Mat tmp2(height, width, CV_8UC1);
        cv::Mat half_mask(height / 2, width / 2, CV_8UC1);
        fill_fixture_gray(gray, fixture);
        gray2 = 255 - gray;
        fill_fixture_gray(mask, fixture);
        fill_fixture_bytes(bgr, fixture);
        fill_fixture_gray(bayer, fixture);
        cv::cvtColor(bgr, lab, cv::COLOR_BGR2Lab);

        auto add = [&](const char* crate_name, const char* operation, auto&& f) {
            out.push_back({crate_name, operation, fixture, mode, time_ms(2, iterations, f)});
        };

        add("mask", "threshold_gt", [&] { cv::threshold(gray, out8, 128, 255, cv::THRESH_BINARY); });
        add("mask", "threshold_ge", [&] { cv::compare(gray, 127, out8, cv::CMP_GT); });
        add("mask", "threshold_adaptive_mean", [&] {
            cv::adaptiveThreshold(gray, out8, 255, cv::ADAPTIVE_THRESH_MEAN_C, cv::THRESH_BINARY, 7, 5);
        });
        add("mask", "threshold_adaptive_gaussian", [&] {
            cv::adaptiveThreshold(gray, out8, 255, cv::ADAPTIVE_THRESH_GAUSSIAN_C, cv::THRESH_BINARY, 7, 5);
        });
        add("mask", "downscale", [&] {
            cv::resize(mask, half_mask, half_mask.size(), 0.0, 0.0, cv::INTER_AREA);
        });
        add("geometry", "resize_nearest", [&] {
            cv::resize(gray, half_mask, half_mask.size(), 0.0, 0.0, cv::INTER_NEAREST);
        });
        add("geometry", "resize_area", [&] {
            cv::resize(gray, half_mask, half_mask.size(), 0.0, 0.0, cv::INTER_AREA);
        });
        add("geometry", "resize_linear", [&] {
            cv::resize(gray, half_mask, half_mask.size(), 0.0, 0.0, cv::INTER_LINEAR);
        });
        add("filter", "blur_gaussian", [&] {
            cv::GaussianBlur(gray, out8, cv::Size(3, 3), 0.0, 0.0, cv::BORDER_REPLICATE);
        });
        add("filter", "blur_median", [&] { cv::medianBlur(gray, out8, 3); });
        add("filter", "filter_bilateral", [&] {
            cv::bilateralFilter(gray, out8, 3, 16.0, 1.5, cv::BORDER_REPLICATE);
        });
        add("filter", "difference_of_gaussians", [&] {
            cv::GaussianBlur(gray, tmp, cv::Size(3, 3), 0.0, 0.0, cv::BORDER_REPLICATE);
            cv::GaussianBlur(gray, tmp2, cv::Size(5, 5), 0.0, 0.0, cv::BORDER_REPLICATE);
            cv::absdiff(tmp, tmp2, out8);
        });
        add("filter", "unsharp_mask", [&] {
            cv::GaussianBlur(gray, tmp, cv::Size(3, 3), 0.0, 0.0, cv::BORDER_REPLICATE);
            cv::addWeighted(gray, 1.75, tmp, -0.75, 0.0, out8);
        });
        add("filter", "high_boost_sharpen", [&] {
            cv::GaussianBlur(gray, tmp, cv::Size(3, 3), 0.0, 0.0, cv::BORDER_REPLICATE);
            cv::addWeighted(gray, 1.5, tmp, -0.5, 0.0, out8);
        });
        add("motion", "absolute_difference", [&] { cv::absdiff(gray, gray2, out8); });
        add("motion", "scene_change", [&] {
            cv::absdiff(gray, gray2, tmp);
            volatile double score = cv::sum(tmp)[0];
            (void)score;
        });
        add("geometry", "remap_identity_nearest", [&] {
            cv::remap(gray, out8, map_x, map_y, cv::INTER_NEAREST, cv::BORDER_REPLICATE);
        });
        add("geometry", "warp_affine_identity_copy", [&] {
            cv::warpAffine(gray, out8, affine_identity, gray.size(), cv::INTER_NEAREST, cv::BORDER_REPLICATE);
        });
        add("geometry", "warp_affine_translation_nearest", [&] {
            cv::warpAffine(gray, out8, affine_translation, gray.size(), cv::INTER_NEAREST, cv::BORDER_REPLICATE);
        });
        add("color", "rgb_to_lab", [&] { cv::cvtColor(bgr, lab, cv::COLOR_BGR2Lab); });
        add("color", "lab_to_rgb", [&] { cv::cvtColor(lab, out3, cv::COLOR_Lab2BGR); });
        add_bayer_compare_rows(mode, fixture, bayer, out3, out4, iterations, out);
        cv::Mat contour_mask(height, width, CV_8UC1);
        fill_fixture_gray(contour_mask, fixture);
        out.push_back({"contour", "suzuki_abe_ccomp_border_following", fixture, mode, time_ms(2, iterations, [&] {
            std::vector<std::vector<cv::Point>> contours;
            std::vector<cv::Vec4i> hierarchy;
            cv::findContours(contour_mask.clone(), contours, hierarchy, cv::RETR_CCOMP, cv::CHAIN_APPROX_NONE);
        })});
    }
}

} // namespace

std::vector<std::string> parse_fixtures(int argc, char** argv) {
    if (argc <= 4) {
        return {"gradient", "random", "sparse", "dense", "equal_rows", "flat", "camera_frame"};
    }
    std::vector<std::string> fixtures;
    std::string value = argv[4];
    std::size_t start = 0;
    while (start <= value.size()) {
        const std::size_t comma = value.find(',', start);
        const std::string part = value.substr(start, comma == std::string::npos ? std::string::npos : comma - start);
        if (!part.empty()) {
            fixtures.push_back(part);
        }
        if (comma == std::string::npos) {
            break;
        }
        start = comma + 1;
    }
    return fixtures.empty()
        ? std::vector<std::string>{"gradient", "random", "sparse", "dense", "equal_rows", "flat", "camera_frame"}
        : fixtures;
}

int main(int argc, char** argv) {
    const int width = argc > 1 ? std::stoi(argv[1]) : 1920;
    const int height = argc > 2 ? std::stoi(argv[2]) : 1080;
    const int iterations = argc > 3 ? std::stoi(argv[3]) : 20;
    const auto fixtures = parse_fixtures(argc, argv);
    std::vector<Result> results;
    run_mode("opencv_optimized_single_thread", true, width, height, iterations, fixtures, results);
    run_mode("opencv_scalarish_single_thread", false, width, height, iterations, fixtures, results);

    std::cout << "# OpenCV Quick Compare\n\n";
    std::cout << "- OpenCV version: " << CV_VERSION << "\n";
    std::cout << "- Size: " << width << "x" << height << "\n";
    std::cout << "- Iterations: " << iterations << "\n";
    std::cout << "- Threads: 1\n\n";
    std::cout << "- Command:";
    for (int i = 0; i < argc; ++i) {
        std::cout << " " << argv[i];
    }
    std::cout << "\n\n";
    std::cout << "| Crate | Operation | Fixture | Mode | Time/iter | ns/px | MP/s |\n";
    std::cout << "| --- | --- | --- | --- | ---: | ---: | ---: |\n";
    std::cout << std::fixed << std::setprecision(3);
    for (const auto& result : results) {
        const double pixels = static_cast<double>(width) * static_cast<double>(height);
        const double ns_per_pixel = result.ms * 1'000'000.0 / pixels;
        const double mp_per_second = pixels / (result.ms * 1000.0);
        std::cout << "| " << result.crate_name << " | " << result.operation << " | "
                  << result.fixture << " | " << result.mode << " | " << result.ms << " ms | "
                  << ns_per_pixel << " | " << mp_per_second << " |\n";
    }
}
