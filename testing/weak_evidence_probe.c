#define _POSIX_C_SOURCE 200809L

#include <errno.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct {
    uint64_t ns;
    uint64_t aux;
} ProbeResult;

static uint64_t now_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ull + (uint64_t)ts.tv_nsec;
}

static int cmp_u64(const void *a, const void *b) {
    uint64_t av = *(const uint64_t *)a;
    uint64_t bv = *(const uint64_t *)b;
    return (av > bv) - (av < bv);
}

static ProbeResult probe_multithreshold_bitpack(const uint8_t *src, int w, int h) {
    int words = (w + 63) / 64;
    uint64_t *strong = calloc((size_t)words * h, sizeof(uint64_t));
    uint64_t *medium = calloc((size_t)words * h, sizeof(uint64_t));
    uint64_t *weak = calloc((size_t)words * h, sizeof(uint64_t));
    if (!strong || !medium || !weak) {
        fprintf(stderr, "alloc failed\n");
        exit(2);
    }
    uint64_t start = now_ns();
    uint64_t count = 0;
    for (int y = 0; y < h; y++) {
        const uint8_t *row = src + (size_t)y * w;
        for (int x = 0; x < w; x++) {
            uint8_t v = row[x];
            uint64_t bit = 1ull << (x & 63);
            size_t idx = (size_t)y * words + (x >> 6);
            if (v < 48) {
                strong[idx] |= bit;
                count++;
            }
            if (v < 64) {
                medium[idx] |= bit;
            }
            if (v < 88) {
                weak[idx] |= bit;
            }
        }
    }
    uint64_t end = now_ns();
    free(strong);
    free(medium);
    free(weak);
    return (ProbeResult){end - start, count};
}

static ProbeResult probe_gradient_bitpack(const uint8_t *src, int w, int h) {
    int words = (w + 63) / 64;
    uint64_t *edges = calloc((size_t)words * h, sizeof(uint64_t));
    if (!edges) {
        fprintf(stderr, "alloc failed\n");
        exit(2);
    }
    uint64_t start = now_ns();
    uint64_t count = 0;
    for (int y = 1; y + 1 < h; y++) {
        const uint8_t *row = src + (size_t)y * w;
        const uint8_t *prev = row - w;
        const uint8_t *next = row + w;
        for (int x = 1; x + 1 < w; x++) {
            int gx = abs((int)row[x + 1] - (int)row[x - 1]);
            int gy = abs((int)next[x] - (int)prev[x]);
            if (gx + gy >= 24) {
                edges[(size_t)y * words + (x >> 6)] |= 1ull << (x & 63);
                count++;
            }
        }
    }
    uint64_t end = now_ns();
    free(edges);
    return (ProbeResult){end - start, count};
}

static ProbeResult probe_integral_stats(const uint8_t *src, int w, int h) {
    int iw = w + 1;
    int ih = h + 1;
    uint32_t *sum = calloc((size_t)iw * ih, sizeof(uint32_t));
    uint64_t *sq = calloc((size_t)iw * ih, sizeof(uint64_t));
    if (!sum || !sq) {
        fprintf(stderr, "alloc failed\n");
        exit(2);
    }
    uint64_t start = now_ns();
    for (int y = 1; y <= h; y++) {
        uint32_t row_sum = 0;
        uint64_t row_sq = 0;
        const uint8_t *row = src + (size_t)(y - 1) * w;
        for (int x = 1; x <= w; x++) {
            uint32_t v = row[x - 1];
            row_sum += v;
            row_sq += (uint64_t)v * v;
            size_t idx = (size_t)y * iw + x;
            sum[idx] = sum[idx - iw] + row_sum;
            sq[idx] = sq[idx - iw] + row_sq;
        }
    }
    uint64_t checksum = sum[(size_t)ih * iw - 1] ^ sq[(size_t)ih * iw - 1];
    uint64_t end = now_ns();
    free(sum);
    free(sq);
    return (ProbeResult){end - start, checksum};
}

static ProbeResult probe_coarse4_weak_ccl(const uint8_t *src, int w, int h) {
    int ds = 4;
    int cw = w / ds;
    int ch = h / ds;
    int n = cw * ch;
    uint8_t *small = malloc((size_t)n);
    uint8_t *mask = calloc((size_t)n, 1);
    int *labels = calloc((size_t)n, sizeof(int));
    int *parent = calloc((size_t)n / 2 + 8, sizeof(int));
    int *area = calloc((size_t)n / 2 + 8, sizeof(int));
    if (!small || !mask || !labels || !parent || !area) {
        fprintf(stderr, "alloc failed\n");
        exit(2);
    }
    uint64_t start = now_ns();
    uint64_t sum = 0;
    uint64_t sumsq = 0;
    int hist[256];
    memset(hist, 0, sizeof(hist));
    for (int y = 0; y < ch; y++) {
        for (int x = 0; x < cw; x++) {
            int s = 0;
            const uint8_t *p = src + (size_t)(y * ds) * w + x * ds;
            for (int yy = 0; yy < ds; yy++) {
                for (int xx = 0; xx < ds; xx++) {
                    s += p[(size_t)yy * w + xx];
                }
            }
            uint8_t v = (uint8_t)((s + 8) >> 4);
            small[y * cw + x] = v;
            sum += v;
            sumsq += (uint64_t)v * v;
            hist[v]++;
        }
    }
    double mean = (double)sum / (double)n;
    double var = (double)sumsq / (double)n - mean * mean;
    if (var < 0.0) var = 0.0;
    int cutoff = (int)(mean - 0.45 * sqrt(var));
    int p35 = 0;
    int acc = 0;
    int target = (n * 35) / 100;
    for (int i = 0; i < 256; i++) {
        acc += hist[i];
        if (acc >= target) {
            p35 = i;
            break;
        }
    }
    if (p35 < cutoff) cutoff = p35;
    if (cutoff < 0) cutoff = 0;
    if (cutoff > 255) cutoff = 255;
    for (int i = 0; i < n; i++) {
        mask[i] = small[i] < cutoff;
    }
    int next_label = 1;
    for (int y = 0; y < ch; y++) {
        for (int x = 0; x < cw; x++) {
            int idx = y * cw + x;
            if (!mask[idx]) continue;
            int left = x > 0 ? labels[idx - 1] : 0;
            int up = y > 0 ? labels[idx - cw] : 0;
            int lab = left ? left : up;
            if (!lab) {
                lab = next_label++;
                parent[lab] = lab;
            }
            labels[idx] = lab;
            if (left && up && left != up) {
                int a = left, b = up;
                while (parent[a] != a) a = parent[a];
                while (parent[b] != b) b = parent[b];
                if (a != b) parent[b] = a;
            }
        }
    }
    for (int i = 0; i < n; i++) {
        int lab = labels[i];
        if (!lab) continue;
        while (parent[lab] != lab) lab = parent[lab];
        area[lab]++;
    }
    uint64_t kept = 0;
    for (int lab = 1; lab < next_label; lab++) {
        if (parent[lab] == lab && area[lab] >= 20) kept++;
    }
    uint64_t end = now_ns();
    free(small);
    free(mask);
    free(labels);
    free(parent);
    free(area);
    return (ProbeResult){end - start, kept};
}

static void usage(const char *argv0) {
    fprintf(stderr, "usage: %s RAW WIDTH HEIGHT [iters]\n", argv0);
}

int main(int argc, char **argv) {
    if (argc < 4) {
        usage(argv[0]);
        return 2;
    }
    const char *path = argv[1];
    int w = atoi(argv[2]);
    int h = atoi(argv[3]);
    int iters = argc >= 5 ? atoi(argv[4]) : 5;
    if (w <= 0 || h <= 0 || iters <= 0) {
        usage(argv[0]);
        return 2;
    }
    FILE *f = fopen(path, "rb");
    if (!f) {
        fprintf(stderr, "open %s: %s\n", path, strerror(errno));
        return 1;
    }
    if (fseek(f, 0, SEEK_END) != 0) return 1;
    long size = ftell(f);
    if (size < 0) return 1;
    if (fseek(f, 0, SEEK_SET) != 0) return 1;
    size_t frame_bytes = (size_t)w * h;
    int frames = (int)((size_t)size / frame_bytes);
    if (frames <= 0) {
        fprintf(stderr, "raw too small\n");
        return 1;
    }
    uint8_t *data = malloc((size_t)frames * frame_bytes);
    if (!data) return 2;
    if (fread(data, frame_bytes, frames, f) != (size_t)frames) return 1;
    fclose(f);

    const char *names[] = {
        "multithreshold_bitpack",
        "gradient_bitpack",
        "integral_stats",
        "coarse4_weak_ccl",
    };
    ProbeResult (*fns[])(const uint8_t *, int, int) = {
        probe_multithreshold_bitpack,
        probe_gradient_bitpack,
        probe_integral_stats,
        probe_coarse4_weak_ccl,
    };
    printf("probe,frames,iters,avg_us,p50_us,p95_us,max_us,aux_sum\n");
    for (int p = 0; p < 4; p++) {
        int count = frames * iters;
        uint64_t *times = malloc((size_t)count * sizeof(uint64_t));
        uint64_t aux_sum = 0;
        int idx = 0;
        for (int it = 0; it < iters; it++) {
            for (int fr = 0; fr < frames; fr++) {
                ProbeResult r = fns[p](data + (size_t)fr * frame_bytes, w, h);
                times[idx++] = r.ns;
                aux_sum += r.aux;
            }
        }
        qsort(times, (size_t)count, sizeof(uint64_t), cmp_u64);
        long double total = 0.0;
        for (int i = 0; i < count; i++) total += times[i];
        int p50 = (count * 50 + 99) / 100 - 1;
        int p95 = (count * 95 + 99) / 100 - 1;
        if (p50 < 0) p50 = 0;
        if (p95 < 0) p95 = 0;
        printf("%s,%d,%d,%.3Lf,%.3f,%.3f,%.3f,%llu\n",
               names[p],
               frames,
               iters,
               total / count / 1000.0L,
               (double)times[p50] / 1000.0,
               (double)times[p95] / 1000.0,
               (double)times[count - 1] / 1000.0,
               (unsigned long long)aux_sum);
        free(times);
    }
    free(data);
    return 0;
}
