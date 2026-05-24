#include <algorithm>
#include <chrono>
#include <cstdint>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <numeric>
#include <opencv2/imgproc.hpp>
#include <string>
#include <vector>

struct Samples {
    std::vector<double> ms;

    void push(std::chrono::steady_clock::duration d) {
        ms.push_back(std::chrono::duration<double, std::milli>(d).count());
    }
};

struct Counts {
    std::vector<size_t> values;
    void push(size_t value) { values.push_back(value); }
};

static std::string arg_value(const std::vector<std::string>& args, const std::string& name) {
    for (size_t i = 0; i + 1 < args.size(); ++i) {
        if (args[i] == name) return args[i + 1];
    }
    return {};
}

static double percentile(std::vector<double> values, double pct) {
    if (values.empty()) return 0.0;
    std::sort(values.begin(), values.end());
    const size_t index = std::min(values.size() - 1, static_cast<size_t>(((values.size() - 1) * pct + 99.0) / 100.0));
    return values[index];
}

static double avg(const std::vector<double>& values) {
    if (values.empty()) return 0.0;
    return std::accumulate(values.begin(), values.end(), 0.0) / values.size();
}

static size_t min_count(const Counts& counts) {
    if (counts.values.empty()) return 0;
    return *std::min_element(counts.values.begin(), counts.values.end());
}

static size_t max_count(const Counts& counts) {
    if (counts.values.empty()) return 0;
    return *std::max_element(counts.values.begin(), counts.values.end());
}

static double avg_count(const Counts& counts) {
    if (counts.values.empty()) return 0.0;
    return static_cast<double>(std::accumulate(counts.values.begin(), counts.values.end(), size_t{0})) / counts.values.size();
}

static void write_sample_row(std::ostream& out, const std::string& name, const Samples& samples) {
    std::vector<double> sorted = samples.ms;
    std::sort(sorted.begin(), sorted.end());
    const double max = sorted.empty() ? 0.0 : sorted.back();
    out << "| " << name << " | " << std::fixed << std::setprecision(3)
        << avg(samples.ms) << " ms | " << percentile(samples.ms, 50.0) << " ms | "
        << percentile(samples.ms, 95.0) << " ms | " << max << " ms |\n";
}

static void write_count_row(std::ostream& out, const std::string& name, const Counts& counts) {
    out << "| " << name << " | " << min_count(counts) << " | " << std::fixed << std::setprecision(2)
        << avg_count(counts) << " | " << max_count(counts) << " |\n";
}

int main(int argc, char** argv) {
    std::vector<std::string> args(argv + 1, argv + argc);
    const std::string raw_path = arg_value(args, "--raw-gray");
    const std::string out_path = arg_value(args, "--out");
    const std::string mask_raw_out = arg_value(args, "--mask-raw-out");
    const int width = std::stoi(arg_value(args, "--width"));
    const int height = std::stoi(arg_value(args, "--height"));
    const int max_frames = arg_value(args, "--max-frames").empty() ? 0 : std::stoi(arg_value(args, "--max-frames"));
    const int block_size = arg_value(args, "--block-size").empty() ? 7 : std::stoi(arg_value(args, "--block-size"));
    const double c = arg_value(args, "--c").empty() ? 7.0 : std::stod(arg_value(args, "--c"));
    const double epsilon_factor = arg_value(args, "--epsilon").empty() ? 0.05 : std::stod(arg_value(args, "--epsilon"));

    std::ifstream input(raw_path, std::ios::binary);
    if (!input) {
        std::cerr << "failed to open " << raw_path << "\n";
        return 1;
    }

    std::vector<uint8_t> raw(static_cast<size_t>(width) * static_cast<size_t>(height));
    cv::Mat gray(height, width, CV_8UC1);
    cv::Mat mask;
    std::vector<std::vector<cv::Point>> contours;
    std::vector<cv::Point> approx;

    Samples threshold, find_contours, simplify_filter, total;
    Counts foreground, contour_count, contour_points, accepted, rejected;
    int frames = 0;
    std::ofstream mask_writer;
    if (!mask_raw_out.empty()) mask_writer.open(mask_raw_out, std::ios::binary);

    while (input.read(reinterpret_cast<char*>(raw.data()), static_cast<std::streamsize>(raw.size()))) {
        std::memcpy(gray.data, raw.data(), raw.size());
        const auto total_start = std::chrono::steady_clock::now();

        auto start = std::chrono::steady_clock::now();
        cv::adaptiveThreshold(gray, mask, 255.0, cv::ADAPTIVE_THRESH_MEAN_C, cv::THRESH_BINARY_INV, block_size, c);
        threshold.push(std::chrono::steady_clock::now() - start);
        foreground.push(static_cast<size_t>(cv::countNonZero(mask)));
        if (mask_writer) {
            mask_writer.write(reinterpret_cast<const char*>(mask.data), static_cast<std::streamsize>(mask.total()));
        }

        start = std::chrono::steady_clock::now();
        contours.clear();
        cv::findContours(mask, contours, cv::RETR_EXTERNAL, cv::CHAIN_APPROX_SIMPLE);
        find_contours.push(std::chrono::steady_clock::now() - start);
        contour_count.push(contours.size());
        size_t point_count = 0;
        for (const auto& contour : contours) point_count += contour.size();
        contour_points.push(point_count);

        start = std::chrono::steady_clock::now();
        size_t accepted_count = 0;
        size_t rejected_count = 0;
        for (const auto& contour : contours) {
            if (contour.size() < 4) {
                ++rejected_count;
                continue;
            }
            const cv::Rect bounds = cv::boundingRect(contour);
            if (bounds.width < 4 || bounds.height < 4) {
                ++rejected_count;
                continue;
            }
            const double perimeter = cv::arcLength(contour, true);
            approx.clear();
            cv::approxPolyDP(contour, approx, std::max(1.0, perimeter * epsilon_factor), true);
            if (approx.size() == 4 && cv::isContourConvex(approx) && std::abs(cv::contourArea(approx)) > 0.0) {
                ++accepted_count;
            } else {
                ++rejected_count;
            }
        }
        simplify_filter.push(std::chrono::steady_clock::now() - start);
        accepted.push(accepted_count);
        rejected.push(rejected_count);
        total.push(std::chrono::steady_clock::now() - total_start);

        ++frames;
        if (max_frames > 0 && frames >= max_frames) break;
    }

    std::ostream* out = &std::cout;
    std::ofstream file;
    if (!out_path.empty()) {
        file.open(out_path);
        out = &file;
    }
    *out << "# OpenCV ArUco-Like Stage Breakdown\n\n";
    *out << "- source: `" << raw_path << "`\n";
    *out << "- size: " << width << "x" << height << "\n";
    *out << "- frames: " << frames << "\n";
    *out << "- threshold: adaptive mean binary_inv block_size=" << block_size << " C=" << c << "\n";
    *out << "- contours: RETR_EXTERNAL CHAIN_APPROX_SIMPLE\n";
    *out << "- approx: approxPolyDP epsilon=max(1, perimeter*" << epsilon_factor << ")\n\n";
    *out << "| Stage | Avg | P50 | P95 | Max |\n";
    *out << "| --- | ---: | ---: | ---: | ---: |\n";
    write_sample_row(*out, "adaptive_threshold", threshold);
    write_sample_row(*out, "find_contours", find_contours);
    write_sample_row(*out, "approx_filter", simplify_filter);
    write_sample_row(*out, "total_no_decode", total);
    *out << "\n| Count | Min | Avg | Max |\n";
    *out << "| --- | ---: | ---: | ---: |\n";
    write_count_row(*out, "mask_foreground_pixels", foreground);
    write_count_row(*out, "contours", contour_count);
    write_count_row(*out, "contour_points", contour_points);
    write_count_row(*out, "accepted_quads", accepted);
    write_count_row(*out, "rejected_contours", rejected);
    return 0;
}
