#include <opencv2/imgproc.hpp>
#include <opencv2/core.hpp>

#include <algorithm>
#include <chrono>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <cmath>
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

void fill_gray(cv::Mat& mat) {
    for (int y = 0; y < mat.rows; ++y) {
        auto* row = mat.ptr<std::uint8_t>(y);
        for (int x = 0; x < mat.cols; ++x) {
            row[x] = static_cast<std::uint8_t>((x * 13 + y * 7) & 0xff);
        }
    }
}

void fill_bgr(cv::Mat& mat) {
    for (int y = 0; y < mat.rows; ++y) {
        auto* row = mat.ptr<cv::Vec3b>(y);
        for (int x = 0; x < mat.cols; ++x) {
            row[x] = cv::Vec3b(
                static_cast<std::uint8_t>((x * 5 + y * 3) & 0xff),
                static_cast<std::uint8_t>((x * 11 + y * 7) & 0xff),
                static_cast<std::uint8_t>((x * 17 + y * 13) & 0xff));
        }
    }
}

void fill_bayer(cv::Mat& mat) {
    for (int y = 0; y < mat.rows; ++y) {
        auto* row = mat.ptr<std::uint8_t>(y);
        for (int x = 0; x < mat.cols; ++x) {
            row[x] = static_cast<std::uint8_t>((x * 19 + y * 23) & 0xff);
        }
    }
}

void fill_mask(cv::Mat& mat) {
    mat.setTo(0);
    for (int y = 32; y < mat.rows - 32; y += 96) {
        for (int x = 32; x < mat.cols - 32; x += 128) {
            cv::rectangle(mat, cv::Rect(x, y, 48, 36), cv::Scalar(255), cv::FILLED);
        }
    }
}

std::uint32_t noise_u32(std::uint32_t seed, int x, int y) {
    std::uint32_t value = seed ^ static_cast<std::uint32_t>(x) * 0x45d9f3bu
        ^ static_cast<std::uint32_t>(y) * 0x119de1f3u;
    value ^= value >> 16;
    value *= 0x7feb352du;
    value ^= value >> 15;
    value *= 0x846ca68bu;
    return value ^ (value >> 16);
}

void fill_mask_fixture(cv::Mat& mat, const std::string& fixture) {
    if (fixture == "random") {
        for (int y = 0; y < mat.rows; ++y) {
            auto* row = mat.ptr<std::uint8_t>(y);
            for (int x = 0; x < mat.cols; ++x) {
                row[x] = static_cast<std::uint8_t>(noise_u32(0xE1D02026u, x, y) & 0xffu);
            }
        }
        return;
    }
    if (fixture == "sparse") {
        mat.setTo(0);
        const int x0 = mat.cols / 4;
        const int y0 = mat.rows / 4;
        const int w = std::max(mat.cols / 6, 1);
        const int h = std::max(mat.rows / 6, 1);
        cv::rectangle(mat, cv::Rect(x0, y0, w, h), cv::Scalar(255), cv::FILLED);
        return;
    }
    if (fixture == "dense") {
        for (int y = 0; y < mat.rows; ++y) {
            auto* row = mat.ptr<std::uint8_t>(y);
            for (int x = 0; x < mat.cols; ++x) {
                row[x] = (((x / 8) + (y / 8)) % 2 == 0) ? 16 : 240;
            }
        }
        return;
    }
    if (fixture == "camera_frame") {
        const float cx = static_cast<float>(mat.cols) * 0.42f;
        const float cy = static_cast<float>(mat.rows) * 0.38f;
        const float radius = static_cast<float>(std::max(std::min(mat.cols, mat.rows), 1)) * 0.45f;
        for (int y = 0; y < mat.rows; ++y) {
            auto* row = mat.ptr<std::uint8_t>(y);
            for (int x = 0; x < mat.cols; ++x) {
                const float dx = static_cast<float>(x) - cx;
                const float dy = static_cast<float>(y) - cy;
                const float distance = std::sqrt(dx * dx + dy * dy);
                if (distance >= std::max(radius, 0.001f)) {
                    row[x] = 24;
                } else {
                    const float t = 1.0f - distance / std::max(radius, 0.001f);
                    row[x] = static_cast<std::uint8_t>(24 + static_cast<int>(200.0f * t));
                }
            }
        }
        return;
    }
    fill_mask(mat);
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

void run_mode(const std::string& mode, bool optimized, int width, int height, int iterations, std::vector<Result>& out) {
    cv::setUseOptimized(optimized);
    cv::setNumThreads(1);

    cv::Mat gray(height, width, CV_8UC1);
    cv::Mat gray2(height, width, CV_8UC1);
    cv::Mat mask(height, width, CV_8UC1);
    cv::Mat bgr(height, width, CV_8UC3);
    cv::Mat lab(height, width, CV_8UC3);
    cv::Mat bayer(height, width, CV_8UC1);
    cv::Mat out8(height, width, CV_8UC1);
    cv::Mat out3(height, width, CV_8UC3);
    cv::Mat tmp(height, width, CV_8UC1);
    cv::Mat tmp2(height, width, CV_8UC1);
    cv::Mat half_mask(height / 2, width / 2, CV_8UC1);
    fill_gray(gray);
    gray2 = 255 - gray;
    fill_mask(mask);
    fill_bgr(bgr);
    fill_bayer(bayer);
    cv::cvtColor(bgr, lab, cv::COLOR_BGR2Lab);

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

    auto add = [&](const char* crate_name, const char* operation, auto&& f) {
        out.push_back({crate_name, operation, "gradient", mode, time_ms(2, iterations, f)});
    };

    add("mask", "threshold", [&] { cv::threshold(gray, out8, 128, 255, cv::THRESH_BINARY); });
    add("mask", "threshold_adaptive_mean", [&] {
        cv::adaptiveThreshold(gray, out8, 255, cv::ADAPTIVE_THRESH_MEAN_C, cv::THRESH_BINARY, 7, 5);
    });
    add("mask", "threshold_adaptive_gaussian", [&] {
        cv::adaptiveThreshold(gray, out8, 255, cv::ADAPTIVE_THRESH_GAUSSIAN_C, cv::THRESH_BINARY, 7, 5);
    });
    add("mask", "downscale", [&] {
        cv::resize(mask, half_mask, half_mask.size(), 0.0, 0.0, cv::INTER_AREA);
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
    add("geometry", "remap", [&] {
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
    add("color", "bayer_demosaic_to_rgb", [&] { cv::cvtColor(bayer, out3, cv::COLOR_BayerRG2BGR); });
    for (const std::string fixture : {"random", "camera_frame", "sparse", "dense"}) {
        cv::Mat contour_mask(height, width, CV_8UC1);
        fill_mask_fixture(contour_mask, fixture);
        out.push_back({"contour", "connected_component_boundaries", fixture, mode, time_ms(2, iterations, [&] {
            std::vector<std::vector<cv::Point>> contours;
            std::vector<cv::Vec4i> hierarchy;
            cv::findContours(contour_mask.clone(), contours, hierarchy, cv::RETR_CCOMP, cv::CHAIN_APPROX_NONE);
        })});
    }
}

} // namespace

int main(int argc, char** argv) {
    const int width = argc > 1 ? std::stoi(argv[1]) : 1920;
    const int height = argc > 2 ? std::stoi(argv[2]) : 1080;
    const int iterations = argc > 3 ? std::stoi(argv[3]) : 20;
    std::vector<Result> results;
    run_mode("opencv_optimized_single_thread", true, width, height, iterations, results);
    run_mode("opencv_scalarish_single_thread", false, width, height, iterations, results);

    std::cout << "# OpenCV Quick Compare\n\n";
    std::cout << "- OpenCV version: " << CV_VERSION << "\n";
    std::cout << "- Size: " << width << "x" << height << "\n";
    std::cout << "- Iterations: " << iterations << "\n";
    std::cout << "- Threads: 1\n\n";
    std::cout << "| Crate | Operation | Fixture | Mode | Time/iter |\n";
    std::cout << "| --- | --- | --- | --- | ---: |\n";
    std::cout << std::fixed << std::setprecision(3);
    for (const auto& result : results) {
        std::cout << "| " << result.crate_name << " | " << result.operation << " | "
                  << result.fixture << " | " << result.mode << " | " << result.ms << " ms |\n";
    }
}
