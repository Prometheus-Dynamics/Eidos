/* AprilTag 3 (v3.4.5) tag36h11 timing (v3 for benches/napa-compare: mmapped raw, corners to 4 decimals,
 * one untimed warm-up call) and per-frame dump for the tag comparison.
 * Times apriltag_detector_detect per frame, one thread; each frame is copied untimed
 * into the working image. Writes the same JSON-lines shape as
 * aruco_video_staged --jsonl: {"frame":i,"markers":[{"id":..,"corners":[[x,y]x4]}]}.
 * usage: apriltag_detect_bench RAW W H FRAMES DECIMATE|c300 OUT.jsonl OUT_ms.csv
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <math.h>
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>
#include "apriltag.h"
#include "tag36h11.h"
#include "common/image_u8.h"
#include "common/zarray.h"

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
        fprintf(stderr, "usage: %s RAW W H FRAMES DECIMATE OUT.jsonl OUT_ms.csv\n", argv[0]);
        return 2;
    }
    const char *raw_path = argv[1];
    const int w = atoi(argv[2]), h = atoi(argv[3]);
    const long max_frames = atol(argv[4]);
    /* "c300": decimate 2 with the quad thresholds min cluster 300 px and critical angle
     * 45 degrees, the rest upstream's (a widely shipped wrapper's default configuration). */
    const int c300 = strcmp(argv[5], "c300") == 0;
    const float decimate = c300 ? 2.0f : (float)atof(argv[5]);
    FILE *jsonl = fopen(argv[6], "w");
    FILE *msf = fopen(argv[7], "w");
    if (!jsonl || !msf) { perror("open output"); return 1; }
    /* mmap the raw read-only (no second copy in RAM); one frame is copied into a reused
     * buffer before the timer starts, as in aruco_video_staged. */
    const size_t fb = (size_t)w * h;
    int fd = open(raw_path, O_RDONLY);
    if (fd < 0) { perror("open raw"); return 1; }
    struct stat st;
    if (fstat(fd, &st) != 0) { perror("fstat"); return 1; }
    long n = (long)(st.st_size / fb);
    if (max_frames > 0 && n > max_frames) n = max_frames;
    const uint8_t *map = mmap(NULL, (size_t)st.st_size, PROT_READ, MAP_SHARED, fd, 0);
    if (map == MAP_FAILED) { perror("mmap"); return 1; }
    uint8_t *work = malloc(fb);

    apriltag_family_t *tf = tag36h11_create();
    apriltag_detector_t *td = apriltag_detector_create();
    apriltag_detector_add_family(td, tf);
    td->quad_decimate = decimate;
    if (c300) {
        td->qtp.min_cluster_pixels = 300;
        td->qtp.critical_rad = 45.0f * (float)M_PI / 180.0f;
    }
    td->nthreads = 1;

    if (n > 0) { /* one untimed warm-up call on frame 0 */
        memcpy(work, map, fb);
        image_u8_t im0 = { .width = w, .height = h, .stride = w, .buf = work };
        apriltag_detections_destroy(apriltag_detector_detect(td, &im0));
    }
    double *ms = malloc(sizeof(double) * (size_t)n);
    long total = 0;
    fprintf(msf, "frame,ms,detections\n");
    for (long f = 0; f < n; ++f) {
        memcpy(work, map + f * fb, fb); /* untimed */
        image_u8_t im = { .width = w, .height = h, .stride = w, .buf = work };
        const double t0 = now_ms();
        zarray_t *dets = apriltag_detector_detect(td, &im);
        const double t1 = now_ms();
        ms[f] = t1 - t0;
        const int k = zarray_size(dets);
        total += k;
        fprintf(msf, "%ld,%.4f,%d\n", f, ms[f], k);
        fprintf(jsonl, "{\"frame\":%ld,\"markers\":[", f);
        for (int i = 0; i < k; ++i) {
            apriltag_detection_t *d;
            zarray_get(dets, i, &d);
            fprintf(jsonl, "%s{\"id\":%d,\"corners\":[", i ? "," : "", d->id);
            for (int j = 0; j < 4; ++j)
                fprintf(jsonl, "%s[%.4f,%.4f]", j ? "," : "", d->p[j][0], d->p[j][1]);
            fprintf(jsonl, "]}");
        }
        fprintf(jsonl, "]}\n");
        apriltag_detections_destroy(dets);
    }
    qsort(ms, (size_t)n, sizeof(double), cmp_d);
    /* same nearest-rank percentile as the other runners' summaries */
    double p50 = n ? ms[(long)(0.50 * (n - 1) + 0.5)] : 0, p99 = n ? ms[(long)(0.99 * (n - 1) + 0.5)] : 0;
    printf("frames %ld decimate %.1f%s threads 1 p50 %.3f p99 %.3f max %.3f detections %ld\n",
           n, decimate, c300 ? " c300" : "", p50, p99, n ? ms[n - 1] : 0.0, total);

    apriltag_detector_destroy(td);
    tag36h11_destroy(tf);
    fclose(jsonl);
    fclose(msf);
    munmap((void *)map, (size_t)st.st_size);
    close(fd);
    free(work); free(ms);
    return 0;
}
