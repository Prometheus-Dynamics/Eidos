# TODO

## Current Focus

Make the ArUco/AprilTag primitive path fast enough to be a viable CM5 building
block before adding more acceleration work. Current target path is:

```text
gray frame -> adaptive mean mask -> external contours -> quad candidates -> bit decode
```

Do not add detector-only shortcuts. Do not skip work because a benchmark frame
looks easy. Do not change the claimed algorithm without naming the new algorithm
and proving the output change. First push scalar and generic primitive quality as
far as possible; only after that should x86/neon/rayon variants be extended.

## Baseline From Stage Comparison

Source: `recording_7d7ca24f`, 200 predecoded 1280x800 gray frames.

### Local x86

| Stage | Eidos Avg | OpenCV-Like Avg | Gap |
| --- | ---: | ---: | ---: |
| adaptive mean threshold | 2.81 ms | 1.05 ms | 2.7x |
| contour trace | 7.37 ms | 2.94 ms | 2.5x |
| quad approx/filter | 1.82 ms | 0.53 ms | 3.4x |
| pre-decode candidate source | 9.19 ms | 4.53 ms | 2.0x |
| decode all candidates | 1.47 ms | n/a | n/a |
| detector total | 13.71 ms | n/a | n/a |

### CM5

| Stage | Eidos Avg |
| --- | ---: |
| adaptive mean threshold | 4.36 ms |
| contour trace | 19.07 ms |
| quad approx/filter | 3.86 ms |
| pre-decode candidate source | 22.93 ms |
| decode all candidates | 3.08 ms |
| detector total | 31.19 ms |

### Key Counts

| Count | Eidos Avg | OpenCV-Like Avg | Meaning |
| --- | ---: | ---: | --- |
| mask foreground pixels | 70,607 | 79,770 | masks are close enough to not explain the gap |
| contours | 3,813 | 4,310 | OpenCV traces more contours, yet is faster |
| contour points | 50,661 | 32,196 | Eidos carries too many border points |
| accepted quads | 76.0 | 47.6 | Eidos sends too many candidates into decode |

Mask comparison:

- Pixel agreement: `99.09%`
- Foreground IoU: `88.35%`
- Worst frame agreement: frame `39`, `98.73%`

## Performance Tasks

### 1. Mask Generation: Adaptive Mean

1. [x] Compare Eidos adaptive mean output to OpenCV per radius/offset using raw
   mask dumps.
   - Inputs: flat, gradient, sparse, dense, random, and real video frames.
   - Required metrics: foreground count, pixel agreement, foreground IoU,
     disagreement heat/count by border vs interior.
   - Goal: confirm whether remaining mask mismatch is intentional threshold
     semantics or implementation drift.
   - Added `mask_dump_compare` and ran flat, gradient, sparse, dense, random,
     and real 200-frame raw video comparisons. Reports live under
     `metrics/current/mask_compare/reports/`.
   - Synthetic flat/gradient/sparse/dense match OpenCV exactly. Random is
     `99.49%` agreement / `98.92%` foreground IoU. Real video is `99.09%`
     agreement / `88.35%` foreground IoU, with disagreements mostly interior,
     so the real mismatch is not explained by border handling alone.

2. [x] Remove the extra full-mask inversion pass from ArUco mask prep.
   - Current flow writes threshold output, then inverts the whole mask.
   - Add named polarity support to adaptive threshold output:
     `Binary` and `BinaryInv` semantics matching OpenCV naming.
   - Expected win: save one full 1280x800 pass on every frame.
   - Proof: exact same mask as current two-pass Eidos path, then compare against
     OpenCV `THRESH_BINARY_INV`.

3. [x] Audit adaptive mean radius 3 path for avoidable row/column work.
   - Check if border rows and interior rows can use separate tight loops.
   - Check whether horizontal window update still does repeated bound logic on
     interior pixels.
   - Check whether `count`/division can be hoisted for interior rows.
   - Required proof: criterion/bench table for radius 3 and generic radius.
   - Audit result: native/NV12/YUYV radius-3 routes through the u16 row-sum
     path with separate edge/interior row loops. Interior pixels use fixed
     horizontal width, hoisted count, and rounded-threshold tables. Current
     proof table: `metrics/current/adaptive_mean_audit/mask.md`.

4. [x] Add a block-size/OpenCV compatibility mode.
   - OpenCV `blockSize=7` corresponds to radius 3.
   - Ensure `offset`/`C` semantics are named and tested.
   - Required proof: real-video mask agreement and synthetic oracle tests.
   - Added `AdaptiveThresholdConfig::from_opencv_block_size` and
     `opencv_block_size()` with odd block-size validation. Tested
     `blockSize=7 -> radius=3` and invalid block-size rejection.

### 2. Contour Trace: Suzuki-Abe External

5. [x] Implement Suzuki-Abe `CHAIN_APPROX_SIMPLE` output mode during tracing.
   - Current evidence: Eidos averages `50,661` contour points/frame vs OpenCV
     `32,196`, despite OpenCV seeing more contours.
   - Do not post-compress after generating full contours if avoidable.
   - Preserve algorithm name: `SuzukiAbeExternalBorderFollowing` with
     `ContourApproximationMode::{None, ChainApproxSimple}`.
   - Required proof: contour bounds and hierarchy compatibility tests.

6. [x] Add contour approximation mode to `ContourFinderConfig`.
   - Modes:
     - `None`: current full border points.
     - `ChainApproxSimple`: only direction-change/end points.
   - Ensure all current callers default to existing behavior unless explicitly
     changed.
   - ArUco candidate source should opt into `ChainApproxSimple`.

7. [x] Add OpenCV-style contour-count/point-count comparison fixture.
   - Same binary masks into OpenCV `findContours(RETR_EXTERNAL,
     CHAIN_APPROX_SIMPLE)` and Eidos contour finder.
   - Report: contour count, total points, bounds match rate, area/perimeter
     deltas.
   - This must become a regression gate for future contour work.
   - Added `tools/opencv_contour_dump.cpp`, `eidos_contour_dump`, and
     `contour_dump_compare`. On the 200-frame OpenCV mask dump, Eidos matches
     OpenCV contour count exactly and has `100%` bounds match across `862,002`
     contours. Report:
     `metrics/current/contour_compare/eidos_vs_opencv_on_opencv_masks_1280x800_200f.md`.

8. [x] Reduce per-contour allocation and Vec churn in Suzuki-Abe output.
   - Audit point buffer reuse for thousands of small contours.
   - Ensure contour point buffers are recycled without repeated allocation.
   - Track allocation count or capacity high-water in metrics.
   - Goal: zero per-frame heap growth after warmup.
   - Added `retained_buffer_high_water_bytes` to operation metrics and wired
     Suzuki-Abe point-buffer capacity into it.
   - Added a 1,024-small-contour reuse regression test proving retained point
     capacity is stable across repeated frames after warmup.

9. [x] Add fast reject hooks during contour tracing if they preserve output.
   - Safe candidates: collect bounds and point count while tracing.
   - Do not reject during tracing yet unless exact output mode remains available.
   - Use the stats to avoid a second measurement pass in quad extraction.
   - Added an aligned `ContourMeasurements` sidecar to `ContourFinder` output.
     Suzuki-Abe emission paths populate bounds and point count when each contour
     is emitted, while preserving the exact contour/hierarchy output.
   - Added a regression test proving Suzuki-Abe trace measurements match
     `ContourMeasurer` and can feed `ContourQuadExtractor::apply_with_measurements`.

10. [x] Measure scan overhead separately from border-follow overhead.
    - Add detailed contour metrics:
      foreground bounds scan, label/mask prep, raster scan, border follow,
      contour finalization.
    - Current CM5 contour trace is `19.07 ms`; we need to know which internal
      substage owns it.

### 3. Quad Candidate Extraction

11. [x] Make quad extraction consume contour stats without remeasuring contours.
    - Current extractor runs `ContourMeasurer` after tracing.
    - If trace already knows bounds/point count, pass those through.
    - Expected win: remove one pass over all contours/points before filtering.
    - Added `ContourQuadExtractor::apply_with_measurements`, with alignment
      validation and tests proving precomputed bounds are consumed instead of
      remeasuring contours. Producing trace-time measurements remains task 9.

12. [x] Tighten Douglas-Peucker fallback to avoid candidate explosion.
    - Current Eidos accepts `76` quads/frame vs OpenCV-like `47.6`.
    - Match OpenCV-style ordering:
      bounds/min-points -> `approxPolyDP` -> exactly 4 vertices -> convex ->
      area/extent/perimeter sanity.
    - Add named config for epsilon policy:
      `PerimeterFraction { fraction: 0.05, min: 1.0 }`.

13. [x] Add reject reason counters to `ContourQuadExtractor`.
    - Counters:
      below min points, below min bounds, approximation not 4, non-convex,
      degenerate area, score/extent reject.
    - Required report: per-frame averages for each reject reason.
    - Goal: know exactly why `3,737` contours/frame are rejected.

14. [x] Remove expensive work from obviously bad contours.
    - Do not compute perimeter/DP for contours failing min bounds/points.
    - Add cheap area/bounds gate before DP where valid.
    - Check if contours with very high point count but tiny bounds are noise.
    - Moved `min_points` rejection ahead of bounds measurement, so tiny
      contours avoid the measurement pass entirely. Existing min-bounds gating
      remains before DP/perimeter work.

15. [x] Compare Eidos DP output to OpenCV `approxPolyDP`.
    - Same contour point lists where possible.
    - Verify epsilon, closed contour handling, duplicate first/last point
      behavior, and convexity semantics.
    - Add tests for exact rectangle, rotated quad, noisy quad, zigzag edge,
      concave shape, and tiny contour.
    - Pinned OpenCV 4.11 `approxPolyDP` expected outputs for the shape suite in
      contour tests. Closed-contour DP now uses a linear extremal split that
      preserves those oracle outputs without the all-pairs hot-path cost.

### 4. Decode Stage

16. [x] Stop cloning quads in stage benches and detector hot paths.
    - Current bench clones `ArucoQuads` to satisfy borrowing.
    - Add decode API that accepts borrowed candidate quads or emits into caller
      output without cloning.
    - Required proof: no behavior change, lower decode/pre-decode overhead.

17. [x] Reduce candidates before decode using stricter but correct quad filters.
    - Decode is `3.08 ms` on CM5 mostly because candidate count is too high.
    - Do not add image-specific fast paths.
    - Use geometry validity: convexity, area, min side length, perimeter,
      aspect ratio, duplicate/nested suppression if algorithmically valid.

18. [x] Add decode-stage reject counters.
    - Counters: sampler out of bounds/clamped, dictionary reject, correction
      reject, duplicate suppression.
    - Required proof: know whether missed detections are sampling, geometry, or
      dictionary decode problems.

19. [x] Investigate direct cell-major sampling without dense patch allocation.
    - Current decoder already avoids dense canonical patch; verify no hidden
      allocation per candidate.
    - Track scratch and allocation high-water for decode.
    - Verified current hot path samples directly into `[u8; 7]` packed marker
      bytes; no dense canonical patch is materialized. Remaining allocation is
      only detection output capacity growth when candidate count exceeds warm
      capacity.

### 5. Pyramid / Multi-Scale Building Blocks

20. [x] Do not tune a detector pipeline yet, but keep primitive pyramid blocks
    benchmarked.
    - Measure area pyramid build, low-res threshold, low-res contours, and
      scaled decode separately.
    - Do not call it detector success until detection quality is proven.
    - Verified primitive timing report:
      `metrics/current/stage_compare/video_aruco_pyramid_primitives_nearest_verified_1280x800_200f.md`.
      This remains a primitive timing report only; detection quality is not
      treated as proven.

21. [x] Make pyramid generation fully reusable and measured.
    - Existing primitive: `build_luma_area_pyramid`.
    - Add metrics for bytes read/written and scratch.
    - Compare area vs nearest only as explicitly named modes.
    - Added `ImagePyramid` operation metrics for path, input/output pixels,
      input/output bytes, retained output capacity, and level count.
    - Added a reuse test that verifies retained pyramid storage is stable and
      the metrics report the 4x4 -> 2x2 -> 1x1 pyramid as 36 input bytes and
      21 output/retained bytes.

22. [x] Validate ArUco3 tau-i scheduling helpers against paper/OpenCV behavior.
    - We can use the helper as a primitive, but the detector policy must not be
      guessed.
    - Add tests for segmentation scale and decode level selection.
    - Covered tau-i segmentation scale, disabled tau behavior, decode-level
      selection, no-positive-level fallback, and coordinate scaling boundaries.

### 6. OpenCV Apples-To-Apples Proof

23. [x] Keep the OpenCV-like stage comparison as a permanent tool.
    - Source: `tools/opencv_aruco_stage_breakdown.cpp`.
    - It must report adaptive threshold, contours, approx/filter, foreground,
      contour count, contour points, accepted/rejected quads.
    - Verified locally against the 200-frame raw-gray fixture:
      `metrics/current/stage_compare/opencv_stage_breakdown_verified_1280x800_200f.md`.

24. [x] Add Eidos/OpenCV markdown comparison output.
    - One command should produce a side-by-side table:
      Eidos stage, OpenCV stage, ratio, count deltas.
    - Include local x86 and CM5 sections where available.
    - Added `aruco_stage_report_compare` for markdown-to-markdown comparison.
      Latest local output:
      `metrics/current/stage_compare/eidos_vs_opencv_stage_compare_1280x800_200f.md`.

25. [x] Build OpenCV `objdetect` on CM5 for full detector timing.
    - Current CM5 OpenCV install only has `core` and `imgproc`.
    - Needed for real OpenCV ArUco/AprilTag detector timing on-device.
    - Install under `/var/lib/helios/eidos-opencv-neon`.
    - Checked CM5 install: `opencv-install-neon` currently exports only
      `opencv_core` and `opencv_imgproc`; no `objdetect`/ArUco library is
      installed.
    - Current CM5 image has no compiler, CMake, make/ninja, or package manager
      in PATH, so OpenCV was cross-built locally in Docker for AArch64 with
      `CPU_BASELINE=NEON` and installed to:
      `/var/lib/helios/eidos-opencv-neon/opencv-install-objdetect-neon`.
    - Deployed AArch64 timing tools:
      `/var/lib/helios/eidos-opencv-neon/eidos/bin/opencv_aruco_stage_breakdown_objdetect`
      and
      `/var/lib/helios/eidos-opencv-neon/eidos/bin/opencv_aruco_detector_timing_objdetect`.
    - CM5 OpenCV-like primitive timing, 200 predecoded 1280x800 gray frames:
      adaptive threshold `6.704 ms`, contours `8.809 ms`, approx/filter
      `1.277 ms`, total no decode `17.333 ms`.
    - CM5 OpenCV full `cv::aruco::ArucoDetector::detectMarkers` timing with
      AprilTag 36h11 dictionary, same input: avg `24.680 ms`, p50 `24.904 ms`,
      p95 `36.035 ms`, max `39.964 ms`, avg detections/frame `0.67`.
    - Reports:
      `/var/lib/helios/eidos-opencv-neon/eidos/metrics/opencv_stage_breakdown_objdetect_neon_1280x800_200f.md`
      and
      `/var/lib/helios/eidos-opencv-neon/eidos/metrics/opencv_aruco_detector_timing_april36h11_neon_1280x800_200f.md`.

### 7. Targets And Gates

26. [ ] First scalar target: CM5 no-CLAHE primitive path under `10 ms`.
    - Mask <= `2 ms`
    - Contour trace <= `5 ms`
    - Quad filter <= `1 ms`
    - Decode <= `2 ms`
    - Progress pass: detector candidate source now uses trace-time contour
      measurements, so quad filtering no longer remeasures every contour.
      Local candidate filter dropped from the baseline `1.82 ms` to
      `326.83 us` on the external path.
    - Backend comparison on the same ArUco mask polarity showed
      `LinkRunsExternalBoundary` is not valid for this detector fixture yet:
      it averaged `5.87 ms` locally but produced `0.00` detections/frame.
    - Current default candidate source is
      `SuzukiAbeCcompBorderFollowing` with full contour output. This avoids the
      external-background flood and improves detection count on the 200-frame
      fixture.
    - Current best local default, 200 predecoded 1280x800 gray frames:
      mask `2.72 ms`, contour `4.71 ms`, filter `626.39 us`, decode
      `840.42 us`, detector total `9.35 ms`, detections/frame `0.94`.
    - Current best CM5 default, same fixture:
      mask `4.39 ms`, contour `11.68 ms`, filter `979.25 us`, decode
      `1.91 ms`, detector total `19.78 ms`, detections/frame `0.94`.
    - CCOMP `ChainApproxSimple` is implemented and tested, but it is not the
      default for this detector path because CM5 regressed from `19.78 ms` to
      `20.30 ms` despite reducing emitted points.
    - Retested CCOMP `ChainApproxSimple` after the i16 linear border-following
      work. It is still not a net win locally: contour regressed from
      `2.71 ms` to `3.05 ms`, candidate filtering improved from `603.10 us` to
      `340.92 us`, and detector total regressed from `4.44 ms` to `4.51 ms`.
      Keep CCOMP candidate source on full contour output for now.
    - Retested `SuzukiAbeExternalBorderFollowing` after the i16 CCOMP work. It
      is still not valid for the target fixture: local contour was `7.76 ms`,
      detector total `9.26 ms`, and detections/frame dropped to `0.47`.
    - Rejected plain step-counter increments in the border followers: local
      detector total regressed from `4.44 ms` to `4.52 ms`.
    - Rejected direct point-offset addition in the i16 follower: local contour
      was roughly neutral, but CM5 contour regressed from `7.52 ms` to
      `7.68 ms`.
    - Rejected forcing `inline(always)` on the i16 linear neighbor helpers:
      local detector total regressed to `4.51 ms`.
    - Rejected generic foreground-run `position()` scanning in the i16 CCOMP
      raster loop: local detector total regressed to `4.65 ms`. A foreground
      run skip needs a real shared `first_zero_u8` primitive before retrying.
    - Rejected a real shared `first_zero_u8` foreground-run skip after adding
      x86/neon/scalar helper coverage: tests passed, but local detector total
      regressed to `4.76 ms`, so it was not kept.
    - Rejected using `ChainApproxSimple` only for suppressed CCOMP hole
      contours in `external_only` mode: output counts stayed valid, but local
      detector total regressed to `4.91 ms`.
    - Remaining bottleneck is contour trace, specifically CCOMP scan/follow
      at `9.43 ms` on CM5; mask is also over target at `4.39 ms`.
    - Added offset-aware, polarity-aware radius-3 SIMD threshold rows for the
      detector's actual `offset=7` + `BinaryInv` adaptive mean config. This
      removed the old scalar fallback that only accelerated `offset=5`.
    - Current best local x86 feature run, same fixture:
      mask `300.73 us`, contour `4.76 ms`, filter `607.71 us`, decode
      `857.66 us`, detector total `6.76 ms`, detections/frame `0.94`.
    - Current best CM5 neon run, same fixture:
      mask `1.16 ms`, contour `11.59 ms`, filter `956.67 us`, decode
      `1.91 ms`, detector total `16.43 ms`, detections/frame `0.94`.
    - Mask now meets the first target on CM5. Task remains open because contour
      trace is still above target by roughly `6.6 ms`.
    - Added detector-stage reporting for contour label setup vs raster
      scan/border follow. On CM5 before the latest contour scan change, CCOMP
      split was label setup `1.73 ms` and raster scan/border follow `9.20 ms`,
      so the main gap was the mutable-label scan/follow path, not setup alone.
    - Changed the i16 CCOMP Suzuki-Abe raster scan to use the immutable source
      mask for foreground-run skipping while keeping all Suzuki-Abe state,
      parent logic, and border labels in the mutable label plane. This avoids
      repeated label-plane reads across background runs without changing the
      algorithm or output.
    - Local x86 after i16 mask-run skipping:
      mask `298.72 us`, contour `3.85 ms`, label setup `982.02 us`, raster
      scan/follow `2.78 ms`, filter `601.11 us`, decode `877.83 us`,
      detector total `5.86 ms`, detections/frame `0.94`.
    - CM5 neon after i16 mask-run skipping:
      mask `1.15 ms`, contour `9.82 ms`, label setup `1.77 ms`, raster
      scan/follow `7.73 ms`, filter `967.62 us`, decode `1.90 ms`,
      detector total `14.71 ms`, detections/frame `0.94`.
    - Rejected a padded i16 label-plane experiment: it improved local
      raster scan/follow from `2.78 ms` to `2.16 ms`, but setup regressed from
      `982.02 us` to `1.68 ms` and detector total regressed from `5.86 ms` to
      `6.21 ms`. Do not reattempt padded i16 without a setup strategy that
      avoids the extra full-plane cost.
    - Cleaned up the accepted i16 scan loop to reuse the row base and avoid
      duplicate absolute-value work. Local x86 moved from detector total
      `5.86 ms` / contour `3.85 ms` to detector total `5.69 ms` / contour
      `3.70 ms`; CM5 neon moved from detector total `14.71 ms` / contour
      `9.82 ms` to detector total `14.67 ms` / contour `9.80 ms`. Counts and
      detections stayed identical.
    - Added a generic exact packed-byte decode path for zero-correction
      dictionaries. This preserves dictionary semantics while avoiding a full
      Hamming scan when `max_correction_bits == 0`, which applies to the
      current AprilTag36h11 fixture.
    - Local x86 after exact decode:
      decode `595.19 us`, detector total `5.61 ms`, detections/frame `0.94`.
    - CM5 neon after exact decode:
      decode `1.46 ms`, detector total `14.30 ms`, detections/frame `0.94`.
    - Added i16 CCOMP label setup row occupancy handling: all-zero rows fill
      labels with zero, all-foreground rows fill with one, and only mixed rows
      run per-pixel conversion. This preserves the label-plane semantics but
      avoids scalar conversion work on uniform rows.
    - Local x86 after row-fill label setup:
      label setup `595.24 us`, contour `3.72 ms`, detector total `5.72 ms`,
      detections/frame `0.94`.
    - CM5 neon after row-fill label setup:
      label setup `1.57 ms`, contour `9.82 ms`, detector total `14.17 ms`,
      detections/frame `0.94`.
    - Changed the i16 CCOMP raster scan background-skip to use the existing
      `first_nonzero_u8` row helper on the immutable mask instead of scalar
      byte-by-byte zero walking. This preserves Suzuki-Abe label state and
      contour output while letting scalar/x86/neon row scanning share the same
      optimized primitive.
    - Local x86 after `first_nonzero_u8` row skipping:
      mask `308.91 us`, contour `3.25 ms`, label setup `574.39 us`, raster
      scan/follow `2.58 ms`, filter `605.57 us`, decode `646.82 us`,
      detector total `5.04 ms`, detections/frame `0.94`.
    - CM5 neon after `first_nonzero_u8` row skipping:
      mask `1.12 ms`, contour `8.40 ms`, label setup `1.36 ms`, raster
      scan/follow `6.73 ms`, filter `960.00 us`, decode `1.40 ms`,
      detector total `12.76 ms`, detections/frame `0.94`.
    - Added an i16 Suzuki-Abe interior border-follow fast path. Interior points
      use linear neighbor offsets and direct right-neighbor label checks, while
      frame-edge points keep the bounded lookup path. This preserves the
      Suzuki-Abe border-following algorithm and contour counts.
    - Local x86 after i16 interior linear border-follow:
      mask `302.33 us`, contour `2.86 ms`, label setup `583.66 us`, raster
      scan/follow `2.18 ms`, filter `604.79 us`, decode `642.32 us`,
      detector total `4.64 ms`, detections/frame `0.94`.
    - CM5 neon after i16 interior linear border-follow:
      mask `1.14 ms`, contour `7.78 ms`, label setup `1.57 ms`, raster
      scan/follow `5.90 ms`, filter `955.44 us`, decode `1.40 ms`,
      detector total `12.11 ms`, detections/frame `0.94`.
    - Extended the i16 linear-offset path to the initial clockwise neighbor
      search for interior border starts. Edge starts still use the bounded
      Suzuki-Abe lookup path.
    - Local x86 after initial-neighbor linear search:
      mask `302.23 us`, contour `2.71 ms`, label setup `569.31 us`, raster
      scan/follow `2.06 ms`, filter `603.10 us`, decode `592.27 us`,
      detector total `4.44 ms`, detections/frame `0.94`.
    - CM5 neon after initial-neighbor linear search:
      mask `1.16 ms`, contour `7.52 ms`, label setup `1.58 ms`, raster
      scan/follow `5.64 ms`, filter `957.70 us`, decode `1.44 ms`,
      detector total `11.90 ms`, detections/frame `0.94`.
    - Task remains open because CM5 contour trace is still about `2.52 ms`
      above the `5 ms` contour target.

27. [ ] Second scalar/generic target: CM5 primitive path under `5 ms`.
    - Requires CHAIN_APPROX_SIMPLE, tighter candidates, and no extra full-frame
      inversion pass.

28. [ ] Stretch target before broad acceleration: CM5 primitive path near `3 ms`.
    - If scalar cannot reach this, document exactly which substage is cycle
      bound and why.

29. [ ] Future acceleration target: CM5 primitive path near `1 ms`.
    - Only after scalar/generic path is proven.
    - Any neon/x86/rayon work must preserve the named algorithm and pass the
      scalar oracle tests.

## Current Debug Fixture

- Source video:
  `/home/sozo/Downloads/recording_7d7ca24f-cccd-439b-85d2-3f7bb69be009_1760371805089.mp4`
- Local raw-gray 200-frame fixture:
  `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- OpenCV-positive frames:
  `52, 70, 77, 79, 82, 84, 85, 86, 91, 95`
- Current stage reports:
  - `metrics/current/stage_compare/eidos_stage_breakdown_points_1280x800_200f.md`
  - `metrics/current/stage_compare/opencv_stage_breakdown_points_1280x800_200f.md`
- Current mask dumps:
  - `metrics/current/stage_compare/eidos_masks_1280x800_200f.raw`
  - `metrics/current/stage_compare/opencv_masks_1280x800_200f.raw`

## CM5 Device Instructions

- Device: `172.31.250.1`
- Login: `root:root`
- Architecture: `aarch64`
- Install/run root: `/var/lib/helios/eidos-opencv-neon/eidos`
- Keep binaries, inputs, and metrics under the data mount:
  `/var/lib/helios/eidos-opencv-neon/eidos`
- Existing raw-gray input:
  `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- Existing video input:
  `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f.mp4`
- Current metrics directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics`

Build current CM5 binaries locally with `cross` when the host linker cannot
link AArch64:

```sh
cross build -p eidos-benches --bin video_aruco_stage_breakdown --release --target aarch64-unknown-linux-gnu --features neon
```

Deploy without relying on SFTP:

```sh
sshpass -p root ssh -o StrictHostKeyChecking=no root@172.31.250.1 \
  'cat > /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_stage_breakdown_current && chmod +x /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_stage_breakdown_current' \
  < target/aarch64-unknown-linux-gnu/release/video_aruco_stage_breakdown
```

Run the current stage breakdown on predecoded raw gray frames:

```sh
sshpass -p root ssh -o StrictHostKeyChecking=no root@172.31.250.1 \
  '/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_stage_breakdown_current \
    --raw-gray /var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw \
    --width 1280 \
    --height 800 \
    --max-frames 200 \
    --out /var/lib/helios/eidos-opencv-neon/eidos/metrics/video_aruco_stage_breakdown_points_cm5_1280x800_200f.md'
```

Fetch or inspect reports:

```sh
sshpass -p root ssh -o StrictHostKeyChecking=no root@172.31.250.1 \
  'cat /var/lib/helios/eidos-opencv-neon/eidos/metrics/video_aruco_stage_breakdown_points_cm5_1280x800_200f.md'
```

## Stop Conditions

- Do not add benchmark-specialized fast paths.
- Do not change algorithms silently.
- Do not mark performance improved without local and, where relevant, CM5
  stage numbers.
- Do not treat pyramid detector experiments as success until detection quality
  is compared on the same frames.
- Do not start broad rayon work until scalar contour and quad extraction have
  been pushed hard and measured.
