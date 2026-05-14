# Performance Gap Task List

This is the active backlog for closing the current 1080p x86 performance and memory gaps without hiding work behind benchmark-specific input shortcuts. The scalar path remains the correctness oracle; x86 backends must preserve the named algorithm and match scalar output within the operation's existing tolerance.

Current reference run:

- Eidos: `metrics/current-x86-rerun-after-gaussian-bayer-2026-05-13`
- OpenCV join: `metrics/opencv-eidos-x86-rerun-after-gaussian-bayer-2026-05-13.md`
- Resolution: `1920x1080`
- Fixtures: `gradient`, `random`, `sparse`, `dense`, `equal_rows`, `flat`, `camera_frame`
- Iterations: `100`

## Targets

- [ ] Keep every comparable operation at or below `1.5x` optimized OpenCV where format and semantics are comparable.
- [ ] Prefer `0 B` scratch for streaming operations.
- [ ] Keep scratch under `100 KiB` where the algorithm does not fundamentally require frame-scale state.
- [ ] Keep per-frame temporary/output allocation at `0 B` in hot paths.
- [ ] Preserve full fixture coverage; no algorithm may special-case fixture identity, value repetition, or synthetic data shape.
- [ ] Record every keep/reject decision with before/after metrics and scratch deltas.

## Current Main Gaps

| Priority | Area | Current Symptom | Main Constraint |
| --- | --- | --- | --- |
| P0 | Packed luma-derived row ops | `motion::absolute_difference` up to `11.96x`, `mask::threshold` up to `8.29x`, `motion::scene_change` up to `6.71x` | Must process packed formats honestly; no fixture/data-shape shortcuts. |
| P0 | Mask topology algorithms | `skeletonize_zhang_suen` up to `1393.34 ms`, `skeletonize` up to `682.68 ms` | Must remain the named thinning algorithm. |
| P0 | Full-frame scratch | `distance_transform` `7.91 MiB`, contour CCOMP `4.46 MiB`, hysteresis `4.00 MiB`, skeletonize `3.96 MiB` | CM5 memory pressure and bandwidth. |
| P1 | Draw overlay/blend | `draw::overlay_frame` around `32-34 ms`, `0 B` scratch | Pure pixel throughput; should be row-kernel friendly. |
| P1 | Filter neighborhood ops | `blur_median` up to `3.26x`, `DoG` up to `1.76x`, `bilateral` up to `1.70x` | Preserve exact kernels and border semantics. |
| P1 | Bayer 3-channel output | Worst row `1.52x`, 4-channel already beats OpenCV | Zero scratch; output packing is the remaining tax. |
| P2 | Color math | `rgb_to_hsv` worst local `16.32 ms`; Lab rows around `1.1x-1.33x` vs OpenCV | Exact rounding/tolerance must be locked before aggressive SIMD. |

## Cross-Cutting Work

- [ ] Add a shared perf notes table to each crate task file with: baseline, OpenCV ratio, scratch, chosen next action, and keep/reject result.
- [ ] Add a small script that prints the top `>1.5x`, `>10 ms`, and `>100 KiB scratch` rows from the latest metrics directory.
- [ ] Add a comparison script mode that groups by operation and reports worst, median, and best fixture ratio instead of only row-level ratios.
- [ ] Add a bench mode for common video-path formats only: `R8`, `GREY`, `NV12`, `YUYV`, `RGBA`, `BGRA`.
- [ ] Add a bench mode for native/common best-case formats only to separate algorithm gap from packed-format tax.
- [ ] Add operation-level metric tags for `streaming`, `stencil`, `topology`, `region`, `draw`, and `color-math`.
- [ ] Add scratch-class tags: `zero`, `row-ring`, `small-table`, `bitset-frame`, `byte-frame`, `u16-frame`, `u32-frame`.
- [ ] Add an automatic warning when a supposedly streaming operation uses more than `100 KiB` scratch.
- [ ] Add exact scalar-vs-x86 parity tests for every new row kernel, including non-vector widths and odd strides.
- [ ] Add random-stride tests for row kernels so benchmarks do not accidentally prove only contiguous happy paths.

## Packed Luma-Derived Ops

These are the largest OpenCV ratio gaps. The goal is to make packed formats respectable without pretending they can always beat native luma.

### Shared Packed Luma Kernels

- [ ] Audit current `eidos-frame` packed luma row APIs and list every crate caller.
- [ ] Add scalar row kernels for fused `RGB3/BGR3/RG24/BG24/RGBA/BGRA/YUYV -> threshold`.
- [ ] Add scalar row kernels for fused two-input packed luma `absolute_difference`.
- [ ] Add scalar row kernels for fused two-input packed luma `threshold_difference`.
- [ ] Add scalar row kernels for fused packed luma `sum_abs_diff` for scene scoring.
- [ ] Split dispatch by format once before the hot loop; remove format checks inside row loops where present.
- [ ] Add YUYV-specific luma extraction that loads only Y bytes.
- [ ] Add RGBA/BGRA-specific scalar loops that ignore alpha without branchy channel maps.
- [ ] Add RGB/BGR 3-byte scalar loops with 2-pixel or 4-pixel unrolling.
- [ ] Add exact rounding tests for each packed luma coefficient path.

### X86 Packed Luma Kernels

- [ ] Add AVX2 packed4 `RGBA/BGRA -> threshold` row kernel.
- [ ] Add AVX2 packed4 `RGBA/BGRA + RGBA/BGRA -> absolute_difference` fused row kernel.
- [ ] Add AVX2 packed4 `RGBA/BGRA + RGBA/BGRA -> threshold_difference` fused row kernel.
- [ ] Add AVX2 packed4 `RGBA/BGRA + RGBA/BGRA -> scene_change SAD` fused row kernel.
- [ ] Add SSSE3/AVX2 RGB/BGR 3-byte luma kernels using shuffle plus multiply-add where exact rounding allows.
- [ ] Add YUYV x86 luma threshold and difference kernels using stride-2 byte loads/shuffles.
- [ ] Add width-tail tests from `0..96` pixels for every packed x86 kernel.
- [ ] Add same-layout and mixed-layout pair tests for two-input packed ops.
- [ ] Benchmark packed kernels on `random`, `flat`, `dense`, and `camera_frame`; keep only wins that generalize.

### Crate Routing

- [ ] Route `mask::threshold` packed formats through fused packed threshold kernels.
- [ ] Route `mask::threshold_otsu` histogram collection through packed luma row kernels.
- [ ] Route `mask::threshold_triangle` histogram collection through packed luma row kernels.
- [ ] Route `mask::apply_luma_arithmetic` packed formats through fused packed arithmetic kernels.
- [ ] Route `motion::absolute_difference` packed formats through fused packed absdiff kernels.
- [ ] Route `motion::scene_change` packed formats through fused packed SAD kernels.
- [ ] Route `filter::blur_median` packed row-ring fill through shared packed luma kernels.
- [ ] Route `filter::blur_gaussian`, DoG, unsharp, and high-boost packed row-ring fill through shared packed luma kernels.
- [ ] Verify packed rows do not allocate or materialize full luma frames unless the caller explicitly asks for reuse.

## Mask Topology Runtime

The slowest absolute runtimes are iterative mask algorithms. These need algorithm-preserving traversal improvements, not a different algorithm hidden under the same name.

### Skeletonization

- [ ] Split `skeletonize` and `skeletonize_zhang_suen` metrics by iteration count, pixels visited, and pixels changed.
- [ ] Add active-frontier tracking for Zhang-Suen: after an iteration, enqueue only neighbors of changed pixels.
- [ ] Add row bitset occupancy to skip rows with no candidate foreground.
- [ ] Add tile/stripe dirty flags to avoid full-frame scans after convergence becomes local.
- [ ] Add early convergence checks based on changed-count, not full-frame equality scans.
- [ ] Add scalar neighbor mask lookup table for the 8-neighborhood deletion predicates.
- [ ] Add x86 helper to compute candidate foreground/neighbor occupancy masks per row.
- [ ] Keep final deletion decisions scalar if vectorizing the predicate risks changing order semantics.
- [ ] Add tests on thin lines, rings, dense blocks, diagonal chains, checkerboards, and noisy random masks.
- [ ] Track worst fixture separately; random/equal_rows behavior should not hide camera-frame performance.

### Flood/Fill/Region Work

- [ ] Audit flood-fill queues for repeated bounds checks and duplicate enqueue attempts.
- [ ] Replace byte visited maps with bitsets where only binary visited state is needed.
- [ ] Add span-based flood fill for horizontal runs while preserving tolerance semantics.
- [ ] Add reusable queue scratch with high-water tracking.
- [ ] Add ROI-bounded flood fill when seed connectivity cannot escape a known component box.
- [ ] Add scalar row scans to find next unvisited foreground run instead of pixel-by-pixel restart.

### Hysteresis

- [ ] Replace full-frame byte state with a 2-bit or bitset state map if only weak/strong/visited states are needed.
- [ ] Split classify, queue propagation, and finalize timings in metrics.
- [ ] Add x86 classify rows for thresholding weak/strong states.
- [ ] Add span/queue propagation to avoid repeatedly scanning stable pixels.
- [ ] Reuse threshold scratch between packed threshold and hysteresis when the operation pipeline permits it.
- [ ] Add compact stack/queue storage using `u32` linear indices only when frame pixels exceed `u16` index range.

## Scratch Reduction

Current memory pressure is mainly explicit scratch, not allocator churn.

### Distance Transform

- [ ] Identify which distance modes truly require `u32`/wide distance storage.
- [ ] Use `u16` or `u8` distance buffers when the output format and maximum distance permit it.
- [ ] Reuse output as distance storage when the algorithm can safely write final distances in place.
- [ ] Split L1/chessboard/L2 implementations so cheap modes do not inherit expensive scratch.
- [ ] Add row-sliced passes where only previous/current/next rows are required.
- [ ] Add saturating-distance mode for `R8` outputs that stops tracking distances above `255` when exact output would clamp.
- [ ] Add x86 row min-plus helpers only after scalar storage width is reduced.
- [ ] Target: reduce `distance_transform` scratch from `7.91 MiB` to under `4 MiB`, then under `100 KiB` for clampable `R8` modes if semantics allow.

### Contour Suzuki-Abe

- [ ] Document exact scratch buffers used by `suzuki_abe_external_border_following` and `suzuki_abe_ccomp_border_following`.
- [ ] Replace full byte/label state with bitsets where only visited/border flags are needed.
- [ ] Use smaller label widths when component count permits; fall back to wider labels only on overflow.
- [ ] Reuse contour scratch across calls through caller-provided scratch objects.
- [ ] Add ROI-bounded contour following for known mask bounds.
- [ ] Keep hierarchy and border-number logic scalar and OpenCV-comparable.
- [ ] Target: reduce CCOMP scratch from `4.46 MiB` toward under `1 MiB` without losing OpenCV hierarchy parity.

### Skeletonize Scratch

- [ ] Replace full-frame mark buffers with bitsets.
- [ ] Reuse active frontier storage between sub-iterations.
- [ ] Store candidate rows as ranges or bitsets, not repeated pixel indices where possible.
- [ ] Target: reduce `skeletonize` scratch from `3.96 MiB` to under `1 MiB`, then test if under `100 KiB` is realistic for 1080p.

### Color Histogram Scratch

- [ ] Review `joint_histogram` scratch shape and bin count assumptions.
- [ ] Support smaller bin configurations without always allocating the maximum histogram.
- [ ] Reuse caller-provided histogram buffers for video streams.
- [ ] Add packed channel histogram kernels for RGBA/BGRA that avoid channel extraction materialization.
- [ ] Target: reduce default scratch from `256 KiB` when fewer bins/channels are requested.

## Draw Throughput

Draw is not memory-heavy, but several rows are slow enough to break the 10 ms target.

- [ ] Confirm current `draw::overlay_frame` x86 backend is used in the full support matrix for all expected blend modes.
- [ ] Add backend tags per draw mode: `source-over`, `replace`, `additive`, `multiply`, etc.
- [ ] Add x86 SourceOver rows for RGB3/BGR3/RG24/BG24 if currently only packed4 is accelerated.
- [ ] Add x86 Replace/additive overlay rows for RGBA/BGRA.
- [ ] Add scalar row-span batching for RGB3/BGR3 to reduce per-pixel function dispatch.
- [ ] Add mask-run extraction so overlay can skip fully transparent/zero mask spans.
- [ ] Add fast row copy for fully opaque overlay spans.
- [ ] Add fast skip for fully transparent overlay spans.
- [ ] Add draw benchmark rows for each blend mode separately.
- [ ] Target: bring `overlay_frame` below `10 ms` for all supported packed layouts, then below `2 ms` for common RGBA/BGRA modes.

## Filter Neighborhood Ops

### Median

- [ ] Add native and packed median compare-network notes to document exact ordering.
- [ ] Add x86 median rows for packed RGB/BGR luma-fill if missing.
- [ ] Add row-ring reuse so packed median does not extract the same source row more than once.
- [ ] Add native YUYV luma row fill for median row rings.
- [ ] Add scalar histogram/sliding median prototype for larger kernels if radius grows beyond 3x3.
- [ ] Target: reduce packed median worst ratio from `3.26x` to under `1.5x`.

### Gaussian, DoG, Sharpen, High Boost

- [ ] Ensure DoG does not run two complete blur pipelines when a fused blur/combine path preserves exact kernels.
- [ ] Reuse row rings between the small and large Gaussian where possible.
- [ ] Add x86 vertical combine rows for packed-luma Gaussian output.
- [ ] Add direct packed luma row fill for YUYV/RGBA/BGRA where missing.
- [ ] Add scalar fast path for common binomial kernels with fixed coefficients.
- [ ] Add tests proving fused paths match separate-pass scalar output.
- [ ] Target: keep Gaussian under `1.5x`; reduce DoG from `1.76x` to under `1.5x`.

### Bilateral

- [ ] Split bilateral metrics into luma extraction, neighborhood load, range weight, and accumulation.
- [ ] Hoist all radius-1 spatial weights to static constants.
- [ ] Precompute small range-weight tables only when table memory is below the scratch budget and benchmarks prove a win.
- [ ] Replace divides in the 3x3 accumulator with reciprocal/multiply when exact rounding is preserved.
- [ ] Add row-cache reuse for packed input luma.
- [ ] Add x86 accumulator prototype for native luma rows, but keep only if table/gather cost does not erase the win.
- [ ] Add scalar unrolled radius-1 disc and square kernels as separate internal backends under the same public algorithm mode.
- [ ] Target: reduce worst ratio from `1.70x` to under `1.5x` without increasing scratch.

### CLAHE

- [ ] Split CLAHE metrics into tile histogram, clipping, redistribution, interpolation, and output write.
- [ ] Reuse tile histograms and clip buffers across frames.
- [ ] Add smaller histogram storage where bin count is below 256.
- [ ] Add x86 histogram update only after scalar tiling is cache-friendly.
- [ ] Add tile-row output interpolation kernels.
- [ ] Target: bring `clahe` worst local time below `10 ms` on random/camera fixtures.

## Color Math

- [ ] Add operation-specific correctness fixtures for HSV, Lab, YCbCr, premultiply, and Bayer.
- [ ] Add OpenCV tolerance notes per color conversion; do not vectorize until rounding expectations are explicit.
- [ ] Add scalar fixed-point HSV conversion prototype for RGB/BGR/RGBA/BGRA.
- [ ] Add x86 HSV conversion only after scalar fixed-point output is locked.
- [ ] Add direct same-layout Lab rows for all packed layouts.
- [ ] Evaluate larger RGB-to-Lab LUT partitions, with static memory budget documented.
- [ ] Add reusable color conversion plan objects for video streams so tables are initialized once.
- [ ] Add x86 Bayer 3-channel store improvements to close the remaining `1.52x` row.
- [ ] Add output-layout-specialized Bayer rows instead of generic channel map stores.
- [ ] Add tests for Bayer border rows, odd widths, and all four CFA patterns.
- [ ] Target: keep Bayer all rows under `1.5x`; bring HSV worst local time below `10 ms`; keep Lab under `1.5x`.

## Geometry And Sampling

Geometry is currently in good shape, but it still needs guardrails as acceleration grows.

- [ ] Add explicit metric tags for identity, translation, affine general, remap nearest, and remap linear.
- [ ] Add x86 RGB3/BGR3 bilinear rows if 3-byte packed remap remains slower than packed4.
- [ ] Add scalar row-specialized affine paths for common scale-only and translation-only transforms.
- [ ] Add ROI support to avoid full-frame warp when callers request subregions.
- [ ] Add precomputed remap-plan object for video streams using the same map repeatedly.
- [ ] Add optional fixed-point map representation to reduce map bandwidth.
- [ ] Add tests for border modes and fractional offsets before adding more SIMD.

## Bench And Validation Work

- [ ] Re-run full Eidos x86 support matrix after each P0 batch.
- [ ] Re-run OpenCV comparison on the same fixtures after each P0 batch.
- [ ] Add a summary artifact listing only rows over `1.5x`, over `10 ms`, or over `100 KiB` scratch.
- [ ] Add scalar-vs-x86 diff images/checksums for representative image outputs.
- [ ] Add fixture-specific summary: random, camera, sparse, dense, flat, equal rows, gradient.
- [ ] Add per-crate markdown tables for "kept optimizations" and "rejected optimizations".
- [ ] Add benchmark noise guard: rerun suspicious regressions before reverting or keeping.
- [ ] Add `--operations` and `--formats` filters if not already available for focused reruns.
- [ ] Add memory bandwidth notes for CM5: bytes read/written per pixel where easy to estimate.

## Suggested Execution Order

1. [ ] Packed fused row kernels: threshold, absolute difference, scene change.
2. [ ] Mask scratch audit: distance transform, hysteresis, skeletonize, Suzuki-Abe.
3. [ ] Skeletonization active-frontier work.
4. [ ] Draw overlay row kernels and mode-specific metrics.
5. [ ] Packed median and DoG row-ring reuse.
6. [ ] Bayer 3-channel store cleanup.
7. [ ] Bilateral radius-1 scalar/x86 accumulator trials.
8. [ ] Color HSV/Lab correctness lock and fixed-point/table experiments.
9. [ ] Full rebench and OpenCV comparison.
10. [ ] Update this checklist with keep/reject results and next bottlenecks.

