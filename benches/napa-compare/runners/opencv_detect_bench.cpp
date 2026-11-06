// OpenCV 5 ArUco/AprilTag detection timing and per-frame dump for the tag comparison
// (benches/napa-compare: v3, corners printed to 4 decimals, one untimed warm-up call, ids read from a
// std::vector<int>: v2 read a cv::Mat with at<int>(i, 0), which OpenCV 5 fills as one row, so every
// marker of a frame was written with one id).
// (v2: the raw is mmapped, not preloaded; the v1 preload ran out of memory on the CM5.)
// Derived from tools/opencv_aruco_detector_timing.cpp (Eidos dev c38f5075): same detector
// call and default parameters, plus: all frames preloaded in memory before timing, a
// --refine switch, per-frame millisecond CSV (for p99/max), and a per-frame JSON-lines dump
// in the same shape as aruco_video_staged --jsonl.
//
// usage: opencv_detect_bench --raw FILE --width W --height H [--frames N]
//        [--refine none|subpix|contour|apriltag] [--threads N] [--dict 36h11]
//        --jsonl OUT.jsonl --ms-csv OUT.csv
#include <algorithm>
#include <chrono>
#include <cstdint>
#include <cstring>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <numeric>
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>
#include <string>
#include <vector>
#include <opencv2/core.hpp>
#include <opencv2/objdetect/aruco_detector.hpp>
#include <opencv2/objdetect/aruco_dictionary.hpp>

static std::string arg(int argc, char** argv, const std::string& name, const std::string& def = "") {
    for (int i = 1; i + 1 < argc; ++i)
        if (name == argv[i]) return argv[i + 1];
    return def;
}

int main(int argc, char** argv) {
    const std::string raw_path = arg(argc, argv, "--raw");
    const int width = std::stoi(arg(argc, argv, "--width", "1280"));
    const int height = std::stoi(arg(argc, argv, "--height", "800"));
    const size_t max_frames = std::stoul(arg(argc, argv, "--frames", "0"));
    const std::string refine = arg(argc, argv, "--refine", "none");
    const int threads = std::stoi(arg(argc, argv, "--threads", "1"));
    const std::string jsonl_path = arg(argc, argv, "--jsonl");
    const std::string ms_path = arg(argc, argv, "--ms-csv");

    cv::setNumThreads(threads);

    cv::aruco::DetectorParameters params;  // OpenCV defaults; the only change is the refinement method
    if (refine == "none") params.cornerRefinementMethod = cv::aruco::CORNER_REFINE_NONE;
    else if (refine == "subpix") params.cornerRefinementMethod = cv::aruco::CORNER_REFINE_SUBPIX;
    else if (refine == "contour") params.cornerRefinementMethod = cv::aruco::CORNER_REFINE_CONTOUR;
    else if (refine == "apriltag") params.cornerRefinementMethod = cv::aruco::CORNER_REFINE_APRILTAG;
    else { std::cerr << "bad --refine\n"; return 2; }

    if (!arg(argc, argv, "--error-correction", "").empty())
        params.errorCorrectionRate = std::stod(arg(argc, argv, "--error-correction"));  // diagnostic only
    cv::aruco::ArucoDetector detector(
        cv::aruco::getPredefinedDictionary(cv::aruco::DICT_APRILTAG_36h11), params);

    // The raw is mmapped read-only (tmpfs pages are shared, so no second copy in RAM).
    // Each frame is copied into one reused buffer before the timer starts, so the timed
    // call runs on a frame already in memory, as in aruco_video_staged.
    const size_t frame_bytes = static_cast<size_t>(width) * height;
    int fd = open(raw_path.c_str(), O_RDONLY);
    if (fd < 0) { std::cerr << "open " << raw_path << " failed\n"; return 1; }
    struct stat st;
    fstat(fd, &st);
    size_t n = static_cast<size_t>(st.st_size) / frame_bytes;
    if (max_frames && n > max_frames) n = max_frames;
    const uint8_t* map = static_cast<const uint8_t*>(mmap(nullptr, static_cast<size_t>(st.st_size), PROT_READ, MAP_SHARED, fd, 0));
    if (map == MAP_FAILED) { std::cerr << "mmap failed\n"; return 1; }

    std::ofstream jsonl;
    if (!jsonl_path.empty()) jsonl.open(jsonl_path);
    std::ofstream ms_csv;
    if (!ms_path.empty()) { ms_csv.open(ms_path); ms_csv << "frame,ms,detections\n"; }

    std::vector<double> ms;
    ms.reserve(n);
    size_t total = 0;
    std::vector<std::vector<cv::Point2f>> corners, rejected;
    std::vector<int> ids;
    cv::Mat gray(height, width, CV_8UC1);
    if (n > 0) {  // one untimed warm-up call on frame 0
        std::memcpy(gray.data, map, frame_bytes);
        detector.detectMarkers(gray, corners, ids, rejected);
    }
    for (size_t f = 0; f < n; ++f) {
        std::memcpy(gray.data, map + f * frame_bytes, frame_bytes);  // untimed: frame is in memory
        corners.clear(); rejected.clear(); ids.clear();
        auto t0 = std::chrono::steady_clock::now();
        detector.detectMarkers(gray, corners, ids, rejected);
        auto t1 = std::chrono::steady_clock::now();
        const double m = std::chrono::duration<double, std::milli>(t1 - t0).count();
        ms.push_back(m);
        total += corners.size();
        if (ms_csv) ms_csv << f << "," << std::fixed << std::setprecision(4) << m << "," << corners.size() << "\n";
        if (jsonl) {
            jsonl << "{\"frame\":" << f << ",\"markers\":[";
            for (size_t i = 0; i < corners.size(); ++i) {
                if (i) jsonl << ",";
                jsonl << "{\"id\":" << ids[i] << ",\"corners\":[";
                for (int j = 0; j < 4; ++j) {
                    if (j) jsonl << ",";
                    jsonl << "[" << std::fixed << std::setprecision(4) << corners[i][j].x << ","
                          << corners[i][j].y << "]";
                }
                jsonl << "]}";
            }
            jsonl << "]}\n";
        }
    }
    std::vector<double> s = ms;
    std::sort(s.begin(), s.end());
    auto pct = [&](double p) { return s.empty() ? 0.0 : s[std::min(s.size() - 1, static_cast<size_t>(p * (s.size() - 1) + 0.5))]; };
    std::cout << std::fixed << std::setprecision(3)
              << "frames " << n << " refine " << refine << " threads " << cv::getNumThreads()
              << " p50 " << pct(0.50) << " p99 " << pct(0.99) << " max " << (s.empty() ? 0.0 : s.back())
              << " mean " << (s.empty() ? 0.0 : std::accumulate(s.begin(), s.end(), 0.0) / s.size())
              << " detections " << total << "\n";
    return 0;
}
