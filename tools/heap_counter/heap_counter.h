/*
 * Process-wide heap counter shim for the Eidos/OpenCV benchmark matrix.
 *
 * Build libheap_counter.so from heap_counter.c and load it with LD_PRELOAD.
 * Harnesses never link against it: they look up heap_counter_snapshot and
 * heap_counter_reset_peak with dlsym(RTLD_DEFAULT, ...) and emit empty memory
 * columns when the shim is absent.
 */
#ifndef EIDOS_HEAP_COUNTER_H
#define EIDOS_HEAP_COUNTER_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define HEAP_COUNTER_ABI_VERSION 1u

/* Layout is part of the ABI; the Rust harness mirrors it with #[repr(C)]. */
struct heap_counter_stats {
    /* HEAP_COUNTER_ABI_VERSION. */
    uint64_t abi_version;
    /* Successful allocation calls: malloc, calloc, realloc (except free-only
     * realloc(p, 0)), posix_memalign, aligned_alloc, memalign, valloc, pvalloc. */
    uint64_t allocs;
    /* Sum of requested sizes for those calls (calloc: nmemb * size). */
    uint64_t alloc_bytes;
    /* free() calls with a non-null pointer, plus realloc(p, 0). */
    uint64_t frees;
    /* Live bytes, measured with malloc_usable_size so frees are exact. */
    uint64_t live_bytes;
    /* Highest live_bytes since the last heap_counter_reset_peak(). */
    uint64_t peak_live_bytes;
    /* Lowest live_bytes since the last heap_counter_reset_peak(). */
    uint64_t low_live_bytes;
};

void heap_counter_snapshot(struct heap_counter_stats* out);

/* Resets both watermarks (peak and low) to the current live_bytes. */
void heap_counter_reset_peak(void);

#ifdef __cplusplus
}
#endif

#endif
