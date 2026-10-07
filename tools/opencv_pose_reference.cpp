// OpenCV square-tag poses for the synthetic cases written by
// `cargo run -p eidos-calibration --example pnp_opencv_compare -- cases`.
//
//   opencv_pose_reference <cases.csv> <out.csv> [reps]
//
// Per case and method: the pose (R row-major, t) in OpenCV's IPPE_SQUARE
// object frame (y up, z out of the marker) and the mean time per call
// over `reps` repetitions (default 200).
//
// Pinhole cases: solvePnP(SOLVEPNP_IPPE_SQUARE) on the distorted pixels
// with the 8-coefficient distortion (OpenCV undistorts internally), then
// also solvePnPRefineLM in the distorted image.
// Fisheye cases: cv::fisheye::undistortPoints (equidistant k1..k4) to
// normalized points, then solvePnP(SOLVEPNP_IPPE_SQUARE) with an identity
// camera matrix; also solvePnPRefineLM on those normalized points (OpenCV
// has no fisheye-model LM refinement), and cv::fisheye::solvePnP.
//
// Build, with P the OpenCV 5 install prefix (scripts/build-opencv5-reference.sh):
//   g++ -O2 -std=c++17 tools/opencv_pose_reference.cpp -I$P/include/opencv5
//       -L$P/lib64 -Wl,-rpath,$P/lib64 -lopencv_geometry -lopencv_imgproc
//       -lopencv_core -o opencv_pose_reference
#include <chrono>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

#include <opencv2/core.hpp>
#include <opencv2/geometry.hpp>

struct Case {
    long id;
    std::string lens;
    double fx, fy, cx, cy, k1, k2, k3, k4, k5, k6, p1, p2, side;
    double uv[8];
};

static std::vector<Case> read_cases(const std::string& path) {
    std::ifstream in(path);
    std::string line;
    std::getline(in, line);
    std::vector<Case> cases;
    while (std::getline(in, line)) {
        std::stringstream ss(line);
        std::string field;
        std::vector<std::string> fields;
        while (std::getline(ss, field, ',')) fields.push_back(field);
        if (fields.size() < 24) continue;
        Case c;
        c.id = std::stol(fields[0]);
        c.lens = fields[1];
        double* dst[] = {&c.fx, &c.fy, &c.cx, &c.cy, &c.k1, &c.k2, &c.k3,
                         &c.k4, &c.k5, &c.k6, &c.p1, &c.p2, &c.side};
        for (int i = 0; i < 13; ++i) *dst[i] = std::stod(fields[3 + i]);
        for (int i = 0; i < 8; ++i) c.uv[i] = std::stod(fields[16 + i]);
        cases.push_back(c);
    }
    return cases;
}

struct Result {
    bool ok;
    cv::Mat rvec, tvec;
};

static void write_row(std::ofstream& out, long id, const char* method, const Result& r, double ns) {
    double R[9] = {0}, t[3] = {0};
    if (r.ok) {
        cv::Mat Rm;
        cv::Rodrigues(r.rvec, Rm);
        for (int i = 0; i < 9; ++i) R[i] = Rm.at<double>(i / 3, i % 3);
        for (int i = 0; i < 3; ++i) t[i] = r.tvec.at<double>(i);
    }
    char buf[1024];
    std::snprintf(buf, sizeof buf,
                  "%ld,%s,%d,%.17g,%.17g,%.17g,%.17g,%.17g,%.17g,%.17g,%.17g,%.17g,%.17g,%.17g,%.17g,%.1f\n",
                  id, method, r.ok ? 1 : 0, R[0], R[1], R[2], R[3], R[4], R[5], R[6], R[7], R[8], t[0],
                  t[1], t[2], ns);
    out << buf;
}

template <typename F>
static double time_ns(F&& f, int reps) {
    f();
    auto start = std::chrono::steady_clock::now();
    for (int i = 0; i < reps; ++i) f();
    auto end = std::chrono::steady_clock::now();
    return std::chrono::duration<double, std::nano>(end - start).count() / reps;
}

int main(int argc, char** argv) {
    if (argc < 3) {
        std::cerr << "usage: opencv_pose_reference <cases.csv> <out.csv> [reps]\n";
        return 2;
    }
    const int reps = argc > 3 ? std::stoi(argv[3]) : 200;
    auto cases = read_cases(argv[1]);
    std::ofstream out(argv[2]);
    out << "case,method,ok,r00,r01,r02,r10,r11,r12,r20,r21,r22,tx,ty,tz,ns\n";
    for (const auto& c : cases) {
        const double h = c.side / 2.0;
        std::vector<cv::Point3d> object = {{-h, h, 0}, {h, h, 0}, {h, -h, 0}, {-h, -h, 0}};
        std::vector<cv::Point2d> image;
        for (int i = 0; i < 4; ++i) image.emplace_back(c.uv[2 * i], c.uv[2 * i + 1]);
        cv::Matx33d K(c.fx, 0, c.cx, 0, c.fy, c.cy, 0, 0, 1);
        if (c.lens == "pinhole") {
            std::vector<double> dist = {c.k1, c.k2, c.p1, c.p2, c.k3, c.k4, c.k5, c.k6};
            Result ippe;
            double ns = time_ns(
                [&] {
                    ippe.ok = cv::solvePnP(object, image, K, dist, ippe.rvec, ippe.tvec, false,
                                           cv::SOLVEPNP_IPPE_SQUARE);
                },
                reps);
            write_row(out, c.id, "ippe_square", ippe, ns);
            Result lm;
            double ns_lm = time_ns(
                [&] {
                    lm.ok = cv::solvePnP(object, image, K, dist, lm.rvec, lm.tvec, false,
                                         cv::SOLVEPNP_IPPE_SQUARE);
                    if (lm.ok) cv::solvePnPRefineLM(object, image, K, dist, lm.rvec, lm.tvec);
                },
                reps);
            write_row(out, c.id, "ippe_square+refineLM", lm, ns_lm);
        } else {
            std::vector<double> D = {c.k1, c.k2, c.k3, c.k4};
            std::vector<cv::Point2d> normalized;
            cv::Matx33d I = cv::Matx33d::eye();
            Result ippe;
            double ns = time_ns(
                [&] {
                    cv::fisheye::undistortPoints(image, normalized, K, D);
                    ippe.ok = cv::solvePnP(object, normalized, I, cv::noArray(), ippe.rvec, ippe.tvec,
                                           false, cv::SOLVEPNP_IPPE_SQUARE);
                },
                reps);
            write_row(out, c.id, "fisheye_undistort+ippe_square", ippe, ns);
            Result lm;
            double ns_lm = time_ns(
                [&] {
                    cv::fisheye::undistortPoints(image, normalized, K, D);
                    lm.ok = cv::solvePnP(object, normalized, I, cv::noArray(), lm.rvec, lm.tvec, false,
                                         cv::SOLVEPNP_IPPE_SQUARE);
                    if (lm.ok) cv::solvePnPRefineLM(object, normalized, I, cv::noArray(), lm.rvec, lm.tvec);
                },
                reps);
            write_row(out, c.id, "fisheye_undistort+ippe_square+refineLM", lm, ns_lm);
            Result fs;
            double ns_fs = time_ns(
                [&] {
                    fs.ok = cv::fisheye::solvePnP(object, image, K, D, fs.rvec, fs.tvec, false,
                                                  cv::SOLVEPNP_IPPE_SQUARE);
                },
                reps);
            write_row(out, c.id, "fisheye::solvePnP(ippe_square)", fs, ns_fs);
        }
    }
    return 0;
}
