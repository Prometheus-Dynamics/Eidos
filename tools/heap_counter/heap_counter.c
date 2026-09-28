/*
 * LD_PRELOAD heap counter for the Eidos/OpenCV benchmark matrix.
 *
 * Interposes the glibc allocation entry points and forwards each one to the
 * matching glibc __libc_* implementation, so no dlsym bootstrap (and no
 * recursion through dlsym's own allocations) is needed. Counters are C11
 * atomics because Rayon, OpenMP, and OpenCV worker threads allocate
 * concurrently. Live bytes are tracked with malloc_usable_size on both the
 * allocation and the free side, so every free subtracts exactly what its
 * allocation added.
 *
 * glibc only: __libc_malloc and friends are exported GLIBC_2.2.5 symbols.
 */
#define _GNU_SOURCE
#include "heap_counter.h"

#include <errno.h>
#include <malloc.h>
#include <stdatomic.h>
#include <stddef.h>
#include <stdint.h>
#include <unistd.h>

extern void* __libc_malloc(size_t size);
extern void __libc_free(void* ptr);
extern void* __libc_calloc(size_t nmemb, size_t size);
extern void* __libc_realloc(void* ptr, size_t size);
extern void* __libc_memalign(size_t alignment, size_t size);
extern void* __libc_valloc(size_t size);
extern void* __libc_pvalloc(size_t size);

#define EXPORT __attribute__((visibility("default")))

static _Atomic uint64_t g_allocs;
static _Atomic uint64_t g_alloc_bytes;
static _Atomic uint64_t g_frees;
static _Atomic int64_t g_live;
static _Atomic int64_t g_peak;
static _Atomic int64_t g_low;

static void raise_peak(int64_t live) {
    int64_t peak = atomic_load_explicit(&g_peak, memory_order_relaxed);
    while (live > peak &&
           !atomic_compare_exchange_weak_explicit(
               &g_peak, &peak, live, memory_order_relaxed, memory_order_relaxed)) {
    }
}

static void lower_low(int64_t live) {
    int64_t low = atomic_load_explicit(&g_low, memory_order_relaxed);
    while (live < low &&
           !atomic_compare_exchange_weak_explicit(
               &g_low, &low, live, memory_order_relaxed, memory_order_relaxed)) {
    }
}

static void add_live(int64_t delta) {
    const int64_t live =
        atomic_fetch_add_explicit(&g_live, delta, memory_order_relaxed) + delta;
    if (delta > 0) {
        raise_peak(live);
    } else if (delta < 0) {
        lower_low(live);
    }
}

static void* record_alloc(void* ptr, size_t requested) {
    if (ptr != NULL) {
        atomic_fetch_add_explicit(&g_allocs, 1, memory_order_relaxed);
        atomic_fetch_add_explicit(&g_alloc_bytes, requested, memory_order_relaxed);
        add_live((int64_t)malloc_usable_size(ptr));
    }
    return ptr;
}

static void record_free(void* ptr) {
    atomic_fetch_add_explicit(&g_frees, 1, memory_order_relaxed);
    add_live(-(int64_t)malloc_usable_size(ptr));
}

EXPORT void* malloc(size_t size) {
    return record_alloc(__libc_malloc(size), size);
}

EXPORT void free(void* ptr) {
    if (ptr == NULL) {
        return;
    }
    record_free(ptr);
    __libc_free(ptr);
}

EXPORT void* calloc(size_t nmemb, size_t size) {
    size_t total = 0;
    if (__builtin_mul_overflow(nmemb, size, &total)) {
        errno = ENOMEM;
        return NULL;
    }
    return record_alloc(__libc_calloc(nmemb, size), total);
}

EXPORT void* realloc(void* ptr, size_t size) {
    if (ptr == NULL) {
        return malloc(size);
    }
    if (size == 0) {
        /* glibc frees and returns NULL for realloc(p, 0). */
        free(ptr);
        return NULL;
    }
    const size_t old_usable = malloc_usable_size(ptr);
    void* result = __libc_realloc(ptr, size);
    if (result != NULL) {
        atomic_fetch_add_explicit(&g_allocs, 1, memory_order_relaxed);
        atomic_fetch_add_explicit(&g_alloc_bytes, size, memory_order_relaxed);
        const size_t new_usable = malloc_usable_size(result);
        if (result == ptr) {
            /* Resized in place: the two blocks never coexisted. */
            add_live((int64_t)new_usable - (int64_t)old_usable);
        } else {
            /* Moved: glibc held both blocks during the copy, so the peak
             * sees old + new before the old block is released. */
            atomic_fetch_add_explicit(&g_frees, 1, memory_order_relaxed);
            add_live((int64_t)new_usable);
            add_live(-(int64_t)old_usable);
        }
    }
    return result;
}

/* glibc's reallocarray calls its internal realloc directly, which would free a
 * tracked block behind our back, so it is interposed too. */
EXPORT void* reallocarray(void* ptr, size_t nmemb, size_t size) {
    size_t total = 0;
    if (__builtin_mul_overflow(nmemb, size, &total)) {
        errno = ENOMEM;
        return NULL;
    }
    return realloc(ptr, total);
}

EXPORT int posix_memalign(void** out, size_t alignment, size_t size) {
    if (alignment % sizeof(void*) != 0 || (alignment & (alignment - 1)) != 0 ||
        alignment == 0) {
        return EINVAL;
    }
    void* ptr = __libc_memalign(alignment, size);
    if (ptr == NULL) {
        return ENOMEM;
    }
    *out = record_alloc(ptr, size);
    return 0;
}

EXPORT void* aligned_alloc(size_t alignment, size_t size) {
    if (alignment == 0 || (alignment & (alignment - 1)) != 0) {
        errno = EINVAL;
        return NULL;
    }
    return record_alloc(__libc_memalign(alignment, size), size);
}

EXPORT void* memalign(size_t alignment, size_t size) {
    return record_alloc(__libc_memalign(alignment, size), size);
}

EXPORT void* valloc(size_t size) {
    return record_alloc(__libc_valloc(size), size);
}

EXPORT void* pvalloc(size_t size) {
    return record_alloc(__libc_pvalloc(size), size);
}

static uint64_t clamp_unsigned(int64_t value) {
    return value < 0 ? 0u : (uint64_t)value;
}

EXPORT void heap_counter_snapshot(struct heap_counter_stats* out) {
    if (out == NULL) {
        return;
    }
    out->abi_version = HEAP_COUNTER_ABI_VERSION;
    out->allocs = atomic_load_explicit(&g_allocs, memory_order_relaxed);
    out->alloc_bytes = atomic_load_explicit(&g_alloc_bytes, memory_order_relaxed);
    out->frees = atomic_load_explicit(&g_frees, memory_order_relaxed);
    out->live_bytes = clamp_unsigned(atomic_load_explicit(&g_live, memory_order_relaxed));
    out->peak_live_bytes = clamp_unsigned(atomic_load_explicit(&g_peak, memory_order_relaxed));
    out->low_live_bytes = clamp_unsigned(atomic_load_explicit(&g_low, memory_order_relaxed));
}

EXPORT void heap_counter_reset_peak(void) {
    const int64_t live = atomic_load_explicit(&g_live, memory_order_relaxed);
    atomic_store_explicit(&g_peak, live, memory_order_relaxed);
    atomic_store_explicit(&g_low, live, memory_order_relaxed);
}
