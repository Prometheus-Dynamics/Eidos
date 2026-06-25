# Fastedge Sparse Pipeline Plan

Date: 2026-06-24

This note maps the relevant Dacha mocap detector ideas onto the current Eidos AprilTag16h5 fastedge detector. The goal is not to copy Dacha literally. Their problem is bright circular marker tracking on mostly black IR frames. Our problem is dim AprilTag recovery with reliable quads, corners, IDs, and low false positives. The useful transfer is the architecture: prove empty work cheaply, emit sparse runs only where needed, build connected components progressively, and carry enough component geometry forward so later stages do not reread the same evidence.

## Sources Reviewed

- Dacha repository: https://github.com/dennisss/dacha
- Dacha mocap overview: https://github.com/dennisss/dacha/blob/master/pkg/vision/mocap/index.md
- Dacha local study clone:
  - `/tmp/dacha-eidos-study/pkg/vision/src/connected_components/simd.rs`
  - `/tmp/dacha-eidos-study/pkg/vision/src/connected_components/rle.rs`
  - `/tmp/dacha-eidos-study/pkg/vision/src/connected_components/component.rs`
  - `/tmp/dacha-eidos-study/pkg/vision/mocap/camera/src/frame_processor.rs`
  - `/tmp/dacha-eidos-study/pkg/vision/mocap/camera/src/capture.rs`
  - `/tmp/dacha-eidos-study/pkg/vision/mocap/camera/src/inst.rs`
- Current Eidos detector/timing context:
  - `detector.md`
  - `target/current_detector_total_cm5.md`
  - `target/current_detector_deep_cm5.md`
  - `crates/aruco/src/live_detector_impl.rs`
  - `crates/aruco/src/roi_frontend_env.rs`
  - `crates/aruco/src/current_fused_hull_dp.rs`
  - `crates/aruco/src/current_boundary_extrema.rs`
  - `crates/mask/src/labeled_rowrun_range.rs`
  - `crates/mask/src/row_threshold_runs.rs`
  - `crates/mask/src/run_label.rs`
  - `crates/mask/src/components/run_online.rs`

## Dacha: What It Actually Does

### Problem shape

Dacha is tracking retroreflective mocap markers. That gives it a much friendlier signal model than ours:

- The foreground is bright.
- The background is mostly black.
- A single global threshold is usable.
- The target shape is a blob, not a coded quad.
- It can reject components with simple blob filters: min area, max area, edge touch, aspect ratio, and circular area error.
- It returns blob centers/radii from moments, not tag IDs or corners.

That means Dacha can collapse thresholding, connected components, component stats, and filtering into one tight primitive.

### Micro architecture

Dacha's connected component path is `RLEConnectedComponentsProcessor`.

The first important trick is a NEON empty-block gate:

- `SIMD_THRESHOLDING_CHUNK_SIZE = 16`
- `is_any_greater_than_threshold()` loads 16 bytes with `vld1q_u8`.
- It reduces the vector with `vmaxvq_u8`.
- If the max is not above threshold, the whole 16-byte chunk is skipped.
- Scalar per-pixel work only happens inside chunks that contain at least one candidate foreground pixel.

The second important trick is run-length connected components:

- It scans one row at a time.
- It builds consecutive foreground runs, not a full label image.
- While building each run it accumulates component evidence: bbox, area/mass, x moment, y moment.
- It merges current-row runs against previous-row runs using sorted run overlap. That is cheap because both run lists are naturally ordered.
- It keeps only current-row and previous-row run lists, plus disjoint-set component state.
- `process_lines()` can be called incrementally on a partial frame slice.
- `finish()` compacts root components and runs the final blob filters.

The important property is that Dacha does not create a large intermediate mask, then trace it, then rediscover geometry. It creates sparse run evidence and component stats directly.

### Macro architecture

Dacha's camera path is also important:

- It uses V4L2 DMA buffers.
- It subscribes to `V4L2_EVENT_FRAME_SYNC` so it knows when a buffer starts filling.
- It splits a frame into 8 chunks (`NUM_FRAME_CHUNKS = 8`).
- It assumes AR0234 frame transfer around `8600us`, computes a chunk time, then waits until each chunk should be available.
- For each chunk it calls `read_partial()` on the DMA buffer and immediately calls `frame_processor.process_lines()`.
- The final chunk is processed after the actual dequeue.
- It uses 4 frame buffers, 2 blob processing threads, and 1 MJPEG thread.
- It explicitly accounts for 64-byte cache line invalidation on BCM2712.

This does not make single-frame still processing magically faster. It reduces live latency by overlapping detector work with frame transfer. For Eidos/Styx, this matters after the detector has a band-streaming API.

## Why Dacha Can Hit Extremely Low CC Times

Dacha's connected components can be under tens of microseconds in favorable cases because most rows/chunks contain no foreground at all. Empty 16-byte chunks are rejected with one vector max and one branch. If almost everything is black, the algorithm spends almost no time building runs, merging labels, or scanning component roots.

That does not automatically apply to AprilTags because our mask evidence is not simply "pixel brighter than threshold." Shadows, reflections, tag interiors, borders, and dim backgrounds mean a global intensity test would drop real tags. The transferable part is the sparse-first design, not the literal threshold.

## Current Eidos Path

The current live detector pipeline in `live_detector_impl.rs` is roughly:

1. Source setup copies or wraps luma into the detector frame.
2. `run_initial_mask_counts_for_pipeline()` prepares mask/count/grid evidence.
3. `run_roi_frontend_from_counts()` builds coarse ROI boxes from the count/grid data.
4. `HalfOpenBoxPrepareCleaner` prepares/splits/pads trace ROIs.
5. `emit_fastedge_mask_cc_runs_from_cached_grids_for_mode_scoped()` emits/labeled fastedge CC runs from cached grids.
6. Optionally rebuilds trace ROIs from current components.
7. Materializes compact runs when downstream paths need them.
8. Builds candidate quads through some combination of:
   - compact run ROI trace,
   - current labeled fused hull/DP,
   - current boundary extrema.
9. Dedups quad candidates.
10. Builds primary and supplemental decode variants.
11. Decodes AprilTag16h5 IDs and runs final cleanup/postprocess.

The repeat-validated current-ish still path has generally been in the low-2ms to high-2ms p95 range after the cleanup/restructure work. Representative current proof data from the active notes:

| Stage | Representative p95 class |
| --- | ---: |
| `mask_prep` | about 0.30-0.39 ms |
| `emit_trace_cc_runs` | about 0.70-1.46 ms depending path/run |
| `roi_quads` | about 0.47-0.64 ms |
| `append_hull_dp_quads` | about 0.26-0.35 ms |
| `append_boundary_extrema_quads` | about 0.13-0.28 ms |
| `decode_post` | about 0.37-0.65 ms |
| total still detector p95 | about 1.7-2.7 ms in the strongest repeat-validated paths |

The old video-path docs are much worse because they include weak rescue behavior and a different pipeline shape. The still-image CM5 fast path is the relevant optimization target here.

## Current Failure Pattern

The current code already has many local optimizations: cached grids, active cells, band splits, current-run hull/DP, current boundary extrema, compact run materialization shortcuts, and many decode gates. The remaining issue is structural.

The expensive frames still produce many row runs and touched roots. Hard frames have repeatedly shown thousands to tens of thousands of row runs. After that happens, later stages pay for:

- active-cell to row-run emission,
- row labeling and root merging,
- post-join root relabel/bounds/geometry rebuild,
- hull/DP or boundary extrema over run geometry,
- quad dedup,
- variant construction and decode over too many candidates.

This is why small micro-optimizations have not moved p95 enough. The detector is still letting hard frames create too much downstream work before it proves which regions matter.

## Micro Gap: Dacha vs Eidos

### Dacha

- Vector gate first.
- Skip empty 16-byte chunks before scalar work.
- Build run and component stats in one pass.
- Keep only previous/current row runs.
- Finish with a small root component set.
- Filter simple blob shape.

### Eidos

- Builds richer grid/mask evidence, which is necessary for dim tags.
- Still emits large row-run/root arrays in hard frames.
- Still has several separate geometry consumers.
- Some paths rebuild or materialize run representations for later stages.
- Candidate generation and decode still see too much ambiguous geometry.

The gap is not "we need one more NEON threshold loop." The gap is that Dacha's vector decision prevents entire downstream structures from existing. Our vector/grid decisions often still feed a large row-run pipeline.

## Macro Gap: Dacha vs Eidos

### Dacha

- Processes camera DMA chunks while the frame is arriving.
- `process_lines()` allows incremental connected components.
- Frame transfer and blob processing overlap.
- The live system is designed around raw 8-bit luma and cache invalidation.

### Eidos

- Current benchmark path is whole-frame still processing.
- Live/realtime can run the detector, but the detector interface is not yet a true progressive band processor.
- Even if Styx camera ingestion were optimized, the detector would still need a chunk/band API to use early rows before full frame arrival.

This gives two separate work streams:

- Static p95: reduce real CPU work for one complete frame.
- Live latency: overlap part of the remaining CPU work with camera transfer.

The first is required for the current sub-5ms and sub-1ms goals. The second helps eventual end-to-end latency but cannot be used as a still-benchmark shortcut.

## Transfer Strategy

The right transfer is a sparse AprilTag evidence pipeline:

1. Replace bright-pixel gating with tag-evidence gating.
2. Emit sparse row runs only inside blocks/spans that could contain useful tag evidence.
3. Build component geometry online while labeling, instead of rebuilding geometry later.
4. Retire or publish components progressively once no later row can touch them.
5. Feed candidate quads from those online components directly into decode.
6. Keep enough debug output to prove coverage, false positives, and timing on all 78 stills.

### Evidence gate for AprilTags

The gate cannot be `max > threshold`. It needs to answer a different question: can this block plausibly contain a tag border/data transition?

Candidate block features:

- local min/max/range,
- dark-pixel count below local background minus threshold,
- bright-pixel count above local background plus threshold,
- mixed dark/bright count,
- small local variance or absolute-difference sum,
- edge-pair evidence across horizontal/vertical lanes,
- optional row/column transition counts.

This can still be SIMD-friendly. For example, 16 or 32 pixels can produce min/max/range with NEON reductions. A block with too little range and no mixed evidence can be skipped before run emission. A block with strong mixed evidence becomes active. Active blocks get a halo so corners and borders are not clipped.

### Sparse active block map

Build an active block map at a fixed cell size, likely 16x8, 16x16, or 32x8. The exact shape should be chosen by measured reject rate and tag coverage.

Outputs:

- active block bitset,
- active row spans,
- optional per-block range/count statistics,
- coverage/noise diagnostics against the golden solid tag mask and current verified detections.

The block map is the Dacha-style "skip all later work" lever. If it does not reject most easy background/noise work, it will not solve p95.

### Sparse run emitter

The row-run emitter should consume active spans, not the full frame. It should avoid looking at every cell/pixel once the block gate says that row span is cold.

Target representation:

- `x0`, `x1`, `y`, and compact label/root fields should fit in 16/32-bit storage for 1280x800.
- Avoid `usize` row-run records in the hot structure where possible.
- Maintain row offsets only for active rows/spans.
- Keep a debug mode that can emit the equivalent full mask for visual review, but do not make full mask materialization part of the hot path.

### Online connected components

Build a primitive closer to Dacha's RLE CCL, but with AprilTag-specific geometry fields:

- current-row runs,
- previous-row runs,
- disjoint-set parent,
- bbox,
- area/pixel count,
- row span count,
- rough edge/extrema accumulators,
- optional dark/bright evidence totals,
- root touch list for active roots only.

The online CC primitive should publish candidate components or component snapshots without needing a second full run-list pass. If a component can no longer be touched by future rows, it can be finalized. In still-image mode this reduces peak work; in live mode it enables chunk processing.

### Candidate geometry from online components

Do not first build components and then run a broad trace unless absolutely necessary. Use online component geometry to create candidate quads:

- bbox and aspect/area gates,
- component extent/extrema,
- coarse hull-like points collected during run emission,
- optional local boundary refine only for promising candidates,
- decode pregate before expensive variant generation.

The current `current_fused_hull_dp` and `current_boundary_extrema` paths are evidence that this direction works. The next step is to make component geometry a first-class output of the sparse CC primitive instead of a later consumer of full current runs.

## Proposed Experiment Plan

### Phase 1: Sparse gate profiler

Build a diagnostic gate that does not change detector output yet.

For every one of the 78 stills, report:

- active block percentage,
- active span count,
- projected row-run search area,
- golden solid-mask coverage,
- verified detection bbox/corner coverage,
- noise area relative to golden mask,
- worst missed non-boundary detections.

Artifacts:

- original | golden solid mask | active block map | active block halo map,
- per-image CSV,
- aggregate p50/p90/p95/max active work counts.

Pass condition:

- No accepted non-boundary detection is gated out.
- Active work is substantially below full-frame on hard images.
- Gate runtime on CM5 is below roughly 0.10-0.20 ms p95.

### Phase 2: NEON evidence gate implementation

Implement the gate as a tight aarch64 path, with scalar fallback only for non-target platforms.

Priority operations:

- vector min/max/range per row chunk,
- packed block accumulators,
- branchless active flag generation where possible,
- row-span packing from active flags.

Do not optimize for x86 first. The target proof is CM5.

Pass condition:

- CM5 timings only.
- Active-map quality matches Phase 1.
- Gate is fast enough that it can replace part of current `mask_prep`, not add on top of it.

### Phase 3: Sparse run emitter

Emit tag-evidence row runs only from active row spans.

Compare against current row-run output:

- run count reduction,
- root count reduction,
- bbox/component coverage,
- missing detections,
- false positives introduced,
- `emit_trace_cc_runs` p95.

Pass condition:

- `emit_trace_cc_runs` class moves from roughly 0.7-1.4 ms p95 toward roughly 0.3-0.5 ms p95.
- No non-boundary required detections are lost.

### Phase 4: Online RLE-style CC primitive

Build a compact component primitive inspired by Dacha:

- current/previous row runs only,
- sorted overlap merge,
- online root/component stats,
- active root list,
- optional component retirement.

This should live in `crates/mask/src/components/` or a new focused module, not as another bench-only helper.

Pass condition:

- Same candidate coverage as current required detector set.
- Less full-run memory traffic.
- Fewer post-label/relabel geometry walks.

### Phase 5: Geometry fusion

Feed online component geometry directly to AprilTag candidate generation:

- bbox gates,
- extrema/hull-like quad proposals,
- selective local boundary refine only for candidates that pass cheap shape/evidence gates.

This is the phase that should reduce both `emit_trace_cc_runs` and `roi_quads`. The target is not to remove all geometry refinement. The target is to stop tracing/rebuilding broad masks and only refine plausible tag candidates.

Pass condition:

- Candidate count drops or stays bounded.
- Corners do not regress on the focused bad-corner set.
- False positives do not increase.
- Total still p95 gets under 2ms first, then under 1.5ms.

### Phase 6: Band-streaming API

Once the sparse gate and online CC are real, expose a detector API similar in spirit to Dacha:

- `reset_frame(width, height)`
- `process_lines(y_start, rows)`
- `finish_frame()`

This is not a replacement for still benchmarks. It is the live latency path. It lets Styx begin mask/CC work while the camera is still delivering later rows.

Pass condition:

- Still-image output parity with full-frame API.
- Live path can process chunks/bands without needing complete frame materialization for early stages.

## Code Targets

Likely places to work:

- `crates/mask/src/row_threshold_runs.rs`: current dual-grid/range/count run builders and active-cell logic.
- `crates/mask/src/labeled_rowrun_range.rs`: current labeled row-run emit/publish/join paths.
- `crates/mask/src/components/run_online.rs`: existing online component direction to either extend or replace with a leaner primitive.
- `crates/mask/src/components/`: best home for a reusable sparse RLE CC primitive.
- `crates/aruco/src/mask_prep.rs`: current AprilTag mask/count prep integration point.
- `crates/aruco/src/roi_frontend_env.rs`: scratch and ROI frontend state that should shrink if sparse gate becomes first-class.
- `crates/aruco/src/live_detector_impl.rs`: stage wiring and timing.
- `crates/aruco/src/current_fused_hull_dp.rs`: current evidence for geometry-from-current-runs.
- `crates/aruco/src/current_boundary_extrema.rs`: current evidence for boundary/extrema-from-current-runs.

## Measurement Rules

All detector speed conclusions must be CM5-only unless explicitly labeled as local development smoke.

Required proof for each candidate:

- Built fresh from current repo state.
- Saved binary hash and git/worktree hash.
- Ran through `scripts/cm5-fastedge-run.sh` or the current equivalent one-pass script.
- Uses no more than 2 Rayon threads for accepted detector claims.
- Reports avg, p50, p90, p95, p99, max for each stage and total.
- Reports detection quality as a set, not raw count only.
- Separates boundary-clipped tags from required non-boundary detections.
- Emits visual sheets for any quality-affecting change:
  - original,
  - gate/mask,
  - component/ROI boxes,
  - final detections.

## Risks

- Dacha's bright-blob assumption does not hold for dim AprilTags. A naive global threshold will lose real tags.
- Too-aggressive sparse gating can clip tag corners and create decode/corner regressions.
- Tag data bits can produce multiple components or noisy interiors; gates should target border/transition evidence, not only filled solid regions.
- Shadows can lower contrast locally, so block thresholds must be local/range-based and tested against the known shadow failures.
- Full mask visual quality can be misleading if the hot path does not actually consume a full mask.
- Unsafe NEON code can be faster, but this repo has many safe Rust paths and some crates may deny unsafe. If unsafe is needed, isolate it in a small audited target-specific module.
- Camera overlap will reduce live latency, not still-image CPU p95. Do not count streaming overlap as detector compute speedup.

## Concrete Next Steps

1. Add a CM5 sparse-gate profiler command that reads the 78-image suite and emits active block maps plus coverage/noise CSVs.
2. Implement two initial gates:
   - `range_minmax_16x16`: NEON min/max/range gate with halo.
   - `mixed_dark_bright_16x8`: local background plus dark/bright count gate.
3. Compare both gates against golden solid masks and verified detections, not raw detection count.
4. If one gate preserves required coverage, wire it into a sparse run emitter behind a named detector config, not an env-only branch.
5. Build a compact online CC prototype that produces component bboxes and minimal geometry directly from sparse runs.
6. Only after Phase 3 or 4 shows real run/root reduction, wire it into the main detector and retime the full pipeline.

## Expected Payoff

The likely win is not shaving 0.05ms from one scalar loop. The likely win is preventing thousands of row runs and roots from existing on hard frames. If the sparse gate can reject most cold blocks while preserving all required tags, then the expensive stages should drop together:

- `mask_prep` should partially collapse into the sparse gate.
- `emit_trace_cc_runs` should fall because it emits and labels fewer runs.
- `roi_quads` should fall because component candidates are fewer and cleaner.
- `decode_post` should fall because fewer weak candidates need variants.

That is the Dacha lesson that maps to us: make the cheap early representation strong enough that the expensive later representation is small.
