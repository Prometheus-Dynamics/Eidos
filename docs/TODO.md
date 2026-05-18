# TODO

## Current Focus

Drive the reusable ArUco/AprilTag primitive path faster without detector-only
shortcuts, data caps, frame-specific skips, or hidden algorithm changes.

Current measured CM5 path on `recording_7d7ca24f`, 200 predecoded
`1280x800` gray frames, scalar stage scheduling with NEON-enabled kernels:

| Stage | CM5 Avg | Local x86 Avg | Current concern |
| --- | ---: | ---: | --- |
| adaptive mean threshold | 1.03 ms | 274.50 us | Full-frame threshold and full mask write |
| run-length CCL no-label | 1.13 ms | 400.14 us | Main remaining full-frame scan |
| ROI Suzuki quad candidates | 550.30 us | 211.59 us | Secondary hot stage; rescans survivor ROIs |
| ROI decode | 11.42 us | 3.90 us | Not currently a bottleneck |
| ROI candidate + decode total | 562.29 us | 215.64 us | Worth reducing after CCL and mask |

Current CCL scratch:

| Target | Scratch |
| --- | ---: |
| current run-length CCL retained scratch | ~204 KiB avg |
| current run-length CCL retained scratch max | ~231 KiB |

Rules:

- Do not add or directly use rayon for this pass. It is fine to make data
  structures and stage APIs easier to split later.
- Do not discard detections or cap ROIs as a speed trick.
- Do not fuse the detector pipeline yet.
- Do not add detector-private CV operations; reusable primitives belong in the
  appropriate CV crate.
- Every completed task must produce a report under `metrics/current/`.
- Every algorithmic change must name the algorithm or mode explicitly.

## Mask Prep Tasks

- [x] Audit the current radius-3 adaptive mean NEON and x86 row kernels for
      wasted scalar work, especially edge handling, column-sum updates, and
      threshold comparison/writeback.
- [x] Add a report that separates adaptive mean threshold time into column-sum
      update, row threshold/write, and edge-row handling on x86 and CM5.
- [x] Add x86 AVX2 stride-1 column update kernels for radius-3 adaptive mean.
      Reported x86 column update moved from ~80.70 us to ~59.26 us, and total
      instrumented mask prep moved from ~348.18 us to ~327.08 us.
- [x] Test shifted-load NEON threshold row reduction and reject it. It
      regressed CM5 mask prep from ~1.14 ms to ~1.21 ms, so the change was
      removed.
- [x] Prototype a scalar/SIMD-friendly exact band API for adaptive thresholding:
      each band receives halo rows, writes only owned rows, and produces the
      same mask as the full-frame path. Do not wire this to rayon yet.
- [x] Compare exact banded adaptive mean output byte-for-byte against the
      current full-frame mask over the 200-frame fixture.
- [x] Benchmark exact banded adaptive mean in a single-thread loop to measure
      API overhead before any future scheduler is considered.
      Reports:
      `metrics/current/mask_prep_x86_bands1_dump_1280x800_200f.md` and
      `metrics/current/mask_prep_x86_bands4_dump_1280x800_200f.md`.
      Exact-output proof:
      `metrics/current/mask_prep_banded_output_compare_1280x800_200f.md`.
      The emitted 200-frame masks matched byte-for-byte. Four sequential bands
      measured ~338.96 us avg versus ~330.66 us avg for the full-frame path,
      so the split API is correct but currently costs ~8.30 us on x86 because
      each band reinitializes its column halo.
- [x] Research and prototype a reusable high-pass/box-local segmentation mode
      for marker-style masks, with explicit naming and output comparison
      against current adaptive mean. This must live in `eidos-mask`, not in a
      detector.
      Added `BoxLocalHighPassThreshold(radius, dark_contrast)`, which names the
      current marker-mask rule directly: foreground means the pixel is darker
      than its local box mean by more than `dark_contrast`. It currently
      delegates to the optimized radius-3 adaptive-mean backend, so it changes
      API semantics without changing output. Report:
      `metrics/current/box_local_high_pass_compare_x86_1280x800_200f.md`.
- [x] Keep adaptive threshold scratch under 100 KiB where possible; document any
      mode that needs more.
      Radius-3 native/NV12/YUYV adaptive mean and box-local high-pass use one
      retained `u16` column-sum buffer, about 2.5 KiB at 1280px width. The
      exact band prototype also stays under this target per worker because each
      band owns the same width-sized column buffer.

## CCL Tasks

- [x] Add deeper CCL instrumentation for row scan, run emission, overlap
      resolution, component stat updates, filter application, and final
      compaction.
      Added run-length no-label diagnostics for row-run search, run emission,
      overlap scan, provisional component stat updates, filter checks, and
      final compaction. Report:
      `metrics/current/ccl_run_length_diagnostics_x86_1280x800_200f.md`.
      Note: this report uses metrics-feature per-run timers, so it is a
      diagnostic split rather than a production timing baseline.
- [x] Design a correct band-compatible CCL data model without using rayon:
      per-band components, first/last row run spans, local ids, and a boundary
      merge table.
      Added `CclBandPlan`, `CclBandRange`, `CclBandComponent`,
      `CclBandBoundaryRun`, and `CclBoundaryMerge`, plus tests for contiguous
      band ranges and four/eight-connectivity boundary overlap semantics.
      Report: `metrics/current/ccl_band_data_model_report.md`.
- [x] Implement a single-thread exact banded CCL prototype that processes bands
      sequentially, merges boundaries, and matches the current full-frame CCL
      component stats for accepted candidates.
- [x] Avoid full label images in the banded CCL prototype. Boundary merging
      should use row runs and compact component ids.
      Added an exact sequential banded run-length CCL prototype with deferred
      post-merge filtering. It uses compact local labels plus first/last row
      boundary runs and does not allocate a full label image. Report:
      `metrics/current/ccl_banded_exact_prototype_report.md`.
- [ ] Measure single-thread banded CCL overhead versus the current full-frame
      run-length CCL on CM5.
      x86 fixture result: current run-length CCL averages 3.49 ms, exact 4-band
      prototype averages 3.40 ms, with matching accepted component counts.
      Scratch regressed from 205 KiB average retained workspace to 339 KiB, so
      memory reuse is the next blocker before treating this as deploy-ready.
- [x] Sweep exact banded CCL band counts on the x86 real-frame fixture.
      4 bands is the current best local speed point: 3.40 ms average CCL and
      4.01 ms average ROI pipeline total. Report:
      `metrics/current/ccl_banded_band_sweep_x86_1280x800_200f.md`.
- [ ] Reduce CCL scratch further by sizing run/component buffers from observed
      fixture maxima and reusing retained storage without over-reserving.
- [ ] Investigate a denser run scanner that emits fewer branches for long
      background spans and dense foreground spans.
- [ ] Add x86 and NEON row-run scan helpers only if they preserve the same CCL
      semantics and improve real fixture timings.
- [ ] Produce a report explaining whether CCL can realistically hit ~1 ms on
      CM5 without directly using rayon.

## ROI Quad Tasks

- [ ] Add ROI quad stage diagnostics separating ROI contour tracing, contour
      approximation, quad filtering, and output assembly.
- [ ] Reuse CCL survivor component stats for cheap rejection before running
      Suzuki on an ROI. This must not cap ROI count or drop valid candidates.
- [ ] Prototype run-boundary export from CCL survivors so ROI quad extraction can
      avoid rescanning the whole ROI mask where possible.
- [ ] Add a reusable component-boundary-to-quad candidate mode in the appropriate
      contour/geometry crate, explicitly named and tested against Suzuki output.
- [ ] Add a cheap bbox/edge-line quad proposal path that falls back to Suzuki
      when confidence is low. Report detection differences and speed deltas.
- [ ] Verify the ROI quad changes on the 0:16-0:26 video window where Eidos had
      flicker versus OpenCV.
- [ ] Keep ROI quad scratch near zero; document any retained buffers and their
      max capacity.

## Validation And Reporting Tasks

- [ ] For every mask/CCL/ROI change, run the 200-frame x86 report first, then
      CM5 only after the local result is proven.
- [ ] Report stage timings as mask, CCL, ROI quads, decode, and estimated total.
- [ ] Report output integrity: mask byte diff, accepted component counts,
      candidate quads, detections, and any frame-level detection differences.
- [ ] Keep generated reports in `metrics/current/` and use names that include
      the operation, backend, resolution, and frame count.
- [ ] Do not compare future split-friendly prototypes as wins unless output
      correctness has been verified against the current path.

## CM5 Device Instructions

Device:

```text
host: 172.31.250.1
login: root:root
repo/runtime root: /var/lib/helios/eidos-opencv-neon/eidos
input raw gray: /var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw
metrics dir: /var/lib/helios/eidos-opencv-neon/eidos/metrics
```

Build:

```sh
cross build -p eidos-benches --bin video_aruco_component_prefilter \
  --release --target aarch64-unknown-linux-gnu --features neon
```

Deploy:

```sh
sshpass -p root ssh -o StrictHostKeyChecking=no root@172.31.250.1 \
  'cat > /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter && chmod +x /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter' \
  < target/aarch64-unknown-linux-gnu/release/video_aruco_component_prefilter
```

Run:

```sh
sshpass -p root ssh -o StrictHostKeyChecking=no root@172.31.250.1 \
  '/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter \
    --raw-gray /var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw \
    --width 1280 --height 800 --max-frames 200 \
    --roi-ccl run-length \
    --min-width 20 --min-height 20 --min-area 300 \
    --min-extent-percent 15 --max-extent-percent 90 --max-aspect-x100 300 \
    --roi-pad 2 --roi-pad-max 2 \
    --out /var/lib/helios/eidos-opencv-neon/eidos/metrics/<report>.md \
    --csv /var/lib/helios/eidos-opencv-neon/eidos/metrics/<report>.csv'
```
