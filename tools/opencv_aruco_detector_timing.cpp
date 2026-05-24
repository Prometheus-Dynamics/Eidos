#include <algorithm>
#include <chrono>
#include <cstdint>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <numeric>
#include <opencv2/core.hpp>
#include <opencv2/objdetect/aruco_detector.hpp>
#include <opencv2/objdetect/aruco_dictionary.hpp>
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

static cv::aruco::PredefinedDictionaryType dictionary_from_name(const std::string& name) {
    if (name.empty() || name == "april_36h11" || name == "DICT_APRILTAG_36h11") {
        return cv::aruco::DICT_APRILTAG_36h11;
    }
    if (name == "april_36h10" || name == "DICT_APRILTAG_36h10") {
        return cv::aruco::DICT_APRILTAG_36h10;
    }
    if (name == "aruco_4x4_50" || name == "DICT_4X4_50") {
        return cv::aruco::DICT_4X4_50;
    }
    if (name == "aruco_5x5_100" || name == "DICT_5X5_100") {
        return cv::aruco::DICT_5X5_100;
    }
    if (name == "aruco_6x6_250" || name == "DICT_6X6_250") {
        return cv::aruco::DICT_6X6_250;
    }
    std::cerr << "unknown dictionary `" << name << "`, using april_36h11\n";
    return cv::aruco::DICT_APRILTAG_36h11;
}

static double percentile(std::vector<double> values, double pct) {
    if (values.empty()) return 0.0;
    std::sort(values.begin(), values.end());
    const size_t index =
        std::min(values.size() - 1, static_cast<size_t>(((values.size() - 1) * pct + 99.0) / 100.0));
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
    return static_cast<double>(std::accumulate(counts.values.begin(), counts.values.end(), size_t{0})) /
           counts.values.size();
}

static void write_sample_row(std::ostream& out, const std::string& name, const Samples& samples) {
    std::vector<double> sorted = samples.ms;
    std::sort(sorted.begin(), sorted.end());
    const double max = sorted.empty() ? 0.0 : sorted.back();
    out << "| " << name << " | " << std::fixed << std::setprecision(3) << avg(samples.ms)
        << " ms | " << percentile(samples.ms, 50.0) << " ms | " << percentile(samples.ms, 95.0)
        << " ms | " << max << " ms |\n";
}

static void write_count_row(std::ostream& out, const std::string& name, const Counts& counts) {
    out << "| " << name << " | " << min_count(counts) << " | " << std::fixed
        << std::setprecision(2) << avg_count(counts) << " | " << max_count(counts) << " |\n";
}

int main(int argc, char** argv) {
    std::vector<std::string> args(argv + 1, argv + argc);
    const std::string raw_path = arg_value(args, "--raw-gray");
    const std::string out_path = arg_value(args, "--out");
    const std::string csv_path = arg_value(args, "--csv");
    const std::string dict_name = arg_value(args, "--dictionary");
    const int width = std::stoi(arg_value(args, "--width"));
    const int height = std::stoi(arg_value(args, "--height"));
    const int max_frames =
        arg_value(args, "--max-frames").empty() ? 0 : std::stoi(arg_value(args, "--max-frames"));

    std::ifstream input(raw_path, std::ios::binary);
    if (!input) {
        std::cerr << "failed to open " << raw_path << "\n";
        return 1;
    }

    cv::aruco::DetectorParameters params;
    cv::aruco::ArucoDetector detector(
        cv::aruco::getPredefinedDictionary(dictionary_from_name(dict_name)), params);

    std::vector<uint8_t> raw(static_cast<size_t>(width) * static_cast<size_t>(height));
    cv::Mat gray(height, width, CV_8UC1);
    std::vector<std::vector<cv::Point2f>> corners;
    std::vector<std::vector<cv::Point2f>> rejected;
    cv::Mat ids;

    Samples detect;
    Counts detections, rejected_candidates;
    int frames = 0;
    std::ofstream csv;
    if (!csv_path.empty()) {
        csv.open(csv_path);
        csv << "frame,detections,ids,corners\n";
    }

    while (input.read(reinterpret_cast<char*>(raw.data()), static_cast<std::streamsize>(raw.size()))) {
        std::memcpy(gray.data, raw.data(), raw.size());
        corners.clear();
        rejected.clear();
        ids.release();

        auto start = std::chrono::steady_clock::now();
        detector.detectMarkers(gray, corners, ids, rejected);
        detect.push(std::chrono::steady_clock::now() - start);

        detections.push(corners.size());
        rejected_candidates.push(rejected.size());
        if (csv) {
            csv << frames << "," << corners.size() << ",";
            if (!ids.empty()) {
                for (int i = 0; i < ids.rows; ++i) {
                    if (i > 0) csv << ";";
                    csv << ids.at<int>(i, 0);
                }
            }
            csv << ",";
            for (size_t i = 0; i < corners.size(); ++i) {
                if (i > 0) csv << ";";
                for (size_t j = 0; j < corners[i].size(); ++j) {
                    if (j > 0) csv << "|";
                    csv << std::fixed << std::setprecision(2) << corners[i][j].x << ":"
                        << corners[i][j].y;
                }
            }
            csv << "\n";
        }
        ++frames;
        if (max_frames > 0 && frames >= max_frames) break;
    }

    std::ostream* out = &std::cout;
    std::ofstream file;
    if (!out_path.empty()) {
        file.open(out_path);
        out = &file;
    }

    *out << "# OpenCV ArUco Detector Timing\n\n";
    *out << "- source: `" << raw_path << "`\n";
    *out << "- size: " << width << "x" << height << "\n";
    *out << "- frames: " << frames << "\n";
    *out << "- dictionary: `" << (dict_name.empty() ? "april_36h11" : dict_name) << "`\n\n";
    *out << "| Stage | Avg | P50 | P95 | Max |\n";
    *out << "| --- | ---: | ---: | ---: | ---: |\n";
    write_sample_row(*out, "detectMarkers", detect);
    *out << "\n| Count | Min | Avg | Max |\n";
    *out << "| --- | ---: | ---: | ---: |\n";
    write_count_row(*out, "detections", detections);
    write_count_row(*out, "rejected_candidates", rejected_candidates);
    return 0;
}
