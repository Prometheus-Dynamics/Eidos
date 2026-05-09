# Eidos Acceleration Taxonomy

This taxonomy is the checklist used by crate operation matrices. An operation is not "optimized" just because it has a rayon, SIMD, or NEON path. Most wins should come from choosing the right algorithm, avoiding unnecessary work, and keeping data movement predictable.

## Checklist Categories

- Algorithmic strategy: lower-complexity algorithm, separable kernel, sliding window, integral image, prefix sums, union-find, early rejection, sparse path, or specialized kernel for common parameters.
- Format-native execution: operate directly on the source `FourCc`/layout when practical; avoid hidden RGB/RGBA/luma materialization.
- Memory traffic: single-pass design, row streaming, cache-friendly traversal, predictable stride handling, minimal rereads, and no unnecessary full-frame temporaries.
- Allocation behavior: caller-provided destinations, reusable operation scratch, preallocated output, no allocation in the per-frame hot path.
- ROI/tile/windowing: process only relevant regions, support tiles for cache locality or parallel work, and preserve ROI origin/metadata where needed.
- Precompute/LUT: lookup tables, kernel coefficients, remap maps, histogram state, dictionary tables, decode plans, and reusable dispatch plans.
- Branch/control flow: branch reduction, hot-path specialization, reject fast paths, and separating uncommon error/edge cases from inner loops.
- Parallel CPU: rayon or manual work splitting where the workload is large enough and memory bandwidth does not dominate.
- Portable SIMD: `std::simd` or equivalent portable vector paths where stable and measurable.
- Architecture SIMD: NEON, AVX2, SSE, or other target-specific kernels behind dispatch and benchmarks.
- Benchmark proof: before/after benchmark, format/size/stride labels, allocation/scratch metrics, and regression threshold.

GPU acceleration is intentionally deferred from the near-term crate checklists. The current priority is CPU-side algorithmic, memory, dispatch, parallelism, and SIMD work that maps cleanly to current deployment targets.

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
