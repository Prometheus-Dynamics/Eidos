#include <algorithm>
#include <cmath>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <opencv2/imgproc.hpp>
#include <string>
#include <vector>

static std::string arg_value(const std::vector<std::string>& args, const std::string& name) {
    for (size_t i = 0; i + 1 < args.size(); ++i) {
        if (args[i] == name) return args[i + 1];
    }
    return {};
}

int main(int argc, char** argv) {
    std::vector<std::string> args(argv + 1, argv + argc);
    const std::string raw_path = arg_value(args, "--mask-raw");
    const std::string out_path = arg_value(args, "--out");
    const int width = std::stoi(arg_value(args, "--width"));
    const int height = std::stoi(arg_value(args, "--height"));
    const int max_frames = arg_value(args, "--max-frames").empty() ? 0 : std::stoi(arg_value(args, "--max-frames"));

    std::ifstream input(raw_path, std::ios::binary);
    if (!input) {
        std::cerr << "failed to open " << raw_path << "\n";
        return 1;
    }

    std::ostream* out = &std::cout;
    std::ofstream file;
    if (!out_path.empty()) {
        file.open(out_path);
        out = &file;
    }
    *out << "frame,index,x,y,width,height,points,area,perimeter\n";

    std::vector<uint8_t> raw(static_cast<size_t>(width) * static_cast<size_t>(height));
    cv::Mat mask(height, width, CV_8UC1);
    std::vector<std::vector<cv::Point>> contours;
    int frame = 0;
    while (input.read(reinterpret_cast<char*>(raw.data()), static_cast<std::streamsize>(raw.size()))) {
        std::memcpy(mask.data, raw.data(), raw.size());
        contours.clear();
        cv::findContours(mask, contours, cv::RETR_EXTERNAL, cv::CHAIN_APPROX_SIMPLE);
        for (size_t index = 0; index < contours.size(); ++index) {
            const auto& contour = contours[index];
            const cv::Rect bounds = cv::boundingRect(contour);
            *out << frame << "," << index << "," << bounds.x << "," << bounds.y << ","
                 << bounds.width << "," << bounds.height << "," << contour.size() << ","
                 << std::abs(cv::contourArea(contour)) << "," << cv::arcLength(contour, true)
                 << "\n";
        }
        ++frame;
        if (max_frames > 0 && frame >= max_frames) break;
    }
    return 0;
}
