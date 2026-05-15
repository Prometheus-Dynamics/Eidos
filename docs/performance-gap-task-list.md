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
- [ ] Keep per-frame temporary/output allocation at `0 B` in hot paths. Progress: component ROI scans use a borrowed row-source wrapper instead of materializing ROI row slices, component filtering reuses generation-marked label maps, keep-top-N reuses retained component sort scratch, component feature extraction reuses its moments buffer, connected-component label images can export into caller-owned `u32` buffers, caller-owned output reserve paths now request full target capacity instead of an ineffective capacity delta, color ROI/masked/weighted stats plus ROI histograms aggregate rows directly instead of materializing selected pixels, hit-or-miss reuses precomputed non-`Any` kernel offsets, configurable morphology reuses cached kernel offsets and rebuilds changed-kernel offsets in the retained buffer, DoG/LoG fallback Gaussian buffers reuse their vertical sum rows, draw filled polygons reuse one scanline intersection buffer per polygon instead of allocating per row, ArUco detection drawing streams marker edges directly instead of building line primitives, component-label drawing streams bounds rectangles directly instead of building rectangle primitives, flow-vector drawing streams arrows directly instead of building arrow primitives, pose-axis drawing streams projected axes directly instead of building arrow primitives, draw adapter primitive/label helpers and HUD layout labels now have caller-owned output variants, prepared draw batches can refresh or clear bounds in place without dropping retained capacity, and generic luma primitive drawing no longer materializes segment/point vectors, sampling has borrowed fill APIs for luma/color/subpixel/quad patches and dense luma remaps with wrong-size failure coverage that preserves caller luma and color buffers for axis-aligned, subpixel, quad, nearest-remap, and bilinear-remap fills, reusable grid-center output with correct retained-capacity growth, and cell-luma sampling accumulates mean/min/max/majority/adaptive stats without materializing cell values, generic local min/max/mean/range filters stream aggregates without window scratch, geometry remap maps can now fill caller-owned point buffers for affine, perspective, camera-model, and fixed-point grids with failure coverage that preserves retained capacity, contour convex hulls, convexity defects, and ranking helpers can fill caller-owned buffers with reusable sort/upper/hull/defect/index scratch and correct retained-capacity growth, quad extraction scores hull points directly without cloning them into a temporary contour, ArUco quad/detection payloads are copyable value types, ArUco detection samples marker grids directly into packed bytes instead of allocating per-quad `Vec<bool>` grids, ArUco quad decoding plus full and prepared detector APIs can fill caller-owned detection outputs, ArUco detection ID merge compacts in the caller-owned output instead of allocating a map, ArUco detection dedup plus spatial merge outputs can reuse caller-owned vectors and spatial merge side scratch, nested suppression no longer materializes area/center side vectors, and tag homography uses fixed four-point pairs instead of a heap vector, temporal smoothers/stabilizers reuse seen-ID sets across frames instead of allocating per update, track stabilization has borrowed-output update APIs for video callers that retain result buffers, observation consensus can reuse accepted/rejected result buffers plus grouped observation scratch and fuses the default mean path directly from retained indices, and prediction has a borrowed-output API for reusable point/velocity buffers.
- [ ] Preserve full fixture coverage; no algorithm may special-case fixture identity, value repetition, or synthetic data shape. Progress: production fixture-identity audit found fixture pattern references only in benchmark fixture generation, the test-fixtures crate, or cfg(test) modules; hot operation crates remain input-driven.
- [x] Record every keep/reject decision with before/after metrics and scratch deltas. See `docs/performance-optimization-decisions.md`; it is now the keep/reject ledger and requires metric references plus scratch deltas before new rows are accepted.

## Current Main Gaps

| Priority | Area | Current Symptom | Main Constraint |
| --- | --- | --- | --- |
| P0 | Packed luma-derived row ops | `motion::absolute_difference` up to `11.96x`, `mask::threshold` up to `8.29x`, `motion::scene_change` up to `6.71x` | Must process packed formats honestly; no fixture/data-shape shortcuts. |
| P0 | Mask topology algorithms | `skeletonize_zhang_suen` up to `1393.34 ms`, `skeletonize` up to `682.68 ms` | Must remain the named thinning algorithm. |
| P0 | Full-frame scratch | `distance_transform` `7.91 MiB`, contour CCOMP `4.46 MiB`, hysteresis `4.00 MiB`, skeletonize `3.96 MiB` | CM5 memory pressure and bandwidth. |
| P1 | Draw overlay/blend | `draw::overlay_frame` around `32-34 ms`, `0 B` scratch | Pure pixel throughput; should be row-kernel friendly. |
| P1 | Filter neighborhood ops | `blur_median` up to `3.26x`, `DoG` up to `1.76x`, `bilateral` up to `1.70x` | Preserve exact kernels and border semantics. |
| P1 | Bayer 3-channel output | Rechecked focused rows are below the old `1.52x` edge case; 3-channel rows sit around `0.93-1.0 ms` at 1080p with `0 B` scratch, while 4-channel rows remain around `0.62-0.65 ms` | Zero scratch; output packing is still the remaining tax, but the current rows are inside the `1.5x` target band. |
| P2 | Color math | `rgb_to_hsv` worst local `16.32 ms`; Lab rows around `1.1x-1.33x` vs OpenCV | Exact rounding/tolerance must be locked before aggressive SIMD. |

## Cross-Cutting Work

- [x] Add a shared perf notes table to each crate task file with: baseline, OpenCV ratio, scratch, chosen next action, and keep/reject result. See `docs/performance-crate-notes.md`.
- [x] Add a small script that prints the top `>1.5x`, `>10 ms`, and `>100 KiB scratch` rows from the latest metrics directory. `testing/summarize_metrics.py` can summarize an Eidos metrics directory and optional OpenCV join.
- [x] Add a comparison script mode that groups by operation and reports worst, median, and best fixture ratio instead of only row-level ratios. `testing/summarize_metrics.py --opencv-join ...` emits operation-level worst/median/best ratios.
- [x] Add a bench mode for common video-path formats only: `R8`, `GREY`, `NV12`, `YUYV`, `RGBA`, `BGRA`. `support_matrix --format-set common-video` narrows rows to those formats.
- [x] Add a bench mode for native/common best-case formats only to separate algorithm gap from packed-format tax. `support_matrix --format-set native-best` narrows to native rows on common best-case formats.
- [x] Add operation-level metric tags for `streaming`, `stencil`, `topology`, `region`, `draw`, and `color-math`. Metrics markdown now includes a `Tag` column.
- [x] Add scratch-class tags: `zero`, `row-ring`, `small-table`, `bitset-frame`, `byte-frame`, `u16-frame`, `u32-frame`. Metrics markdown now includes a `Scratch Class` column.
- [x] Add an automatic warning when a supposedly streaming operation uses more than `100 KiB` scratch. Metrics index now emits a `Scratch Warnings` section for streaming rows over the threshold.
- [x] Add exact scalar-vs-x86 parity tests for every new row kernel, including non-vector widths and odd strides. See `docs/x86-row-parity-audit.md`; frame owns broad shared row parity, and crate-local color, filter, geometry, mask, and motion x86 rows now have direct or operation-oracle scalar parity coverage for short, odd, vector-tail, and strided rows where applicable.
- [x] Add random-stride tests for row kernels so benchmarks do not accidentally prove only contiguous happy paths. Shared strided luma copy, threshold, grayscale arithmetic, and SAD helpers now cover deterministic odd strides.
- [x] Add a dependency map of shared kernels to consuming operations so one row-kernel improvement can be verified across every crate it affects. See `docs/performance-kernel-dependency-map.md`.
- [x] Add a "kernel owner" note for each shared primitive: `frame`, `sampling`, `scratch`, `filter`, `mask`, or crate-local. See `docs/performance-kernel-dependency-map.md`.
- [x] Add a "do not duplicate" audit for x86 intrinsics: repeated byte load, luma, absdiff, threshold, blend, and horizontal sum code should be owned once. See `docs/performance-kernel-dependency-map.md`.
- [x] Add a repeated-pass audit for every operation: count full-frame reads, full-frame writes, and full-frame scratch scans. See `docs/performance-hot-loop-audit.md`.
- [x] Add a dispatch audit: every operation should pick algorithm/mode/layout/backend once before entering hot loops. See `docs/performance-hot-loop-audit.md`.
- [x] Add an in-place capability matrix: safe in-place, unsafe in-place, scratch-assisted in-place, or impossible. See `docs/in-place-capability-matrix.md`.
- [x] Add a zero-copy/borrow capability matrix for ROI, plane views, row views, and output reuse. See `docs/zero-copy-borrow-matrix.md`.
- [x] Add a precompute-plan capability matrix for video streams: reusable maps, LUTs, kernels, histograms, contour scratch, and row rings. See `docs/precompute-plan-matrix.md`.
- [x] Add "same source row read count" metrics for stencil operations that repeatedly sample neighboring rows. Per-crate metrics markdown now exposes declared reads-per-pixel and writes-per-pixel beside measured byte counters, making repeated source-row pressure visible for stencil/local-window rows.
- [x] Add "branch density" notes for topology and color conversion hot loops where branch mispredicts are likely a real cost. See `docs/performance-hot-loop-audit.md`.

## Shared Kernel Consolidation

The largest long-term win is to stop solving the same byte, row, stencil, and scratch problems separately in each crate. These tasks are about making one well-tested primitive lift many operations.

### Row Load And Store Primitives

- [x] Inventory all direct row iteration code in `color`, `mask`, `motion`, `filter`, `geometry`, and `draw`. See `docs/performance-hot-loop-audit.md`.
- [x] Consolidate row slicing, stride validation, and tail handling into shared helpers. `eidos-frame` now owns `row_prefix`, `row_prefix_mut`, packed row prefix, and checked visible-byte helpers; representative copy rows use those helpers and frame tests cover short rows and packed byte validation.
- [x] Add shared scalar `copy_row` for `u8`, packed3, and packed4 layouts. Frame owns checked `copy_u8_row` and packed row copy helpers; color native luma copy uses the shared path.
- [x] Add shared x86 `copy_row` or delegate to `copy_from_slice` only after benchmarks prove the standard path is best. `copy_u8_row` and `copy_packed_row` intentionally delegate to `copy_from_slice`; see `docs/copy-row-backend-decision.md`.
- [x] Add shared row fill for `u8`, packed3, packed4, and arbitrary repeated pixel values. Frame owns `fill_u8_row`, packed4 pattern fill, and packed RGB/RGBA color fill; draw uses the shared packed fill path.
- [x] Add shared row blend/write-mask helpers that draw, color, and motion can reuse. Frame-owned mask highlight, RGBA mask replace, SourceOver, and additive packed row primitives are now exposed through the shared row-kernel facade; draw and motion already route their overlay/highlight rows through these helpers.
- [x] Add shared row min/max scan helpers for contrast, normalization, thresholding, and statistics. Frame owns native and strided luma row min/max scans; frame-level luma min/max, luma normalization, and packed channel stats now use frame-owned scan paths.
- [x] Add shared row histogram helpers for luma, channel, and small-bin histograms. Frame now owns luma histograms, packed channel histograms, and scene small-bin delta histograms.
- [x] Add shared row compare helpers: threshold, range threshold, equality mask, greater-than mask. Frame now owns threshold, native/strided range masks, packed channel range masks, equality masks, and greater-than masks.
- [x] Add shared row pack/unpack helpers for `u8`, `u16`, and `i16` intermediate buffers. Frame owns scalar u8->u16, u8->i16, u16->u8 saturating, and i16->u8 saturating row helpers with tail-width tests.
- [x] Add parity tests for all shared helpers with padded strides and odd widths. See `docs/shared-row-parity-coverage.md`; frame-owned row helpers cover odd widths, vector tails, padded destination tails, odd strides, packed layout pairs, and ROI/visible-row padding.

### Luma And Channel Derived Rows

- [x] Create a single luma coefficient definition and rounding policy used by every crate. `eidos-frame` now owns packed Rec.601 luma sums plus truncate and rounded helpers; mask, motion, filter, and color call through that policy.
- [x] Add shared scalar luma row readers that can either write a luma row or call a fused callback. `LumaRow::copy_luma_to` now centralizes native, YUYV, and packed luma row materialization.
- [x] Add shared x86 luma row readers for RGB/BGR packed3, packed4, NV12, and YUYV. Packed RGB/BGR use `packed_luma_row`; YUYV now uses `luma_strided_row`; NV12/native rows use direct row copies.
- [x] Add channel-select row readers so color histograms and draw paths can avoid generic format maps. Packed channel extraction, packed blend, mask overlay, constant-color span, and frame-overlay row math now live in `eidos-frame`; draw owns clipping/span/window generation and delegates packed row writes through frame-owned helpers. See `docs/alpha-blend-row-ownership.md` and `docs/color-row-primitive-consolidation.md`.
- [x] Add alpha-read/alpha-write helpers for premultiply, blending, overlay, and masking. Frame owns packed alpha row/range helpers with RGB/BGR treated as opaque, premultiply/unpremultiply rows, masked blend rows, constant-color span blend rows, and packed4 frame overlay rows. See `docs/alpha-blend-row-ownership.md`.
- [x] Add pair-row luma readers for two-input motion operations. `sum_abs_diff_luma_rows` now centralizes native, YUYV, same-packed, and mixed-format row-pair SAD.
- [x] Add row-ring luma cache owned by `frame` or `scratch` so filter/mask/motion do not each build their own. Frame now exposes `ensure_luma_row_ring_row` over `LumaRows`, and scratch owns reusable row-ring/tag storage.
- [x] Add a no-materialize rule: derived luma should be row-streamed unless an operation documents reuse. The shared luma rule is row-stream by default; row-ring materialization is the documented reuse exception for local-window operations.
- [x] Benchmark shared luma readers alone, then through every consumer operation. Support-matrix rows now include `frame/luma_access` for native luma, NV12, YUYV, and packed RGB/BGR/RGBA/BGRA inputs, while existing mask/filter/color/motion consumers continue exercising the same shared luma row readers through operation benchmarks.

### Byte Math Primitives

- [x] Consolidate `absdiff`, saturated add/sub, min/max, clamp, threshold, and compare into shared scalar/x86 rows. Frame owns scalar rows and x86 prefixes for absdiff, saturating add/sub, min/max, clamp, threshold, range, equality, greater-than, and binary mask combine. See `docs/shared-byte-math-row-audit.md`.
- [x] Add shared horizontal sum and SAD rows for scene change, metrics, histograms, and template scoring. `sum_abs_diff_luma_rows` and `luma_row_pair_delta_*stats` now own scene-change row deltas and histogram bins.
- [x] Add shared masked copy/select rows for draw overlay, mask apply, and color apply-mask. Frame owns sparse mask apply, RGBA mask replace, packed RGB clear-by-mask, and packed overlay rows; draw, mask, motion, and color apply-mask now call shared row helpers.
- [x] Add shared binary mask combine rows for mask ops and detector preprocessing. Mask combine now uses frame-owned scalar/x86 binary mask row kernels.
- [x] Add shared bit-pack and bit-unpack rows for occupancy maps, visited maps, and compact masks. Frame owns scalar LSB-first byte-mask bit pack/unpack helpers with odd-width and tail-preservation tests.
- [x] Add shared prefix-sum row primitives for integral image, adaptive threshold, box blur, and local statistics. Frame owns leading-zero exclusive `u8 -> u32` and `u8 -> (u32, u64 square)` row prefix helpers with odd-width and tail-preservation tests.
- [x] Add shared sliding-window row primitives for box filters, local mean, and variance. Frame owns scalar truncated-edge rolling `u32` and paired `u32/u64` row window sums with radius and tail-width parity tests.
- [ ] Add x86 variants only after scalar ownership and exactness are locked.

### Stencil And Row-Ring Primitives

- [ ] Consolidate 3-row ring buffer management for Gaussian, median, edge, morphology, demosaic, and local statistics.
- [x] Add shared border-row policies: clamp, constant, reflect, replicate, and skip-border. Frame owns scalar 1D border sample/index helpers for clamp, constant, reflect, replicate, and skip semantics with coordinate parity tests.
- [x] Add shared 3x3 neighborhood load helpers for scalar kernels. Frame owns a clamp-edge `Neighborhood3x3U8` loader with parity coverage, and the median/gradient scalar tails use the shared loader.
- [ ] Add shared x86 inner-row stencil helpers for 3x3 separable and non-separable kernels.
- [x] Add shared morphology min/max row kernels for mask and filter users. Frame owns binary 3x3 morphology rows for mask users plus grayscale 3x3 min/max/gradient inner rows for filter-style kernels.
- [x] Add shared gradient row kernels for Sobel, Scharr, Prewitt, gate-by-gradient, and detector edge scoring. Frame owns Sobel/Prewitt/Scharr 3x3 magnitude rows plus gradient-threshold mask gating, with filter and mask callers routed through those shared kernels.
- [x] Add shared row-ring lifetime support in scratch so video loops can reuse capacity. Scratch now owns a named `u8` row-ring plus `usize` row-tag helper that preserves capacity and invalidates tags between requests.
- [x] Add tests proving border rows match scalar reference for each supported border policy. Frame now checks clamp, constant, reflect, replicate, and skip against an independent scalar oracle across empty, singleton, short, and odd-width rows.

### Scratch And State Primitives

- [x] Add shared bitset frame type with row-based access and fast clear/fill. Scratch now exposes a named borrowed bitset-frame view with byte stride, row access, get/set, range set, clear, and tail-masked fill.
- [x] Add shared compact queue/deque for flood fill, hysteresis, watershed, contour work, and active-frontier thinning. Scratch now owns reusable named `u32` deques with front/back operations and capacity/live-byte accounting.
- [x] Add shared label buffer abstraction with `u16` and `u32` backends plus overflow fallback. Scratch now exposes a named label-buffer view that stores labels as `u16` when the configured maximum permits it and falls back to `u32` otherwise.
- [x] Add shared row-run representation for connected components, contours, fill, and morphology reconstruction. Scratch now owns reusable named `RowRun` vectors with half-open row spans for compact dense-region state.
- [x] Add scratch high-water metrics per named buffer, not just total scratch. `ScratchDiagnostics` now includes sorted named-region details with buffer name, element type, live bytes, and retained capacity bytes.
- [x] Add scratch reuse policies: persistent per-operation scratch, caller-provided scratch, and temporary scoped scratch. Scratch now has owned operation storage, borrowed caller storage, and scoped temporary reuse that clears live buffers before and after the block while retaining capacity.
- [x] Add bitset occupancy helpers for "row has any foreground", "row all foreground", and "find first set". Scratch bitset frames now expose tail-masked row-any, row-all, and first-set scans for scalar callers.
- [x] Add x86 row occupancy scans for bitset and byte mask rows. Frame byte-mask first/last/any scans already select SSE2 under `x86`; scratch bitset rows now expose SSE2 any/all/first-set scans behind the `x86` feature with scalar fallback and vector-tail/tail-bit tests.
- [x] Add clear-with-generation markers where clearing full-frame visited buffers is currently expensive. Scratch now owns named generation-mark buffers that advance the active generation between passes without clearing the full mark slice.

### Dispatch And Backend Selection

- [x] Centralize runtime x86 feature detection instead of repeating checks in each crate. `eidos-core` owns `X86FeatureSet` detection/backend labels, benchmark reporting uses it, and crate-local x86 dispatch now calls through the shared detector.
- [x] Add backend decision logging in metrics: scalar, scalar-specialized, x86-sse2, x86-ssse3, x86-sse4.1, x86-avx2. Operation metrics now carry `CvBackendKind`, stable bench text includes `metrics_selected_backend`, and metrics markdown prefers recorded backend labels before inferred support-matrix labels.
- [ ] Add cold-path dispatch structs for format, mode, border, and backend so hot loops receive function pointers or monomorphized closures.
- [x] Audit dynamic trait/object calls inside per-pixel loops. See `docs/performance-hot-loop-audit.md`; current operation hot loops do not show broad trait-object dispatch, and the main risk is closure-heavy generic row transforms.
- [x] Audit `match` statements inside inner loops and move them to setup where possible. See `docs/performance-hot-loop-audit.md`; remaining match/branch cleanup is now tied to concrete color, draw, geometry, filter, and motion sites.
- [x] Add a backend reject log when an x86 path exists but is not selected because CPU feature is missing. `CvMetricsState::reject_backend` records the rejected backend id plus caller-provided reason id through `BackendRejected` events.
- [x] Add "scalar-specialized" reporting for non-SIMD wins like row-run, span, fixed-kernel, and in-place paths. `CvBackendKind::ScalarSpecialized` is part of operation metrics and benchmark reporting.

## Crate-Wide Review Tasks

These are broader catch-up tasks for every crate, including operations that are not currently behind OpenCV. The goal is to keep fast operations fast while removing duplication and shared weak spots.

### `eidos-frame`

- [x] Make `eidos-frame` the owner of all format-native row readers and writers. See `docs/frame-row-ownership.md`.
- [x] Add a public-but-internal row-kernel module layout for scalar, x86, and future neon. `eidos-frame::row_kernels` now owns hidden scalar, simd, x86, and neon backend slots, with scalar facade coverage over shared copy/fill/threshold/absdiff/SAD rows.
- [x] Add borrowed plane/row view helpers for packed, planar, and semi-planar formats. See `docs/frame-borrowed-row-view-coverage.md`.
- [x] Add exact luma coefficient documentation and tests against every caller's expected values. `packed_luma_rgb`, `packed_luma_rgb_rounded`, and `packed_luma_sum` document the Rec.601 policies and have parity coverage.
- [x] Add shared row-pair kernels for two-frame operations. Frame now owns row-pair SAD and scene-change delta stats for native, NV12, YUYV, same-packed, and mixed luma sources.
- [x] Add shared row-ring fill from any supported input format. Frame now owns tagged luma row-ring fill for native luma, packed RGB/BGR/RGBA/BGRA, YUYV, NV12, and Bayer rows.
- [x] Add stride/padding fuzz tests. Frame tests now sweep representative luma, packed, YUYV, and Bayer single-plane formats across widths, heights, and padding while asserting visible-row writes do not touch padding.
- [x] Add helpers for safe output alias checks used by in-place operations. Frame now exposes output alias state plus allow/disallow policy validation over Styx backing alias detection.
- [x] Add operation-independent bandwidth estimation helpers for metrics. Frame now exposes visible-frame byte estimates and row-stream read/write bandwidth estimates by format class.

### `eidos-color`

- [ ] Review every conversion for generic per-pixel closure overhead. A same-layout indexed-loop trial was rejected because focused 1080p metrics `metrics/current-color-same-layout-indexed-2026-05-14` did not improve HSV and regressed `rgb_to_ycbcr BGR3->BGR3` from the old run's roughly `2.58 ms` to roughly `5.26 ms`; mixed-layout and alpha-change paths still need review.
- [x] Split color conversion paths into same-layout, layout-change, channel-drop, and channel-add modes. `PackedColorConversionPlan` classifies same-layout, alpha add/drop, RGB/BGR swap, and mixed-layout pairs before row iteration; see `docs/color-conversion-plan-audit.md`.
- [x] Add reusable conversion plans for video streams: coefficients, tables, output layout, and backend. `PreparedColorConvertPlan` caches the named algorithm, source/destination formats, packed channel layouts, and dimensions for repeated video conversions; the lower-level `PackedColorConversionPlan` caches row layout/output shape. See `docs/color-conversion-plan-audit.md`.
- [x] Consolidate channel swap, alpha handling, and mask apply with draw row primitives. Color channel swap, alpha premultiply/unpremultiply, and apply-mask now route packed row math through frame-owned row helpers shared with draw/motion; see `docs/color-row-primitive-consolidation.md`.
- [ ] Add fixed-point paths for HSV/HSL/YCbCr where OpenCV parity tolerances allow it.
- [x] Add table-size budget for Lab and gamma-style transforms. See `docs/color-table-and-histogram-budget.md`.
- [x] Add direct packed3 and packed4 paths for threshold_color, histograms, and stats. Single and multi `RgbRange` masks now use direct packed row paths for packed3/packed4, and histogram/stats/percentile paths use frame-owned packed channel rows.
- [x] Add row-level channel statistics shared with histogram and percentile operations. Packed channel histograms, joint histograms, stats, and percentiles now use frame-owned row helpers.
- [x] Add specialized `RGBA -> RGB`, `RGB -> RGBA`, `BGRA -> BGR`, and `BGR -> BGRA` rows. Raw channel-copy conversion now routes alpha add/drop pairs through direct row loops instead of generic offset maps, with padded-output coverage for all four pairs.
- [x] Add in-place support review for channel swap, alpha premultiply, color adjust, and LUT operations. See `docs/in-place-capability-matrix.md` for color operation aliasing classifications.

### `eidos-mask`

- [x] Classify every operation as streaming, local-window, topology, region, or distance/state. See `docs/mask-operation-classes.md` for the operation-by-operation taxonomy and optimization direction.
- [x] Move streaming mask ops onto shared byte row kernels. Threshold, invert, combine, grayscale arithmetic, sparse apply, copy, and fill route through `eidos-frame` row helpers; histogram/reduction thresholds use frame-owned histogram rows plus the shared threshold write pass. See `docs/mask-streaming-row-kernel-audit.md`.
- [ ] Move all packed-derived mask ops onto shared packed luma fused kernels.
- [ ] Replace ad hoc full-frame state buffers with scratch primitives where possible. Progress: morphology now exposes retained temp-mask/kernel capacity; majority and sparse-prune neighborhood filters now expose retained integral/output buffer capacity; gradient-gate now reuses and reports its gray/gradient work masks and retained morphology temps; morphological reconstruction, connected-components, clear-border, remove-small-noise, and remove-small-holes now expose retained current-state, frontier, component, label-selection, border-clear, and background-mask capacity; support-matrix rows report that scratch instead of treating it as `0 B`.
- [ ] Add bitset-backed visited/candidate buffers for topology ops.
- [ ] Add row-run representations for morphology reconstruction, fill holes, clear border, and connected components.
- [x] Add in-place support review for threshold, invert, combine, morphology, fill, and clear-border. See `docs/in-place-capability-matrix.md` for mask operation aliasing classifications.
- [ ] Add compact output modes for binary masks where callers do not need byte-per-pixel output.
- [x] Add operation metrics for queue pushes, queue pops, changed pixels, iterations, and skipped rows. `CvOperationCounters` exposes these counters and both operation reports and per-crate metrics markdown render them.
- [x] Add correctness fixtures for empty, full, single-pixel, checkerboard, thin-line, nested-hole, and noisy masks. Mask tests cover empty connected components, solid/full masks, checkerboard morphology/downscale, thin skeleton crosses/centerlines, hole-fill and border-clear nested/background cases, noisy/sparse components, and oracle-backed cleanup/flood-fill/distance cases.

### `eidos-motion`

- [x] Move all two-input luma work onto shared pair-row kernels. Motion scene score/report and absolute-difference paths now use frame-owned row-pair helpers.
- [x] Add fused packed kernels for diff, thresholded diff, and scene-change SAD. Frame-owned packed-pair luma absdiff, threshold-state, and SAD rows are exposed through the shared row-kernel facade and used by motion diff/threshold/scene paths.
- [x] Add shared background update kernels for running average/variance with exact rounding tests. `motion::background::baseline` owns shared row kernels for running-average and running-variance updates, with oracle coverage across update policies and model-footprint metrics on the public operations.
- [x] Add ROI support for motion operations when a caller tracks a region. `FrameDifference::apply_roi` covers threshold masks and `AbsoluteDifference::apply_roi` now covers heatmap diffs while clearing output outside the requested ROI.
- [x] Add in-place review for trail, heat map fade, background update, and highlight operations. See `docs/in-place-capability-matrix.md` for motion operation aliasing classifications.
- [x] Add persistent model/scratch objects for video streams. Background models keep their model buffers across frames, threshold hysteresis keeps state rings, and motion summary now exposes caller-owned reuse paths for region extraction, merge output, and lifecycle match state.
- [x] Add mixed-format pair support audit; reject or specialize instead of generic slow conversion. See `docs/mixed-format-pair-audit.md`.
- [x] Add metrics for bytes read from current, previous, and model frames separately. `CvOperationCounters` now exposes current/input, previous-input, model, and output-written byte counters for motion and other multi-source ops to fill.
- [x] Add x86 paths for common `RGBA/BGRA` highlight and overlay modes through draw/color shared rows. Frame now owns motion-highlight Replace, half-average SourceOver, and Additive masked row helpers; RGBA/BGRA select SSSE3 rows while RGB/BGR keep scalar row helpers with the same alpha-preserving semantics.

### `eidos-filter`

- [ ] Move every local-window operation onto shared row-ring primitives. Progress: generic convolution fallback now reuses one clamped row-window vector per apply call instead of allocating it for every output row, and radius-zero local, median, and speckle filters now collapse to direct luma copy or zero-range row fills instead of building sampling windows; remaining work is moving median/rank and other neighborhood ops onto shared row-ring ownership.
- [ ] Split filter metrics into row-fill, horizontal pass, vertical pass, combine pass, and output write.
- [x] Add Gaussian blur metrics as the first shared-blur breakdown step. `GaussianBlur` now reports selected path, input/output bytes, scratch high-water, and detailed stage timings for luma setup versus row execution, giving DoG/LoG/unsharp/high-boost follow-up work a measured baseline.
- [x] Split Gaussian blur row metrics into horizontal/row-fill and vertical/output stages. `GaussianBlur` now records luma setup, horizontal sum/luma-row preparation, and vertical combine/output write timings separately when detailed metrics are enabled.
- [x] Add bilateral metrics for path, scratch, and coarse stage timing. `BilateralFilter` now reports native versus derived-luma path choice, input/output bytes, scratch high-water, and detailed luma-setup versus row-execution timings so future accumulator and row-cache changes can be compared without guessing.
- [x] Add DoG metrics for Gaussian-family split timing. `DifferenceOfGaussians` now reports native versus derived-luma path choice, input/output bytes, scratch high-water, and detailed stage timings for luma setup, materialization, small blur, large blur, and combine on the materialized path.
- [x] Add LoG metrics for Gaussian-family split timing. `LaplacianOfGaussian` now reports native versus derived-luma path choice, input/output bytes, scratch high-water, and detailed stage timings for luma setup, Gaussian blur, and Laplacian output.
- [x] Add unsharp and high-boost metrics for Gaussian-family combine timing. Both in-place sharpeners now report native path choice, input/output bytes, scratch high-water, and detailed stage timings for table build, Gaussian blur, and blend/combine work.
- [x] Add local-window filter metrics for median, local filter modes, and speckle denoise. These operations now report native versus derived-luma path choice, source/destination bytes, retained window scratch, and luma setup versus row execution timing, giving the packed/local-window gap a measured baseline.
- [ ] Consolidate Gaussian, DoG, unsharp, high-boost, and LoG shared blur components. Progress: radius-1 clamp unsharp/high-boost now route exact common linear factors (`0.5`, `0.75`, `1.0`, `1.5`, `2.0`) through fused row-ring blend paths instead of building the 64 KiB blend table.
- [x] Add fused pipelines only when exact separate-pass scalar output is preserved. DoG radius-1/2 now fuses small/large Gaussian row rings with the combine pass and keeps oracle coverage against separate full-frame Gaussian output.
- [x] Add fixed-kernel specializations for 3x3, 5x5, and common binomial kernels. Gaussian radius-1 uses the fixed `[1, 2, 1]` separable path, while DoG radius-1/2 shares fixed `[1, 2, 1]` and `[1, 4, 6, 4, 1]` row-ring kernels.
- [x] Add reusable coefficient/precompute objects for video streams. Gaussian blur and Gaussian-family sharpeners now fill their owned integer-kernel buffers in place instead of replacing them with freshly allocated vectors on repeated generic-radius calls; bilateral already keeps reusable fixed/range/spatial weight buffers.
- [ ] Add packed input row-cache reuse across chained filters.
- [x] Add in-place support review for filters where source dependency permits it. See `docs/in-place-capability-matrix.md` for local, separable, and combine-stage filter aliasing classifications.
- [ ] Add x86 native and packed-row kernels for hot stencils before adding rayon.
- [x] Add scratch target per filter family: zero, row-ring only, or documented tile/hist state. See `docs/filter-scratch-targets.md`.

### `eidos-geometry` And `eidos-sampling`

- [ ] Consolidate remap, warp, resize, and sampler row kernels under shared sampling primitives.
- [x] Add remap-plan objects for stable video transforms. `PreparedRemapPlan` now owns either floating coordinates or compact fixed-point coordinates and can be reused through `Remapper::apply_prepared` across frames without rebuilding or converting the map each call.
- [x] Add map format options: floating, fixed-point, compact affine, and translation-only. `PreparedRemapPlan` now supports full floating maps, compact fixed-point maps, zero-storage affine transforms, and zero-storage translation transforms; prepared translation dispatches to the existing clamp translation fast paths when interpolation/border semantics allow it.
- [x] Add ROI and output-window support for all geometry ops. Resize already supports source ROI; floating, fixed-point, and prepared remap plus affine and perspective warp now have destination-window update APIs so callers can avoid full-frame sampling/writes when only a subregion needs to be refreshed.
- [x] Add in-place review for crop, flip, rotate, and identity/translation cases. See `docs/in-place-capability-matrix.md` for geometry operation aliasing classifications.
- [ ] Add border-mode parity tests across every accelerated backend. Progress: geometry affine linear clamp fast paths now have expected-output tests for odd-width luma, packed3, and packed4 rows against independent clamp-border interpolation oracles while preserving destination padding.
- [ ] Add packed3 row kernels where packed4 is fast but RGB/BGR remains scalar.
- [ ] Add shared interpolation rows for detectors and aruco warps.
- [x] Add metrics for source bytes read versus destination bytes written. Operation counters and metrics markdown now expose input/read and output/write byte totals.

### `eidos-draw`

- [x] Split draw metrics by primitive type and blend mode. Draw support-matrix rows now carry stable `CvOperationId` values for primitive families and separate mask/frame overlay blend modes instead of collapsing every draw benchmark to `unknown`.
- [x] Consolidate fill, copy, blend, mask, and channel write kernels with `eidos-frame`. Draw span fills, mask overlays, motion highlights, and frame overlays now call frame-owned packed row kernels/facades instead of owning duplicate layout/blend loops in draw.
- [x] Add span generation APIs so primitives emit spans and row kernels write spans. Draw now has an explicit clipped `DrawSpan` with shared byte-bound validation, and filled rectangles/horizontal lines emit spans before calling frame-backed row writers.
- [x] Add run-length mask overlay to skip zero-mask spans. Mask overlay row kernels now iterate nonzero `MaskRuns` and skip contiguous zero regions before blending/writing.
- [x] Add direct RGB/BGR blend rows, not only RGBA/BGRA. Mask overlay now dispatches once per row to scalar RGB/BGR/RGBA/BGRA masked Replace/SourceOver/Additive row kernels instead of per-pixel read/blend/write dispatch, with expected-output coverage for all packed layouts.
- [x] Add fast opaque, transparent, and same-color span paths based on config, not input data inspection. Frame-owned span and mask row helpers skip transparent SourceOver/Additive config colors and use direct fill/copy paths for opaque SourceOver; draw span and frame overlay tests cover those config-driven paths.
- [x] Add in-place review for overlay, draw contour, draw label map, and heat map. See `docs/in-place-capability-matrix.md` for draw target aliasing classifications.
- [x] Add batch drawing API so repeated primitives amortize setup. `PreparedDrawBatch` owns static primitive lists and caches conservative per-primitive bounds once so repeated video-frame draws avoid per-frame bounds setup and can reuse the same validated batch.
- [x] Add clipping precompute for repeated overlays in video streams. Prepared primitive batches precompute bounds and cull fully off-frame primitive draws; mask/frame overlays now accept `PreparedOverlayWindow` so repeated video overlays can reuse validated source/destination dimensions instead of rebuilding the overlay window every call.

### `eidos-contour`

- [x] Keep Suzuki-Abe scalar for topology; accelerate scans, row occupancy, and scratch handling around it. The current CCOMP path keeps border-number tracing and hierarchy construction scalar while using compact labels and ROI setup around it.
- [x] Consolidate contour input scans with mask row occupancy helpers. Suzuki-Abe foreground bounds and row empty/full checks route through frame-owned `slice_has_nonzero_u8`, `slice_has_zero_u8`, `first_nonzero_u8`, and `last_nonzero_u8`, with contour tests covering padded/tail row semantics.
- [x] Replace scratch maps with bitsets or compact labels where possible. Binary boundary/background state uses `MarkPlane` bitsets, scanline components use `LabelPlane` `u8/u16/u32`, and Suzuki-Abe CCOMP uses `u8 -> i16 -> i32` label fallback.
- [x] Add row-run bridge from mask connected components to contour candidates. `ConnectedComponents::run_spans` now exposes finalized, origin-adjusted component runs without allocating or rescanning the mask, giving contour/detector candidate code a row-run bridge for component-bounded work.
- [x] Add ROI-bounded contour extraction for masks with known foreground bounds. `ContourFinder::apply_roi` now slices mask rows to the caller-supplied ROI, offsets emitted points through the existing ROI offset path, and records metrics/scratch against the bounded pixel count.
- [x] Add metrics for contours found, borders followed, pixels visited, and hierarchy nodes. `CvOperationCounters` now includes reusable work counters, and `ContourFinder` records input pixels, output contour items, hierarchy nodes, and emitted contour points for every trace mode.
- [x] Add correctness fixtures against OpenCV for external, CCOMP, holes, touching components, and border-touching shapes. Contour tests now encode OpenCV-parity shape expectations for multiple external components, edge-touching merged components, holes, hierarchy suppression, ROI coordinates, all-foreground frames, and border-touching components with holes without adding OpenCV as a test-time dependency.
- [x] Add contour draw handoff to draw span kernels. `ContourDrawer` now streams contour segments directly into packed/luma line raster kernels, so horizontal contour edges still hit the span path without allocating a per-frame `Vec<DrawPrimitive>`.
- [x] Add reusable contour storage to avoid per-frame vector capacity churn. `ContourFinder` drains prior output point vectors into its owned buffer pool before each extraction, and coverage now checks that contour point capacities are preserved across repeated frames.

### `eidos-detectors` And `eidos-aruco`

- [x] Ensure detector preprocessing reuses mask/filter/geometry accelerated paths instead of local copies. See `docs/detector-preprocessing-reuse-audit.md`; the current ArUco detector routes mask prep through `eidos-mask`, candidate contours/measurements through `eidos-contour`, and marker sampling/decode through `eidos-aruco` rather than owning duplicate CV kernels.
- [x] Add operation breakdown metrics: threshold, contour, candidate filter, warp, bit sampling, decode. ArUco detector reports now expose substage breakdowns for adaptive mean threshold, Suzuki-Abe contour trace, candidate filtering, bit-grid sampling, and dictionary decode; warp/bit sampling are represented by the current quad bit-grid sampler until detector warps become a separate primitive stage.
- [x] Add reusable detector plan objects for camera/video streams. `PreparedArucoDetectorPlan` now pins config, dictionary metadata, and frame dimensions, creates reusable `ArucoDetector` instances, validates stream-frame compatibility, and applies the same detector across same-shape frames without rebuilding the pipeline.
- [x] Add ROI support after candidate prediction/tracking. `ArucoDetector::apply_roi_with_report`, prepared-plan ROI dispatch, and `CandidateQuadFinder::apply_roi` now validate frame ROIs, limit contour/candidate extraction to the tracked region, and keep decoded quads in full-frame coordinates. Adaptive thresholding is still full-frame until a true adaptive ROI kernel lands.
- [x] Consolidate bit-grid sampling with sampling/geometry kernels. See `docs/aruco-bit-grid-sampling-audit.md`; ArUco bit-grid sampling uses `eidos_sampling::sample_quad_point`, `eidos_sampling::sample_luma`, and `eidos_frame::luma_source`, keeping only marker-domain threshold/grid policy local.
- [x] Add vector Hamming helpers only if decode becomes hot after upstream wins. Deferred by measurement: current ArUco metrics put `decode_quad` at roughly 450-480 ns per candidate with 0 B scratch, so vector Hamming is not a present bottleneck compared with sampling/preprocess/candidate extraction.
- [x] Add correctness fixtures with known marker IDs and expected rejected candidates. ArUco detector tests now cover a known `Aruco4x4_50` marker ID and a marker-shaped all-white candidate that must produce one decode rejection with zero detections.

### `eidos-temporal`

- [x] Review frame blending, decay, accumulator, and history operations for shared byte/float row kernels. Motion highlight routes through frame-owned packed blend rows; heatmap fade and motion trail now use shared frame byte row helpers. Temporal structured-observation history has no frame-row buffers to move.
- [x] Add persistent scratch/model objects for video loops. Detection, observation, pose, and track stabilizers already retain model maps across frames; `ObservationConsensus` now uses a rolling `VecDeque` plus reusable frame buffers so sliding-window updates do not allocate and shift a fresh frame vector every call.
- [x] Add in-place support review for decay/fade operations. See `docs/in-place-capability-matrix.md` for temporal model-buffer aliasing classifications.
- [x] Add x86 byte and float blend kernels only after scalar rounding semantics are locked. Temporal has no frame-local blend kernel left to accelerate; heatmap fade/trail byte rows route through frame-owned row helpers, and motion background float model rows own their x86 parity surface under `eidos-motion`/`docs/x86-row-parity-audit.md`.
- [x] Add metrics for model memory footprint per operation. Core metrics now track `model_footprint_bytes`, reports/bench markdown render it, and running-average/running-variance background models populate it from their persistent model buffers.

### `eidos-io`

- [x] Ensure decode/encode paths can produce native formats directly when downstream ops prefer them. IO decode coverage now asserts PGM emits `R8`, PPM emits `RGB3`, and raw frame loads preserve the sidecar FourCC with native path metrics and zero conversions/materializations.
- [x] Add zero-copy frame wrapping where external buffers outlive the operation. `wrap_raw_frame_buffer` now wraps caller-owned `Arc<[u8]>` raw buffers as read-only external `FrameLease`s when the buffer already matches the declared stride layout, records borrowed-output metrics, and rejects visible-only padded buffers that would require materialization.
- [x] Add stride and alignment metadata preservation through IO. Raw frame load reports now record output stride, visible row bytes, per-row padding, padded-vs-visible input, bytes read, allocated output bytes, and native format-preserving metrics; fixture/raw sidecars continue to round-trip plane stride and offset metadata.
- [x] Add conversion-avoidance notes for camera/video ingest paths. See `docs/video-ingest-conversion-avoidance.md`.
- [x] Add metrics for decode output format and conversion materialization. PGM and PPM debug loaders now expose report-returning APIs with output FourCC/channel, encoded bytes read, decoded bytes written, allocated-output bytes, conversion count, and materialization count while the old frame-only loaders route through the measured path.

### `eidos-scratch`

- [x] Add named scratch arenas so metrics identify which buffer causes high-water use. Named scratch regions now report per-buffer type, live bytes, and retained capacity through `ScratchDiagnostics::named_region_details`.
- [x] Add typed scratch helpers for row rings, bitsets, queues, labels, histograms, and maps. Scratch now has semantic helpers for row rings, bitset frames, compact deques, label buffers, zeroed `u32` histograms, and `u32` maps.
- [x] Add clear/reuse policies that avoid full-frame zeroing when generation counters are enough. Scratch now exposes scoped reuse plus generation-mark buffers for repeated visited/candidate state.
- [x] Add memory budget enforcement hooks for CM5-style constrained targets. Scratch now has checked named byte and `u32` reservations that reject capacity growth before exceeding a caller-provided budget.
- [x] Add per-operation scratch plan docs. See `docs/scratch-plan.md` for scratch policies, primitive selection rules, and operation-family adoption targets.

## Operation Family Reviews

### Streaming Single-Pass Operations

- [ ] Ensure threshold, invert, LUT, copy, fill, absdiff, scene-change, alpha premultiply, channel swap, and overlay write one destination row per source row. Threshold, color-to-luma, frame difference, mask grayscale arithmetic, box blur, and resize now record source bytes read and destination bytes written through operation metrics; LUT, gamma, equalize, contrast stretch, and in-place channel swap now iterate directly over already-clipped visible row slices instead of adding a redundant per-row `take(width)` adapter; remaining streaming ops need the same accounting.
- [x] Ensure no streaming op allocates scratch unless it has a documented reason. See `docs/streaming-single-pass-audit.md`; direct row-streaming threshold, mask ops, motion diff/trail/fade, color write rows, and draw overlays run on caller-owned rows with `0 B` scratch, while adaptive/local/reduction/materialization APIs document why they are outside the single-pass bucket.
- [x] Ensure streaming ops expose borrowed-output APIs where the crate API allows it. See `docs/streaming-single-pass-audit.md`; hot transform APIs take caller-owned destination frames/masks, with allocation only exposed as explicit convenience output modes such as `MaskOutput::Alloc` or IO loader materialization.
- [x] Add scalar unroll or chunked loops for tiny operations where SIMD is not always available. Frame-owned scalar fallbacks for byte fade decay, masked add/sub trails, and mask inversion now process fixed 8-byte chunks with exact scalar tails while preserving the existing row-oracle coverage.
- [ ] Add x86 row kernels for streaming ops only after scalar dispatch overhead is minimized.

### Histogram And Statistics Operations

- [ ] Share histogram buffers and update kernels across Otsu, Triangle, equalize, CLAHE, color histograms, percentiles, and stats. Progress: color ROI histograms now update bins directly from packed rows without materializing ROI pixels first; owned color histogram and percentile APIs now retain reusable histogram buffers instead of rebuilding stack histograms per call; equalize, Otsu, and Triangle expose fixed scratch-capacity accounting and regression tests prove repeated frames retain only their fixed histogram/table storage; support-matrix rows now report retained scratch for Otsu, Triangle, equalize, CLAHE, color histograms, and color percentiles instead of hiding it as `0 B`.
- [x] Support smaller bin counts without maximum scratch. Joint histograms now expose owned and caller-buffer quantized NxN paths; exact 256x256 remains the default.
- [x] Add packed channel histogram paths for color stats. Color histogram, joint histogram, percentile, and stats operations use frame-owned packed channel row helpers.
- [ ] Add per-tile histogram reuse for CLAHE and local thresholding.
- [ ] Add x86 histogram update experiments only after scalar table/cache behavior is clean.
- [x] Add exact expected-output tests for flat, gradient, sparse, and random histograms. Color histograms now compare BGRA padded flat, gradient, sparse, and deterministic random fixtures against explicit expected histograms.

### Local Statistics And Adaptive Thresholds

- [ ] Share integral-image or sliding-window engines across adaptive mean, Niblack, Sauvola, local filters, and box blur. Progress: majority and sparse-prune neighborhood filters now expose retained integral/output buffer capacity so their current integral-image memory pressure is visible before engine consolidation; area-cleanup component state is also visible in metrics before row-run/shared-scratch consolidation, and adaptive mean/Gaussian thresholds now have retained local scratch coverage across large-to-small video frame sequences.
- [ ] Add row-ring local sum and sum-square buffers sized by window radius, not full frame.
- [ ] Add fixed-radius specializations for common windows.
- [ ] Add packed luma row-ring fill to avoid repeated packed extraction.
- [ ] Add x86 update rows for vertical/horizontal rolling sums.
- [x] Add correctness fixtures with borders and odd window sizes. Adaptive mean, Gaussian, Sauvola, and Niblack tests cover radius-three odd windows, border rows, padded destinations, native and packed/BGR luma inputs, and exact oracle comparisons.

### Region And Component Operations

- [ ] Share row-run and union-find utilities across connected components, fill holes, clear border, extract regions, contours, and watershed prep.
- [ ] Add smaller label widths and overflow fallback.
- [ ] Add bitset visited/candidate state.
- [x] Add ROI-bounded component extraction. `ConnectedComponents::apply_roi` now slices the requested window, sizes labels to ROI area, offsets component bounds/features back to frame coordinates, and validates empty/out-of-bounds windows.
- [ ] Add span queues instead of pixel queues where connectivity semantics allow.
- [x] Add metrics for component count, run count, queue length, and label width selected. `ConnectedComponentsDiagnostics` now reports component count, RLE run count, flood-fill queue high-water, selected label width, and label buffer bytes after each extraction.

### Geometry-Like Sampling Operations

- [ ] Share interpolation kernels across resize, remap, warp, aruco bit sampling, detector warps, and image pyramids. Progress: sampling patch extraction now routes owned and borrowed luma/color/subpixel/quad patch paths through the same fill kernels, ArUco bit sampling exposes direct packed-byte sampling for detector decode, and image pyramids now have a borrowed-output `apply_into` path so repeated video frames can reuse level storage.
- [x] Add fixed-point mapping plans for repeated video transforms. Geometry now has direct fixed-point remap execution plus `PreparedRemapPlan::from_fixed_point_grid`, so repeated video maps can stay in compact integer storage across frames without per-frame float-map materialization.
- [x] Add common-case affine split: identity, translation, scale-only, rotation/shear/general. Runtime warp dispatch handles identity copy, integer nearest translation, fractional linear translation, and nearest axis-aligned scale/offset as direct first-plane paths; prepared remap plans now represent translation and general affine as compact transform maps instead of forcing full remap grids.
- [ ] Add packed3 and packed4 interpolation rows.
- [x] Add border-mode test matrix before new backends. Geometry remap tests now cover clamp, mirror, repeat, reflect101, constant, transparent, and skip-error behavior, plus fractional linear Reflect101 oracle coverage before adding more accelerated sampling backends.

### Color And Pixel-Format Operations

- [x] Share channel maps and layout descriptors across color, frame, draw, and IO. See `docs/packed-layout-and-histogram-audit.md`; `eidos-frame` owns `PackedChannels`, packed channel offsets, packed RGB offsets, and packed color row/view/sink types used by color, draw, mask, motion, and IO-facing row paths.
- [ ] Add direct native paths for every common camera/video format: `NV12`, `YUYV`, `R8`, `GREY`, `RGBA`, `BGRA`.
- [x] Add explicit slow-path labels when an operation is forced through derived luma or conversion. Support-matrix benchmark and crate metrics markdown now include `Path Cost` labels such as `native`, `slow-derived-luma`, `slow-converted`, and `slow-materialized`.
- [x] Add plan objects for repeated conversions in video streams. `PreparedColorConvertPlan` covers repeated packed colorspace conversions and validates algorithm/layout/dimensions before dispatch; see `docs/color-conversion-plan-audit.md`.
- [x] Add exact tolerance docs for color conversions before SIMD/table changes. See `docs/color-conversion-tolerances.md`; it records exact-byte requirements for HSV, YCbCr, premultiply/unpremultiply, and Bayer, plus the current Lab encoded and round-trip byte tolerances.

### Topology And Iterative Operations

- [x] Add active-set/frontier APIs shared by skeletonize, hysteresis, watershed, reconstruction, and flood fill. `eidos-scratch` now exposes `ActiveFrontierMut` over the reusable compact `u32` deque so topology operations can share push/pop/frontier semantics instead of each naming raw queues differently; morphological reconstruction uses a persistent operation-owned `u32` active frontier queue and reusable current-state buffer instead of allocating `current`/`next` vectors and repeatedly scanning stable pixels.
- [ ] Add dirty-row and dirty-tile tracking. Progress: Zhang-Suen now carries dirty row ranges between sub-iterations and scans only expanded neighbors of deleted pixels; tile/stripe dirty tracking remains open for iterative morphology and broader topology users.
- [ ] Add generation-marked visited buffers to avoid clearing. Progress: connected-component filtering, keep-labels, remove-labels, and keep-top-N now reuse an operation-owned generation-marked label map instead of allocating per-call keep vectors or hash sets.
- [x] Add bitset neighborhood helpers. Flood fill and hole fill now share baseline row/flat bitset stride, get/set, and range-set helpers instead of keeping local duplicate visited-state primitives.
- [x] Add metrics for iteration count, active pixels, skipped rows, and changed pixels. Core operation counters now expose active-pixel work beside iteration, skipped-row, and changed-pixel counters; skeletonize records active scan area for both iterative morphology and Zhang-Suen thinning, and metrics reports include the new field.
- [x] Add correctness tests that catch order-dependent topology differences. Zhang-Suen thinning now has an asymmetric tight-versus-padded stride test in addition to the topology fixture oracle suite, so scan/order behavior cannot depend on storage padding or stale destination contents.

## Memory And CM5 Review

- [x] Estimate bytes read and written per pixel for each operation family. See `docs/cm5-memory-bandwidth-notes.md`.
- [x] Mark operations likely memory-bandwidth-bound versus compute-bound. See `docs/cm5-memory-bandwidth-notes.md`.
- [x] Add a CM5 target budget table for scratch, bandwidth, and expected FPS at 1080p. See `docs/cm5-memory-bandwidth-notes.md`.
- [x] Add "avoid full-frame scratch" alternatives for every operation above `100 KiB`. See `docs/cm5-memory-bandwidth-notes.md`.
- [x] Add row/tile streaming alternatives for every operation above `1 MiB`. See `docs/cm5-memory-bandwidth-notes.md`.
- [x] Add persistent scratch reuse examples for video pipelines. See `docs/cm5-memory-bandwidth-notes.md`.
- [x] Add memory-pressure benchmarks that run representative operation chains, not only single ops. `operation_chains --chain mask-contour-draw` now runs an in-process adaptive mean threshold -> Suzuki-Abe CCOMP contour -> contour draw loop with reusable buffers and can be wrapped by `testing/measure_command_memory.py` for process RSS.
- [x] Add RSS/high-water process memory capture for long video-like bench loops. `testing/measure_command_memory.py` wraps focused bench commands and reports wall time plus child max RSS.
- [x] Add cache-warm and cold-cache benchmark modes. `support_matrix --cache-mode warm` runs an unrecorded warmup row before measurement, and `--cache-mode cold` performs fixed `64 MiB` pre-row cache eviction; this is a row-level probe, not a per-iteration cold-cache claim.
- [x] Add allocation regression tests that fail if hot-path temp/output allocation returns. `support_matrix_streaming_rows_guard_hot_path_allocations` now covers representative native and packed-derived threshold rows with odd dimensions and fails on any recorded temporary or output allocation.

## Correctness And Naming Review

- [x] Ensure every public operation name or config states the algorithm: Suzuki-Abe, Zhang-Suen, bilinear Bayer 3x3, binomial Gaussian, etc. See `docs/operation-naming-audit.md`; support-matrix method naming is tested, and public configs expose algorithm/mode enums for contour, skeletonize, Bayer demosaic, distance transforms, interpolation, and filter modes.
- [ ] Ensure each operation has a scalar reference path with direct tests.
- [x] Ensure x86 backends cannot silently change algorithm mode. See `docs/backend-algorithm-guardrails.md`; backend modules are execution slots only, metrics expose backend selection, and scalar remains the named-mode oracle.
- [ ] Add OpenCV parity tests where the algorithm is intended to match OpenCV behavior.
- [x] Add generated fixture images for visual sanity checks: threshold+contour, warp, draw overlay, demosaic, Lab/HSV round-trip. `cargo run -p eidos-examples --bin eidos_visual_sanity --no-default-features` now generates deterministic PNGs under `examples/output/visual-sanity/` and prints per-output checksums.
- [ ] Add edge-case tests for odd widths, odd heights, one-row images, one-column images, empty masks, full masks, and border-touching shapes. Progress: fixed, Otsu, Triangle, adaptive mean, adaptive Gaussian, Sauvola, Niblack, and hysteresis thresholds now have expected-output coverage for one-column or degenerate padded rows; motion frame-difference, absolute-difference, scene-change, running background model, energy-summary, region, and flow-plan rows now cover one-column inputs/outputs; contour tracing algorithms now cover one-column padded vertical runs with expected bounds, and contour analysis/filter/ranking now cover empty, point, line, and duplicate-point inputs; draw mask overlay and primitive line/rect drawing now cover one-column padded RGB rows; geometry nearest and linear resize plus rotate, flip, and crop now cover one-column padded luma rows; sampling luma and packed-color point, bilinear, owned patch, and borrowed patch paths now cover one-column padded sources; color-to-luma, color mask, channel swap, and alpha premultiply/unpremultiply now cover one-row, one-column, odd-width, and padded packed frames with expected byte outputs; I/O PPM debug export now covers one-column padded BGRA rows without serializing padding or alpha; mask invert, combine, copy, fill, sparse apply, grayscale arithmetic, and downscale now cover one-row/one-column ROI or frame cases with exact output and padding preservation; filter LUT now covers one-column padded in-place rows with exact output bytes; filter named edge kernels, DoG, unsharp mask, high-boost sharpen, and non-max suppression now cover one-row or one-column padded luma/edge rows against independent oracles.
- [x] Add expected-output edge-case coverage for filter local-window degenerate dimensions. Gaussian blur, local range, and median blur now compare one-row or one-column outputs against scalar clamp oracles instead of only checking that the kernels do not panic.
- [x] Add expected-output edge-case coverage for mask topology and morphology degenerate inputs. Hole fill, border clear, and rectangular morphology now compare empty, full, one-row, and one-column masks against independent scalar oracles.
- [ ] Add "expected output" tests, not only "does not crash" tests, for every operation family. Progress: fixed, Otsu, Triangle, adaptive mean, adaptive Gaussian, Sauvola, Niblack, and hysteresis thresholds now compare explicit expected masks for degenerate and border-touching cases instead of only validating diagnostics; motion frame-difference and absolute-difference rows now compare exact one-column output bytes and padding preservation, scene-change compares exact one-column aggregate score/histogram fields, running background models compare one-column state updates against independent oracles, and motion summary/regions compare one-column energy plus four-connected components against independent oracles; contour tracing algorithms now compare one-column vertical-run bounds/point counts while preserving padding, and contour analysis/filter/ranking compare degenerate contours against explicit expected geometry/selection behavior; ArUco quad/detection merge, filter, and select helpers now compare empty/reused-output behavior explicitly; calibration homography degeneracy, normalized solve, RANSAC, projection, and decomposition failure paths now compare explicit expected `None`/report outputs; I/O raw and fixture loaders now compare invalid zero-dimension, too-small-stride, empty-plane, non-contiguous-plane, and bad-length failure paths explicitly; draw mask overlay and primitive line/rect drawing now compare exact one-column blended or drawn RGB output and padding preservation, and draw adapter reuse helpers now compare empty component/flow output clearing explicitly; geometry resize, rotate, flip, and crop now compare one-column outputs against independent oracles while preserving padding; sampling luma and packed-color point, bilinear, owned patch, and borrowed patch paths now compare exact one-column outputs; color-to-luma, color mask, color channel/alpha hot paths, color HSV, YCbCr, and Lab ROI conversions, I/O PPM debug export, ArUco quad decode and detector output reuse, calibration triangulation, temporal prediction output reuse/error clearing, temporal consensus reused-result clearing, basic mask invert/combine/copy/fill/sparse-apply paths, mask grayscale arithmetic, mask downscale, gradient gate, filter LUT, filter named edge kernels, DoG, unsharp mask, high-boost sharpen, and non-max suppression now compare exact output bytes and padding preservation where relevant.
- [x] Add tolerance documentation for every lossy conversion or interpolation path. See `docs/color-conversion-tolerances.md` and `docs/lossy-operation-tolerances.md`; accelerated lossy paths must match scalar/oracle byte output unless the public mode names a different rounding policy.
- [x] Add a review pass for operation names that hide algorithm details or use vague names like "finder" or "extractor". See `docs/operation-naming-audit.md`; support-matrix tests now fail if a catalog row falls back to `not benchmarked` instead of an explicit method description.

## Packed Luma-Derived Ops

These are the largest OpenCV ratio gaps. The goal is to make packed formats respectable without pretending they can always beat native luma.

### Shared Packed Luma Kernels

- [x] Audit current `eidos-frame` packed luma row APIs and list every crate caller. See `docs/packed-luma-row-audit.md`.
- [x] Add scalar row kernels for fused `RGB3/BGR3/RG24/BG24/RGBA/BGRA/YUYV -> threshold`. `threshold_packed_luma_row` and `threshold_luma_strided_row` own the fused packed/YUYV paths and fixed threshold routes through them.
- [x] Add scalar row kernels for fused two-input packed luma `absolute_difference`. `abs_diff_packed_luma_pair_row` now covers same-layout and mixed packed3/packed4 pairs, with same-layout dispatch preserving the existing x86 row.
- [x] Add scalar row kernels for fused two-input packed luma `threshold_difference`. `packed_luma_difference_mask_row` covers all packed3/packed4 layout pairs and is used by mask grayscale arithmetic thresholded `AbsDiff` and motion frame difference thresholded output.
- [x] Add scalar row kernels for fused packed luma `sum_abs_diff` for scene scoring. `sum_abs_diff_packed_luma_pair_row` now covers same-layout and mixed packed3/packed4 pairs, with same-layout dispatch preserving the existing x86 row.
- [x] Split dispatch by format once before the hot loop; remove format checks inside row loops where present. See `docs/packed-layout-and-histogram-audit.md`; packed luma threshold, luma extraction, absdiff, SAD, and threshold-state rows select `PackedChannels` layouts before entering const-generic scalar/x86 loops.
- [x] Add YUYV-specific luma extraction that loads only Y bytes. YUYV paths use frame-owned stride-2 luma rows for copy, threshold, arithmetic, and SAD, with odd-stride parity tests.
- [x] Add RGBA/BGRA-specific scalar loops that ignore alpha without branchy channel maps. Packed4 threshold and luma rows dispatch to const-offset layouts that never read alpha.
- [x] Add RGB/BGR 3-byte scalar loops with 2-pixel or 4-pixel unrolling. Packed luma extraction and fused threshold scalar rows now use fixed-layout 4-pixel unrolled loops.
- [x] Add exact rounding tests for each packed luma coefficient path. Frame tests lock `packed_luma_sum`, truncate-vs-rounded luma helpers, packed threshold rows, packed pair absdiff, packed pair SAD, and packed threshold-difference rows against scalar oracles.

### X86 Packed Luma Kernels

- [x] Add AVX2 packed4 `RGBA/BGRA -> threshold` row kernel. `threshold_packed_luma_row` dispatches RGBA/BGRA to AVX2 when available, falling back to SSSE3/scalar.
- [x] Add AVX2 packed4 `RGBA/BGRA + RGBA/BGRA -> absolute_difference` fused row kernel. `abs_diff_packed_luma_row` dispatches packed4 same-layout rows to AVX2 when available, falling back to SSSE3/scalar.
- [x] Add AVX2 packed4 `RGBA/BGRA + RGBA/BGRA -> threshold_difference` fused row kernel. Same-layout packed4 threshold-difference now dispatches to AVX2 when available, with mixed packed3/4 remaining on SSSE3/scalar.
- [x] Add AVX2 packed4 `RGBA/BGRA + RGBA/BGRA -> scene_change SAD` fused row kernel. `sum_abs_diff_packed_luma_row` dispatches packed4 same-layout SAD to AVX2 when available, falling back to SSSE3/scalar.
- [x] Add SSSE3/AVX2 RGB/BGR 3-byte luma kernels using shuffle plus multiply-add where exact rounding allows. RGB/BGR 3-byte packed luma, threshold, absdiff, threshold-difference, and SAD have SSSE3 paths.
- [x] Add YUYV x86 luma threshold and difference kernels using stride-2 byte loads/shuffles. YUYV threshold and grayscale arithmetic/difference rows dispatch to stride-2 x86 helpers where available.
- [x] Add width-tail tests from `0..96` pixels for every packed x86 kernel. Packed luma, threshold, absdiff, threshold-difference, SAD, mixed-layout pair rows, and grayscale arithmetic pair rows now sweep `0..96`.
- [x] Add same-layout and mixed-layout pair tests for two-input packed ops. Pair tests cover all RGB/BGR/RGBA/BGRA combinations for absdiff, threshold-difference, SAD, and grayscale arithmetic modes.
- [x] Benchmark packed kernels on `random`, `flat`, `dense`, and `camera_frame`; keep only wins that generalize. Focused mask/motion packed-luma pass covered random/flat/dense/camera_frame at 640x360; no rows exceeded 10 ms or 100 KiB.

### Crate Routing

- [x] Route `mask::threshold` packed formats through fused packed threshold kernels. Fixed threshold dispatches packed rows through `eidos_frame::threshold_packed_luma_row` and YUYV through `threshold_luma_strided_row`.
- [x] Route `mask::threshold_otsu` histogram collection through packed luma row kernels. Otsu builds histograms through frame-owned `build_luma_histogram_rows`, which routes packed layouts to packed luma histogram rows.
- [x] Route `mask::threshold_triangle` histogram collection through packed luma row kernels. Triangle builds histograms through frame-owned `build_luma_histogram_rows`, which routes packed layouts to packed luma histogram rows.
- [x] Route `mask::apply_luma_arithmetic` packed formats through fused packed arithmetic kernels. Packed arithmetic now routes all modes through `grayscale_arithmetic_packed_luma_pair_row`, with `AbsDiff` delegating to the existing specialized pair row when no threshold is requested.
- [x] Route `motion::absolute_difference` packed formats through fused packed absdiff kernels. Raw packed absdiff now uses `abs_diff_packed_luma_pair_row` for same-layout and mixed packed3/packed4 pairs.
- [x] Route `motion::threshold_difference` hysteresis classification through frame-owned native, YUYV, and packed-pair threshold-state row kernels. The operation still uses the same weak/strong hysteresis algorithm, but no longer owns local packed luma iterator loops.
- [x] Route `motion::scene_change` packed formats through fused packed SAD kernels. Sum-only rows use `sum_abs_diff_packed_luma_pair_row`, and score/report rows now use frame-owned packed-pair delta stats for same-layout and mixed packed3/packed4 pairs.
- [x] Route `filter::blur_median` packed row-ring fill through shared packed luma kernels. Median/speckle derived-luma row cache now fills YUYV through `luma_strided_row` and packed RGB/BGR/RGBA/BGRA through `packed_luma_row`.
- [x] Route `filter::blur_gaussian`, DoG, unsharp, and high-boost packed row-ring fill through shared packed luma kernels. Gaussian and DoG now use frame-owned luma row helpers for packed/YUYV row fill; unsharp/high-boost validate `Luma8` and have no legal packed-input row-ring path.
- [x] Verify packed rows do not allocate or materialize full luma frames unless the caller explicitly asks for reuse. Packed threshold, diff, SAD, color-to-luma, and filter row-fill paths use frame-owned row helpers or row rings; full luma frames are limited to explicit color-to-luma/pyramid outputs. Packed adaptive/local stats still need shared row-ring routing and remain tracked separately.

## Mask Topology Runtime

The slowest absolute runtimes are iterative mask algorithms. These need algorithm-preserving traversal improvements, not a different algorithm hidden under the same name.

### Skeletonization

- [x] Split `skeletonize` and `skeletonize_zhang_suen` metrics by iteration count, skipped scan rows, and pixels changed. `Skeletonize` now implements `CvInstrumentedOp`, reports native scalar-specialized execution, scratch high-water, iteration counters, bounded-scan skipped rows, and exact Zhang-Suen deletion counts through operation metrics and support-matrix rows.
- [x] Add active-frontier tracking for Zhang-Suen: after an iteration, enqueue only neighbors of changed pixels. The retained row-range frontier scans expanded neighbors of deleted pixels after each sub-iteration while keeping delayed deletion and scalar Zhang-Suen predicates unchanged. Focused x86 1080p rerun `metrics/current-zhang-suen-dirty-rows-merged-2026-05-14` cut worst random from the rejected index-arithmetic run's roughly `2.03 s` to `660 ms`, equal rows from roughly `727 ms` to `43 ms`, and camera/dense from roughly `16-17 ms` to `11.5-11.7 ms`.
- [ ] Add row bitset occupancy to skip rows with no candidate foreground. Progress: Zhang-Suen uses compact dirty row ranges plus per-row first/last foreground scans instead of a full bounding rectangle after the first changed pass; true bitset occupancy remains open.
- [ ] Add tile/stripe dirty flags to avoid full-frame scans after convergence becomes local.
- [x] Add early convergence checks based on changed-count, not full-frame equality scans. Zhang-Suen subiterations now use deletion-mark counts to drive convergence and expose those changed-pixel counts through metrics; no full-frame equality scan is used for termination.
- [x] Reject scalar neighbor mask lookup table for the 8-neighborhood deletion predicates. The table preserved the Zhang-Suen deletion rules but regressed the focused 1080p rerun `metrics/current-zhang-suen-lut-2026-05-14`: random moved from roughly `1369 ms` current to `1556-1572 ms`, and equal rows from roughly `512 ms` to `671 ms`. The next useful work is reducing visited pixels/active bounds, not replacing the existing predicate math.
- [ ] Add x86 helper to compute candidate foreground/neighbor occupancy masks per row.
- [x] Keep final deletion decisions scalar if vectorizing the predicate risks changing order semantics. See `docs/zhang-suen-backend-boundary.md`; future helpers may narrow candidate rows/pixels, but Zhang-Suen neighbor predicates and delayed mark application remain scalar-oracle governed under the named `ZhangSuenThinning` mode.
- [x] Add tests on thin lines, rings, dense blocks, diagonal chains, checkerboards, and noisy random masks. Zhang-Suen now has a fixture suite that compares each topology case against an independent thinning oracle.
- [x] Track worst fixture separately; random/equal_rows behavior should not hide camera-frame performance. `testing/summarize_metrics.py` now emits an operation-level fixture worst-case table with the worst fixture/time and the camera-frame worst time side by side.

### Flood/Fill/Region Work

- [x] Audit flood-fill queues for repeated bounds checks and duplicate enqueue attempts. See `docs/flood-fill-queue-audit.md`; current flood-fill paths mark before enqueue, use bounded neighbor-row probes, expose queue high-water, and queue span seeds rather than revisiting pixels as raw BFS nodes.
- [x] Replace byte visited maps with bitsets where only binary visited state is needed. `SeededFloodFill::apply_output` and `ToleranceLumaFloodFill::apply` now use one-bit visited scratch for `Copy` and fill-zero output modes, reducing visited scratch from `width * height` bytes to `ceil(width / 8) * height` bytes while preserving exact output counts.
- [x] Add span-based flood fill for horizontal runs while preserving tolerance semantics. In-place, output-mask/nonzero-fill, and bitset `Copy`/fill-zero paths now expand horizontal spans and enqueue neighbor runs instead of walking four-neighbor pixels one at a time; focused flood-fill tests cover in-place, output modes, oracle matching, and tolerance-luma behavior.
- [x] Add reusable queue scratch with high-water tracking. Seeded and tolerance-luma flood fill now expose `FloodFillDiagnostics` with filled-pixel counts and queue high-water while continuing to use scratch-owned reusable traversal queues.
- [x] Add ROI-bounded flood fill when seed connectivity cannot escape a known component box. `SeededFloodFill::apply_roi` now validates a caller-provided mask ROI, keeps the seed in full-frame coordinates, and constrains span expansion/neighbor-run propagation to that window while preserving the existing 4-connected fill semantics.
- [x] Add scalar row scans to find next unvisited foreground run instead of pixel-by-pixel restart. Flood-fill connected-component seeding now jumps over background runs with the shared row scan helper and skips already-labeled foreground runs before starting the next component.

### Hysteresis

- [ ] Replace full-frame byte state with a 2-bit or bitset state map if only weak/strong/visited states are needed.
- [x] Split classify, queue propagation, and finalize timings in metrics. `HysteresisThresholdDiagnostics` now reports classified pixels, initial weak/strong counts, promoted weak pixels, queue high-water, and nanosecond timings for classify, propagation, and finalize phases.
- [x] Move weak/strong threshold classification into reusable frame row kernels for native luma, YUYV, and packed luma pairs.
- [x] Move motion hysteresis finalize into a reusable frame row helper that checks direct 3x3 state neighbors without per-pixel slice searches.
- [x] Add x86 classify rows for thresholding weak/strong states. Native luma uses the mask-local SSE2 classifier, packed RGB/BGR/RGBA/BGRA uses frame-owned packed luma threshold rows for low/high classification, and YUYV now uses a mask-local stride-2 SSE2 classifier with scalar tail fallback.
- [ ] Add span/queue propagation to avoid repeatedly scanning stable pixels.
- [ ] Reuse threshold scratch between packed threshold and hysteresis when the operation pipeline permits it.
- [x] Add compact stack/queue storage using `u32` linear indices only when frame pixels exceed `u16` index range. Hysteresis threshold now uses a scratch-owned `u16` queue for frames up to `u16::MAX` pixels and falls back to `u32` only above that.

## Scratch Reduction

Current memory pressure is mainly explicit scratch, not allocator churn.

### Distance Transform

- [x] Identify which distance modes truly require `u32`/wide distance storage. L1 and chessboard only need capped `u8` storage for `R8` output semantics; L2 keeps wider row work buffers for squared-distance envelope math.
- [x] Use `u16` or `u8` distance buffers when the output format and maximum distance permit it. L1 and chessboard now use capped `u8` storage; L2 already uses capped `u16` row work buffers.
- [x] Reuse output as distance storage when the algorithm can safely write final distances in place. Contiguous L1/chessboard `R8` outputs use the destination plane as the distance buffer after alias validation.
- [x] Split L1/chessboard/L2 implementations so cheap modes do not inherit expensive scratch. L1/chessboard use capped byte storage and destination reuse where legal; L2 remains on the wider row-buffer path needed for squared-distance envelope math.
- [ ] Add row-sliced passes where only previous/current/next rows are required.
- [x] Add saturating-distance mode for `R8` outputs that stops tracking distances above `255` when exact output would clamp. L1/chessboard increments saturate at `255`; L2 capped row buffers clamp squared distances to the `R8` output cap.
- [ ] Add x86 row min-plus helpers only after scalar storage width is reduced.
- [x] Target: reduce `distance_transform` scratch from `7.91 MiB` to under `4 MiB`, then under `100 KiB` for clampable `R8` modes if semantics allow. Focused 1080p rerun `metrics/current-distance-refresh-2026-05-14` shows L1 and chessboard native `R8/GREY` rows at `0 B` scratch, while L2 uses `41.26 KiB` row work buffers on non-trivial random/gradient/sparse fixtures and `0 B` on trivial camera-frame rows.

### Contour Suzuki-Abe

- [x] Document exact scratch buffers used by `suzuki_abe_external_border_following` and `suzuki_abe_ccomp_border_following`. See `docs/contour-suzuki-abe-scratch.md`.
- [x] Replace full byte/label state with bitsets where only visited/border flags are needed. External/background visited state uses `MarkPlane` bitsets; CCOMP retains label maps where Suzuki-Abe border numbering needs labels.
- [x] Use smaller label widths when component count permits; fall back to wider labels only on overflow. CCOMP tries padded `u8`, then `i16`, then `i32`; scanline components use `LabelPlane` `u8/u16/u32`.
- [x] Reuse contour scratch across calls through caller-provided scratch objects. `ContourFinder` retains its label, queue, mark-plane, Suzuki-Abe, hierarchy, and point-buffer storage between `apply` calls, exposes `scratch_capacity_bytes()` for memory auditing, and has regression coverage proving retained CCOMP scratch survives a noisy-to-sparse frame sequence instead of being dropped between frames.
- [x] Add ROI-bounded contour following for known mask bounds. `ContourFinder::apply_roi` gives every contour algorithm, including external Suzuki-Abe border following, a caller-provided bounded row view and preserves full-frame point coordinates.
- [x] Keep hierarchy and border-number logic scalar and OpenCV-comparable. The Suzuki-Abe CCOMP implementation keeps scalar NBD parent/hole logic and only changes surrounding storage width/ROI selection.
- [x] Add contour metrics for selected label width, retained label bytes, borders followed, and visited border pixels. CCOMP rows now emit a `SelectedLabelStorage` metrics event with `8`, `16`, or `32` label bits plus retained selected-label bytes; support-matrix crate markdown surfaces those values as `Label Bits` and `Label Bytes`; contour count, hierarchy nodes, emitted points, followed borders, visited border pixels, input pixels, and scratch high-water report through operation counters.
- [ ] Target: reduce CCOMP scratch from `4.46 MiB` toward under `1 MiB` without losing OpenCV hierarchy parity.

### Skeletonize Scratch

- [x] Replace full-frame mark buffers with compact state. Zhang-Suen no longer uses a full-frame deletion mark image; it stores delayed deletion marks as compact `u16` indices for frames up to `u16::MAX` pixels and falls back to `u32` indices only above that range, preserving the required delayed deletion semantics.
- [x] Reuse active frontier storage between sub-iterations. Zhang-Suen deletion marks are retained and cleared across sub-iterations instead of reallocated.
- [x] Store candidate rows as ranges or bitsets, not repeated pixel indices where possible. Zhang-Suen uses compact `u16` deletion indices for frames up to `u16::MAX` pixels, falls back to `u32` only above that, and now carries retained per-row dirty scan ranges between sub-iterations.
- [x] Compact Zhang-Suen dirty row ranges to 32-bit coordinates. Focused scratch check `metrics/current-zhang-suen-u32-row-ranges-2026-05-14` reduced peak scratch from `77.75 KiB` to `60.88 KiB` while keeping the same dirty-row frontier semantics.
- [ ] Target: reduce `skeletonize` scratch from `3.96 MiB` to under `1 MiB`, then test if under `100 KiB` is realistic for 1080p.

### Color Histogram Scratch

- [x] Review `joint_histogram` scratch shape and bin count assumptions. See `docs/color-table-and-histogram-budget.md`.
- [x] Support smaller bin configurations without always allocating the maximum histogram. `JointHistogram::calculate_quantized` returns owned NxN bins and `calculate_quantized_into` accepts caller-owned NxN bins for explicit quantized histograms; exact 256x256 remains the default.
- [x] Reuse caller-provided histogram buffers for video streams. `ColorHistogram::calculate_into` and `JointHistogram::calculate_into` accept caller-owned storage and return borrowed views, while the existing owned-result APIs remain available. The support-matrix `joint_histogram` runner now uses `calculate_into` with one reusable exact bin buffer outside the iteration loop, so the benchmark no longer models repeated owned-result allocation; focused rerun `metrics/current-color-joint-reuse-bins-2026-05-14` still reports the real `256 KiB` exact-bin high-water.
- [x] Add packed channel histogram kernels for RGBA/BGRA that avoid channel extraction materialization. Color histograms, joint histograms, stats, and percentiles route through frame-owned packed channel row helpers.
- [x] Target: reduce default scratch from `256 KiB` when fewer bins/channels are requested. See `docs/packed-layout-and-histogram-audit.md`; exact joint histograms keep the required `256 KiB` result shape, while `calculate_quantized`/`calculate_quantized_into` use `bins_per_channel^2` storage and `calculate_into` avoids repeated owned-result allocation for video loops.

## Draw Throughput

Draw is not memory-heavy, but several rows are slow enough to break the 10 ms target.

- [x] Confirm current `draw::overlay_frame` x86 backend is used in the full support matrix for all expected blend modes. Focused x86 overlay reruns show packed4 SourceOver selecting `x86-ssse3`, same-layout packed3 SourceOver using scalar row copy because implicit alpha makes it equivalent to Replace, and Replace/Additive split into mode-specific rows.
- [x] Add backend tags per draw mode: `source-over`, `replace`, `additive`, `multiply`, etc. Support matrix rows now split mask/frame overlays into replace, source-over, and additive operations while retaining the legacy aggregate names.
- [x] Reject separate x86 SourceOver rows for RGB3/BGR3/RG24/BG24 as unnecessary. Same-layout packed3 SourceOver has implicit source alpha `255`, so it is exactly a row copy and already routes through `copy_from_slice`; focused 1080p reruns keep these rows around `130-159 us` with `0 B` scratch. Mixed-layout packed3 SourceOver remains covered by scalar channel-map rows because it is not a current slow path.
- [x] Add x86 Replace/additive overlay rows for RGBA/BGRA. Frame-owned packed4 additive overlay now has a scalar fallback plus SSSE3 row helper that computes `round(src_rgb * src_alpha / 255)`, saturating-adds into destination RGB, and writes destination alpha as `255`. Focused 1080p rerun `metrics/current-draw-additive-packed4-x86-2026-05-14` moves RGBA/BGRA additive from roughly `7.7 ms` to `676-691 us`, with `0 B` scratch.
- [x] Add scalar row-span batching for RGB3/BGR3 to reduce per-pixel function dispatch. Primitive spans now dispatch once per span to layout-specialized RGB/BGR/RGBA/BGRA SourceOver/Additive row loops, with expected-output coverage for packed layouts.
- [x] Add mask-run extraction so overlay can skip fully transparent/zero mask spans. Mask overlay uses nonzero run extraction for replace/source-over/additive row kernels and transparent config colors return before scanning rows.
- [x] Add fast row copy for fully opaque overlay spans. Frame overlay now uses same-layout row copies for Replace and same-layout packed3 SourceOver, plus layout-specialized row loops for other opaque packed SourceOver cases instead of per-pixel source/destination adapters. Focused x86 rerun: packed3 `overlay_frame_source_over` dropped from roughly `31-33 ms` to `144-197 us` at 1080p with `0 B` scratch; packed4 x86 stays around `0.86-0.93 ms`.
- [x] Add fast same-layout opaque additive rows for RGB/BGR frame overlays. Same-layout packed3/RG24/BG24 additive no longer does per-channel alpha multiply/divide when the source layout has no alpha; focused 1080p rerun `metrics/current-draw-additive-opaque-row-2026-05-14` moves those rows from roughly `7.1 ms` to `142-159 us`, with `0 B` scratch. RGBA/BGRA additive remains around `7.7 ms` because variable source alpha still requires the weighted path.
- [x] Add fast skip for fully transparent overlay spans. Mask overlay returns early for transparent SourceOver/Additive colors from config; frame overlay per-source-alpha paths remain separate work.
- [x] Add draw benchmark rows for each blend mode separately. Draw support matrix now includes mode-specific `overlay_mask_*` and `overlay_frame_*` rows for replace, source-over, and additive.
- [x] Target: bring `overlay_frame` below `10 ms` for all supported packed layouts, then below `2 ms` for common RGBA/BGRA modes. Focused x86/scalar reruns put same-layout packed3 SourceOver and Additive around `130-159 us`, packed4 SourceOver at roughly `0.85-0.93 ms`, packed4 Additive around `676-691 us`, and Replace below `215 us`, all with `0 B` scratch.

## Filter Neighborhood Ops

### Median

- [x] Add native and packed median compare-network notes to document exact ordering. See `docs/filter-median-compare-network.md`; the note records the scalar 19-step compare-swap sequence, packed/YUYV luma-cache input policy, and accelerated-backend parity guardrails.
- [x] Add x86 median rows for packed RGB/BGR luma-fill if missing. Packed median uses the frame-owned packed luma row helper inside the three-row cache; current x86 metrics label packed median rows as `x86-sse2`.
- [x] Add row-ring reuse so packed median does not extract the same source row more than once. `median_filter_packed_rows_3x3_cached` keeps three luma rows tagged by source row index and is covered by `median_blur_reads_packed_bgr_luma_through_row_cache`.
- [x] Add native YUYV luma row fill for median row rings. The same median row cache fills YUYV rows through `eidos_frame::luma_strided_row`; current metrics show YUYV median using `11.25 KiB` scratch rather than full-frame luma materialization.
- [x] Reject speckle threshold-window early-out. It preserved output, but `metrics/current-filter-speckle-threshold-shortcut-2026-05-14` regressed 1080p `denoise_speckles` to roughly `15-17 ms`, versus current metrics around `0.63-2.08 ms`; median/speckle should not add a pre-median min/max proof in this form.
- [x] Add scalar histogram median prototype for larger kernels if radius grows beyond 3x3. Radius greater than 1 now uses a touched-bin histogram median path instead of sorting every sampled window, while radius-1 keeps the 3x3 compare-network path and border semantics are covered by a radius-2 oracle test.
- [x] Reduce sparse-window median histogram scan cost. Larger-radius median now sorts and scans only touched bins for sparse windows, falling back to a full 256-bin scan only when the local value set is dense.
- [ ] Target: reduce packed median worst ratio from `3.26x` to under `1.5x`.

### Gaussian, DoG, Sharpen, High Boost

- [x] Ensure DoG does not run two complete blur pipelines when a fused blur/combine path preserves exact kernels. The radius-1/2 clamp path uses fixed small/large horizontal row rings and combines directly to the destination; focused 1080p x86 rerun `metrics/current-filter-dog-avx2-2026-05-14` shows native rows at roughly `553-610 us`, YUYV at `698-710 us`, and packed-derived RGB/BGR/RGBA/BGRA at roughly `830-900 us`.
- [x] Reuse row rings between the small and large Gaussian where possible. DoG 1/2 computes the radius-1 and radius-2 horizontal rows together for rows needed by both kernels, with separate tagged rings only for the different vertical support sizes.
- [x] Add x86 vertical combine rows for packed-luma Gaussian output. Radius-1 binomial Gaussian now dispatches the native/packed-luma horizontal and vertical combine rows through AVX2 when available, with SSE2/scalar fallback. Focused 1080p x86 rerun `metrics/current-filter-gaussian-avx2-final-2026-05-14` labels native rows as `x86-avx2` and shows native `R8/GREY/NV12` at roughly `179-203 us`, YUYV at `283-299 us`, and packed-derived RGB/BGR/RGBA/BGRA at roughly `436-506 us`.
- [x] Add direct packed luma row fill for YUYV/RGBA/BGRA where missing. Radius-1 Gaussian uses direct YUYV luma sampling and cached frame-owned packed luma rows for RGB/BGR/RGBA/BGRA; the native/YUYV paths no longer allocate the packed-luma row ring.
- [x] Add scalar fast path for common binomial kernels with fixed coefficients. Radius-1 clamp Gaussian uses the fixed `[1, 2, 1]` separable row-ring path, and DoG 1/2 uses fixed `[1, 2, 1]` plus `[1, 4, 6, 4, 1]` rings.
- [x] Add tests proving fused paths match separate-pass scalar output. Existing tests `dog_radius_1_2_preserves_repeated_row_binomial_result` and `dog_radius_modes_match_full_frame_gaussian_oracles` cover the fused DoG 1/2 path against the full-frame Gaussian oracle.
- [x] Target: keep Gaussian under `1.5x`; reduce DoG from `1.76x` to under `1.5x`. Gaussian is now under the optimized OpenCV rows from `metrics/current/opencv_vs_eidos.md` on the focused random/camera rerun: native rows are `0.38-0.44x` of the listed OpenCV baseline and packed-derived rows are roughly `0.76-0.88x`, with scratch `11.33 KiB` for native/YUYV and `16.95 KiB` for packed-derived row-cache paths.

### Bilateral

- [x] Split bilateral metrics into luma extraction, neighborhood load, range weight, and accumulation. `BilateralFilter` now records detailed stages for luma source setup, fixed/floating range-spatial weight preparation, neighborhood row/luma-ring loading, and accumulator/output work so scalar and x86 trials can target the real bottleneck instead of treating the row pass as one opaque block.
- [x] Hoist all radius-1 spatial weights to static constants. Common radius-1 disc bilateral now uses a static 257-entry side/center weight table instead of the old 768-entry square table layout, and non-common disc configs prepare the same compact layout. Focused 1080p rerun `metrics/current-bilateral-disc-weights-2026-05-14` stayed in the `6.0-6.4 ms` range with scratch unchanged.
- [x] Precompute small range-weight tables only when table memory is below the scratch budget and benchmarks prove a win. The radius-1 disc path keeps the small 256-entry fixed range/spatial weights, but rejects the 256x256 weighted-sample pair table because `metrics/current-bilateral-no-pair-table-2026-05-14` improved random/camera 1080p rows from roughly `7.0-7.2 ms` to `6.1-6.4 ms` for most formats while keeping scratch unchanged.
- [x] Reject replacing 3x3 accumulator divides with reciprocal/multiply for now. The fixed-point bilateral denominator is data-dependent per output pixel, and the current `((weighted + weight_sum / 2) / weight_sum)` rounding is part of the scalar oracle; approximate reciprocal math would change outputs unless a proven exact integer reciprocal scheme is added with parity tests.
- [x] Add row-cache reuse for packed input luma. Bilateral keeps a tagged three-row luma cache for YUYV/RGB/BGR/RGBA/BGRA sources, and YUYV row fill now routes through the shared `eidos_frame::luma_strided_row` helper. Focused rerun `metrics/current-bilateral-yuyv-row-helper-rerun-2026-05-14` keeps YUYV around `6.09-6.13 ms` with `5.66 KiB` scratch.
- [ ] Add x86 accumulator prototype for native luma rows, but keep only if table/gather cost does not erase the win.
- [x] Add scalar unrolled radius-1 disc and square kernels as separate internal backends under the same public algorithm mode. `ScalarBilateral3x3` now owns separate disc and square interior kernels plus row-level unrolled dispatch, while the public `BilateralSpatialSupport` mode preserves the named algorithm semantics.
- [ ] Target: reduce worst ratio from `1.70x` to under `1.5x` without increasing scratch.

### CLAHE

- [x] Split CLAHE metrics into tile histogram, clipping, redistribution, interpolation, and output write. Current CLAHE is tile-local and has no inter-tile interpolation stage, so it now reports histogram build, clipping/excess setup, redistribution/table write, output write, and histogram clear as separate detailed stages.
- [x] Add CLAHE coarse tile-stage metrics. `Clahe` now reports native path choice, in-place input/output bytes, retained scratch high-water, and aggregate stage timings for histogram build, equalization table build, output write, and histogram clear, so future tile/output optimizations can be compared stage-by-stage.
- [x] Avoid per-tile sorting for high-occupancy histograms without changing the tile-local equalization algorithm. `build_touched_equalize_table` now keeps the sorted touched-bin path for sparse tiles and scans the fixed 256-bin histogram for high-occupancy tiles, with explicit lowest-bin handling for `cdf_min`. Focused 1080p x86 rerun `metrics/current-clahe-hybrid-bin-scan-2026-05-14` improves random rows from roughly `24.5 ms` to `18.9-19.1 ms`, gradient from roughly `16.8 ms` to `13.8-14.0 ms`, and keeps camera/sparse/dense at roughly `3.2-4.0 ms`, all with `0 B` scratch.
- [x] Reuse tile histograms and clip buffers across frames. `Clahe` owns its histogram/table/touched-bin buffers, exposes `scratch_capacity_bytes`, support-matrix rows report the retained capacity, and regression coverage proves dense-tile touched-bin capacity is retained for subsequent sparse frames instead of reallocating per tile/frame.
- [x] Reject CLAHE loop-shaping micro-trials that do not reduce tile work. Chunked histogram/output loops and integer equalization-table math regressed the 1080p target rows, while passing known tile totals was noise-level against a fresh same-shape control; see `docs/performance-optimization-decisions.md`.
- [ ] Add smaller histogram storage where bin count is below 256.
- [ ] Add x86 histogram update only after scalar tiling is cache-friendly.
- [ ] Add tile-row output interpolation kernels.
- [ ] Target: bring `clahe` worst local time below `10 ms` on random/camera fixtures. Camera is already below target (`3.9-4.0 ms`); random remains above target at roughly `19 ms`, so the next CLAHE work needs to reduce tile histogram/output passes rather than only equalization-table setup.

## Color Math

- [x] Add operation-specific correctness fixtures for HSV, Lab, YCbCr, premultiply, and Bayer. HSV and Lab include forward and inverse ROI-vs-full-frame parity coverage for their fixed encoded paths; YCbCr has packed-layout round-trip/oracle coverage plus ROI-vs-full-frame parity; alpha premultiply/unpremultiply covers edge alpha values and padding; Bayer covers all CFA patterns, packed output layouts, repeated edge rows, odd sizes, and wide x86 chunk/tail rows.
- [x] Add OpenCV tolerance notes per color conversion; do not vectorize until rounding expectations are explicit. See `docs/color-conversion-tolerances.md`.
- [x] Add scalar fixed-point HSV conversion prototype for RGB/BGR/RGBA/BGRA. Packed-frame conversion already used `rgb_to_encoded_hsv`; ROI conversion now uses the same fixed encoded path instead of the older float HSV path, with a full-frame-vs-ROI parity test.
- [ ] Add x86 HSV conversion only after scalar fixed-point output is locked.
- [x] Reject HSV inverse table-hoist trial. Moving `encoded_hsv_to_rgb` table lookup outside the row closure preserved output, but focused 1080p rerun `metrics/current-color-hsv-table-hoist-2026-05-14` regressed random rows from the previous 100-iteration baseline's roughly `14.5-15.5 ms` to roughly `15.5-16.2 ms`; camera-frame rows improved slightly, but the mixed fixture result does not justify keeping the change.
- [x] Add direct same-layout Lab rows for all packed layouts. `rgb_to_lab_rows` and `lab_to_rgb_rows` already dispatch same-layout RGB/BGR/RGBA/BGRA through indexed direct loops; ROI RGB-to-Lab now uses the same fixed encoded tables as full-frame conversion instead of the older float path.
- [x] Evaluate larger RGB-to-Lab LUT partitions, with static memory budget documented. `docs/color-table-and-histogram-budget.md` now rejects full RGB888 Lab LUTs at roughly `48 MiB`, rejects RGB565/2-channel partition tables without an explicit lower-precision mode, and keeps the current fixed encoded table strategy around `122 KiB` for forward Lab.
- [x] Add reusable color conversion plan objects for video streams so tables are initialized once. `PreparedColorConvertPlan` is a copyable format/dimension/channel descriptor for packed color conversions, HSV/Lab/YCbCr row tables remain `OnceLock` static state, and RGB-to-Lab now has coverage proving one prepared plan can be reused across multiple same-shape frames while matching the direct path.
- [x] Add x86 Bayer 3-channel store improvements to close the remaining `1.52x` row. Focused refresh `metrics/current-bayer-refresh-2026-05-14` did not reproduce a material `>1.5x` active gap: 3-channel bilinear rows are about `0.93-1.0 ms` at 1080p with `0 B` scratch, and the older OpenCV join is mostly `1.39x-1.49x` with only edge/noise rows around `1.51x-1.52x`.
- [x] Add output-layout-specialized Bayer rows instead of generic channel map stores. Bayer dispatch now routes each CFA/layout/algorithm combination into const-generic row kernels (`demosaic_*_bilinear_fast::<BGR, BPP, GREEN_SMOOTHED>`), and the fallback interior path uses layout-specialized 3-channel/4-channel writers instead of a generic channel map. Existing oracle tests cover RGB, BGR, RGBA, and BGRA output layouts across all four CFA patterns.
- [x] Add tests for Bayer border rows, odd widths, and all four CFA patterns. Bayer bilinear tests cover repeated/border rows, odd 5x5 frames, 37-wide x86 chunk/tail rows, all four CFA patterns, and RGB/BGR/RGBA/BGRA output layouts against an oracle.
- [ ] Target: keep Bayer all rows under `1.5x`; bring HSV worst local time below `10 ms`; keep Lab under `1.5x`.

## Geometry And Sampling

Geometry is currently in good shape, but it still needs guardrails as acceleration grows.

- [x] Add explicit metric tags for identity, translation, affine general, remap nearest, and remap linear. Support-matrix benchmark markdown now labels geometry rows as `resize-nearest`, `remap-nearest`, `remap-linear`, `affine-identity`, `affine-translation-nearest`, or `affine-general-linear`.
- [ ] Add x86 RGB3/BGR3 bilinear rows if 3-byte packed remap remains slower than packed4.
- [x] Add scalar row-specialized affine paths for common scale-only and translation-only transforms. Geometry now has direct first-plane paths for clamp identity copy, integer nearest translation, fractional linear translation, and nearest clamp axis-aligned scale/scale+offset. The scale path computes row coordinates once per output row and copies pixels from a row-specialized loop instead of calling the generic matrix/sampler path per pixel.
- [x] Add ROI support to avoid full-frame warp when callers request subregions. `RemapWindowArgs`, `FixedPointRemapWindowArgs`, `PreparedRemapWindowArgs`, `WarpAffineWindowArgs`, and `WarpPerspectiveWindowArgs` limit sampling and writes to a validated destination rectangle while preserving the same nearest/linear interpolation and border behavior as full-frame operations.
- [x] Add precomputed remap-plan object for video streams using the same map repeatedly. `PreparedRemapPlan` validates destination dimensions once per apply and keeps stable float/fixed-point maps reusable for video-frame loops; tests cover applying one compact fixed-point plan to two different frames with expected outputs.
- [x] Add optional fixed-point map representation to reduce map bandwidth. `FixedPointRemapGrid` can now be passed directly to `Remapper::apply_fixed_point`, keeping repeated video maps in compact integer storage during execution instead of first materializing a full `Vec<PointF>`. The fixed-point path is covered against the floating remap path for matching linear-clamp output.
- [x] Add tests for border modes and fractional offsets before adding more SIMD. Geometry remap now has a luma nearest border-mode matrix for clamp, mirror, repeat, reflect101, constant, transparent, and skip-error behavior, plus a fractional linear Reflect101 oracle test.

## Bench And Validation Work

- [ ] Re-run full Eidos x86 support matrix after each P0 batch.
- [ ] Re-run OpenCV comparison on the same fixtures after each P0 batch.
- [x] Add a summary artifact listing only rows over `1.5x`, over `10 ms`, or over `100 KiB` scratch. Generated by `testing/summarize_metrics.py`.
- [x] Add scalar-vs-x86 diff images/checksums for representative image outputs. `testing/compare_visual_sanity.py` runs `eidos_visual_sanity` through scalar and `--features x86` builds, compares per-output checksums, and can write a markdown parity report.
- [x] Add fixture-specific summary: random, camera, sparse, dense, flat, equal rows, gradient. Generated by `testing/summarize_metrics.py`.
- [x] Add per-crate markdown tables for "kept optimizations" and "rejected optimizations". See `docs/performance-optimization-decisions.md`.
- [x] Add benchmark noise guard: rerun suspicious regressions before reverting or keeping. `testing/compare_metrics_runs.py` compares matching rows between focused metrics directories and flags time/scratch deltas large enough to justify a rerun before keep/reject decisions.
- [x] Add `--operations` and `--formats` filters if not already available for focused reruns. `support_matrix` now supports `--operations`, `--formats`, `--format-set`, and `--path-kind`.
- [x] Add memory bandwidth notes for CM5: bytes read/written per pixel where easy to estimate. See `docs/cm5-memory-bandwidth-notes.md`.

## Suggested Execution Order

1. [x] Packed fused row kernels: threshold, absolute difference, scene change. Fixed threshold, absdiff, thresholded diff, and scene-change SAD now route packed formats through shared fused scalar/x86 row kernels; see the packed-luma section for per-operation coverage.
2. [ ] Mask scratch audit: distance transform, hysteresis, skeletonize, Suzuki-Abe. Distance, hysteresis queue, skeletonize deletion marks, and Suzuki-Abe scratch buffers have concrete reductions documented; remaining work is row/tile state and caller scratch plumbing.
3. [x] Skeletonization active-frontier work. Zhang-Suen dirty row ranges are implemented and measured; iterative morphology row/tile state remains under the broader mask scratch audit.
4. [x] Draw overlay row kernels and mode-specific metrics. Frame/mask overlays now have mode-specific benchmark rows, prepared overlay windows, frame-owned packed row kernels, x86 packed4 SourceOver/Additive/Replace coverage where applicable, and current focused runs are below the original 10 ms target.
5. [x] Packed median and DoG row-ring reuse. Packed median uses frame-owned packed-luma row fill in its row cache, and DoG radius-1/2 uses reusable row rings with fused combine instead of full duplicate blur outputs.
6. [x] Bayer 3-channel store cleanup. Focused 1080p rerun: `metrics/current-bayer-refresh-2026-05-14`; current rows are already inside the target band, so no semantic-risky rewrite is justified for this pass.
7. [x] Bilateral radius-1 scalar accumulator trials. Radius-1 disc and square paths now use explicit `ScalarBilateral3x3` accumulator backends with compact fixed-weight storage; the remaining x86 accumulator prototype stays tracked separately until it proves an output-exact win.
8. [x] Color HSV/Lab correctness lock and fixed-point/table experiments. HSV/Lab/YCbCr tolerances, correctness fixtures, scalar fixed-point HSV, Lab table budget, same-layout Lab rows, and reusable color plans are complete; x86 HSV and remaining timing targets stay tracked in the Color Math section.
9. [ ] Full rebench and OpenCV comparison.
10. [x] Update this checklist with keep/reject results and next bottlenecks. Current next bottlenecks: Zhang-Suen random remains the runtime worst case even after dirty row ranges and likely needs candidate bitset/tile pruning; iterative morphology skeletonization still needs row/tile state to shrink two retained full-mask work frames; contour CCOMP needs a fresh same-fixture scratch/ratio check after the compact Suzuki-Abe storage work; and the next global decision point is a full x86 support-matrix plus optimized OpenCV comparison.
