/* NAPA C core timing and per-frame dump for benches/napa-compare.
 *
 * This file is Eidos's own runner. It contains no NAPA code: it includes NAPA's public header
 * (napa_core.h) from a NAPA checkout given at build time and links its napa_core.c from there
 * (see build.sh), so the result is a GPLv3 binary that stays outside the Eidos repo.
 *
 * Times napa_detect per frame, one thread. Each frame is copied untimed into a reused buffer,
 * as the other runners do; one untimed warm-up call on frame 0 comes first. Parameters are the
 * Python package's NapaDetector defaults (napa_detector.py, v0.6.2): min_tag_px 22, max_hamming
 * the family's recommended value, min_contrast 20, min_border_cells 22, sharpening 0.25,
 * split_touching "auto" (2), 64 results, one thread, the optional passes off; MIN_TAG_PX
 * changes the first. Built against a header whose napa_params layout the library doesn't
 * read (napa_params_size), it refuses to run. Writes the same JSON-lines shape as the other runners:
 * {"frame":i,"markers":[{"id":..,"corners":[[x,y]x4]}]}, corners as NAPA reports them (OpenCV
 * corner order, pixel-centre coordinates).
 *
 * usage: napa_detect_bench RAW W H FRAMES MIN_TAG_PX OUT.jsonl OUT_ms.csv
 */
#define _POSIX_C_SOURCE 199309L
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#include "napa_core.h"

#define MAX_OUT 64

static double now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec * 1e3 + ts.tv_nsec / 1e6;
}

static int cmp_d(const void *a, const void *b) {
    double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}

int main(int argc, char **argv) {
    if (argc < 8) {
        fprintf(stderr, "usage: %s RAW W H FRAMES MIN_TAG_PX OUT.jsonl OUT_ms.csv\n", argv[0]);
        return 2;
    }
    const int w = atoi(argv[2]), h = atoi(argv[3]);
    const long max_frames = atol(argv[4]);
    const int min_tag_px = atoi(argv[5]);
    FILE *jsonl = fopen(argv[6], "w");
    FILE *msf = fopen(argv[7], "w");
    if (!jsonl || !msf) { perror("open output"); return 1; }
    const size_t fb = (size_t)w * h;
    int fd = open(argv[1], O_RDONLY);
    if (fd < 0) { perror("open raw"); return 1; }
    struct stat st;
    if (fstat(fd, &st) != 0) { perror("fstat"); return 1; }
    long n = (long)(st.st_size / fb);
    if (max_frames > 0 && n > max_frames) n = max_frames;
    const uint8_t *map = mmap(NULL, (size_t)st.st_size, PROT_READ, MAP_SHARED, fd, 0);
    if (map == MAP_FAILED) { perror("mmap"); return 1; }
    uint8_t *work = malloc(fb);

    napa_family_layout layout;
    if (napa_family_info("tag36h11", &layout) != 0) { fprintf(stderr, "no tag36h11\n"); return 1; }
    if (napa_params_size() != (int)sizeof(napa_params)) {
        fprintf(stderr, "napa_params layout mismatch: header %zu, library %d\n", sizeof(napa_params),
                napa_params_size());
        return 1;
    }
    napa_params params = { min_tag_px, layout.recommended_hamming, 20, 22, 25, 2 };
    napa_detector *det = napa_create();
    if (!det) { fprintf(stderr, "napa_create failed\n"); return 1; }
    napa_detection out[MAX_OUT];

    if (n > 0) {
        memcpy(work, map, fb);
        if (napa_detect(det, work, w, h, w, &params, out, MAX_OUT) < 0) {
            fprintf(stderr, "napa_detect failed\n");
            return 1;
        }
    }
    double *ms = malloc(sizeof(double) * (size_t)(n ? n : 1));
    long total = 0, saturated = 0;
    fprintf(msf, "frame,ms,detections\n");
    for (long f = 0; f < n; ++f) {
        memcpy(work, map + f * fb, fb); /* untimed */
        const double t0 = now_ms();
        const int k = napa_detect(det, work, w, h, w, &params, out, MAX_OUT);
        const double t1 = now_ms();
        if (k < 0) { fprintf(stderr, "napa_detect failed on frame %ld: %d\n", f, k); return 1; }
        ms[f] = t1 - t0;
        total += k;
        saturated += k == MAX_OUT;
        fprintf(msf, "%ld,%.4f,%d\n", f, ms[f], k);
        fprintf(jsonl, "{\"frame\":%ld,\"markers\":[", f);
        for (int i = 0; i < k; ++i) {
            fprintf(jsonl, "%s{\"id\":%d,\"corners\":[", i ? "," : "", out[i].id);
            for (int j = 0; j < 4; ++j)
                fprintf(jsonl, "%s[%.4f,%.4f]", j ? "," : "", out[i].corners[2 * j], out[i].corners[2 * j + 1]);
            fprintf(jsonl, "]}");
        }
        fprintf(jsonl, "]}\n");
    }
    qsort(ms, (size_t)n, sizeof(double), cmp_d);
    double p50 = n ? ms[(long)(0.50 * (n - 1) + 0.5)] : 0, p99 = n ? ms[(long)(0.99 * (n - 1) + 0.5)] : 0;
    printf("frames %ld min_tag_px %d max_hamming %d p50 %.4f p99 %.4f max %.4f detections %ld saturated %ld\n",
           n, min_tag_px, params.max_hamming, p50, p99, n ? ms[n - 1] : 0.0, total, saturated);
    napa_destroy(det);
    fclose(jsonl);
    fclose(msf);
    munmap((void *)map, (size_t)st.st_size);
    close(fd);
    free(work);
    free(ms);
    return 0;
}
