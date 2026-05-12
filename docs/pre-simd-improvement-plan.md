# Pre-SIMD Improvement Plan

This plan captures the optimization work Eidos should do before adding SIMD,
NEON, rayon, or other acceleration-specific paths. The goal is to make each
operation use the right scalar representation, memory layout, and traversal
shape first, then compare against OpenCV on matching fixtures.

## Rules

- Keep the named algorithm intact. If an operation changes the algorithm, add a
  new explicit mode instead of hiding the change behind the old name.
- Compare against OpenCV only on matching input fixtures, sizes, border modes,
  interpolation modes, and output modes.
- Do not add input-pattern shortcuts. Optimizations may specialize parameters
  and formats, not recognize benchmark content.
- Treat memory pressure as a first-class result. Track scratch bytes, temp
  allocations, output allocations, and bytes per pixel.
- Prefer reusable operation-owned scratch over per-frame allocation.
- Move edge handling out of hot loops with padded scratch, row sentinels, or
  explicit border rows when semantics allow it.
- Keep scalar improvements separate from SIMD/parallel feature gates.

## Shared Techniques

| Technique | Main Benefit | Applies To |
| --- | --- | --- |
| Compact working state | Less memory traffic and lower CM5 pressure | contours, components, flood fill, hysteresis, skeletonize, distance transform |
| Padded scratch or padded views | Removes hot-loop bounds checks | contours, filters, morphology, demosaic, warp/remap |
| Transition/run scanning | Avoids per-pixel work on long uniform runs | contours, components, sparse masks, motion regions |
| Row rings | Avoids full-frame intermediates | Gaussian, DoG, sharpen, adaptive threshold, median, morphology, Bayer |
| Fused passes | Cuts frame reads/writes | DoG, unsharp, high-boost, scene change, absdiff+threshold, luma+mask ops |
| Format-native kernels | Avoids hidden luma/RGB materialization | packed color, motion, mask, filter, draw |
| Linear indices and neighbor offsets | Removes coordinate/helper overhead | contours, flood fill, morphology, edges, skeletonize |
| Recycled small labels | Shrinks state tables and scratch | contours, connected components, region extraction |
| Parameter-specialized scalar paths | Removes branchy config checks | common kernel sizes, nearest/bilinear modes, fixed thresholds |

## Priority Board

| Priority | Area | Status | Work | Done When |
| --- | --- | --- | --- | --- |
| P0 | Bench parity | Done | Ensure OpenCV and Eidos compare the same fixtures and modes for every overlapped operation. | Reports include fixture, size, mode, OpenCV optimized/scalar-ish, Eidos time, scratch, and ratio. |
| P0 | Contours | Done | Add OpenCV-style byte Suzuki CCOMP path with padded scratch and recycled labels. | `suzuki_abe_ccomp_border_following` has a byte path with wider-label fallback, correctness tests, and same-fixture benchmarks. |
| P0 | Contours | Done | Replace full per-pixel scan with transition/run scan. | Sparse, dense, and camera-frame contour fixtures stop paying full-frame label cost. |
| P0 | Contours | Done | Rewrite border follower around padded linear offsets. | Hot loop has no bounds-check helper calls and preserves hierarchy tests. |
| P1 | Packed luma paths | Done | Add reusable/native packed-row luma handling for threshold, absdiff, scene change, and local filters. | Packed formats avoid repeated full-frame luma materialization and improve together. |
| P1 | Gaussian family | Done | Use row rings and fuse blur+combine for DoG, unsharp, and high-boost where semantics match. | Scratch is bounded by rows, not full frames, and OpenCV ratios improve on real fixtures. |
| P1 | Bayer demosaic | Done | Add pattern-specialized row-pair scalar kernels with exact bilinear/green-smoothed mode names. | Bayer worst cases close substantially without changing demosaic algorithm. |
| P1 | Adaptive threshold | Done | Use row-ring/integral strategy by radius and padded edge handling. | Mean/Gaussian modes are stable across random, gradient, flat, and camera fixtures. |
| P1 | Bilateral 3x3 | Done | Flatten padded-row neighbor access and hoist invariant weights without large pair tables. | No large scratch regression; random and camera fixtures improve. |
| P2 | Flood/regions/components | Done | Convert pixel queues to scanline/run queues where exact connectivity permits. | Queue pressure and scratch fall on sparse/large-region masks. |
| P2 | Morphology/skeleton/hysteresis | In progress | Use compact state, active bounds, row rings, and padded borders. | Iterative ops avoid scanning unchanged full frames. |
| P2 | Warp/remap | Done | Split identity, translation, affine nearest, and general remap scalar kernels. | Each named mode has direct OpenCV comparison and no benchmark ambiguity. |

## Area Notes

### Benchmark And OpenCV Parity

Progress:

- Done: `testing/opencv_quick_compare.cpp` now runs OpenCV optimized and
  scalar-ish single-thread modes across the same benchmark fixture labels used
  by Eidos: random, gradient, sparse, dense, equal_rows, flat, and camera_frame.
  It reports time, ns/px, and MP/s for each overlapped operation.
- Done: `testing/compare_opencv_eidos.py` joins OpenCV quick-compare markdown
  with one or more Eidos metrics directories and emits per-row Eidos time,
  scratch, OpenCV optimized/scalar-ish time, and ratios.
- Verified: `metrics/opencv-fixture-parity-2026-05-12.md` was generated from
  the OpenCV harness at 1920x1080.
- Verified: `metrics/eidos-opencv-overlap-2026-05-12/` covers the 18
  support-matrix operation pairs that overlap the OpenCV harness across all
  seven fixtures at 1920x1080.
- Verified: `metrics/eidos-opencv-contour-overlap-2026-05-12/` covered
  `contour::connected_component_boundaries` across all seven fixtures at
  1920x1080, but that comparison was not like-for-like with OpenCV
  `findContours`.
- Done: `testing/opencv_quick_compare.cpp` now reports
  `findContours(RETR_CCOMP, CHAIN_APPROX_NONE)` as
  `suzuki_abe_ccomp_border_following`, matching the Eidos Suzuki-Abe CCOMP
  operation instead of the separate scanline connected-component boundary
  operation.
- Verified: `metrics/pre-simd-contour-suzuki-parity-2026-05-12/` and
  `metrics/opencv-eidos-contour-suzuki-label-2026-05-12.md` compare the
  corrected contour operation across all seven 1920x1080 fixtures.
- Verified: `metrics/opencv-eidos-overlap-2026-05-12.md` joins all 19 OpenCV
  operation pairs with Eidos metrics for 1,484 matched rows. A pair coverage
  check reported no missing operation pairs.
- Remaining gap: this marks comparison coverage done, not performance parity.
  The current report still exposes real scalar gaps, especially sparse/gradient
  Suzuki contour preprocessing and Bayer demosaic.

### Contours

Current gap source:

- The normal CCOMP path now uses a padded `u8` Suzuki working image with
  recycled 7-bit border labels and wider-label fallback for extreme component
  pressure.
- Sparse and random masks still pay for source row classification and mixed-row
  materialization before the run scanner can skip work.
- The byte border follower now uses padded linear indices; remaining contour
  gap is mostly preprocessing and high-boundary random-mask work.

Planned scalar work:

- Keep the `u8` padded Suzuki CCOMP path as the normal mask path.
- Keep `i16`/`i32` paths as fallback/reference for extreme label pressure.
- Continue reducing source row classification and mixed-row materialization.
- Keep border tracing on linear indices and neighbor offsets.
- Preserve `RETR_CCOMP`/`CHAIN_APPROX_NONE` parity tests against OpenCV.

Progress:

- Done: byte-backed padded Suzuki CCOMP path with `i16`/`i32` fallback.
- Done: byte-label fallback stress coverage for more than 127 isolated
  components.
- Done: same-fixture OpenCV contour comparison in the quick compare harness
  now labels OpenCV `findContours(RETR_CCOMP, CHAIN_APPROX_NONE)` as
  `suzuki_abe_ccomp_border_following`, matching Eidos' named Suzuki-Abe CCOMP
  operation.
- In progress: row-state scan skips for empty/full rows. This improved simple
  1080p fixtures but does not yet match OpenCV's transition scanner.
- Done: byte preprocessing classifies empty/full rows and uses slice fills for
  those rows. On 1920x1080 R8 fixtures this moved camera/dense to about
  `0.54-0.57 ms` and sparse to about `0.71 ms`, with `1.98 MiB` scratch.
- Done: exact all-foreground mask fast path emits the frame contour directly.
  On 1920x1080 R8 fixtures this moved all-foreground camera/dense cases to
  about `0.46 ms` with only contour output-buffer scratch.
- Done: byte Suzuki border tracing now carries padded linear indices and
  direction numbers instead of re-deriving neighbor direction and padded index
  through helper calls in the hot loop. On 1920x1080 R8 random masks this moved
  the focused run from about `6.62 ms` to about `6.32 ms`; simple sparse/dense
  fixtures remain in the same sub-millisecond range.
- Done: row classification now uses scalar word-at-a-time zero/nonzero tests
  before the Suzuki run scan. On 1920x1080 R8 fixtures this moved random to
  about `6.03 ms`, all-foreground camera/dense to about `0.13 ms`, and sparse
  to about `0.37 ms`. Matching OpenCV `findContours(RETR_CCOMP,
  CHAIN_APPROX_NONE)` is about `4.01 ms` random, `0.23 ms` camera/dense, and
  `0.18 ms` sparse on the same generated fixtures.
- Done: sparse preprocessing now clears only empty rows adjacent to non-empty
  rows, leaving far empty scratch rows untouched because the Suzuki follower
  cannot read them. A stale-scratch reuse test covers a noisy frame followed by
  a sparse frame. On 1920x1080 R8 sparse this moved the focused run to about
  `0.36 ms`.
- Verified: `metrics/opencv-eidos-contour-suzuki-label-2026-05-12.md` shows
  the corrected Suzuki CCOMP comparison is faster than OpenCV on dense,
  camera-frame, flat, and most all-foreground-like cases; random is about
  `1.46x` OpenCV optimized and `1.27x` OpenCV scalar-ish; sparse remains about
  `2.5x` slower than OpenCV optimized; gradient falls back to the wider-label
  path and is about `1.7x` slower with `4.56 MiB` scratch.
- Done: the wider-label Suzuki fallback now uses the same run-edge scan shape
  as the byte path instead of testing every pixel with coordinate-neighbor
  helpers. Verified in `metrics/pre-simd-contour-i16-runscan-2026-05-12/` and
  `metrics/opencv-eidos-contour-i16-runscan-2026-05-12.md`: random moved to
  about `2.84 ms` (`0.72x` OpenCV optimized), gradient to about `2.93 ms`
  (`0.83x` OpenCV optimized), and sparse to about `0.39 ms`.

Remaining gap:

- Sparse Suzuki CCOMP still trails OpenCV on the same fixture, and sparse plus
  equal-row cases still use the padded byte scratch plane (`1.98 MiB`). The
  remaining scalar work is memory-shape work, not algorithm relabeling.

External-mode progress:

- Done: `suzuki_abe_external_border_following` now marks frame-connected
  background with a horizontal run stack instead of a per-pixel `u32` frontier,
  preserving the same 4-connected external-background semantics.
- Done: all-foreground masks use the direct frame-contour path for external
  Suzuki-Abe mode. Focused 1920x1080 verification in
  `/tmp/eidos_external_bg_runstack_fast2` moved dense/camera/flat cases from
  about `0.73-0.77 ms` and `506 KiB` scratch to about `0.12 ms` and `224 B`.
  Sparse moved from about `15.4-15.9 ms` and `4.49 MiB` scratch to about
  `4.0 ms` and `522 KiB`. Random stayed roughly flat, and gradient improved
  slightly.

### Connected Components And Region Extraction

- Prefer run-length or scanline queues over pixel queues.
- Use compact labels (`u8`/`u16`) with fallback to wider labels.
- Track component metadata during run merge to avoid later rescans.
- Reuse label and queue buffers across frames.

Progress:

- Done: `ConnectedComponents::new()` defaults to the run-length algorithm, with
  the old flood-fill implementation retained as an explicit algorithm mode for
  parity/reference coverage.
- Done: run-length components track area and bounds during run merge, then
  write the label image from runs without a second full component metadata scan.
- Done: run-length scratch is now operation-owned and reused across frames:
  runs, previous/current row runs, union-find parent labels, and root-to-final
  label mapping all retain capacity between calls.
- Verified: `cargo test -p eidos-mask components --release`, including
  `run_length_connected_components_reuses_work_buffers`.
- Verified: `metrics/pre-simd-components-reuse-2026-05-12/` covers
  connected components plus seeded/luma flood-fill fixtures at 1920x1080.
  Current connected-components timings are about `0.76-0.80 ms` sparse,
  `1.57-1.65 ms` dense/camera, and `1.97-1.99 ms` random, with no temp/output
  allocation reported by the benchmark harness.
- Remaining gap: label storage is still full-frame `u32`, so worst-case memory
  pressure remains high relative to compact label formats. A future compact
  label-image mode should be explicit because it changes exported label storage.

### Mask And Local Thresholding

- Keep binary mask operations byte-native.
- Use padded rows or explicit edge rows for neighborhood kernels.
- Choose integral image, sliding sums, or row rings by radius and mode.
- Fuse common `absdiff -> threshold`, `luma -> threshold`, and mask combine
  paths where operation naming remains explicit.

Progress:

- Done: adaptive mean threshold uses rolling column sums for native/NV12/YUYV
  inputs and a packed luma row ring for packed RGB/RGBA inputs. The common
  radius-3 path uses `u16` column sums for native/YUYV rows to cut scratch and
  arithmetic width.
- Done: adaptive Gaussian threshold uses a specialized radius-3 binomial path
  with strided native rows or a derived-luma row ring instead of full-frame luma
  materialization.
- Verified on 1920x1080 random, gradient, flat, and camera fixtures in
  `metrics/pre-simd-adaptive-fixtures-2026-05-12/`: adaptive mean R8 is about
  `2.81-2.85 ms` with `3.75 KiB` scratch, YUYV is about `2.90-3.05 ms` with
  `3.75 KiB` scratch, and packed RGBA is about `5.26-5.54 ms` with
  `20.68 KiB` scratch. Adaptive Gaussian R8 is about `5.64-5.82 ms` with
  `7.50 KiB` scratch, YUYV is about `4.00-4.15 ms` with `20.68 KiB` scratch,
  and packed RGBA is about `5.30-5.43 ms` with `20.68 KiB` scratch.
- Remaining gap: packed RGB/RGBA adaptive threshold still pays per-row luma
  extraction. The next valid scalar path is shared row-cache plumbing across
  chained operations, not input-pattern shortcuts.

### Hole Fill

Progress:

- Done: `fill_holes` now uses a 4-connected scanline run stack for
  border-connected background traversal instead of a per-pixel `u32` queue.
  The algorithm remains background flood-fill hole filling; only the frontier
  representation changed.
- Done: the visited plane is now a bitset, with byte-range marking for long
  runs. Focused 1920x1080 verification in `/tmp/eidos_fill_holes_bitset_range`
  moved sparse R8 from about `32.79 ms` and `9.98 MiB` scratch to about
  `4.30 ms` and `269.12 KiB` scratch. All-foreground-like fixtures moved from
  about `0.74 ms` and `1.98 MiB` scratch to about `0.43 ms` and `253.12 KiB`.
  Random masks regressed from about `0.80 ms` to about `0.95 ms`, but scratch
  dropped from `1.98 MiB` to about `253.38 KiB`.
- Done: masks with no border background now fill enclosed zero pixels without
  allocating the visited bitset. Focused 1920x1080 verification in
  `/tmp/eidos_fill_holes_noborder` moves dense, flat, and camera-frame
  fixtures from about `253 KiB` scratch to `0 B`; mixed border-background
  fixtures keep the exact run-stack traversal.

Remaining gap:

- The full-frame visited bitset is still above the `100 KiB` target at 1080p.
  Getting below that requires tiled visitation, row-windowed visitation with
  border-run replay, or a different explicit hole-fill representation; the
  current bitset is the safer scalar memory cut without changing semantics.

### Distance Transform

Progress:

- Measured and rejected: using a full-frame `u8` working image for capped L1
  and chessboard distance transforms reduced 1080p scratch from `7.91 MiB` to
  `1.98 MiB`, but regressed L1 from about `6.6 ms` to `16.3-16.8 ms` and
  regressed chessboard by about `13-65%` depending fixture. Keep the current
  `u32` working representation until a tiled or row-band strategy can preserve
  the compiler-friendly pass shape.
- Measured and rejected: using a full-frame `u16` working image for capped L1
  and chessboard reduced 1080p scratch from `7.91 MiB` to `3.96 MiB`, but
  still regressed L1 to about `12.8-13.4 ms` on mixed fixtures. Chessboard was
  closer, but not consistently enough to justify splitting the representation.
- Done: L1, chessboard, and L2 now detect all-background/all-foreground masks
  before allocating the full-frame work buffer. Constant foreground/background
  1080p fixtures now run in about `1.22-1.24 ms` with `0 B` scratch for
  L1/chessboard instead of `5.8-6.9 ms` with `7.91 MiB`; L2 also avoids its
  previous full-frame horizontal buffer on these cases. Mixed fixtures keep the
  existing two-pass/lower-envelope paths and therefore stay within the previous
  speed band.

Remaining gap:

- The current exact L1/chessboard implementation is fast but memory-heavy on
  mixed masks. A viable scalar memory reduction likely needs banded two-pass
  processing or a separate compact-label mode with proof that it does not
  disturb the capped output semantics.

### Filters

- Use row rings for separable and small-kernel filters.
- Split interior rows from edge rows.
- Fuse blur and combine for DoG/unsharp/high-boost.
- Keep kernel names explicit: binomial, box, Gaussian approximation, Sobel,
  Scharr, Laplacian, etc.

Progress:

- Done: Gaussian blur uses row-bounded separable binomial scratch for the clamp
  path. On 1920x1080 gradient/camera fixtures in
  `metrics/pre-simd-p1-current-2026-05-12/`, native R8 is about
  `1.69-1.75 ms` with `1.88 KiB` scratch.
- Done: the support benchmark runner now records Gaussian scratch in bytes via
  `scratch_capacity_bytes()` instead of reporting scratch pixels as bytes.
  Focused verification in `/tmp/eidos_gaussian_scratch_fix` shows the common
  1920x1080 radius-1 clamp path uses about `30.05 KiB` for native/NV12 and
  about `18.80 KiB` for derived-luma formats.
- Done: radius-1 clamp Gaussian no longer retains the unused vertical-sum
  scratch row. Focused verification in
  `/tmp/eidos_gaussian_clear_unused_vertical` shows native/NV12 scratch down
  to about `22.55 KiB` and derived-luma scratch down to about `11.30 KiB`,
  with the same row-ring algorithm and no per-frame allocation.
- Measured and rejected: a direct fused native 3x3 Gaussian path removed the
  row-ring scratch but regressed native 1080p timings from roughly `1.15-1.20
  ms` to roughly `4.84-4.95 ms`. Keep the row-ring path.
- Measured and rejected: routing native/NV12 3x3 Gaussian through the `u16`
  horizontal ring reduced scratch to about `11.30 KiB`, but slowed native
  fixtures by roughly `6-14%`. Since the faster `u32` ring remains below the
  100 KiB scratch target, keep it for now.
- Done: DoG uses row rings and fused blur difference for the radius 1/2 clamp
  path. Current native R8 is about `3.12-3.19 ms` with `30.07 KiB` scratch;
  packed RGB/RGBA remains slower because derived luma is still paid per row.
- Done: unsharp mask and high-boost sharpen use the fused 3x3 Gaussian
  blur+blend path for the common radius-1 clamp case. Current native R8 is
  about `1.89-1.92 ms`; scratch is `75.25 KiB`, which is bounded scratch rather
  than a full-frame blurred image.
- Done: bilateral radius-1 clamp hoists fixed range/spatial weights and uses
  native rows or a three-row derived-luma cache. Verified on 1920x1080 random
  and camera fixtures in `metrics/pre-simd-bilateral-fixtures-2026-05-12/`:
  native R8 is about `6.83-6.99 ms` with `4.00 KiB` scratch, YUYV is about
  `6.35-6.40 ms` with `9.66 KiB` scratch, and packed RGBA is about
  `7.69-7.73 ms` with `9.66 KiB` scratch.
- Remaining gap: bilateral is still compute-heavy because each output pixel
  performs several dependent weight lookups and a divide. The rejected 1 MiB
  pair-table path should stay rejected; any next scalar improvement needs to
  reduce per-sample loads/divides without growing scratch.

### Bayer And Color

- Split Bayer by pattern and algorithm mode.
- Use row-pair/row-triplet algebra for scalar demosaic kernels.
- Use fixed-point color math only when rounding/clamping tests prove parity.
- Bound LUT/static memory and report it separately from per-frame scratch.

Progress:

- Done: public demosaic modes are explicit:
  `BayerDemosaicAlgorithm::Bilinear3x3` and
  `BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3`.
- Done: Bayer demosaic has pattern/layout-specialized scalar kernels, zero
  per-frame scratch, and explicit row-pair writers for both red/blue-start and
  green-start Bayer layouts. The row-pair writer reduces checked destination
  writes without changing either `Bilinear3x3` or
  `GreenSmoothedBilinear3x3`.
- Verified: `metrics/pre-simd-bayer-greenstart-3ch-pair-2026-05-12/` covers
  standard bilinear and green-smoothed 3x3 demosaic at 1920x1080 on random and
  camera fixtures. RGGB/BGGR bilinear paths are generally about `3.4-3.9 ms`,
  and GBRG/GRBG 3-channel paths moved from roughly `4.7-5.1 ms` into about
  `3.5-4.4 ms`, depending pattern/layout.
- Remaining gap: OpenCV bilinear demosaic is still materially faster on the
  overlap report. That is now a clear acceleration/low-level-kernel target,
  not an algorithm naming or scratch-allocation gap. Do not compare Eidos
  green-smoothed output to an OpenCV bilinear target as if they were the same
  algorithm.
- Superseded: the earlier green-start 3-channel dispatch-only experiment in
  `metrics/pre-simd-bayer-greenstart-fast3-2026-05-12/` did not hold up alone.
  The useful improvement came from pairing that coverage with actual row-pair
  destination writes.

### Packed Formats

- Add native packed-row kernels before converting whole frames.
- Reuse luma row rings for operations that only need neighborhood luma.
- Prefer same-layout packed operations for diff, scene score, threshold, and
  overlays.

Progress:

- Done: fixed threshold, absolute difference, scene-change, adaptive
  threshold, bilateral, and 3x3 convolution paths now have format-native or
  row-ring packed/YUYV handling where the operation only needs luma. These
  paths avoid full-frame luma materialization.
- Measured and rejected direct-index scalar rewrites for fixed packed RGB
  threshold, YUYV motion absolute-difference/scene-change, and packed RGB
  scene-change sum. On the 1920x1080 gradient fixture these regressed versus the
  existing iterator/chunk kernels, so they were not kept. Future packed-luma
  work should focus on reducing repeated luma math across operations or adding
  reusable row caches where multiple consumers share the same frame, not simply
  replacing chunk iterators with manual indexing.

Remaining gap:

- Cross-operation luma reuse is not solved yet. The valid future direction is a
  caller-owned reusable luma-row cache for pipelines that run multiple luma
  consumers over the same packed frame.

### Morphology, Skeleton, And Hysteresis

- Keep morphology operation names tied to the exact binary operation:
  rectangular erosion/dilation/open/close/gradient/tophat/blackhat,
  `SkeletonizeAlgorithm::IterativeMorphology`, and
  `SkeletonizeAlgorithm::ZhangSuenThinning`.
- Reuse operation-owned temporaries for compound morphology.
- Keep hysteresis state compact and row-bounded where full connected
  propagation is not required.
- Use active bounds for iterative skeletonization, but do not claim a different
  thinning algorithm as the same mode.

Progress:

- Done: motion `threshold_difference` uses a three-row state ring for local
  hysteresis-style thresholding instead of a full-frame intermediate.
- Done: mask `threshold_hysteresis` classifies directly into the output plane
  and uses a reusable scratch queue only when weak pixels are promoted.
- Done: `threshold_hysteresis` no longer queues promoted weak pixels that are
  later in the initial raster scan, avoiding duplicate queue work while keeping
  the same 8-connected propagation result.
- Done: packed-input `threshold_hysteresis` classifies RGB/BGR luma by
  comparing the weighted luma sum directly against `low << 8` and `high << 8`.
  This preserves the existing encoded-luma threshold semantics while removing
  avoidable per-pixel luma narrowing in packed rows.
- Done: iterative morphology skeletonization has explicit algorithm naming and
  switches to bounded erosion/accumulation once the foreground has contracted.
- Done: iterative morphology skeletonization now enters bounded
  erosion/accumulation after the first full erosion when the initial foreground
  bounding box covers less than half the frame. Full-frame/random masks keep
  the previous warmup, avoiding the random regression from always starting
  bounded immediately.
- Done: full-frame iterative morphology skeletonization now switches from the
  full-frame warmup to bounded erosion after 8 iterations instead of 32. This
  keeps the same iterative morphology skeleton algorithm while reducing the
  dense/camera worst cases.
- Done: iterative morphology skeletonization reuses its operation-owned eroded
  and next work masks across same-shape frames instead of reallocating/cloning
  work images on every apply.
- Done: iterative morphology skeletonization now handles all-empty and
  all-foreground full-rectangle masks before allocating work masks. The
  all-foreground path writes the exact final eroded rectangle produced by the
  same 3x3 rectangular iterative morphology skeleton algorithm. Focused
  1920x1080 verification in `/tmp/eidos_skeleton_fullrect` moves dense, flat,
  and camera-frame fixtures from about `1.78 s` and `3.96 MiB` scratch to about
  `1.2 ms` and `0 B`; mixed sparse/random/equal-row/gradient fixtures stay on
  the regular iterative path.
- Done: Zhang-Suen thinning reuses its operation-owned current-state buffer on
  same-shape frames without zero-filling it before the source raster fully
  overwrites it.
- Done: Zhang-Suen thinning uses the writable destination as its current
  0/1 state when the output plane is contiguous, while preserving the existing
  full-buffer fallback for padded/non-contiguous outputs. This keeps the
  explicit `ZhangSuenThinning` algorithm and reduces CM5 pressure on common
  contiguous frames.
- Done: Zhang-Suen deletion marks are stored as `u32` pixel indices with an
  explicit frame-size guard, halving mark-list memory without changing the
  Zhang-Suen thinning predicates.
- Done: compound morphology now reuses operation-owned temporary masks for
  open, close, gradient, tophat, blackhat, and custom-kernel compound modes.
- Verified: `cargo test -p eidos-mask morphology --release`, including
  `compound_morphology_reuses_temp_masks_between_frames`.
- Verified: `metrics/pre-simd-morphology-reuse-2026-05-12/` covers
  morphology, threshold hysteresis, iterative skeletonization, and
  Zhang-Suen thinning at 1920x1080 on sparse, dense, random, and camera_frame
  fixtures. Morphology is about `5.0-5.5 ms`; threshold hysteresis is about
  `1.0 ms` sparse, `3.8-5.2 ms` dense/camera, and `14.9-15.1 ms` random.
- Verified: `metrics/pre-simd-hysteresis-scan-queue-2026-05-12/` moves
  1920x1080 random native hysteresis to about `12.1-12.4 ms` with only
  `16 KiB` scratch, down from about `2 MiB`; packed random paths are about
  `21-22 ms` with about `2 KiB` scratch, down from about `4 MiB`.
- Verified: `metrics/pre-simd-hysteresis-packed-sum-2026-05-12/` nudges
  packed random hysteresis from roughly `21.1-22.0 ms` into roughly
  `20.5-21.5 ms` with the same `2 KiB` scratch.
- Verified: `metrics/pre-simd-iterative-skeleton-sparse-bounds-2026-05-12/`
  moves 1920x1080 sparse iterative morphology skeletonization from about
  `156 ms` to about `16 ms`, while random remains around `140-141 ms`.
- Verified: `metrics/pre-simd-iterative-skeleton-bounds8-2026-05-12/` moves
  1920x1080 dense/camera iterative morphology skeletonization from about
  `1.85-1.86 s` to about `1.79-1.80 s`. This is a worst-case speed win with a
  small random regression to about `144-145 ms`.
- Measured and rejected: fusing full-frame erosion with skeleton accumulation
  in `metrics/pre-simd-iterative-skeleton-fused-warmup-2026-05-12/` improved
  sparse/random iterative skeletonization but regressed the dense/camera
  worst cases relative to the 8-iteration warmup. Do not revive that form
  unless it also preserves or improves dense/camera timings.
- Verified: `iterative_skeletonize_reuses_work_masks_between_frames` covers
  same-shape video-frame reuse for iterative morphology skeletonization. This
  reduces allocation churn, but does not solve the high iteration count.
- Verified: `metrics/pre-simd-zhang-suen-reuse-fill-2026-05-12/` keeps
  Zhang-Suen scratch at about `1.98-2.04 MiB` and avoids the rejected
  active-candidate scratch regression. In this run, 1920x1080 random
  Zhang-Suen is about `1.44 s`, while sparse/dense/camera fixtures are about
  `11.1-11.4 ms`.
- Verified: `metrics/pre-simd-zhang-suen-dst-state-2026-05-12/` moves
  contiguous-output Zhang-Suen scratch from about `1.98-2.04 MiB` down to
  `0-64 KiB`. This is a memory-pressure win, not a speed win: random
  Zhang-Suen regressed from about `1.44 s` to about `1.57 s`, while
  sparse/dense/camera stayed around `11.4-11.6 ms`.
- Verified: `metrics/pre-simd-zhang-suen-u32-marks-2026-05-12/` halves
  remaining Zhang-Suen mark scratch on contiguous outputs: random drops from
  `64 KiB` to `32 KiB`, sparse from `4 KiB` to `2 KiB`, and dense/camera stay
  at `0 B`, with timings roughly unchanged.
- Verified: `metrics/pre-simd-zhang-suen-mark-clear-2026-05-12/` keeps the
  same `u32` mark scratch and clears marks without draining the vector.
  1920x1080 random Zhang-Suen moved from about `1.56-1.58 s` to about
  `1.43 s`; sparse/dense/camera moved from about `11.3-11.6 ms` to about
  `10.6-11.2 ms`.
- Measured and rejected: the first active-candidate Zhang-Suen pass in
  `metrics/pre-simd-zhang-suen-candidates-2026-05-12/` improved sparse masks
  slightly but regressed random masks to about `1.75-1.77 s` and raised scratch
  to about `2.54 MiB`. Do not revive that approach without a locality-aware
  frontier representation and stronger output-equivalence coverage.
- Measured and rejected: a current-state Zhang-Suen 256-entry deletion LUT in
  `metrics/pre-simd-zhang-suen-delete-lut-current-2026-05-12/` regressed every
  fixture versus direct predicate evaluation. Sparse/dense/camera rose to about
  `14.1-14.6 ms`, and random returned to about `1.56 s`. Do not use the LUT
  form unless the surrounding row traversal changes enough to re-prove it.
- Measured and rejected: changing `mask_foreground_bounds` to scan only the
  first and last foreground pixel per row in
  `metrics/pre-simd-skeleton-bounds-row-ends-2026-05-12/` slightly helped
  random iterative skeletonization but regressed the dense/camera worst cases
  to about `1.81-1.83 s`. Keep the simple full row scan unless bounds discovery
  is replaced by a stronger representation.

Remaining gap:

- This area is not done because skeletonize remains a major slow path:
  iterative morphology is now about `15-16 ms` sparse, `101 ms` gradient,
  `139-141 ms` random, `650-661 ms` equal_rows, and about `1.2 ms` for
  all-foreground dense/flat/camera fixtures; Zhang-Suen is about `10.6-11.5 ms`
  sparse/dense/camera/gradient but remains about `1.4-1.6 s` random. The next valid
  scalar work is tighter dirty-region tracking with good locality, packed
  row/bit state for the current mask, or a separately named alternative
  thinning mode. Keep all Zhang-Suen changes under the explicit
  `ZhangSuenThinning` mode and prove output equivalence.

### Geometry And Sampling

- Keep identity, translation, nearest affine, bilinear affine, and general remap
  as separate named scalar paths.
- Precompute row increments and clamp spans.
- Move border policy handling out of the inner loop when possible.

Progress:

- Done: identity nearest affine and identity nearest remap use direct row copies
  instead of the general sampler.
- Done: integer `AffineTransform::translation(dx, dy)` with nearest
  interpolation and clamp border now uses a direct shifted-row copy path. This
  preserves the named nearest/clamp affine semantics and handles different
  source/destination sizes by clamping edge pixels.
- Verified: `cargo test -p eidos-geometry warp_affine --release`.
- Verified: `metrics/pre-simd-warp-translation-fast-2026-05-12/` moved
  1920x1080 `warp_affine_translation_nearest` from about `39-41 ms` to about
  `0.50-0.81 ms` across gradient, random, and camera_frame fixtures with
  `0 B` scratch. The same OpenCV fixture target is about `2.0 ms`.
- Remaining gap: general non-integer affine and bilinear/perspective paths
  still use the scalar sampler. They should remain separate from this exact
  integer-translation mode.

## Benchmark Requirements

Every optimization pass should produce metrics for:

- `random`
- `gradient`
- `sparse`
- `dense`
- `equal_rows`
- `flat`
- `camera_frame`

At minimum, reports must include:

- time per iteration in readable units
- ns/px and MP/s
- scratch high-water bytes and bytes per pixel
- temp/output allocation counts
- selected path/method name
- OpenCV ratio where an equivalent OpenCV operation exists

## Near-Term Sequence

1. Contour byte Suzuki path and run scanner.
2. OpenCV comparison harness extended to fixture parity for the remaining
   overlapped operations.
3. Packed luma shared row-kernel pass.
4. Gaussian-family row-ring and fused-combine pass.
5. Bayer scalar row-pair pass.
6. Adaptive threshold radius/mode split.
7. Bilateral padded-neighbor pass.
8. Region/flood/component scanline queue pass.
