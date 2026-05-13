# Eidos Acceleration Taxonomy

This taxonomy is the checklist used by crate operation matrices. An operation is not "optimized" just because it has a rayon, SIMD, or NEON path. Most wins should come from choosing the right algorithm, avoiding unnecessary work, and keeping data movement predictable.

## Checklist Categories

- Algorithmic strategy: lower-complexity algorithm, separable kernel, sliding window, integral image, prefix sums, union-find, early rejection, sparse path, or specialized kernel for common parameters.
- Format-native execution: operate directly on the source `FourCc`/layout when practical; avoid hidden RGB/RGBA/luma materialization.
- Memory traffic: single-pass design, row streaming, cache-friendly traversal, predictable stride handling, minimal rereads, and no unnecessary full-frame temporaries.
- Allocation behavior: caller-provided destinations, reusable operation scratch, preallocated output, no allocation in the per-frame hot path.
- ROI/tile/windowing: process only relevant regions, support tiles for cache locality or rayon work, and preserve ROI origin/metadata where needed.
- Precompute/LUT: lookup tables, kernel coefficients, remap maps, histogram state, dictionary tables, decode plans, and reusable dispatch plans.
- Branch/control flow: branch reduction, hot-path specialization, reject fast paths, and separating uncommon error/edge cases from inner loops.
- Parallel CPU: rayon or manual work splitting where the workload is large enough and memory bandwidth does not dominate.
- Portable SIMD: `std::simd` or equivalent portable vector paths where stable and measurable.
- Architecture SIMD: NEON, AVX2, SSE, or other target-specific kernels behind dispatch and benchmarks.
- Benchmark proof: before/after benchmark, format/size/stride labels, allocation/scratch metrics, and regression threshold.

GPU acceleration is intentionally deferred from the near-term crate checklists. The current priority is CPU-side algorithmic, memory, dispatch, rayon, and SIMD work that maps cleanly to current deployment targets.

## Matrix Rule

Every operation row should eventually answer:

- [ ] Algorithmic strategy
- [ ] Format-native execution
- [ ] Allocation-free hot path
- [ ] Reusable scratch/precompute
- [ ] ROI/tile/windowed execution
- [ ] Cache-friendly traversal
- [ ] Branch/dispatch specialization
- [ ] Parallel CPU path
- [ ] Portable SIMD path
- [ ] Architecture SIMD path
- [ ] Benchmark/regression coverage

## CPU Acceleration Toolbox

These are CPU-side techniques only. GPU, DSP, and external accelerator paths stay out of scope until the CPU baseline is honest and reproducible.

| Technique | CPU-specific? | Architecture-specific? | Notes |
| --- | --- | --- | --- |
| Algorithmic specialization | No | No | Same public algorithm, less avoidable work: separable kernels, row rings, prefix sums, integral images, histogram windows, and fused passes. |
| Format-native kernels | No | No | Operate on the caller's layout directly when the operation semantics allow it; avoid hidden packed-to-RGB/luma materialization. |
| In-place destination support | No | No | Valid only when read/write dependencies are safe or when traversal order preserves required source samples. |
| Borrowed/zero-copy views | No | No | Use ROIs, planes, row slices, and shared lookup/precompute state instead of allocating converted frames. |
| Scratch reuse | No | No | Keep operation-owned buffers sized for the high-water mark; no per-frame hot-path allocation. |
| Cache/blocking/tiling | CPU-oriented | No | Improves locality and can reduce scratch size; tile boundaries must preserve exact kernel/border semantics. |
| Branch and dispatch splitting | CPU-oriented | No | Separate common parameter sets, border rows, and cold edge cases from inner loops. |
| Fixed-point arithmetic | CPU-oriented | No | Useful for color, filtering, geometry, and demosaic when it preserves defined rounding/clamping behavior. |
| Lookup tables/precompute | CPU-oriented | No | Good for gamma/color maps, remap plans, kernels, and dictionary decisions; must account for static and reusable memory. |
| Manual loop unrolling | CPU-oriented | No | Portable, but should be backed by benchmarks because it can hurt instruction cache and compiler scheduling. |
| Rayon/manual threading | Yes | No | CPU work splitting. Useful after single-thread memory traffic is under control. |
| SIMD | Yes | No | Portable vector paths where available; still acceleration work and must stay behind benchmarked paths. |
| Architecture SIMD | Yes | Yes | NEON/SSE/AVX/etc. behind dispatch, feature gates, and per-target benchmarks. |
| CPU intrinsic prefetch | Yes | Often | Last-resort memory-latency tuning after layout and traversal are fixed. |

## Current Algorithm Benefit Map

| Area | Pre-acceleration work | Later CPU acceleration fit |
| --- | --- | --- |
| Contours, Suzuki-Abe | Use real border-number raster following for OpenCV-comparable outer/hole hierarchy; reduce scratch from full component labels where possible after correctness. | SIMD has low value for pointer-like border walks; threading may help independent ROIs/tiles, but hierarchy merging is non-trivial. |
| Bayer demosaic | Reduce repeated neighbor loads with row-pair algebra and exact bilinear rounding. | Strong SIMD/NEON candidate because channels are regular stencil math. |
| Bilateral 3x3 | Hoist invariant spatial weights, reduce divides/loads, keep pair tables small or reusable only if they pay for real fixtures. | SIMD can help weighted sums, but range lookup and gathers limit ideal speedup. |
| RGB/Lab and color transforms | Fixed-point/LUT partitioning with bounded static memory and exact output tests against OpenCV tolerances. | SIMD helps packed arithmetic and widening once rounding semantics are locked. |
| Gaussian, DoG, sharpen | Fuse blur/combine where the named algorithm permits; use row rings and separable/binomial kernels exactly. | SIMD and threading both fit well after scratch reuse is clean. |
| Packed luma-derived ops | Add native packed-row kernels or reusable luma row rings so threshold/diff/scene/median do not repeatedly extract temporary luma. | SIMD is likely required for parity with unpacked paths on packed formats. |
| Warp/remap | Split identity/copy, translation, and general affine/remap paths without changing interpolation or border semantics. | SIMD helps interpolation math; threading helps large frames if memory bandwidth holds. |

## Feature Gate Layout

Acceleration gates are intentionally inert until a crate has a proven backend. They exist so crate APIs, benchmarks, and CI can select the same names before implementation starts.

| Feature | Meaning | Composition rule |
| --- | --- | --- |
| `rayon` | CPU work splitting with rayon or manual chunking. | Can compose with scalar, portable SIMD, or architecture SIMD only after tile/chunk boundaries are proven identical to scalar output. |
| `simd` | Portable vector kernels that are not tied to one CPU family. | Should be selected before target-specific SIMD unless a target-specific backend is explicitly faster. |
| `neon` | AArch64 NEON implementations. | Must be guarded by both `feature = "neon"` and `target_arch = "aarch64"` or equivalent target-feature checks. |
| `x86` | x86/x86_64 SIMD implementations such as SSE/AVX. | Must be guarded by both `feature = "x86"` and runtime or compile-time CPU feature checks. |

The default backend remains scalar. Architecture-specific features are opt-in because `cargo test --all-features` must stay buildable on non-matching hosts, and because target-specific code must never silently replace the reference path without benchmark and correctness evidence.

Backend modules should follow this order:

1. `scalar`: always present and treated as the correctness oracle.
2. `simd`: compiled only with `simd`.
3. `neon` or `x86`: compiled only with both crate feature and target guards.
4. `rayon`: dispatch wrapper that splits work and calls the best available per-chunk kernel.

This means the natural composition is `rayon(best_scalar_or_simd_kernel)`, not a separate duplicate algorithm for every feature combination. The operation owns algorithm semantics once; backends only change how the same row, tile, or stencil kernel is executed.

## First Exploration Order

1. Packed luma-derived row kernels: threshold, fixed/adaptive threshold input rows, frame difference, scene change, and median-style packed paths all pay the same byte-unpack/luma math tax. A shared vectorized packed-luma row backend should improve several crates at once.
2. Bayer bilinear demosaic: regular stencil math, no scratch, high remaining gap, and a clean scalar oracle. This is the best first architecture SIMD proof.
3. Gaussian-family row kernels: blur, DoG, sharpen, and high-boost have regular row/column kernels and can combine SIMD with rayon tiling after border parity is locked.
4. Motion difference and threshold-style mask ops: simple byte math, easy exactness tests, and useful for video streams.
5. Draw packed pixel writes: contour/detection overlays are currently scalar writes; SIMD can help clears/fills/blends, while streaming primitives should happen before threading.
6. Contours: keep scalar Suzuki-Abe as the primary path. Acceleration should target scanning/marking helpers and ROI/tile scheduling only after hierarchy parity is protected.

Do not start with contours as the SIMD proving ground. Border following has data-dependent control flow, so SIMD will not explain or close large contour gaps by itself. Use contours to prove better memory layout, streaming draw, and carefully scoped scan helpers.
