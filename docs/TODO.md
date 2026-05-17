# TODO

## Current Focus

Improve the reusable Eidos CV primitives themselves. Do not tune the current detector as a special case, do not add noise cleanup stages, do not change detector behavior to hide primitive cost, and do not chase release-profile changes.

Use local x86 runs as the fast inner loop. The CM5 is the validation target and should be used after meaningful local movement, not after every tiny change.

## Constraints

- Do not include video decode time in CV pipeline metrics.
- Do not optimize or discuss marker decode cost for this pass.
- Do not add detector-specific fused shortcuts as the primary solution.
- Do not add extra cleanup/noise-reduction stages to make contour inputs easier.
- Do not silently replace algorithms. New algorithm families must be named modes with explicit configs.
- Do not focus on `opt-level` or profile policy right now.
- Keep memory/scratch visible, but current priority is reducing cycles in the existing generic algorithms.

## Measurement Tasks

1. [ ] Add per-frame CSV output to `video_detector_pipeline`.
   - Include frame index, stage timings, pipeline total, candidate count, detection count, CLAHE config, input source mode, and backend feature set.
   - Report p50, p90, p95, p99, min, max, and worst-frame index in the markdown summary.
   - Keep raw-frame read/copy outside the timed CV sections.

2. [ ] Add a reusable command/report for the real camera clip.
   - Source clip: `/home/sozo/Downloads/recording_7d7ca24f-cccd-439b-85d2-3f7bb69be009_1760371805089.mp4`.
   - Local mode: ffmpeg video input is acceptable because timers exclude decode.
   - CM5 mode: use predecoded raw gray input because CM5 ffmpeg lacks raw/image encoders.
   - Always test no-CLAHE and CLAHE variants separately.

3. [ ] Add x86-to-CM5 ratio reporting.
   - Compare matching local x86 and CM5 NEON stage rows.
   - Track ratio per stage, not just whole pipeline.
   - Use this to prioritize local work before CM5 validation.

4. [ ] Keep metric folders clean.
   - Current result files should live under `metrics/current/`.
   - Old one-off folders should not be used as active decision inputs unless explicitly referenced in this file.

## Adaptive Mean Threshold

Goal: improve the generic adaptive mean implementation for all radii without hard-specializing radius 3 as the first move.

1. [ ] Audit the current generic sliding-window path.
   - Identify where per-pixel border checks, variable counts, row-ring tags, luma abstraction calls, and divisions happen.
   - Write down the exact hot-loop cost before editing.

2. [ ] Split generic border and interior processing.
   - Interior path should use constant window width/height for any radius.
   - Border path handles clamped variable windows separately.
   - Preserve exact output semantics.

3. [ ] Reduce per-pixel arithmetic in the generic path.
   - Avoid computing a mean when a direct threshold comparison is enough.
   - Precompute constants that only depend on radius, width, or row.
   - Avoid repeated count calculations in the interior.

4. [ ] Tighten row and luma access.
   - Move native row lookup out of the inner loop.
   - Make hot kernels operate on plain slices wherever possible.
   - Ensure `R8`, `GREY`, and `NV12` native-luma paths avoid repeated abstraction cost.

5. [ ] Rebench adaptive mean locally.
   - Run fixture sweep at 1280x800, 720p, and 1080p.
   - Include radii beyond 3 so the improvement is proven generic.
   - Compare scalar and x86 where available.

6. [ ] Validate adaptive mean on CM5 after local improvement is real.
   - Cross-build NEON.
   - Run focused CM5 metrics only after local rows improve meaningfully.

## CLAHE

Goal: make CLAHE configuration unambiguous and improve the general algorithm. Exact 256-bin CLAHE remains exact; approximate/constant-time variants must be separate named modes.

1. [ ] Fix CLAHE config semantics.
   - Document that current `tile_width` and `tile_height` are pixel tile dimensions.
   - Add an explicit grid-style constructor/config helper so OpenCV-style `8x8` grid usage maps to pixel tile sizes.
   - Ensure reports show both pixel tile size and derived grid count.

2. [ ] Rebench exact CLAHE with sane tile configs.
   - Test OpenCV-style grid equivalent, `64x64`, `80x80`, `128x80`, and `160x100` on the real camera clip.
   - Record candidate-count side effects separately from CLAHE runtime.

3. [ ] Audit exact CLAHE internals.
   - Compare touched-bin bookkeeping against full 256-bin clear/scan for different tile sizes.
   - Measure histogram build, clip/redistribute, table build, and apply stages.
   - Choose per-tile strategy by measured cost, not by assumption.

4. [ ] Improve exact CLAHE table generation and application.
   - Reduce redundant table work.
   - Reuse retained buffers/tables where semantics allow.
   - Keep output identical for exact mode.

5. [ ] Evaluate `Clahe64` and other named bounded variants honestly.
   - Do not call them replacements for exact CLAHE.
   - Report quality delta and threshold/candidate impact on the real clip.
   - Keep only variants with a clear speed/quality role.

6. [ ] Decide whether CLAHE should have a Rayon backend.
   - Only after scalar/general improvements are done.
   - CLAHE tiles are independent, so Rayon is plausible.
   - Benchmark thread overhead and CM5 behavior before making it a default feature path.

## Suzuki-Abe Contours

Goal: improve the general contour implementation while preserving the claimed Suzuki-Abe behavior.

1. [ ] Audit scan-loop and border-follow costs.
   - Identify repeated bounds checks, neighbor checks, label/visited accesses, and allocation churn.
   - Compare camera-frame, sparse, dense, and high-component masks.

2. [ ] Split edge handling from interior scan where possible.
   - Keep the algorithm the same.
   - Reduce branch/bounds overhead in the common interior path.

3. [ ] Improve retained contour storage.
   - Reuse point buffers across frames where ownership permits.
   - Reserve from previous high-water marks without unbounded growth.
   - Avoid repeated small allocations during normal video workloads.

4. [ ] Review label/visited representation.
   - Use smaller state only when image dimensions and label requirements make it safe.
   - Do not change hierarchy semantics.
   - Keep scratch accounting explicit.

5. [ ] Rebench Suzuki-Abe locally.
   - Include external and CCOMP modes separately.
   - Include real-frame masks produced by adaptive threshold, not only synthetic fixtures.

6. [ ] Validate contour improvements on CM5.
   - Run focused CM5 contour and real-video pipeline rows only after local movement is real.

## Shared Kernel Work

1. [ ] Identify shared row/window kernels used by multiple primitives.
   - Adaptive thresholds.
   - Local normalization / local mean-stddev.
   - CLAHE tile scans.
   - Morphology window scans.
   - Median/local filters.

2. [ ] Consolidate reusable row access helpers.
   - Keep zero-copy native luma paths obvious.
   - Avoid introducing abstraction overhead into hot loops.

3. [ ] Add backend parity only after scalar shape is good.
   - Scalar first.
   - x86 locally.
   - NEON on CM5.
   - Rayon only when the algorithm naturally partitions and scalar/x86/NEON are already sane.

## Proof Requirements

Each completed optimization task needs:

- Correctness tests against existing oracle/property coverage.
- Local x86 metrics before and after.
- Scratch/retained memory report.
- CM5 validation for meaningful wins.
- A short note if an attempted strategy is rejected.

## CM5 Notes

- Target: `172.31.250.1`
- Login: `root:root`
- Install/test root: `/var/lib/helios`
- Current work root: `/var/lib/helios/eidos-opencv-neon`
- Cross-build NEON example:
  `cross build -p eidos-benches --bin video_detector_pipeline --release --target aarch64-unknown-linux-gnu --features neon`
- Deploy without `scp`:
  `sshpass -p root ssh root@172.31.250.1 'cat > /var/lib/helios/eidos-opencv-neon/eidos/bin/video_detector_pipeline' < target/aarch64-unknown-linux-gnu/release/video_detector_pipeline`
- Mark executable:
  `sshpass -p root ssh root@172.31.250.1 'chmod +x /var/lib/helios/eidos-opencv-neon/eidos/bin/video_detector_pipeline'`
- CM5 ffmpeg cannot currently pipe rawvideo/image output, so use predecoded raw gray files for video pipeline timing.
