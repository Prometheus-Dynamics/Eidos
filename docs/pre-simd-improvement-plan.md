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
| P0 | Bench parity | In progress | Ensure OpenCV and Eidos compare the same fixtures and modes for every overlapped operation. | Reports include fixture, size, mode, OpenCV optimized/scalar-ish, Eidos time, scratch, and ratio. |
| P0 | Contours | Done | Add OpenCV-style byte Suzuki CCOMP path with padded scratch and recycled labels. | `suzuki_abe_ccomp_border_following` has a byte path with wider-label fallback, correctness tests, and same-fixture benchmarks. |
| P0 | Contours | In progress | Replace full per-pixel scan with transition/run scan. | Sparse, dense, and camera-frame contour fixtures stop paying full-frame label cost. |
| P0 | Contours | Done | Rewrite border follower around padded linear offsets. | Hot loop has no bounds-check helper calls and preserves hierarchy tests. |
| P1 | Packed luma paths | Pending | Add reusable/native packed-row luma handling for threshold, absdiff, scene change, and local filters. | Packed formats avoid repeated full-frame luma materialization and improve together. |
| P1 | Gaussian family | Pending | Use row rings and fuse blur+combine for DoG, unsharp, and high-boost where semantics match. | Scratch is bounded by rows, not full frames, and OpenCV ratios improve on real fixtures. |
| P1 | Bayer demosaic | Pending | Add pattern-specialized row-pair scalar kernels with exact bilinear/green-smoothed mode names. | Bayer worst cases close substantially without changing demosaic algorithm. |
| P1 | Adaptive threshold | Pending | Use row-ring/integral strategy by radius and padded edge handling. | Mean/Gaussian modes are stable across random, gradient, flat, and camera fixtures. |
| P1 | Bilateral 3x3 | Pending | Flatten padded-row neighbor access and hoist invariant weights without large pair tables. | No large scratch regression; random and camera fixtures improve. |
| P2 | Flood/regions/components | Pending | Convert pixel queues to scanline/run queues where exact connectivity permits. | Queue pressure and scratch fall on sparse/large-region masks. |
| P2 | Morphology/skeleton/hysteresis | Pending | Use compact state, active bounds, row rings, and padded borders. | Iterative ops avoid scanning unchanged full frames. |
| P2 | Warp/remap | Pending | Split identity, translation, affine nearest, and general remap scalar kernels. | Each named mode has direct OpenCV comparison and no benchmark ambiguity. |

## Area Notes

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
- Done: same-fixture OpenCV contour comparison in the quick compare harness.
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

### Connected Components And Region Extraction

- Prefer run-length or scanline queues over pixel queues.
- Use compact labels (`u8`/`u16`) with fallback to wider labels.
- Track component metadata during run merge to avoid later rescans.
- Reuse label and queue buffers across frames.

### Mask And Local Thresholding

- Keep binary mask operations byte-native.
- Use padded rows or explicit edge rows for neighborhood kernels.
- Choose integral image, sliding sums, or row rings by radius and mode.
- Fuse common `absdiff -> threshold`, `luma -> threshold`, and mask combine
  paths where operation naming remains explicit.

### Filters

- Use row rings for separable and small-kernel filters.
- Split interior rows from edge rows.
- Fuse blur and combine for DoG/unsharp/high-boost.
- Keep kernel names explicit: binomial, box, Gaussian approximation, Sobel,
  Scharr, Laplacian, etc.

### Bayer And Color

- Split Bayer by pattern and algorithm mode.
- Use row-pair/row-triplet algebra for scalar demosaic kernels.
- Use fixed-point color math only when rounding/clamping tests prove parity.
- Bound LUT/static memory and report it separately from per-frame scratch.

### Packed Formats

- Add native packed-row kernels before converting whole frames.
- Reuse luma row rings for operations that only need neighborhood luma.
- Prefer same-layout packed operations for diff, scene score, threshold, and
  overlays.

Progress:

- Measured and rejected direct-index scalar rewrites for fixed packed RGB
  threshold, YUYV motion absolute-difference/scene-change, and packed RGB
  scene-change sum. On the 1920x1080 gradient fixture these regressed versus the
  existing iterator/chunk kernels, so they were not kept. Future packed-luma
  work should focus on reducing repeated luma math across operations or adding
  reusable row caches where multiple consumers share the same frame, not simply
  replacing chunk iterators with manual indexing.

### Geometry And Sampling

- Keep identity, translation, nearest affine, bilinear affine, and general remap
  as separate named scalar paths.
- Precompute row increments and clamp spans.
- Move border policy handling out of the inner loop when possible.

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
