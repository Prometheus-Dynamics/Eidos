#include <algorithm>
#include <chrono>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <numeric>
#include <string>
#include <vector>

#include <opencv2/core.hpp>
#include <opencv2/imgproc.hpp>

namespace {

struct FrameSpec {
    std::string label;
    std::string path;
    int width = 0;
    int height = 0;
};

std::vector<unsigned char> read_file(const std::string& path) {
    std::ifstream file(path, std::ios::binary);
    if (!file) {
        throw std::runtime_error("failed to open " + path);
    }
    file.seekg(0, std::ios::end);
    const auto size = file.tellg();
    file.seekg(0, std::ios::beg);
    std::vector<unsigned char> data(static_cast<std::size_t>(size));
    file.read(reinterpret_cast<char*>(data.data()), size);
    if (!file) {
        throw std::runtime_error("failed to read " + path);
    }
    return data;
}

std::vector<FrameSpec> default_cap_g5_frames(const std::string& root) {
    std::vector<FrameSpec> frames;
    for (int i = 1; i <= 22; ++i) {
        char label[32];
        std::snprintf(label, sizeof(label), "cap%03d", i);
        frames.push_back({label, root + "/" + label + ".gray.raw", 1280, 720});
    }
    for (int i = 1; i <= 9; ++i) {
        char label[32];
        std::snprintf(label, sizeof(label), "g5-cap%03d", i);
        frames.push_back({label, root + "/" + label + ".gray.raw", 1280, 720});
    }
    return frames;
}

double percentile(std::vector<double> values, double p) {
    if (values.empty()) {
        return 0.0;
    }
    std::sort(values.begin(), values.end());
    const double pos = (static_cast<double>(values.size() - 1) * p);
    const auto index = static_cast<std::size_t>(pos + 0.5);
    return values[std::min(index, values.size() - 1)];
}

}  // namespace

int main(int argc, char** argv) {
    try {
        std::string root = "/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605";
        int kernel_size = 41;
        int threshold = 12;
        int repeats = 100;
        bool per_frame = false;
        for (int i = 1; i < argc; ++i) {
            const std::string arg = argv[i];
            auto next = [&]() -> std::string {
                if (i + 1 >= argc) {
                    throw std::runtime_error("missing value after " + arg);
                }
                return argv[++i];
            };
            if (arg == "--root") {
                root = next();
            } else if (arg == "--kernel") {
                kernel_size = std::stoi(next());
            } else if (arg == "--threshold") {
                threshold = std::stoi(next());
            } else if (arg == "--repeats") {
                repeats = std::stoi(next());
            } else if (arg == "--per-frame") {
                per_frame = true;
            } else {
                throw std::runtime_error("unknown arg " + arg);
            }
        }

        const auto frames = default_cap_g5_frames(root);
        const cv::Mat kernel =
            cv::getStructuringElement(cv::MORPH_RECT, cv::Size(kernel_size, kernel_size));
        std::vector<std::vector<unsigned char>> buffers;
        buffers.reserve(frames.size());
        std::vector<cv::Mat> images;
        images.reserve(frames.size());
        for (const auto& frame : frames) {
            auto data = read_file(frame.path);
            const auto expected = static_cast<std::size_t>(frame.width * frame.height);
            if (data.size() != expected) {
                throw std::runtime_error(frame.label + " size mismatch");
            }
            buffers.push_back(std::move(data));
            images.emplace_back(frame.height, frame.width, CV_8UC1, buffers.back().data());
        }

        cv::Mat blackhat;
        cv::Mat mask;
        for (const auto& image : images) {
            cv::morphologyEx(image, blackhat, cv::MORPH_BLACKHAT, kernel);
            cv::threshold(blackhat, mask, threshold - 1, 255, cv::THRESH_BINARY);
        }

        std::vector<double> samples_us;
        samples_us.reserve(static_cast<std::size_t>(repeats) * images.size());
        std::vector<std::vector<double>> by_frame(images.size());
        std::uint64_t checksum = 0;
        for (int r = 0; r < repeats; ++r) {
            for (std::size_t i = 0; i < images.size(); ++i) {
                const auto start = std::chrono::steady_clock::now();
                cv::morphologyEx(images[i], blackhat, cv::MORPH_BLACKHAT, kernel);
                cv::threshold(blackhat, mask, threshold - 1, 255, cv::THRESH_BINARY);
                const auto end = std::chrono::steady_clock::now();
                const double us =
                    std::chrono::duration<double, std::micro>(end - start).count();
                samples_us.push_back(us);
                by_frame[i].push_back(us);
                checksum += static_cast<std::uint64_t>(cv::countNonZero(mask));
            }
        }

        const double sum = std::accumulate(samples_us.begin(), samples_us.end(), 0.0);
        const double avg = samples_us.empty() ? 0.0 : sum / samples_us.size();
        std::cout << "frames=" << images.size() << " repeats=" << repeats
                  << " samples=" << samples_us.size() << " kernel=" << kernel_size
                  << " threshold=" << threshold << " checksum=" << checksum << "\n";
        std::cout << "avg_us=" << avg << " p50_us=" << percentile(samples_us, 0.50)
                  << " p90_us=" << percentile(samples_us, 0.90)
                  << " p95_us=" << percentile(samples_us, 0.95)
                  << " p99_us=" << percentile(samples_us, 0.99)
                  << " max_us=" << percentile(samples_us, 1.00) << "\n";

        if (per_frame) {
            std::cout << "label,avg_us,p50_us,p95_us,max_us\n";
            for (std::size_t i = 0; i < frames.size(); ++i) {
                const double frame_sum =
                    std::accumulate(by_frame[i].begin(), by_frame[i].end(), 0.0);
                const double frame_avg =
                    by_frame[i].empty() ? 0.0 : frame_sum / by_frame[i].size();
                std::cout << frames[i].label << "," << frame_avg << ","
                          << percentile(by_frame[i], 0.50) << ","
                          << percentile(by_frame[i], 0.95) << ","
                          << percentile(by_frame[i], 1.00) << "\n";
            }
        }
        return 0;
    } catch (const std::exception& err) {
        std::cerr << "error: " << err.what() << "\n";
        return 1;
    }
}
