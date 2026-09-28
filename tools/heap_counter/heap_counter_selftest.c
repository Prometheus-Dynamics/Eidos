/*
 * Sanity check for libheap_counter.so. Build and run with
 * tools/heap_counter/build.sh --test; the test must run under LD_PRELOAD of
 * the shim and fails loudly when the counters are not interposed.
 */
#define _GNU_SOURCE
#include "heap_counter.h"

#include <dlfcn.h>
#include <malloc.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef void (*snapshot_fn)(struct heap_counter_stats*);
typedef void (*reset_fn)(void);

static snapshot_fn snapshot;
static reset_fn reset_peak;
static int failures;

#define CHECK(cond, ...)                                        \
    do {                                                        \
        if (!(cond)) {                                          \
            fprintf(stderr, "FAIL %s:%d: ", __FILE__, __LINE__); \
            fprintf(stderr, __VA_ARGS__);                       \
            fputc('\n', stderr);                                \
            ++failures;                                         \
        }                                                       \
    } while (0)

/* Opaque sink so the compiler cannot elide allocation pairs. */
void* volatile g_sink;

static void test_counts_and_bytes(void) {
    struct heap_counter_stats before;
    struct heap_counter_stats after;
    reset_peak();
    snapshot(&before);
    void* a = malloc(1000);
    void* b = calloc(10, 100);
    void* c = NULL;
    CHECK(posix_memalign(&c, 64, 4096) == 0, "posix_memalign failed");
    void* d = aligned_alloc(128, 256);
    void* e = memalign(32, 48);
    g_sink = a;
    g_sink = b;
    g_sink = c;
    g_sink = d;
    g_sink = e;
    snapshot(&after);
    CHECK(after.allocs - before.allocs == 5, "allocs=%llu",
          (unsigned long long)(after.allocs - before.allocs));
    const uint64_t requested = 1000 + 1000 + 4096 + 256 + 48;
    CHECK(after.alloc_bytes - before.alloc_bytes == requested, "alloc_bytes=%llu",
          (unsigned long long)(after.alloc_bytes - before.alloc_bytes));
    const uint64_t usable = malloc_usable_size(a) + malloc_usable_size(b) +
                            malloc_usable_size(c) + malloc_usable_size(d) +
                            malloc_usable_size(e);
    CHECK(after.live_bytes - before.live_bytes == usable, "live delta=%llu usable=%llu",
          (unsigned long long)(after.live_bytes - before.live_bytes),
          (unsigned long long)usable);
    CHECK(after.peak_live_bytes == after.live_bytes, "peak=%llu live=%llu",
          (unsigned long long)after.peak_live_bytes, (unsigned long long)after.live_bytes);
    free(a);
    free(b);
    free(c);
    free(d);
    free(e);
    snapshot(&after);
    CHECK(after.live_bytes == before.live_bytes, "live not restored: %llu != %llu",
          (unsigned long long)after.live_bytes, (unsigned long long)before.live_bytes);
    CHECK(after.frees - before.frees == 5, "frees=%llu",
          (unsigned long long)(after.frees - before.frees));
    CHECK(after.peak_live_bytes - before.live_bytes == usable, "peak extra=%llu",
          (unsigned long long)(after.peak_live_bytes - before.live_bytes));
}

static void test_peak_and_low(void) {
    struct heap_counter_stats base;
    struct heap_counter_stats after;
    void* keep = malloc(1 << 16);
    g_sink = keep;
    reset_peak();
    snapshot(&base);
    free(keep);
    void* big = malloc(1 << 20);
    g_sink = big;
    free(big);
    snapshot(&after);
    const uint64_t keep_usable = (uint64_t)1 << 16;
    CHECK(base.live_bytes - after.low_live_bytes >= keep_usable, "low watermark missed free");
    CHECK(after.peak_live_bytes >= after.low_live_bytes + ((uint64_t)1 << 20),
          "peak watermark missed 1 MiB block");
    CHECK(after.peak_live_bytes < base.live_bytes + ((uint64_t)1 << 20),
          "peak should not include the freed 64 KiB block");
}

static void test_realloc(void) {
    struct heap_counter_stats before;
    struct heap_counter_stats after;
    snapshot(&before);
    char* p = malloc(16);
    p = realloc(p, 1 << 20);
    CHECK(p != NULL, "realloc failed");
    g_sink = p;
    snapshot(&after);
    CHECK(after.allocs - before.allocs == 2, "realloc allocs=%llu",
          (unsigned long long)(after.allocs - before.allocs));
    CHECK(after.live_bytes - before.live_bytes == malloc_usable_size(p), "realloc live");
    CHECK(realloc(p, 0) == NULL, "realloc(p, 0) should free");
    snapshot(&after);
    CHECK(after.live_bytes == before.live_bytes, "realloc(p, 0) leaked accounting");
    char* q = reallocarray(NULL, 8, 8);
    q = reallocarray(q, 16, 1024);
    g_sink = q;
    free(q);
    snapshot(&after);
    CHECK(after.live_bytes == before.live_bytes, "reallocarray leaked accounting");
}

static void* thread_body(void* unused) {
    (void)unused;
    for (int i = 0; i < 10000; ++i) {
        void* p = malloc((size_t)(i % 512) + 1);
        g_sink = p;
        free(p);
    }
    return NULL;
}

static void test_threads(void) {
    struct heap_counter_stats before;
    struct heap_counter_stats after;
    enum { kThreads = 8 };
    pthread_t threads[kThreads];
    for (int i = 0; i < kThreads; ++i) {
        CHECK(pthread_create(&threads[i], NULL, thread_body, NULL) == 0, "pthread_create");
    }
    for (int i = 0; i < kThreads; ++i) {
        pthread_join(threads[i], NULL);
    }
    /* Thread stacks and TLS may be cached, so measure a second round only. */
    snapshot(&before);
    for (int i = 0; i < kThreads; ++i) {
        CHECK(pthread_create(&threads[i], NULL, thread_body, NULL) == 0, "pthread_create");
    }
    for (int i = 0; i < kThreads; ++i) {
        pthread_join(threads[i], NULL);
    }
    snapshot(&after);
    CHECK(after.allocs - before.allocs >= (uint64_t)kThreads * 10000u, "thread allocs=%llu",
          (unsigned long long)(after.allocs - before.allocs));
    CHECK(after.live_bytes == before.live_bytes, "thread live drift %lld",
          (long long)(after.live_bytes - before.live_bytes));
}

int main(void) {
    snapshot = (snapshot_fn)dlsym(RTLD_DEFAULT, "heap_counter_snapshot");
    reset_peak = (reset_fn)dlsym(RTLD_DEFAULT, "heap_counter_reset_peak");
    if (snapshot == NULL || reset_peak == NULL) {
        fprintf(stderr, "FAIL: heap counter shim is not preloaded\n");
        return 2;
    }
    struct heap_counter_stats probe;
    memset(&probe, 0, sizeof probe);
    snapshot(&probe);
    if (probe.abi_version != HEAP_COUNTER_ABI_VERSION) {
        fprintf(stderr, "FAIL: abi_version=%llu\n", (unsigned long long)probe.abi_version);
        return 2;
    }
    test_counts_and_bytes();
    test_peak_and_low();
    test_realloc();
    test_threads();
    if (failures != 0) {
        fprintf(stderr, "heap_counter selftest: %d failure(s)\n", failures);
        return 1;
    }
    printf("heap_counter selftest: ok\n");
    return 0;
}
