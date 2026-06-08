#define _POSIX_C_SOURCE 200809L

#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct {
    const char* label;
    char path[512];
    int width;
    int height;
} FrameSpec;

static uint64_t now_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ull + (uint64_t)ts.tv_nsec;
}

static int cmp_double(const void* a, const void* b) {
    const double da = *(const double*)a;
    const double db = *(const double*)b;
    return (da > db) - (da < db);
}

static double percentile(double* values, int count, double p) {
    if (count <= 0) {
        return 0.0;
    }
    double* copy = (double*)malloc((size_t)count * sizeof(double));
    if (!copy) {
        return 0.0;
    }
    memcpy(copy, values, (size_t)count * sizeof(double));
    qsort(copy, (size_t)count, sizeof(double), cmp_double);
    int index = (int)((double)(count - 1) * p + 0.5);
    if (index < 0) index = 0;
    if (index >= count) index = count - 1;
    const double out = copy[index];
    free(copy);
    return out;
}

static int read_file_exact(const char* path, uint8_t* dst, size_t len) {
    FILE* file = fopen(path, "rb");
    if (!file) {
        fprintf(stderr, "open failed %s: %s\n", path, strerror(errno));
        return -1;
    }
    const size_t got = fread(dst, 1, len, file);
    fclose(file);
    if (got != len) {
        fprintf(stderr, "short read %s: got %zu expected %zu\n", path, got, len);
        return -1;
    }
    return 0;
}

static void filter_line_u8(
    const uint8_t* src,
    int n,
    int src_stride,
    uint8_t* dst,
    int dst_stride,
    int radius,
    int want_max,
    int* deque)
{
    int head = 0;
    int tail = 0;
    const int last = n - 1;
    for (int i = -radius; i < n + radius; ++i) {
        int sample = i;
        if (sample < 0) sample = 0;
        if (sample > last) sample = last;
        const uint8_t value = src[sample * src_stride];
        while (tail > head) {
            const int back = deque[tail - 1];
            const uint8_t back_value = src[back * src_stride];
            if (want_max) {
                if (back_value > value) break;
            } else {
                if (back_value < value) break;
            }
            --tail;
        }
        deque[tail++] = sample;

        const int expired_before = i - (2 * radius);
        while (tail > head && deque[head] < expired_before) {
            ++head;
        }

        const int out = i - radius;
        if (out >= 0 && out < n) {
            dst[out * dst_stride] = src[deque[head] * src_stride];
        }
    }
}

static void horizontal_filter(
    const uint8_t* src,
    uint8_t* dst,
    int width,
    int height,
    int radius,
    int want_max,
    int* deque)
{
    for (int y = 0; y < height; ++y) {
        filter_line_u8(
            src + (size_t)y * (size_t)width,
            width,
            1,
            dst + (size_t)y * (size_t)width,
            1,
            radius,
            want_max,
            deque);
    }
}

static void vertical_filter(
    const uint8_t* src,
    uint8_t* dst,
    int width,
    int height,
    int radius,
    int want_max,
    int* deque)
{
    for (int x = 0; x < width; ++x) {
        filter_line_u8(src + x, height, width, dst + x, width, radius, want_max, deque);
    }
}

static uint64_t blackhat_count(
    const uint8_t* src,
    int width,
    int height,
    int radius,
    int threshold,
    uint8_t* tmp1,
    uint8_t* tmp2,
    uint8_t* tmp3,
    uint8_t* closed,
    int* deque)
{
    horizontal_filter(src, tmp1, width, height, radius, 1, deque);
    vertical_filter(tmp1, tmp2, width, height, radius, 1, deque);
    horizontal_filter(tmp2, tmp3, width, height, radius, 0, deque);
    vertical_filter(tmp3, closed, width, height, radius, 0, deque);

    const size_t pixels = (size_t)width * (size_t)height;
    uint64_t count = 0;
    for (size_t i = 0; i < pixels; ++i) {
        count += ((int)closed[i] - (int)src[i]) >= threshold;
    }
    return count;
}

static int push_cap_g5_frames(FrameSpec* frames, int max_frames, const char* root) {
    int n = 0;
    for (int i = 1; i <= 22 && n < max_frames; ++i) {
        static char labels[31][32];
        snprintf(labels[n], sizeof(labels[n]), "cap%03d", i);
        frames[n].label = labels[n];
        snprintf(frames[n].path, sizeof(frames[n].path), "%s/%s.gray.raw", root, labels[n]);
        frames[n].width = 1280;
        frames[n].height = 720;
        ++n;
    }
    for (int i = 1; i <= 9 && n < max_frames; ++i) {
        static char labels2[31][32];
        snprintf(labels2[n], sizeof(labels2[n]), "g5-cap%03d", i);
        frames[n].label = labels2[n];
        snprintf(frames[n].path, sizeof(frames[n].path), "%s/%s.gray.raw", root, labels2[n]);
        frames[n].width = 1280;
        frames[n].height = 720;
        ++n;
    }
    return n;
}

int main(int argc, char** argv) {
    const char* root = "/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605";
    int kernel = 41;
    int threshold = 12;
    int repeats = 100;
    int per_frame = 0;
    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--root") == 0 && i + 1 < argc) {
            root = argv[++i];
        } else if (strcmp(argv[i], "--kernel") == 0 && i + 1 < argc) {
            kernel = atoi(argv[++i]);
        } else if (strcmp(argv[i], "--threshold") == 0 && i + 1 < argc) {
            threshold = atoi(argv[++i]);
        } else if (strcmp(argv[i], "--repeats") == 0 && i + 1 < argc) {
            repeats = atoi(argv[++i]);
        } else if (strcmp(argv[i], "--per-frame") == 0) {
            per_frame = 1;
        } else {
            fprintf(stderr, "unknown or incomplete arg: %s\n", argv[i]);
            return 2;
        }
    }
    const int radius = kernel / 2;
    FrameSpec frames[31];
    const int frame_count = push_cap_g5_frames(frames, 31, root);
    const size_t pixels = 1280u * 720u;
    uint8_t* src = (uint8_t*)malloc(pixels);
    uint8_t* tmp1 = (uint8_t*)malloc(pixels);
    uint8_t* tmp2 = (uint8_t*)malloc(pixels);
    uint8_t* tmp3 = (uint8_t*)malloc(pixels);
    uint8_t* closed = (uint8_t*)malloc(pixels);
    int* deque = (int*)malloc((size_t)(1280 + kernel + 8) * sizeof(int));
    double* samples = (double*)malloc((size_t)frame_count * (size_t)repeats * sizeof(double));
    double* frame_samples = (double*)malloc((size_t)repeats * sizeof(double));
    if (!src || !tmp1 || !tmp2 || !tmp3 || !closed || !deque || !samples || !frame_samples) {
        fprintf(stderr, "allocation failed\n");
        return 1;
    }

    int sample_count = 0;
    uint64_t checksum = 0;
    double sum = 0.0;
    printf("frames=%d repeats=%d kernel=%d threshold=%d\n", frame_count, repeats, kernel, threshold);
    if (per_frame) {
        printf("label,avg_us,p50_us,p95_us,max_us,checksum\n");
    }
    for (int f = 0; f < frame_count; ++f) {
        if (read_file_exact(frames[f].path, src, pixels) != 0) {
            return 1;
        }
        (void)blackhat_count(src, 1280, 720, radius, threshold, tmp1, tmp2, tmp3, closed, deque);
        double frame_sum = 0.0;
        uint64_t frame_checksum = 0;
        for (int r = 0; r < repeats; ++r) {
            const uint64_t start = now_ns();
            const uint64_t count =
                blackhat_count(src, 1280, 720, radius, threshold, tmp1, tmp2, tmp3, closed, deque);
            const uint64_t end = now_ns();
            const double us = (double)(end - start) / 1000.0;
            samples[sample_count++] = us;
            frame_samples[r] = us;
            frame_sum += us;
            sum += us;
            checksum += count;
            frame_checksum += count;
        }
        if (per_frame) {
            printf(
                "%s,%.3f,%.3f,%.3f,%.3f,%llu\n",
                frames[f].label,
                frame_sum / (double)repeats,
                percentile(frame_samples, repeats, 0.50),
                percentile(frame_samples, repeats, 0.95),
                percentile(frame_samples, repeats, 1.00),
                (unsigned long long)frame_checksum);
        }
    }
    printf(
        "samples=%d avg_us=%.3f p50_us=%.3f p90_us=%.3f p95_us=%.3f p99_us=%.3f max_us=%.3f checksum=%llu\n",
        sample_count,
        sum / (double)sample_count,
        percentile(samples, sample_count, 0.50),
        percentile(samples, sample_count, 0.90),
        percentile(samples, sample_count, 0.95),
        percentile(samples, sample_count, 0.99),
        percentile(samples, sample_count, 1.00),
        (unsigned long long)checksum);
    free(src);
    free(tmp1);
    free(tmp2);
    free(tmp3);
    free(closed);
    free(deque);
    free(samples);
    free(frame_samples);
    return 0;
}
