# Eidos Image Operations — Competitive Parity Work Board

> **Scalar parity first. Complete operation and format coverage second.
> Backend proof third.**

**Target:** one format-native public facade per operation family; scalar
performance at least as fast as optimized, single-threaded OpenCV 5 in every
applicable operation/format cell; verified portable-SIMD, x86, NEON, Rayon, and
combined routes; broader native format coverage than OpenCV and image-rs.

**Status:** 2026-09-26 · **Active gate:** backend feature completeness
(section 1a) · **Goal complete:** no

This is the single authoritative control page for the image-operations goal.
The detector roadmap is a separate workstream. Checked
manifests, tests, and checksum-verified benchmark artifacts are evidence; chat
summaries and ad hoc notes are not.

## 1a. Backend feature-completeness program (2026-09-26)

The owner set this as the active priority on 2026-09-26. Backend coverage
comes first: every public pixel operation, in every mode, radius and format,
gets a route in each opt-in vector feature (`x86`, `neon`, `simd`) and uses
`rayon` wherever the work splits. The default build stays portable scalar;
SIMD is always opt-in. Per-cell OpenCV tuning resumes after coverage.

**Measured starting point.** `support_matrix --metrics-dir` at 320x240 under
`x86,simd,rayon` runs 182 operations:

| State | Operations |
| --- | ---: |
| Vector route on every format cell | 22 |
| Vector route on some cells | 14 |
| Reports scalar only | 40 |
| Reports no backend telemetry | 106 |

**Source inventory:** only ~55 of ~170 public operations have any vector
path, and most of those cover one mode: radius 1 only, one format, or one
exact kernel. Every kernel is hand-written once per backend (`x86_impl/`,
`neon_impl/`, `row_kernels/simd.rs`). The `simd` feature is the `wide`
crate, not `std::simd`, and is compiled out whenever `x86` or `neon` is on.
Some routes report the wrong backend:
- `BoxBlur` reports AVX2 while its vertical pass is scalar.
- `FrameDifference::apply_roi` reports a vector backend over a scalar loop.
- The raw mask candidates report `Native` for every kind.

**Phase 0 result (2026-09-26).** Every pixel operation in the support
harness now reports the backend that actually ran; the rare exceptions are
the non-pixel crates (aruco, detectors, calibration, temporal), which the
policy marks inapplicable. The generated ledger
[`backend-coverage.csv`](backend-coverage.csv) and its
[summary](backend-coverage.md) are the Phase 2 to-do list. Regenerate them
with `scripts/backend-coverage.py run` (NEON runs on the Cortex-A76 through
`scripts/aarch64-remote-runner.sh`).

Every crate labels by one rule, `eidos_frame::backend_tally`: an operation
reports the backend that wrote the majority of its output pixels, so
vectorized intermediate passes (column sums, histograms) do not count. Under
that rule:

| Axis | Covered | Missing | Coverage |
| --- | ---: | ---: | ---: |
| x86 | 517 | 1,030 | 33% |
| NEON (measured on the Cortex-A76) | 527 | 1,020 | 34% |
| Rayon (1080p) | 502 | 1,045 | 32% |
| portable-SIMD (`wide`) | 162 | 1,385 | 10% |

The 70 cells per vector axis that moved from covered to missing are mask
local-statistics thresholds whose column sums are vectorized but whose
output compare is scalar.

**Phase 2, first wave (2026-09-27).** The vector layer gained an integer
tower (u8/i16/i32), packed-channel split/merge, masks/select and lane
reversal. Ported families: color (channel order, YCbCr, Bayer, luma,
threshold-color, stats, premultiply), mask thresholds, filter windows/edges/
suppression, and motion luma-pair/hysteresis. Output stays byte-identical,
and a route is used only where it measured faster.

| Axis | Covered | Missing | Coverage |
| --- | ---: | ---: | ---: |
| x86 | 841 | 660 | 56% |
| NEON (measured on the Cortex-A76) | 851 | 650 | 57% |
| portable-SIMD (`wide`) | 495 | 970 | 34% |
| Rayon | 526 | 1,001 | 34% |

Blocked on layer primitives the agents reported:
- f32 lanes: background models, Sauvola/Niblack, bilateral and guided
  filters, normalizers.
- 16-bit load/store: box and DoG vertical passes.
- byte table lookup: LUT adjustments, alpha unpremultiply.
- two-channel split: YUYV.
- unsigned 16-bit multiply-high: exact small divides.
- transpose: rotate 90/270.

**Phases.**
0. *Coverage you can trust.*
   - Every pixel operation reports its selected backend.
   - Every operation/mode/format declares each backend as required or
     inapplicable (with a reason) in the route-contract registry.
   - A test gate checks observed routes against the declarations for each
     profile, including NEON on the aarch64 board, and wrong labels are
     fixed.
   - Non-pixel code (pose math, smoothing, point-list contour analysis) is
     declared inapplicable.
1. *Write each kernel once.*
   - A thin internal vector layer in `eidos-frame`, implemented for
     SSE2/AVX2 (`x86`, runtime-dispatched), NEON (`neon`) and `wide`
     (`simd`).
   - Kernels are generic over that layer, with one harness proving every
     backend byte-identical to scalar.
   - Existing hand-tuned kernels stay where they win and fold in once a
     generic one matches them.
2. *Fill the gaps family by family.*
   - Extend existing vector kernels to all modes first (radii, formats,
     borders).
   - Then cover the scalar-only families: color and luma conversions,
     blur and filters, morphology and thresholds, geometry, motion and
     draw, and component and distance scans.
   - A route is done only when it is byte-identical to scalar and never
     slower than scalar.

## 1b. ArUco staged pipeline stages (2026-10-03)

The staged ArUco path (`ArucoMaskPrep` and `CandidateQuadFinder` on a
half-size plane, rescaled quads, then decode on the full frame) gained
public, caller-scratch stages and a safer default. Each stage reads a
one-byte luma `FrameLease` (R8, GREY, NV12 luma) in place, tight or strided,
and makes no heap allocation per call once its output has grown.

- **Decode default (changed).** `QuadDetectionDecoder::new` and
  `ArucoDetectorConfig::default` use `QuadDecodePolicy::ADAPTIVE`: 3x3-mean
  cells thresholded per quad with Otsu over the whole grid (border
  included), then marker validation. The old default stays available as
  `QuadDecodePolicy::POINT_128` (`new_with_policy`, or the new
  `ArucoDetectorConfig::decode` field); `new_with_config` is unchanged and
  adds validation only through `with_validation`. `Mean3x3Otsu` was fixed:
  it split the payload alone and read the Otsu level as bright.
  `Mean3x3BestHamming` without validation is documented as unsafe for small
  dictionaries.
- **`MarkerValidator`** (also built into the decoder): OpenCV-equivalent
  gates (convexity, perimeter rate, corner spacing, frame margin,
  error-correction rate, border error rate) plus a class-mean contrast and a
  payload check at the grid's own midpoint. Rejections carry a
  `MarkerRejectReason`.
- **`CornerRefiner`**: two-pass edge-fit sub-pixel corners into
  `RefinedCorners` (f32, parallel to the detections);
  `TagPoseEstimator::apply_refined_into` takes them.
- **`rayon` is optional in `eidos-aruco`**; without the feature it is not
  linked, and fork-join sites run serially.

Evidence: `aruco_replay_staged` on two 20-frame replay sets of markers
composited over real OV9782 backgrounds (4x4_50, 36h11) keeps 55/60 and
58/60 with 0 false positives (`Mean3x3BestHamming` alone: 68 on 4x4_50);
refined corners are 0.55 px median from truth on 36h11 and 0.20 px from
OpenCV `cornerSubPix`. Open: Cortex-A76 timing of decode, validation and
refinement (host: about 0.03-0.04 ms decode, 0.01 ms separate validation,
0.09-0.15 ms refinement for three markers).

## 1c. ArUco stage seam: foreground runs (2026-10-04)

The ArUco stages can hand the foreground from threshold to quads as runs
instead of a byte mask, and every stage call is allocation-free once warm.

- **Seam type.** `eidos_mask::CompactRunImage` (re-exported from
  `eidos-aruco` and `eidos-detectors`): per-row `RowRun { start_x, end_x }`
  with row offsets, reused across frames.
- **Threshold to runs.** `ArucoMaskPrep::apply_runs_into` thresholds
  straight into runs; no mask is written. x86 gained an AVX2 run row
  (16 pixels per step, runs cut from 64-pixel bit words); the portable
  `simd` route thresholds each row with the mask route's window kernel into
  a one-row buffer. Tests prove the runs equal the mask's runs for widths
  1-97, strided sources, NV12/YUYV, radii 1-7, both polarities, and on
  x86, `simd` and NEON (qemu).
- **Runs to quads.** `CandidateQuadFinder::apply_runs_into` joins runs into
  8-connected components by union-find, drops components whose bounding box
  is under `min_width`/`min_height` before tracing, paints the survivors
  into a one-bit plane and replays the byte-mask route's Suzuki-Abe scan on
  them. The quads are identical, in order, to `CandidateQuadFinder::apply`
  on the same mask (random masks, synthetic marker scenes, and 40 real
  640x400 camera frames). That route emits some hole borders as contours
  (it marks a border pixel whenever its right neighbour is background), and
  the run path reproduces that exactly.
- **Byte-mask route, same outputs, faster.** External-only Suzuki-Abe
  tracing no longer restarts the frame with 16-bit labels after 126
  borders; labels only need to mean "visited" there. That alone took the
  candidate-quad stage on 640x400 camera frames from 0.48 to 0.23 ms on the
  host.
- **Fixes found on the way.** The NEON adaptive-mean run rows read every
  other pixel set (`0x0f0f...` nibbles) as a full span and dropped the gaps;
  the x86 and NEON radius-5 run rows disagreed with the mask route, so runs
  now take the mask route's window rows wherever the mask does; the contour
  mask copy treated a `0x01` byte after a `0x00` byte as background.
- **Host numbers** (Ryzen, `simd,x86`, one pinned core, 20 + 20 camera
  frames at 640x400, p50): mask prep 0.065 ms, runs prep 0.086 ms;
  candidate quads 0.48 ms before, 0.22-0.23 ms on the mask route now,
  0.19-0.21 ms on the run route.
- **Allocations.** `tests/aruco_stage_allocations.rs` in `eidos-detectors`
  counts zero heap allocations per call at 1280x800 and 640x400 for mask
  prep, quads (mask and runs) and `ArucoDetector::apply_into`.
- **Pending.** Cortex-A76 timing of `aruco_quad_stage` (cross-built with
  `neon,simd`).

## 1. Remaining work at a glance

### Scope headline

| Scope | Authoritative current count |
| --- | ---: |
| Public operation identities | 191 |
| Benchmark-eligible identities | 179 |
| Provisionally excluded identities | 12 |
| Eligible identities represented | 79 / 179 (44.1%) |
| Eligible identities still missing | 100 |
| Represented identities at all-cell scalar parity | 15 / 63 (23.8%) |
| Represented identities with exact cells at exact scalar parity | 10 / 37 (27.0%) |
| Current represented matrix | 127 variants / 1,458 cells / 20 categories (the 2026-07-27 seal covered 111 / 1,390 / 14) |
| Sealed-evidence exact scope | 76 variants / 522 cells |
| Post-seal filtered exact progress | +12 complete variants / +61 winning cells; box 3x3 and 5x5 are each 8/8, sharpen is 4/4, Gaussian 3x3 and 5x5 are each 8/8, Median 5x5 is 8/8, Speckle radius-1 is 8/8, hysteresis is 8/8, frame difference is 8/8, exact-half Area/Linear are 2/8 and 3/8 at the default target, nearest-half and nearest-quarter are each 8/8, and retained mask-combine pass 1 is 0/16 |
| Required backend profiles | 16: 8 desktop + 8 aarch64 board |

The 76-variant/522-cell exact scope is derived from the sealed benchmark
evidence. The retained sharpen bracket makes the current runner's declared
scope 78 variants/526 cells and adds four winning cells. The retained box 3x3
result replaces eight losses in the accepted seal with eight wins. The retained
box 5x5 row-pair route replaces its four accepted-seal losses with wins and
completes the public box-blur identity's exact variants. The retained hysteresis
row-pair route closes four cells, and its fixed-ternary bitplane leaf closes the
remaining four. The authenticated default-target exact-half seal adds one net
Area/Linear win and closes the four remaining nearest-half losses. The
authenticated Gaussian 5x5 current-state seal replaces its sole fresh-seal
exact loss with a win, and the retained Gaussian 3x3 row-pair seal replaces all
eight of its fresh-seal losses with wins. Retained tight-plane and fixed-stride
YUYV frame-difference routes replace seven fresh-seal losses and complete that
exact variant. The retained Median 5x5 adjacent-row route replaces all eight
fresh-seal losses and completes that exact variant. The retained Speckle
adjacent-row route replaces six fresh-seal losses and completes its exact
variant. The retained center-crop span route replaces four more exact losses
while leaving BGRA open. The retained nearest-quarter packed-4 leaf replaces
its two remaining losses and completes that exact variant. The literal
seal-cell-replacement projection is therefore 232/526
exact wins and 28
complete variants. Area-half and Linear-half remain open because six and five
of their eight exact cells are still below parity. Mask-combine pass 1 improves
all 16 cells against the fresh-seal binary but crosses none, so it does not
change the projected win or completion counts. Those results are not spliced
into the whole-matrix totals below. The exact scope is not yet locked by a
repository-generated semantic manifest, and the final whole-project seal must
reconcile the projection.

### Completion gates

| Gate | Verified now | Exact work remaining |
| --- | ---: | --- |
| **G0 — evidence hygiene** | Fresh current-source scalar seal and paired source snapshot are checksum-archived | Preserve the compatibility key and paired evidence for every later seal |
| **G1 — represented scalar parity** | 400 / 1,390 cells at `>=1.00x` (28.8%); 25 / 111 variants and 15 / 63 public identities complete | Close 990 cells across 86 variants and 48 represented identities |
| **G1a — exact scalar priority** | 167 / 522 cells at `>=1.00x` (32.0%); 16 / 76 variants and 10 / 37 identities with exact cells complete | Close 355 cells across 60 variants and 27 identities with exact cells |
| **G2 — drift-proof matrix model** | Existing one-frame manifest covers the represented matrix | Add exact-scope lock and typed operands, results, fixtures, aliases, and generated cells |
| **G3 — complete catalog coverage** | 63 / 179 eligible identities represented | Add 116 identities; decide all 12 provisional exclusions; add required OpenCV modules |
| **G4 — complete scalar parity** | Not measurable until G3 fixes the final cell set | Seal every applicable expanded-matrix cell at `>=1.00x` |
| **G5 — backend proof** | Cortex-A76 uses the full current manifest; no whole profile is sealed | Migrate desktop driver; seal 8 desktop + 8 Cortex-A76 profiles |
| **G6 — comparison and release report** | Not started | Run image-rs overlap and publish the reproducible Myra/aarch64-board package |

Do not add unlike backlog counts:

- The 355 exact losses are contained inside the 990 represented losses.
- The 60 exact-open variants are contained inside the 86 all-cell-open variants.
- The 27 exact-open public identities are contained inside the 48 all-cell-open
  represented identities.
- The 116 missing identities are not in the 1,390-cell denominator. The final
  matrix will be larger; approximately 2,228 cells is only a planning estimate.
- The 400/1,390 result is the accepted fresh whole-matrix seal, not a splice of
  older filtered brackets.

## 2. Ordered critical path

| Order | Gate | Exit condition |
| ---: | --- | --- |
| 1 | **G0 — normalize evidence** | Every retained result cited by the board has a checksum-verified durable bundle; current-source scalar seal exists |
| 2 | **G1a — exact scalar parity** | Every cell classified exact by the next full seal is correct and `OpenCV/Eidos >= 1.00x` |
| 3 | **G1 — remaining represented parity** | All 1,390 current cells meet `1.00x`, including packed and deliberate-nonparity API work |
| 4 | **G2 — freeze the matrix model** | One typed manifest generates operand roles, fixtures, semantic scope, variants, and exact expected cells |
| 5 | **G3 — complete operation coverage** | All 179 eligible identities are represented and all 12 exclusions have written decisions |
| 6 | **G4 — seal expanded scalar matrix** | Every final operation/format cell passes correctness and scalar parity |
| 7 | **G5 — seal backend profiles** | 8 desktop and 8 Cortex-A76 profiles prove route, executor, workers, output, and timing |
| 8 | **G6 — publish** | image-rs overlap, Myra/OpenCV 5 matrix, aarch64-board/NEON matrix, architecture summary, operations added, and provenance are packaged |

At most one unaccepted production candidate stays in the tree. Every retained
kernel change requires an output-correct, all-applicable-format,
candidate-versus-rollback-control bracket. A family geomean cannot hide one
losing cell.

## 3. Active scalar queue

### Represented losses by category

Exact work is a subset of the all-cell columns.

| Category | Open variants, all | Loss cells, all | Open variants, exact | Loss cells, exact |
| --- | ---: | ---: | ---: | ---: |
| channel swap | 1 | 35 | 1 | 35 |
| color adjustment | 1 | 6 | 0 | 0 |
| color to luma | 1 | 12 | 0 | 0 |
| colorspace | 5 | 155 | 0 | 0 |
| filter | 6 | 118 | 4 | 30 |
| geometry | 18 | 123 | 13 | 83 |
| luma | 17 | 270 | 10 | 58 |
| luma adjustment | 2 | 4 | 0 | 0 |
| luma arithmetic | 5 | 90 | 5 | 30 |
| mask | 7 | 28 | 7 | 28 |
| morphology | 14 | 56 | 14 | 56 |
| motion | 6 | 79 | 5 | 31 |
| pyramid | 1 | 10 | 1 | 4 |
| sharpen | 2 | 4 | 0 | 0 |
| **Total** | **86** | **990** | **60** | **355** |

The first six all-cell buckets—luma, colorspace, filter, geometry, luma
arithmetic, and motion—contain 835 / 990 losses (84.3%).

### Ranked exact-kernel shortlist

| Shared kernel family | Exact losses | Current status |
| --- | ---: | --- |
| Binary morphology | 56 | Open, but scalar route churn is paused: fixed conversion cost is quantified and three additional exact candidates regressed; revisit with a representation contract or vector backend |
| Channel-order conversion | 35 | Improved again in a frozen-reference bracket; current source has 12/36 wins, while the fresh seal remains the canonical queue count |
| Shifted grayscale arithmetic | 30 in accepted seal; 11 current-source close | Tight native/NV12 whole-plane dispatch plus mode-static fixed chunks are retained. The frozen-reference final family run has 29/40 exact wins; all 11 misses are within 3.1% of parity and all 10 YUYV cells remain wins |
| Fixed threshold | 20 in accepted seal; 4 current-source close aliases | The retained all-format run has 20/24 declared exact wins and 9/9 physical exact wins. YUYV is 7.000702x faster than OpenCV; the four remaining declared aliases are within 4.4% of parity and no material exact loss remains |
| Local min/max/range 5x5 | 24 in accepted seal; 7 current-source close | The retained no-feature/native-codegen family run has 17/24 declared exact wins and 6/9 physical wins. All seven declared misses are within 4.3% of parity, all three physical misses are within 1.9%, and no material exact loss remains; timing is frozen until backend work or the final whole-project seal |
| Box blur 3x3 | 8 in accepted seal; current source complete | The retained scalar row-pair route is 8/8 exact wins at `1.516888x`; all 20 applicable cells improved against control, while the remaining eight packed-3 conversion-plus-filter cells stay open |
| Box blur 5x5 | 4 in accepted seal; current source complete | The retained six-row scalar row-pair route is 8/8 exact wins at `1.198974x`; packed-4 remains 4/4 faster, while the remaining eight packed-3 conversion-plus-filter cells stay open |
| Gaussian binomial 3x3 | 8 in accepted seal; current source complete | The retained two-output-row scalar route is 8/8 exact wins at `1.388014x`; every applicable format cell improves against control, while the remaining eight packed-3 conversion-plus-filter cells stay open |
| Linear half/double resize | 14 in accepted seal; default-target half remains open | Exact 2x has an 8/8 no-feature/native-codegen result at `1.698266x`. Exact-half native-codegen is formally 15/16 at `1.236788x`, with a supportive but non-substitutable BGR3 diagnostic. The required default-target seal is only 3/8 for Linear at `0.915039x`; do not credit native autovectorization as bare-minimum scalar completion |
| Area half resize | 6 in accepted seal; default-target half remains open | Native-codegen is 8/8 at `1.236075x`, but the authenticated default-target seal is 2/8 at `0.898308x`. BPP1 wins; packed-3 and packed-4 remain open pending a genuinely better generic scalar route or explicit backend work |
| Nearest half resize | 4 in accepted seal; default-target scalar complete | The authenticated default-target run is 8/8 exact wins at `1.956662x` (range `1.071825x`–`3.396941x`). Native-codegen remains 8/8 at `3.543047x`; the safe paired packed-3 leaf closes all four fresh-seal losses without changing the facade |
| Nearest quarter resize | 2 in accepted seal; current source complete | The retained packed-4 factor-four leaf closes RGBA and BGRA while preserving the pre-existing luma and packed-3 loops. The final all-format result is 8/8 exact wins against frozen OpenCV 5 at `1.301643695x` (range `1.085213705x`–`1.560153627x`) |
| Flip and 180-degree reversal | 31 in accepted seal; 13 current-source losses | Retained scalar reversal kernels moved the family to 19/32 declared wins and 14/20 physical wins. Vertical is 8/8 and all six packed horizontal cells win; luma horizontal and packed-3 flip-both/rotate-180 remain open |
| Quarter turns | 13 in accepted seal; 6 current-source losses | The tiled scalar series moves the family from 3/16 to 10/16 wins and closes all eight packed-3 cells. Four luma aliases and packed-4 rotate-270 remain material; scalar timing is frozen until a distinct vector backend or final seal |
| Dense nearest remap | 8 | Open; retained scalar series is 2.233513x faster than its pre-series control, but all eight cells still miss OpenCV |
| Median 3x3 | 8 | Helper improvement retained and archived; the full-row sorted-rank-plane follow-up was rejected after one diagnostic Eidos-only A/B/A bracket, so the family remains open on the retained kernel |
| Speckle radius-1 threshold-16 | 6 in accepted seal; current source complete | The retained adjacent-output-row route is 8/8 exact wins at `1.373086x` against the frozen OpenCV 5 corpus. It improves all eight changed native/NV12/YUYV cells at `1.329147x` against the bracketed control; packed conversion-semantic work remains later all-cell work |
| Frame difference threshold-16 | 7 in accepted seal; current source complete | Retained whole-plane and fixed-stride YUYV routes close the exact variant at 8/8 wins and `1.746992x`. Packed RGB/BGR/RGBA/BGRA also reach 12/12 timing wins at `1.081549x`, so all 20 declared timings win at `1.310219x`; those 12 packed cells remain explicitly conversion-semantic nonparity rather than being mislabeled exact |
| Median 5x5 | 8 in accepted seal; current source exact-complete | The tight adjacent-output-row route reaches 8/8 exact wins against the frozen OpenCV 5 corpus at `1.081304x` (range `1.008414x`–`1.301550x`). The six changed native/NV12 cells are 6/6 at `1.017959x`; YUYV remains 2/2. The exact scalar subsection is frozen, while the 12 packed conversion-semantic cells remain later all-cell work rather than being mislabeled exact |
| Hysteresis state/output | 8 in accepted seal; current source complete | Retained paired-row state generation plus fixed-ternary bitplane output improves all 20 cells and reaches 8/8 exact wins at `2.047125x` |
| Mask combine | 16 | Retained frame-level tight-plane dispatch and exact 64-byte scalar blocks improve all 16 cells, but the authenticated result remains 0/16 at `0.914423x`; 4 losses are close and 12 material |
| **Named shortlist** | **316 / 355** | **89.0% of exact losses** |
| Other exact families | 39 / 355 | Rank after the shortlist is refreshed |

After exact parity, 635 other represented loss cells remain. Packed formats
still count even when decoding, repacking, or awkward pixel widths make parity
harder.

## 4. Matrix completion work

### Infrastructure required before broad expansion

1. Lock the current sealed-evidence exact partition: 522 cells / 76 variants.
2. Add typed operand roles for multiple inputs, multiple outputs, scalar
   results, structured results, and result-only operations.
3. Bind configured benchmark identities explicitly to shared public facades.
4. Add fixture identity and deterministic structured-output digests.
5. Generate the expected-cell manifest from one source of truth instead of
   duplicating fixed totals across Rust, C++, and Python.
6. Add central fixtures for Myra RGB/luma, masks, shifted pairs, Bayer
   mosaics, nonopaque alpha, ArUco boards, calibration observations, and
   temporal data.
7. Add a second pinned OpenCV 5 reference build for `video`, `calib3d`,
   `objdetect`, and selected `opencv_contrib` comparisons.

### First expansion batch

Landed 2026-09-25: `in_place_channel_swap` (category `channel_swap_in_place`,
6 PackedSameFormat cells, exact against in-place `cv::cvtColor`) and
`threshold_color` as `threshold_color_luma64_192` (category `color_mask`, 12
PackedToLumaOutput cells against `cvtColor` + `inRange`; conversion semantics
differ, so every cell is timing-only). Both runners, the manifest, the three
orchestrators, and their tests now expect 113 variants / 1,408 cells. The
frozen 1,390-cell OpenCV corpus does not contain the 18 new cells, so the next
full seal must run OpenCV fresh with the `compatibility-key-change` intent.

First timing (Eidos-only against a one-off OpenCV run of the same 18 cells, 7
samples, CPU 10): in-place swap is at parity (`1.056x`–`1.469x` on five cells;
the sixth moved between RG24 and RGB3 across runs with identical code, so it
is a measurement artifact). The luma-range mask was rewritten onto the shared
`packed_luma_row` kernel plus a branch-free range loop: 2.5x–4.8x faster, with
RGBA/BGRA now `1.107x`–`1.289x` against OpenCV. Packed-3 inputs stay at
`0.63x` because the truncating packed-3 luma row cannot deinterleave with
baseline SSE2; the x86 backend already owns that shuffle.

`alpha_premultiply` and `alpha_unpremultiply` are deferred to the non-opaque
alpha fixture (section 4, item 6). Myra decodes to fully opaque RGBA, where
both libraries are the identity and checksums would match coincidentally.
Their semantics also differ from OpenCV: Eidos premultiplies with
`(v*a + 127) / 255` (correct rounding) against OpenCV's `(v*a + 128) / 255`,
and unpremultiplies alpha-zero pixels to the stored value where OpenCV writes
zero.

### Second expansion batch: mask topology

Landed 2026-09-25: nine exact `mask_topology` variants over the thresholded
Myra mask (`>= 128`), each R8->R8 and GREY->GREY (18 cells): `mask_copy`,
`distance_transform_l1` (public `distance_transform`),
`distance_transform_cityblock`, `distance_transform_chessboard`,
`distance_transform_l2`, `hit_or_miss_vertical_line3x3`,
`flood_fill_seeded_center`, and in-place `clear_border` and `fill_holes`.
The matrix is now 122 variants / 1,408 + 18 = 1,426 cells.

Each OpenCV recipe reproduces Eidos semantics exactly; all 18 cells are
checksum-identical to OpenCV 5. Hit-or-miss pads with constant 0 before
`MORPH_HITMISS` because Eidos treats outside pixels as background. Flood fill
uses `FLOODFILL_MASK_ONLY | FLOODFILL_FIXED_RANGE` on a seed-dependent range.
Clear-border and fill-holes pad, `floodFill` from the corner, then crop or
`compare` + `bitwise_or`. Chessboard and precise L2 saturate float output with
`convertTo`; L1 uses OpenCV's native 8-bit path.

Adding these cells exposed a real Eidos correctness bug. The in-place span
fills behind `clear_border` and in-place `SeededFloodFill` filled a whole
neighbor run but queued only its first pixel, whose rightward scan then
stopped on the run's own already-filled pixels. The rest of each run never
propagated vertically. On Myra, `clear_border` left border-connected
foreground behind; a brute-force BFS oracle matched OpenCV, not Eidos. Runs
are now queued as `(start index, end x)` pairs. The existing
`border_clear_oracle` helper had never been called by any test; new
randomized tests compare `BorderClear`, `HoleFill`, and in-place
`SeededFloodFill` against 4-connected oracles and fail without the fix.

Follow-up scalar work on the same cells (7 samples, CPU 10, against a one-off
OpenCV 5 run of these 18 cells; the desktop was under interactive load, so
figures are indicative). Every output stayed checksum-identical to OpenCV:

| Variant | First Eidos | Now | OpenCV/Eidos now |
| --- | ---: | ---: | ---: |
| hit_or_miss_vertical_line3x3 | 23.4 ms | 1.47 ms | `1.44x`–`1.48x` |
| flood_fill_seeded_center | 6.0 ms | 1.26 ms | `1.39x` |
| fill_holes | 17.0 ms | 5.8 ms | `1.02x` |
| distance_transform_chessboard | 22.6 ms | 10.0 ms | `1.25x`–`1.39x` |
| distance_transform_l1 / cityblock | 15.5 ms | 9.7 ms | `0.89x`–`1.01x` |
| distance_transform_l2 | 59.8 ms | 53.3 ms | `1.27x`–`1.41x` |
| clear_border | (incorrect) | 2.5 ms | about `1.35x` |
| mask_copy | 0.14 ms | 0.12 ms | `0.95x`–`2.03x` |

The family is 12/18 wins at a `1.175x` geomean. The changes:

- Hit-or-miss evaluates the 3x3 interior as a branch-free byte kernel:
  per-cell must-be-on and must-be-off masks over nine overlapping slices.
- Mask-output flood fill and `fill_holes` share one linear span fill
  (`span_fill_marks`). It marks each run in full when discovered and queues
  it once with its parent extent, skips the parent's filled extent, and marks
  long runs eight bytes at a time. Hole fill marks a byte plane and finishes
  with one branch-free select pass; the old bitset path is removed.
- `clear_border` keeps its two-row scratch contract
  (`topology_benchmark_rows_report_low_scratch_paths`). `span_fill_in_place`
  clears whole runs in the mask itself, where a cleared pixel is its own
  visited mark. It floods each border seed's component depth-first from a
  compact `(y, x0, x1)` stack. A full-frame byte-plane variant was faster
  but broke that contract and was replaced. The 32-byte budget on the 16x8
  fixture had only been met by the pre-fix traversal, which skipped work.
- L1 and chessboard passes split into a vectorizable vertical step and a
  horizontal scan written as `x + prefix_min(row[k] - k)`. A block
  prefix-min, a branch-free `min`, and a two-chain scan were each measured and
  rejected as neutral or slower.

### Third expansion batch

Landed 2026-09-25 (125 variants / 1,454 cells):

- `threshold_adaptive_mean_radius8_c5` (public
  `threshold_adaptive_mean_radius8`): 20 luma cells against
  `adaptiveThreshold(MEAN_C, 17, 5)`. Like the block-7 variant it is
  algorithm-variant, because Eidos clips the window at the border where
  OpenCV replicates. First timing was `0.57x`–`0.60x` on luma inputs and about
  `0.32x` on packed inputs. The general-radius row kernels now share one
  bounds-check-free, saturation-free interior loop. The packed path had kept
  a per-pixel division loop and now uses the table kernel: 1.2x–2.2x faster
  with unchanged output, `0.72x`–`0.78x` on luma inputs and `0.65x`–`0.74x`
  on packed inputs. The remaining gap is the packed-3 luma conversion and
  the column-sum passes.
- `merge_masks_shifted` (public `merge_masks`): 2 exact cells against
  `bitwise_or`. `MergeMasks` looked every source row up inside its pixel
  loop (18.4 ms). It is now allocation-free, whole-row, and single-pass for the
  first pair: about 0.19 ms, `0.85x` of OpenCV's AVX2 `bitwise_or`, which is
  bandwidth-bound. A new oracle test covers zero to three inputs.
- `apply_mask_luma128` (public `apply_mask`): 6 exact in-place cells against
  `compare` + masked `bitwise_and` that keeps alpha. The packed row kernel is
  now branch-free. Four-byte pixels AND one `u32` keep mask, and three-byte
  pixels map eight mask bits through a compile-time table to three `u64`
  keep words. All six cells win at `1.63x`–`1.94x`.

### Fourth expansion batch: mask cleanup

Landed 2026-09-25 (127 variants / 1,458 cells), all exact:

- `mask_downscale_half_floor` (public `downscale`): the 2x2 floor mean. OpenCV
  has no floor area resize, so the recipe area-resizes a x4 16-bit copy (whose
  2x2 mean is the exact block sum) and maps `sum / 4` to its floor with a
  `-0.375` bias before `convertTo` rounding. Eidos wins at `1.45x`–`1.64x`.
- `remove_small_noise_area16` (public `remove_small_noise`): in place, clears
  4-connected foreground components of area at most 16. OpenCV needs
  `connectedComponentsWithStats` plus a per-label keep table; Eidos wins at
  about `7.7x`.

### Scalar follow-ups under the portable-default rule (2026-09-25)

- Dense nearest remap: **retained**. Rows run in 256-point chunks: a
  branch-free pass clamps in float (a NaN-safe `max`/`min`), rounds half away
  from zero exactly, and forms `u32` source offsets, then a gather copies the
  pixels. Non-finite chunks fall back to the point sampler, so the
  serial-prefix error contract holds. Output is byte-identical; the Myra
  checker-offset cells go from about 9–11 ms to 7.2–8.8 ms (about `0.63x`
  luma, `0.62x` four-byte, and `0.73x` three-byte against the seal's OpenCV
  times). A first version using saturating `as` casts and a checked gather
  was 1.6x slower, which shows the unchecked conversion and gather are what
  let it vectorize. The 50 MB interleaved float map read is the floor both
  libraries share.
- Packed three-byte luma rows: **rejected and reverted**. One
  little-endian `u32` load per pixel was 1.17x faster in an isolated
  micro-benchmark, but in place `color_to_luma` slowed to `0.91x`–`0.93x` on all
  four packed-3 cells, and the luma-mask cells were inconclusive under load.

### Scalar attempts on width-bound families (2026-09-25)

- Binary erode/dilate (radius 1 and 2): **retained**. Wherever the scalar
  packed route would run, single erode/dilate passes now use a separable
  byte min/max (vertical over `2r + 1` rows, then horizontal, 0/255 normalize)
  that the compiler vectorizes with baseline `pminub`/`pmaxub`. This avoids the
  bit pack/unpack that dominated the packed route. Output is byte-identical;
  an interleaved A/B/A/B under load gave 3x3 erode about 0.60 ms against
  0.88–0.91 ms (about `1.46x`), 3x3 dilate about 0.72–0.81 ms against
  0.89–1.24 ms, and 5x5 about 1.0 ms against 1.05–1.27 ms. That is still
  short of OpenCV's 0.37 ms (3x3) and 0.48 ms (5x5). Radius-2 single passes
  now also run across Rayon workers. Compound ops (open, close, gradient,
  top-hat, black-hat) stay packed, because packing once and chaining bit ops
  (about 1.06 ms at 3x3) beats two separable passes. Profiles with explicit
  vector routes keep them. New oracle cases cover frames large enough for
  the route.
- Packed three-byte channel swap: **no retained change**. A three-word
  24-byte SWAR permutation matched the current six-byte-pair kernel (3.50 ms
  against 3.54 ms in isolation); two- and four-block lane batching and a fixed
  48-byte permutation were slower. Without a byte shuffle the swap stays about
  2.5x a plain copy, while OpenCV's AVX2 swap runs near copy speed.
- Median 3x3: **no retained change**. Quiet-machine micro-benchmarks of
  three portable shapes (per-plane sorting networks 3.5 ms, row-pair shared
  column sorts 3.55 ms, fused 2.9 ms) all lost to the current kernel's
  1.37 ms. OpenCV takes 0.65 ms. This family needs the vector backends.
- Luma horizontal flip: **no retained change**. On a quiet machine the
  current forward `u128` byte-swap kernel took 0.21–0.22 ms. Backward
  `u128` swaps (0.28 ms), `u16` lane reversal (0.23 ms), and 16- and
  32-byte array reversals (0.39–0.40 ms) were all slower. A plain row copy
  takes 0.12 ms and OpenCV 0.13–0.145 ms, so the gap is the missing byte
  shuffle.
- Packed four-byte quarter turns: **retained, now 4/4 wins**. The 4x4
  `u128` tiles keep their full-height band traversal but skip per-access
  bounds checks after one span assertion per band. Source-row blocking of
  64–256 rows was tried and lost to the unblocked form here. The Myra
  BGRA/RGBA rotate_90/rotate_270 cells drop from 3.3–3.8 ms to
  2.46–2.94 ms with unchanged checksums, against OpenCV's 3.12–3.65 ms
  (about `1.2x`–`1.3x`).
- Luma quarter turns: **retained**. The paired 8x8 SWAR tiles now walk
  128-row source blocks across each band's column pairs, and their loads and
  stores skip per-access bounds checks after one span assertion per band.
  A micro-benchmark on the 2160x2880 frame showed that a plain
  load/store pass over the traversal (0.65 ms) cost more than OpenCV's whole
  kernel. Blocking only paid off once the per-tile bounds checks were gone:
  the safe pre-sliced form reached 0.90 ms and the unchecked form 0.77 ms,
  against 1.07 ms. The Myra cells move from about 1.06 ms to 0.75–0.83 ms
  with unchanged checksums (about `0.37x`–`0.41x` to `0.50x`–`0.57x`
  against OpenCV's 0.40–0.44 ms). What remains is the SWAR arithmetic
  itself (0.38 ms over the 0.38 ms memory floor), so parity needs the
  vector transpose backends.

The original proposal was eight color identities:
`threshold_color`, `in_place_channel_swap`, `alpha_premultiply`,
`alpha_unpremultiply`, `histogram_color`, `joint_histogram`,
`measure_color_stats`, and `measure_color_percentiles`. The planning estimate
is eight variants and 50 cells, leaving 108 eligible identities missing. The
typed manifest must generate the real count before it becomes a gate.

## 5. Target architecture and performance contract

- One clean public facade per operation family. Configuration, format, CPU
  backend, and executor selection stay behind that facade unless genuinely
  different semantics require a separate call.
- Applicable formats are processed natively; converting through a dynamic image
  or another library is not an implementation strategy.
- Scalar is the baseline and must match or beat optimized, single-threaded
  OpenCV 5 in every applicable operation/format cell before SIMD or Rayon is
  credited.
- The reference is OpenCV as a user gets it from a normal install: default
  build options, including its runtime CPU dispatch (AVX2 on the desktop
  reference) and IPP. It is not an OpenCV build stripped down to match the
  Eidos baseline target. (Owner decision, 2026-09-25.) The intent is that Eidos
  is plainly better than what people already use. Scalar should beat that
  reference wherever it can, including cells where OpenCV's wider vectors
  leave the SSE2 baseline close but behind. Where the gap is bounded by vector
  width (median 3x3, packed-3 deinterleave, channel order, byte reversal,
  binary morphology), the explicit SIMD and Rayon profiles are what make Eidos
  faster, and they are expected to widen the lead everywhere else.
- Eidos keeps `default = []`: a plain install is the scalar build, so the scalar
  build must carry the "plainly better" claim itself. (Owner decision,
  2026-09-25.)
- The default build is portable Rust only: no `std::arch` intrinsics, not even
  ISA-baseline SSE2/NEON. Explicit intrinsics belong to the opt-in `x86`,
  `neon`, and `simd` features. (Owner decision, 2026-09-25.) Scalar gains
  come from algorithms and code shapes the compiler vectorizes on its own. The
  retained no-feature Median 5x5 route predates this rule: it uses
  `std::arch::x86_64::__m128i` loads and empty `asm!` register fences to steer
  codegen (no SIMD arithmetic). It needs an owner decision before it is
  changed.
- Portable SIMD, x86, NEON, Rayon, and supported combinations require explicit
  correctness, route-selection, and performance evidence.
- Dependencies remain thin and purposeful. Eidos owns the kernels whose
  performance it promises.

## 6. Counting model

These units are related, but they are not interchangeable:

| Unit | Meaning | Current count |
| --- | --- | ---: |
| Catalog operation identity | Public support-summary identity; configurations and aliases can share a Rust call | 191 |
| Benchmark-eligible identity | Catalog identity expected to have a performance comparison | 179 |
| Represented identity | Eligible identity currently mapped into the Myra/OpenCV matrix | 63 |
| All-cell-complete represented identity | Public identity whose every represented variant/format cell is at least `1.00x` | 15 |
| Exact-covered identity | Represented public identity with at least one exact-semantic cell in the accepted seal | 37 |
| Exact-complete identity | Exact-covered identity whose every exact-semantic cell is at least `1.00x` | 10 |
| Configured variant | One named benchmark configuration; a callable family can have several | 111 |
| Format cell | One variant plus an applicable input/output format pair | 1,390 |
| Exact-candidate cell | Declared exact candidate whose Myra output checksum matched OpenCV in the accepted fresh seal | 522 |
| Backend profile | Scalar/SIMD/ISA/Rayon feature combination to seal | 16 |

The 1,390 cells describe only the 63 catalog identities represented today. The
matrix will grow as the 116 missing eligible identities are added. Two internal
benchmark aliases, `filter/prewitt_edges` and `filter/scharr_edges`, are
deliberately not counted as additional public catalog coverage.

The authoritative current scalar evidence is preserved outside the watched
workspace at
`../Eidos-metrics-archive-20260713/eidos-full-1390-scalar-current-s7-cpu10-20260727-v2.tar.zst`
(SHA-256 `cfc57c76f70d482b1b306c39e615ccaf42a086cdd27e7c8b7f748254ee2c8947`).
Its member `eidos-full-1390-scalar-current-s7-cpu10-20260727-v2/` has an
`artifacts.sha256` covering all 12 artifacts: the manifest, both binaries, raw
samples, summaries, report, provenance, and canonical inputs.

The exact dirty-worktree source state used to build that seal is paired with it
at
`../Eidos-metrics-archive-20260713/eidos-source-provenance-20260727T-current-scalar-seal-v2.tar.zst`
(SHA-256 `6487c74c1b92ff7ee18163b4e562970af6531432ec5eafd72efbb0516116d023`).
The older combined evidence archive,
`eidos-image-ops-current-20260714.tar.zst` (SHA-256
`9c905eee3bd5a86afc07444b121dd18517e7cc953e2a306a311cf8ed1ac22de4`),
remains historical evidence for the 2026-07-13 seal and earlier filtered
brackets; it does not supply current queue counts. The independently
checksum-pinned median 3x3 bracket is named in section 9.

## 7. Definition of done

The goal is complete only when all of these gates are closed:

1. Every public catalog identity is classified as performance-matrix eligible
   or has a written, reviewed reason why an image benchmark is not applicable.
2. Every eligible identity is represented in the Rust, OpenCV 5, desktop, and
   aarch64 board runners for every semantically applicable operand and format. Configured
   identities that share semantics remain variants of one facade.
3. The scalar Eidos path is at least as fast as the normal optimized,
   single-threaded OpenCV 5 reference in every applicable cell. Aggregate
   geomeans are diagnostic only; a large win cannot hide a losing format.
4. Exact operations prove exact output. Deliberately different conversion or
   algorithm semantics remain a separate partition and are never promoted by a
   coincidental checksum match.
5. Portable SIMD, x86, NEON, Rayon, and their supported combinations have
   current-source correctness and performance evidence. A compiled feature is
   not evidence that an operation selected that backend.
6. The final report includes the Myra desktop matrix, the aarch64 board matrix, the
   relevant image-rs comparison, architecture changes, operations added, and
   reproducible provenance.

Performance labels used during development:

- `OpenCV/Eidos >= 1.05`: clear Eidos win.
- `0.95 <= OpenCV/Eidos < 1.05`: close bracket; repeat the Eidos-only
  candidate/control A/B against the canonical OpenCV corpus and require at
  least `1.00` in the sealed matrix before calling it complete.
- `OpenCV/Eidos < 0.95`: material scalar loss and optimization priority.

## 8. Catalog coverage

| Crate | Catalog identities | Represented | Eligible missing | Provisional exclusion | Total unrepresented |
| --- | ---: | ---: | ---: | ---: | ---: |
| aruco | 4 | 0 | 4 | 0 | 4 |
| calibration | 5 | 0 | 5 | 0 | 5 |
| color | 21 | 13 | 8 | 0 | 8 |
| contour | 19 | 0 | 8 | 11 | 19 |
| detectors | 4 | 0 | 4 | 0 | 4 |
| draw | 16 | 0 | 16 | 0 | 16 |
| filter | 34 | 25 | 9 | 0 | 9 |
| frame | 1 | 0 | 0 | 1 | 1 |
| geometry | 15 | 10 | 5 | 0 | 5 |
| mask | 47 | 23 | 24 | 0 | 24 |
| motion | 12 | 8 | 4 | 0 | 4 |
| sampling | 7 | 0 | 7 | 0 | 7 |
| temporal | 6 | 0 | 6 | 0 | 6 |
| Total | 191 | 79 | 100 | 12 | 112 |

The live support catalog currently emits 1,610 format rows across 194
support/implementation crate-operation labels and 191 public summary
operations. Of those rows, 1,589 are benchmark-eligible and 21 are not. That is
182 eligible support labels: 179 public identities plus three internal algorithm
labels. The benchmark flag is now computed by the same operation-and-format
predicate for declared and synthetic rows.

The checked-in Myra coverage manifest maps all 111 configured variants to 63
public identities and 65 effective support labels. Tests lock the mapping counts,
the exact two represented internal aliases, the six family representatives, the
count of 116 eligible missing public identities, and the exact 12 provisional
exclusions. This makes catalog coverage machine-derived instead of manually
inferred.

The manifest now encodes eight exact format domains. They expand to 1,390 unique
cells with a machine-readable expected-cell artifact. The Rust runner validates
every selected cell and sample count; the OpenCV runner consumes the same
artifact and independently rejects missing, duplicate, or unexpected cells. The
orchestrator performs a third exact-set comparison and retains the manifest and
its hash with the benchmark evidence.

The support catalog remains an implementation inventory. A row marked
benchmark-eligible does not by itself prove that it has emitted benchmark data,
correct output, scalar parity, or backend coverage; those are separate gates.

### Matrix expansion prerequisites

The 116 missing identities cannot all fit the current one-input/one-output
frame cell. Section 4 is the authoritative prerequisite list. The current
planning estimate is approximately 838 new cells, producing a matrix near
2,228 cells; neither number becomes a gate until the typed manifest generates
the exact set. The current sealed core/imgproc/imgcodecs reference remains
untouched while the additional pinned OpenCV build is added.

## 9. Formal scalar baseline seal

Evidence states are deliberately separate:

| State | Meaning | Current status |
| --- | --- | --- |
| **Accepted fresh seal** | One complete current-source, checksum-pinned matrix run paired with its source snapshot | 400 wins / 990 losses; 167 / 522 exact wins from 2026-07-27 |
| **Historical seal** | Superseded complete run retained for comparison only | 411 wins / 979 losses from 2026-07-13 |
| **Historical filtered projection** | Superseded splice of the 2026-07-13 seal and then-accepted filtered brackets; never a whole-matrix run | 428 wins / 962 losses; 185 / 522 exact wins |
| **Filtered bracket history** | Durable candidate/control evidence that explains retained decisions but is not spliced into current totals | Channel-order, box-blur, median 3x3, linear-double, dense-remap, threshold, arithmetic, flip/180, quarter-turn, and frame-difference brackets below |
| **Active experiment** | Source may be edited, but it has not passed the full benchmark gate | None |
| **Rejected** | Candidate regressed or was unstable and production was restored | Scalar experiment ledger below |

The accepted fresh formal baseline is:

- Fixture: `Myra.jpg`, 2160x2880,
  SHA-256 `8e8f99dbf6fd1b2b8f084566f1b5b9020427ebdc8e0f66ded618fc4e28fb2f80`.
- Eidos: `--no-default-features`, one scalar thread.
- OpenCV: 5.0.0 commit `40738fb16ceddb5fb3fea747585f7ce6abb0605b`,
  optimized, IPP 2026, one thread, OpenCL disabled.
- Seven samples, five warmups, at least 50 ms per sample, CPU 10 affinity.
- Shared expected-cell manifest: 1,390 cells across 111 variants; all cells
  emitted by both runners, seven samples per cell, 566 output-checksum matches,
  522 exact-semantic cells, and zero unexpected output mismatches.
- Evidence: the current benchmark and paired source archives named in section
  6. The benchmark member's 12-artifact manifest and the outer archive
  checksums validate.

The fresh seal has 350 clear-win, 96 close, and 944 material-loss cells. Eidos
meets the final `1.00x` target in 400 cells and misses it in 990. The
declared-FourCC geomean is `0.827554x` over all API work and `0.995342x` for the
exact-semantic partition. Physical-layout-dealiased exact work has a
`1.018504x` geomean, but that aggregate does not hide the per-cell requirement.

### Canonical OpenCV reuse during scalar iterations

The stable extracted canonical reference is
`../Eidos-metrics-archive-20260713/canonical-opencv5-myra-s7-cpu10-20260727-v2/`;
its `opencv_samples.csv` comes from the fresh seal and is the reference for
ordinary scalar optimization iterations. The default iteration protocol is an
Eidos-only candidate/rollback-control A/B under the same seven-sample,
five-warmup, 50 ms minimum, CPU-affinity, manifest, and fixture settings.
Filtered A/B runs must still cover every applicable format in the changed
family and preserve candidate/control Eidos checksums.

`scripts/bench-myra-opencv5-matrix.py --reuse-opencv-from <directory>
--reuse-opencv-manifest-sha256 <sha256>` implements this protocol. Reuse
requires the independently stored SHA-256 of the source `artifacts.sha256`;
the canonical v2 pin is
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`.
The manifest bytes are authenticated before they are decoded or used to trust
any artifact, so coherently rewriting the local payload and its local manifest
still fails unless the external pin is also deliberately changed. The pin is
illegal in fresh mode and is copied into output provenance. The CLI requires
exactly one OpenCV mode:
canonical reuse, or `--fresh-opencv-intent` with one of
`compatibility-key-change`, `method-correction`,
`subsection-final-verification`, or `full-matrix-seal`. Omitting both modes or
supplying both fails in argument parsing before output creation, compilation,
or measurement; the selected intent is recorded in provenance. Reuse validates
the frozen artifact manifest,
provenance, OpenCV runner source and binary, fixture/canonical-input hashes,
host/core/timing settings, and exact selected cell set before building Eidos.
It does not run `pkg-config`, compile C++, or execute OpenCV; the emitted
provenance records those stages as `not_run`. The negative compatibility test
also rejects a changed CPU affinity before creating an output directory.

Canonical OpenCV timings may be reused only while the OpenCV compatibility key
is unchanged. That key comprises the Myra and canonical-input hashes, expected
cell manifest and selected cell set, OpenCV runner source and binary, pinned
OpenCV commit/build/install and runtime settings, CPU affinity, and timing/reset
protocol. An Eidos source or binary change alone does not invalidate it.
OpenCV is not rerun for candidate iterations. It is rerun when that key changes
or a method error invalidates the frozen reference; otherwise the next
mandatory rerun is the final whole-matrix seal. A genuinely completed
subsection may receive at most one fresh reference verification when it
materially reduces risk. Once that subsection verification passes, its OpenCV
timings are frozen again until the final project seal unless the compatibility
key changes or a method error invalidates them. Neither a close result nor a
new Eidos candidate is a reason to rerun OpenCV.
Diagnostic ratios formed from reused OpenCV samples do not replace the
required Eidos candidate/control comparison.

Heap memory is measured by an opt-in `--heap` pass. Both runners look up the
`tools/heap_counter` LD_PRELOAD shim with `dlsym(RTLD_DEFAULT, ...)`; without
it the five memory columns (`heap_allocs`, `heap_alloc_bytes`,
`heap_peak_extra_bytes`, `heap_retained_bytes`, `heap_setup_bytes`,
`csv_schema_version=3`) stay empty and no probe runs. With `--heap`, after the
timing pass the orchestrator builds and self-tests the shim, then runs both
runners again under it (one sample, batch=1), so the shim never touches a timed
sample. Each cell gets one extra untimed call bracketed by counter snapshots;
`cell_summary.csv`, `aggregate_summary.csv` (`scope=heap_memory`) and the
report gain the memory comparison. In reuse mode the heap pass executes the
verified reused OpenCV binary once, for memory only. Adding the probe changed
the OpenCV runner source, so evidence recorded before schema 3 (including the
v2 pin above) no longer satisfies the reuse compatibility key; one fresh
`compatibility-key-change` OpenCV run re-establishes a canonical reference.

Comparison semantic status and notes now have one authority: the Rust runner's
selected Eidos/OpenCV contract. The orchestrator still requires OpenCV's
independent `reference_kind` to agree, then normalizes only the duplicated
OpenCV semantic fields and records the affected cell count in provenance.
Timings, checksums, cell keys, and reference kinds are never rewritten. This
lets an evidence-backed exactness promotion such as sharpen reuse unrelated
frozen OpenCV cells without changing the monolithic C++ measurement binary;
actual C++ source or binary drift remains a hard reuse failure.

### Current-seal category results

This table describes the accepted 2026-07-27 seal and drives section 3. It uses
the final `1.00x` per-cell target, not the looser `0.95x` triage floor.

| Benchmark category | Variants | Variants complete | Variants open | Cells | Cells `>=1.00x` | Cells `<1.00x` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| channel_swap | 1 | 0 | 1 | 36 | 1 | 35 |
| color_adjust | 1 | 0 | 1 | 6 | 0 | 6 |
| color_to_luma | 1 | 0 | 1 | 12 | 0 | 12 |
| colorspace | 6 | 1 | 5 | 216 | 61 | 155 |
| filter | 9 | 3 | 6 | 144 | 26 | 118 |
| geometry | 22 | 4 | 18 | 176 | 53 | 123 |
| luma | 23 | 6 | 17 | 460 | 190 | 270 |
| luma_adjust | 8 | 6 | 2 | 16 | 12 | 4 |
| luma_arithmetic | 5 | 0 | 5 | 100 | 10 | 90 |
| mask | 8 | 1 | 7 | 30 | 2 | 28 |
| morphology | 14 | 0 | 14 | 56 | 0 | 56 |
| motion | 10 | 4 | 6 | 124 | 45 | 79 |
| pyramid | 1 | 0 | 1 | 10 | 0 | 10 |
| sharpen | 2 | 0 | 2 | 4 | 0 | 4 |
| Total | 111 | 25 | 86 | 1,390 | 400 | 990 |

### Current-seal public-method results

A public method is complete only when every configured variant and applicable
format cell mapped to that public identity meets `1.00x`. This is stricter than
counting a method by its geomean. Family representatives and the two internal
benchmark aliases do not inflate the 63-identity denominator.

| Public crate | Represented methods | Methods complete | Methods open | Variants complete / open | Cells `>=1.00x` / `<1.00x` |
| --- | ---: | ---: | ---: | ---: | ---: |
| color | 9 | 1 | 8 | 1 / 8 | 62 / 208 |
| filter | 25 | 9 | 16 | 15 / 21 | 192 / 302 |
| geometry | 10 | 1 | 9 | 4 / 18 | 53 / 123 |
| mask | 11 | 1 | 10 | 1 / 33 | 48 / 278 |
| motion | 8 | 3 | 5 | 4 / 6 | 45 / 79 |
| **Total** | **63** | **15** | **48** | **25 / 86** | **400 / 990** |

The exact subset covers 37 public identities:

| Public crate | Methods with exact cells | Exact-complete methods | Exact-open methods | Exact variants complete / open | Exact cells `>=1.00x` / `<1.00x` |
| --- | ---: | ---: | ---: | ---: | ---: |
| color | 1 | 0 | 1 | 0 / 1 | 1 / 35 |
| filter | 13 | 5 | 8 | 10 / 11 | 87 / 71 |
| geometry | 9 | 2 | 7 | 3 / 13 | 45 / 83 |
| mask | 8 | 1 | 7 | 1 / 30 | 23 / 135 |
| motion | 6 | 2 | 4 | 2 / 5 | 11 / 31 |
| **Total** | **37** | **10** | **27** | **16 / 60** | **167 / 355** |

The exact-semantic subset contains 76 variants and 522 cells. Sixteen variants
meet `1.00x` in every exact cell and 60 remain open; the same 16/60 split holds
at the material-loss floor because every open exact variant has at least one
cell below `0.95x`. Exact work has 167 winning cells and 355 losing cells; 143
are clear wins, 49 are close, and 330 are material losses.

### Accepted post-seal scalar work

The 2026-07-27 whole-matrix run supersedes the prior bracket-spliced projection.
Current queue counts therefore come only from the fresh seal: 400 wins and 990
losses overall, 167 wins and 355 losses exact, 25/111 complete variants
overall, 16/76 complete exact variants, 15/63 all-cell-complete public
identities, and 10/37 exact-complete public identities. The superseded
projection was 428/962 overall and 185/337 exact; those figures remain history
only and are not a current performance denominator. The fresh seal's
declared-FourCC geomeans are `0.827554x` overall and `0.995342x` exact. Its
classifications are 350 clear, 96 close, and 944 material overall; exact work
is 143 clear, 49 close, and 330 material.

The filtered brackets below remain durable decision evidence, but their
per-cell timings are no longer substituted into whole-matrix totals. This
distinction matters where a filtered bracket and a long full-suite seal straddle
the threshold differently.

For queue planning, literal replacement of accepted-seal cells by the retained
filtered results gives the following exact-only projection. Sharpen contributes
four newly declared cells; box 3x3 replaces its accepted-seal 0/8 with 8/8,
frame difference replaces 1/8 with 8/8, Median 5x5 replaces 0/8 with 8/8, and
Speckle radius-1 replaces 2/8 with 8/8. The retained center-crop span route
replaces 3/8 with 7/8 but leaves that variant open on BGRA. The retained
nearest-quarter packed-4 leaf replaces 6/8 with 8/8. This is a current-source
projection, not a synthetic whole-matrix benchmark:

| Public crate | Methods complete / open with exact cells | Exact variants complete / open | Exact cells `>=1.00x` / `<1.00x` |
| --- | ---: | ---: | ---: |
| color | 0 / 1 | 0 / 1 | 1 / 35 |
| filter | 10 / 5 | 18 / 5 | 126 / 36 |
| geometry | 2 / 7 | 5 / 11 | 56 / 72 |
| mask | 1 / 7 | 1 / 30 | 23 / 135 |
| motion | 4 / 2 | 4 / 3 | 26 / 16 |
| **Total** | **17 / 22** | **28 / 50** | **232 / 294** |

| Kernel family | Decision | Bracket evidence | Effect versus bracket control |
| --- | --- | --- | --- |
| Packed-4 exact-half quotient/remainder SWAR | **Rejected before timing and rolled back** | The arithmetic proof passed all `511 × 511 = 261,121` reachable horizontal-pair-sum states, but the required final no-feature fat-LTO gate failed. The retained packed-4 loop is 21 instructions for two outputs (`10.5/output`); the candidate primary loop is 57 for four (`14.25/output`, `1.357143x` control) and its remainder is 32 for two (`16/output`). The acceptance ceiling was `0.65x` control, or `6.825/output` | LLVM coalesced the source-level `u64` work into 16-byte loads but expanded the carry-free quotient/remainder arithmetic. The linked symbol grew from 781 to 1,212 bytes (`+55.19%`). No timing or OpenCV command ran, and production geometry source was restored byte-exact to SHA-256 `ff102957cef0eb76a1c7d50f749feec3944927d2d53d8c4be3541c5145586be8` |
| Nearest-quarter packed-4 sparse block | **Retained; exact variant complete and frozen** | The final all-eight-format saved-binary control/candidate/control bracket contains 168 timed rows, seven samples per cell per leg, byte-identical manifests/canonical inputs, and identical semantics/output checksums. Frozen OpenCV 5 was reused under manifest pin `63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`; C++ and OpenCV were not executed. All eight exact cells win at OpenCV/Eidos geomean `1.301643695x`, range `1.085213705x`–`1.560153627x`. RGBA is `1.498027408x` and BGRA `1.560153627x`, closing both accepted-seal losses | Timestamp-interpolated control/candidate is `1.200897624x` across all eight cells and `2.047084715x` across RGBA/BGRA (`2.050262652x`/`2.043911703x`). Luma is `0.992054663x` and packed-3 is `1.011990095x`, consistent with their control-identical linked loops. A safe factor-four packed-4 leaf emits eight outputs per backedge from sparse dword loads with no hot call, bounds/panic edge, spill, multiply/divide, or per-output branch; total `.text` grows 448 bytes. The first draft exposed and rejected an outlined-helper luma regression before refinement; splitting the three generic scalar pixel widths restored luma/packed-3 and factor-two loop shapes exactly. The no-feature geometry suite passes 163/163, focused maximal desktop profiles pass 3/3, and AArch64 NEON+SIMD+Rayon checks |
| Sharpen fixed-mode blend | **Retained and archived; subsection complete** | The corrected fresh OpenCV 5 final seal is 4/4 exact, 4/4 faster, and has declared-FourCC OpenCV/Eidos geomean `1.769808x` (range `1.642301x`–`1.874543x`). The preceding candidate reused the frozen reference with `cxx_invoked=false`, `run_opencv=not_run`, and all four OpenCV checksums matched. The current runner promotes both variants and all four cells into the exact partition | Adjacent control/final Eidos geomean `3.365855x`; every cell improved `3.168359x`–`3.761918x`. Fixed-mode selection moved outside the pixel loop, LLVM now emits three 8-pixel scalar-profile vector loops, and fixed/general scalar, SSE2, and NEON blends use nearest-even rounding. All 65,536 byte input pairs per fixed mode were checked; 1,412 tests passed across all 8 desktop profiles, and all 4 AArch64 NEON combinations type-check |
| Shifted grayscale arithmetic scalar series | **Retained; material losses closed, family has 11 close cells** | The frozen-reference I9 family verification covers all 100 format/output cells; provenance records `opencv_execution_intent=canonical-reuse`, `cxx_invoked=false`, and `run_opencv=not_run`. All 100 Eidos checksums and semantic fields match I3. OpenCV/Eidos is `1.170650x` over 40 exact cells with 29 wins and 11 close losses, `1.021952x` over 30 native/NV12 cells with 19 wins, `1.759613x` over 10 YUYV cells with 10 wins, and `0.517100x` over the 60 packed conversion-semantics cells. The worst exact miss is `0.969299x`; no material exact loss remains. Packed conversion work remains open and is not mislabeled exact. No fresh subsection OpenCV seal was run | Original-control/I9 is `1.096291x` over all 100 cells and `1.247666x` exact; I3/I9 is `1.032599x` all and `1.070667x` exact. I3 retains the one-call tight Native/NV12 plane route. I4 adds an exact 32-byte raw AbsDiff loop; I6 gives saturating-add and max exact 64-byte loops while keeping subtract compact; I9 enables the same 64-byte shape only for min. The public facade remains format-native and mode-generic. Backend metrics now match actual scalar, SSE2, SSSE3, AVX2, NEON, and Rayon routes, including mixed, packed non-AbsDiff, and zero-threshold scalar cases. Rejected I5/I7/I8 evidence records subtract instability and final-LTO YUYV layout sensitivity rather than hiding those tradeoffs. All eight desktop workspace-library profiles passed 15,983 tests with zero failures; all four AArch64 NEON combinations plus the NEON mask-test harness type-check |
| Fixed threshold scalar series | **Retained and archived; material exact losses closed, subsection frozen** | The one final 60-cell run reused the immutable 1,390-cell OpenCV 5 reference; provenance records `opencv_execution_intent=canonical-reuse`, `cxx_invoked=false`, `run_opencv=not_run`, and successful 60-cell subset validation. Declared exact work is 20/24 wins at `1.685481x`; all 9 physical exact cells win at `1.974183x`. YUYV is 6/6 at `7.000702x`. The four declared exact misses are native layout aliases from `0.956137x` to `0.987587x`; no material exact loss remains. Packed conversion-nonparity is `0.934014x` declared and `0.997865x` physical: all RGBA/BGRA cells win, while packed-3 remains about 18% behind. No fresh OpenCV run was made | Eidos old/new is `2.442743x` over all 60 cells, `1.753748x` exact, `7.923696x` YUYV, and `3.046619x` packed. A fixed-stride safe `step_by(2)` leaf replaces YUYV pseudo-gathers; exact-sliced BPP3 chunks and one private endian-explicit BPP4 word leaf replace the hot bounds-heavy four-pixel unroll behind the same facade. Final LTO has zero hot bounds/panic edges, a 12-instruction YUYV vector loop, four isolated packed leaves, byte-identical native code, and a packed facade reduced from 3,015 to 762 bytes. Level-zero and rejection telemetry are truthful. Exhaustive row tests cover all 256 levels and widths 0–129; all eight desktop frame/mask profiles passed, and all four AArch64 NEON combinations type-check |
| Local min/max/range 5x5 scalar series | **Retained; material exact losses closed, family has 7 close aliases** | The sole final 60-cell family verification reused the immutable OpenCV 5 reference; provenance records `opencv_execution_intent=canonical-reuse`, `cxx_invoked=false`, `run_opencv=not_run`, and successful 60-of-1,390-cell validation. The no-feature/native-codegen result is 17/24 declared exact wins at `1.317889x`, 6/9 physical exact wins at `1.431288x`, and 53/60 all-work wins at `1.518005x`. All 36 packed conversion-nonparity cells win at `1.668027x`. The seven declared exact losses are `0.957397x`–`0.996581x`; the three physical losses are `0.981023x`–`0.989122x`, so no material exact loss remains | Versus the immediately preceding measured binary, Eidos improves `1.085519x` over all 60 cells and `1.173528x` over the 24 exact cells; physically weighted Min and Max improve 14.31% and 14.78%, while the unchanged Range control moves −2.04%. A worker-local six-row ring now refills only newly exposed rows, stores extrema in safe 64-byte-aligned/padded rows, and emits two output rows together. Native/NV12 Min and Max dispatch once at the facade into const-specialized callbacks; linked code has separate 2,333-byte callbacks, 429-byte populate leaves, and four independent 128-byte vertical chains with only 0.36% total `.text` growth. The public one-call facade, derived-format route, odd tails, Rayon worker isolation, and source/padding guarantees remain intact. Five portable, five native, and six native+Rayon targeted tests pass |
| Flip and rotate-180 scalar reversal series | **Retained and archived; timing frozen until backend work or final seal** | The sole accepted 32-cell family verification reused the immutable OpenCV 5 reference; provenance records `opencv_execution_intent=canonical-reuse`, `cxx_invoked=false`, and `run_opencv=not_run`. All 32 exact checksums match. Declared work is 19/32 wins at `1.010555x`; physical-layout-dealiased work is 14/20 wins at `1.035795x`. Vertical is 8/8 at `1.170928x`; horizontal is 6/8 at `1.016574x` with all six packed formats winning. Flip-both is 2/8 at `0.930419x`, and rotate-180 is 3/8 at `0.941656x`. The 13 strict losses comprise three close and ten material cells | Eidos old/new is `1.213070x` over all 32 cells. Tight flip-both/rotate spans, direct reversed-row vertical copies, luma word loops, exact RGB24 reverse-source blocks, and grouped packed-3/packed-4 horizontal tiles remain behind the existing facade. A forward RGB24 experiment was rejected after its first completed family verification exposed the regression; the corrected route was then verified once and frozen. Exhaustive stride/tail/tile tests cover all eight formats, 1,250 desktop geometry tests passed across all eight feature profiles, and all four AArch64 NEON combinations type-check |
| Quarter-turn scalar transpose series | **Retained; packed-3 parity closed, timing frozen until vector work or final seal** | The sole 16-cell family comparison reused the immutable OpenCV 5 reference and records `cxx_invoked=false` and `run_opencv=not_run`. All 16 exact checksums match. It moved the family from 3/16 to 10/16 wins; the formal run is `0.851355x` declared and `0.856619x` physical. A later saved-binary packed-4 traversal A/B did not rerun the comparison; its diagnostic frozen-reference join is `0.857313x` declared and `0.875318x` physical, still 10/16 wins. All eight packed-3 cells now win. The remaining six material losses are four luma aliases and rotate-270 RGBA/BGRA | Current-bracket Eidos old/new is `1.201871x`. Direct 32-row bands route to paired 8x8 luma, 4x4 RGB24, or 4x4 packed-4 scalar tiles with exact arbitrary tails and optional Rayon. Consolidating RGB24 tile rows shrank clockwise/CCW kernels by 616/409 bytes. Forward packed-4 CCW bands improved both target cells about `1.065x` despite slower unchanged controls. A much smaller single-luma kernel lost all four cells at `0.894626x`; paired packed-4 tiles more than doubled CCW code and were rejected before timing. All eight desktop profiles passed 1,270 geometry tests; four AArch64 NEON combinations plus the maximal test harness type-check |
| Center-crop validated visible-window copy | **Retained and archived as a partial scalar improvement; subsection remains open on BGRA** | The sole permitted saved-binary Eidos control/candidate/control bracket contains 168 valid sample rows: eight exact cells, seven samples per cell per leg, byte-identical manifests, and matching semantics and output checksums. Every cell is faster than both controls; timestamp-interpolated and plain geometric control/candidate are both `1.141480728x` (range `1.068138876x`–`1.313522958x`). The trust-pinned frozen OpenCV 5 join is 7/8 wins at `1.099013723x` (range `0.979312913x`–`1.279772140x`). BGRA is the sole miss at `0.979312913x` (`127,939.667 ns` candidate versus `125,292.968 ns` OpenCV), so the aggregate win does not mark scalar work complete. OpenCV/C++ was not compiled or executed | Summed medians fall from control A/B `0.818076152/0.797178878 ms` to `0.726655832 ms`; frozen OpenCV sums to `0.775852387 ms`. A reusable `eidos-frame` rectangular visible-plane copier sits behind the unchanged crop facade and shared bandwidth-bound Auto/Rayon scheduler. Its non-constructible validation token holds both borrows and their alias/read/write proof; all eight direct layouts share the same route with unchanged error precedence and metrics. The final static gate passed 342 no-feature tests with one intentionally ignored proof, 52 focused Rayon tests, and AArch64+Rayon checking. Aggregate linked `.text` grew only 0.318672%, while the sole strided hot backedge became a two-row bulk-copy loop with no accessor, bounds/panic/error edge, or per-pixel fallback |
| Channel-order conversion | **Retained** | 36/36 exact checksums; OpenCV/Eidos geomean `0.767891x`; 4 wins, 32 losses | Eidos old/new geomean `1.233438x`; net +3 target cells: four crossed upward and one crossed downward |
| Channel-order unchecked fixed-word access | **Retained and archived; family still open** | 36/36 exact checksums; the frozen OpenCV 5 reference was reused with `cxx_invoked=false` and `run_opencv=not_run`; OpenCV/Eidos geomean is `0.776850x`, with 12 wins and 24 losses | Immediate control/candidate geomean `1.090792x`; 31/36 cells improved. Every affected cell improved: packed-3 swap `1.083329x`, add-alpha `1.214639x`, swap-add-alpha `1.466823x`, and swap-drop-alpha `1.009590x`. One-time clipped-row proofs now feed unchecked unaligned fixed-word access, removing hot bounds machinery and enabling better LLVM codegen without changing the facade or format routes. The hot channel row shrank from `0x1229` to `0x1164` bytes and total `.text` by 232 bytes. All 8 desktop profiles passed 722 tests and all 8 AArch64/NEON profile checks passed |
| Channel-order tight whole-plane span | **Rejected after one joint Eidos-only A/B/A bracket** | All 36 channel cells remained checksum-exact. The candidate improved 23/26 affected non-copy cells at `1.009776x` geomean, but lost `RGBA→RG24` at `0.975159x`, `BGRA→BG24` at `0.986278x`, and `BGRA→RGBA` at `0.885990x`; the last was slower than both controls. Frozen OpenCV/candidate was only 1/26 on the affected set at `0.692552x`. The per-cell rule rejects the aggregate gain | The static gate itself passed: tight and strided local leaves were inlined without hot spills, calls, or bounds edges, and aggregate text grew only 0.3514%. That evidence does not override measured regressions. No second timing run was made and OpenCV was not compiled or executed |
| Packed YCbCr layout-static tight spans | **Rejected before timing and rolled back** | The preflight stopped on the required final no-feature fat-LTO gate. Both eight-pixel-unrolled leaves remained scalar, each retained 37 `imul` instructions, neither emitted packed multiply-add/vector arithmetic, and the forward leaf spilled heavily. The reverse/forward functions were `0x84f`/`0x910` bytes, while the simpler draft had already grown aggregate YCbCr text by 34.49% | Only the worst physical `Rgb→Bgra` forward and `Rgb→Bgr` reverse routes were attempted; failure of either was defined to reject expansion to the remaining layouts. No correctness timing or OpenCV run followed the static failure. All scoped source was restored, and the restored no-feature color crate passes `cargo check` |
| Channel-order exact 24-byte swap block | **Rejected and rolled back** | 36/36 exact checksums; canonical OpenCV was reused rather than rerun | The three-load/three-store non-overlapping eight-pixel transform was algebraically exact and had no hot bounds branches, but all eight packed-3 swap cells regressed; retained/candidate geomean `0.750305x` |
| Channel-order exact four-pixel alpha-drop block | **Rejected and rolled back** | 36/36 exact checksums; canonical OpenCV was reused rather than rerun | All eight affected cells regressed. Retained/candidate geomean was `0.956648x` for unchanged-order drop and `0.619348x` for swap-drop, so LLVM's existing auto-vectorized overlapping-store loop remains |
| Box blur 7x7 narrow reciprocal | **Retained** | All 20 format cells measured; 8/8 exact checksums and zero unexpected mismatches; 14 wins, 6 packed losses; OpenCV/Eidos geomean `1.127312x` | Control/candidate geomean `1.369440x` over all formats (`1.565343x` exact, `1.252656x` non-exact); every cell improved by at least `1.2376x` and 14 crossed `1.00x` |
| Box blur 5x5 six-row contiguous row-pair kernel | **Retained and archived; exact subsection complete and frozen** | The sole final 20-cell comparison reused the immutable OpenCV 5 reference; provenance records `compile_cpp=not_run`, `cxx_invoked=false`, `run_opencv=not_run`, and successful trust-pinned 20-of-1,390 selection. All eight exact checksums match and win at OpenCV/Eidos geomean `1.198974x` (range `1.027021x`–`1.809325x`). Declared work is 12/20 wins at `0.952564x`, physical-layout work is 5/7 at `1.017017x`, and only the eight packed-3 conversion-plus-filter cells remain below parity | Saved current-control/development-candidate exact geomean is `1.069659x` with all eight exact cells improved; all-cell geomean is `1.033772x` with 16/20 improved. The four packed-4 aliases give back `0.14%`–`1.32%` but remain `3.70%`–`4.75%` faster than OpenCV, so no format-specific exception was added. Tight destinations now share four middle horizontal sums across two output rows using a six-row ring; strided destinations keep the unchanged five-row fallback. Linked baseline code handles eight pixels with six source loads, two reciprocal pipelines, and two stores with no hot spills, calls, bounds edges, or division. Scalar tests are 170/170, five desktop profiles are 925/925, and all three AArch64 NEON checks pass |
| Box blur 3x3 sliced row-pair kernel | **Retained and archived; exact subsection complete** | The sole final 20-cell comparison reused the immutable OpenCV 5 reference; provenance records `cxx_invoked=false` and `run_opencv=not_run`. All eight exact checksums match and win at OpenCV/Eidos geomean `1.516888x`; the declared result is 12/20 wins at `1.083635x`, while the physical-layout-dealiased result is 5/7 wins at `1.171751x`. The only losses are eight packed-3 conversion-plus-filter cells | Original-control/final Eidos geomean is `1.292293x`; all 20 cells improved, including `1.552673x` exact and `1.183530x` over derived formats. Radius one now shares four source rows across two destinations, writes tight contiguous destinations directly, and gives LLVM whole-interior equal-length slices that produce a clean 16-lane SSE2 scalar-profile loop. Strided/external destinations retain the safe pending-row fallback behind the same facade. All eight desktop profiles passed 176 targeted tests with zero failures and all four AArch64 NEON combinations type-check |
| Gaussian binomial 5x5 current-state seal | **Production candidate rejected; exact subsection complete and frozen** | The sole final 20-cell comparison reused the immutable OpenCV 5 reference; provenance records `compile_cpp=not_run`, `cxx_invoked=false`, `run_opencv=not_run`, and a successful 20-of-1,390-cell trust-pinned subset validation. All eight exact checksums match and win at OpenCV/Eidos geomean `1.577183x`; all declared work is 12/20 wins at `1.204783x`, and packed conversion-nonparity is 4/12 at `1.006762x`. Native/NV12 is 6/6 and YUYV is 2/2; the eight remaining losses are all packed-3 conversion-plus-filter cells | A fresh current-worktree rollback/candidate A/B/A bracket rejected the paired-row candidate: it lost all 20 cells at control/candidate geomean `0.936902x`, including `0.896648x` exact. Production Gaussian code was restored byte-for-byte to SHA-256 `59d8e75642412620e4d305d7aceac8e4dafd1e5e7d3261b27ef63d8a9fbeac80`; the final runner binary is byte-identical to that rollback control. The retained cross-layout scratch-reuse regression test passes under all five desktop feature combinations, all three AArch64 NEON checks pass, and the complete scalar filter suite is 168/168. The exact crossing comes from already-retained shared luma/frame improvements, not from an unproven Gaussian kernel change |
| Gaussian binomial 3x3 contiguous row-pair kernel | **Retained; exact subsection complete and frozen** | The clean final 20-cell comparison reused the immutable OpenCV 5 reference after all concurrent build work stopped; provenance records `compile_cpp=not_run`, `cxx_invoked=false`, `run_opencv=not_run`, and successful trust-pinned 20-of-1,390 selection. All eight exact checksums match and win at OpenCV/Eidos geomean `1.388014x` (range `1.148855x`–`2.349937x`). Declared work is 12/20 wins at `1.044745x`: native/NV12 is 6/6, YUYV 2/2, packed-4 4/4, and only the eight packed-3 conversion-plus-filter cells remain below parity. The first attempted formal directory is rejected because concurrent feature-profile builds visibly distorted alias timings | Saved current-control/final Eidos geomean is `1.450499x` over all 20 cells and `1.877579x` exact; every cell improves (`1.017933x`–`2.930288x`). Tight destinations now emit two rows from four source rows, sharing the two middle rows while preserving the existing one-call facade and strided fallback. The linked baseline-x86 loop handles 16 pixels with exactly 12 source-vector loads and two stores, no spills, hot calls, panic edges, or loop-carried pixel dependency; its horizontal-first revision is 95 instructions, 13 fewer than the rejected spilling draft. A new all-format/alias/layout-transition regression exercises odd/even and tiny contiguous shapes; scalar tests are 169/169, five desktop profiles are 920/920, and all three AArch64 NEON checks pass |
| Hysteresis paired state/output plus fixed ternary bitplanes | **Retained; exact subsection complete and frozen** | The sole final 20-cell comparison reused the immutable OpenCV 5 reference; provenance records `compile_cpp=not_run`, `cxx_invoked=false`, `run_opencv=not_run`, and successful trust-pinned 20-of-1,390 selection. All eight exact checksums match and win at OpenCV/Eidos geomean `2.047125x` (range `1.217901x`–`2.566700x`): native/NV12 is 6/6 at `2.411994x` and YUYV is 2/2 at `1.251552x`. Declared work is 8/20 wins at `0.967506x`; packed conversion-nonparity remains 0/12 at `0.587030x` and stays in the later packed-work gate | The saved Eidos-only control/candidate/control bracket improves all 20 cells at geomean `1.376697x` and the eight exact cells at `1.915867x`. Tight destinations retain the four-state-row/two-output-row route; its invariant is now specialized to ternary `0/1/2` states and lowered through shifted overlapping words into per-byte strong-neighbor and active-state bitplanes. The primary linked loop falls from 5.75 to 1.46875 instructions/output (47 instructions for 32 outputs), with no calls, spills, bounds edges, division, multiplication, or byte equality tests. Strided destinations, odd tails, arbitrary-marker helpers, and the public one-call facade remain unchanged. Scalar frame/motion suites passed 225 tests with one ignored before the final shortest-buffer regression was added and passed; 80/80 focused desktop-profile gates and 10/10 AArch64 NEON/combined gates pass |
| Frame difference whole-plane, fixed-stride YUYV, and packed scalar series | **Retained and archived; exact subsection complete and frozen** | The final comparison reuses the immutable OpenCV 5 reference pinned by manifest SHA-256 `63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`; no C++ was compiled or executed. All eight exact native/NV12/YUYV cells match checksums and win at OpenCV/Eidos geomean `1.746992x`. The 12 packed RGB/BGR/RGBA/BGRA cells also win on timing at `1.081549x` (range `1.063286x`–`1.109565x`), but their Eidos/OpenCV checksums differ because the declared comparison includes different luma-conversion rounding; they remain conversion-semantic nonparity. All 20 declared timings win at `1.310219x` without inflating the exact count | Tight encoded sources now expose their contiguous luma plane once, YUYV reuses the shared fixed-stride-two scalar arithmetic, and packed same-layout inputs use strict-threshold-specialized scalar leaves behind the unchanged one-call facade. The packed result improves `3.208171x` over the preceding Eidos control and is stable against the diagnostic v3 binary at `0.998102x`. Exhaustive packed tests cover all 256 thresholds, every difference mode and channel order, clean/dirty blocks, tails, alpha independence, fractional-luma floors, guards, and source integrity. Final no-feature suites pass 173 frame tests (one ignored) and 67 motion tests; x86, portable-SIMD, Rayon, and combined targeted profiles pass, while AArch64 Cortex-A76 scalar+SIMD+NEON+Rayon test targets type-check through the proper cross-target `cargo check` gate |
| Mask-combine tight-plane scalar pass 1 | **Retained and archived; family still open** | The sole formal 16-cell run reused the immutable OpenCV 5 reference with its required manifest pin; provenance records `compile_cpp=not_run`, `cxx_invoked=false`, and `run_opencv=not_run`. All 16 R8/GREY input/output cells are exact checksum matches. OpenCV/Eidos is 0/16 wins at `0.914423x`, range `0.814667x`–`0.972781x`; AND is `0.898927x`, OR `0.897072x`, Subtract `0.918443x`, and XOR `0.944028x`. Four losses are close and 12 material, so no projected parity count changes | Fresh-seal source/final Eidos geomean is `1.085000x`; all 16 cells improve `1.015496x`–`1.151879x`. The facade now passes validated leases directly to one tight serial whole-plane call, removes redundant layout walks, and outlines the strided/Rayon fallback. Exact arbitrary-nonzero AND uses unsigned minimum, while all modes use fixed 64-byte scalar blocks that lower to four baseline vectors per block. The public call, arbitrary-nonzero semantics, formats, strided behavior, and Rayon routing remain intact. A 128-byte block and canonical-only raw route were rejected. The full 745-test scalar mask suite, targeted desktop feature combinations, and NEON/combined AArch64 checks pass |
| Shared packed-3 luma 8+4-byte SWAR leaf | **Rejected before timing and rolled back** | The packed-luma oracle suite passed 14/14, but the linked no-feature codegen gate failed, so neither Eidos nor OpenCV was benchmarked. The same safe source shape is independently preserved as a rejected isolated candidate in the fixed-threshold archive | The leaves shrank from `0x4a8/0x4ab` to `0x251/0x237`, but their hot loops became roughly 78–86 scalar instructions per four outputs with six callee-saved pushes, versus the control's roughly 96–105 SSE2 instructions per 16 outputs and one 16-byte store. Production `mask_morphology.rs` was restored byte-exact to SHA-256 `0acf8273a7e8ce61e4473a44aef2045b8f6a5430781175ac96714a8b6734f581` |
| Median 3x3 min/max middle selection | **Retained and archived; family still open** | All 20 cells measured; 8/8 exact checksums; zero unexpected mismatches; OpenCV/Eidos geomean `0.548430x` overall and `0.523595x` exact; 0 wins | Stable adjacent control/candidate geomean `1.116288x` overall (`1.227725x` exact, `1.047675x` non-exact); every cell improved by `1.018167x`–`1.525765x`, with no target crossings |
| Linear-double packed-3 outlined carry reuse | **Retained and archived; family still open** | 8/8 exact checksums in both saved-binary brackets; canonical OpenCV was reused rather than rerun; retained OpenCV/Eidos geomean `0.609913x`, with 0/8 target wins | Isolated I0/I1 geomean `1.052256x`; all four packed-3 aliases improved `1.101520x`–`1.107498x`; independent repeat improved them `1.095512x`–`1.101425x`, while unchanged controls showed no reproducible loss. The leaf shrank from 2,527 to 1,858 bytes and full geometry tests passed all 8 desktop feature profiles plus AArch64 checks for all 4 NEON profiles |
| Linear-double packed-3 safe fixed chunks | **Retained and archived; family still open** | 8/8 exact checksums in both saved-binary brackets; canonical OpenCV was reused rather than rerun; retained OpenCV/Eidos geomean `0.655833x`, with 0/8 target wins | I1/I2 geomean `1.075288x`, with packed-3 aliases improving `1.152722x`–`1.157008x`; independent repeat was `1.076195x` overall and `1.157228x`–`1.163237x` packed-3. The leaf shrank from 1,858 to 1,103 bytes, its loop has no bounds branches, and the full 8 desktop + 4 AArch64 feature gate passed |
| Linear-double packed-4 outlined safe chunks | **Retained and archived; family still open** | 8/8 exact checksums in both saved-binary brackets; canonical OpenCV was reused rather than rerun; retained OpenCV/Eidos geomean `0.677170x`, with 0/8 target wins | Outline/candidate geomean `1.025892x`, with RGBA/BGRA improving `1.104536x`/`1.105074x`; independent repeat was `1.025315x` overall and `1.103985x`/`1.103773x` packed-4. The leaf shrank from 3,077 to 2,350 bytes, LLVM auto-vectorized the exact-chunk body on scalar x86_64, and the full 8 desktop + 4 AArch64 feature gate passed |
| Linear-double luma-u16 / packed-4 compression final | **Retained; exact-2x scalar subsection complete and frozen** | The sole final eight-cell Eidos run reused the immutable 1,390-cell OpenCV 5 corpus; provenance records `target-cpu=native`, `cxx_invoked=false`, `compile_cpp=not_run`, `run_opencv=not_run`, and successful 8-of-1,390 selection. All eight checksums are exact and all eight formats win. OpenCV/Eidos geomean is `1.698266x`, ranging from `1.197022x` for BG24 to `2.557389x` for R8 | The paired-luma loop now uses exact eight-interval `u16` blocks and falls to 65 default / 53 native instructions with no hot calls or stack traffic. Packed-4 uses two-stage butterfly byte compression; its default leaf shrinks from `0x92e` to `0x802` (`0x5df` native). Packed-3 stays at the retained `0x44f` / `0x86e` leaves. Eight desktop profiles passed 1,282 geometry tests, the forced large exact-2x Rayon path passed in all four Rayon profiles, and four AArch64 NEON combinations type-check |
| Shared exact-half Area/Linear scalar kernels | **Retained and archived; native-codegen improved, default-target subsection open** | The native-target 16-cell formal run reused the immutable OpenCV 5 corpus and records `cxx_invoked=false`, `compile_cpp=not_run`, and `run_opencv=not_run`. It is formally 15/16 declared wins at `1.236788x` and 10/10 physical-layout wins at `1.259639x`: Area is 8/8 at `1.236075x`, while Linear is 7/8 at `1.237502x`. The BGR3 saved-binary diagnostic is supportive at `1.041775x`, but its directory lacks its own command, binary, and provenance, so it is not substituted for the formal `0.988843x` cell. The required default-target seal is 24/24 exact but only 2/8 Area wins at `0.898308x` and 3/8 Linear wins at `0.915039x` | BPP1 gives native LLVM a 17-instruction, 16-output AVX2 loop and AArch64 an `ld2/uaddl/uaddw/rshrn` scalar-profile form. BPP3 uses an exhaustive exact pair-floor/parity packed-byte identity; BPP4 keeps its winning shape. Four further safe default-target packed-3 ideas—quarter/remainder SWAR, direct four/eight-output blocks, exact 4+2-byte loads, and rounded-average recognition—were rejected before timing: none beat the retained 86-instruction/four-output loop or its `14.3`-cycle Zen 3 throughput model. Production source was restored byte-exact. All eight desktop profiles and four AArch64 combinations pass |
| Nearest-half paired packed-3 scalar leaf | **Retained and archived; default-target subsection complete and frozen** | The authenticated default-target 24-cell seal isolates Nearest at 8/8 exact wins and `1.956662x`, ranging from `1.071825x` to `3.396941x`; provenance records no default features, `target-cpu=default`, canonical reuse, and no C++ compile or OpenCV execution. The earlier native-codegen run is also 8/8 at `3.543047x`. Packed three-byte aliases are `2.053529x`–`2.164442x` at the default target and `2.380060x`–`2.424191x` native | The same facade now routes BPP3 tails to a safe 12-source-byte/six-destination-byte leaf. Native code falls from 26 instructions with hot bounds edges for one output to 76 instructions for 16 outputs (`4.75/output`); default falls to `5.5/output`. Winning BPP1/BPP4 loops are instruction-identical to control. Direct and facade oracles cover every tail, packed alias, stride padding, guard, source-integrity, and route metric case; eight desktop profiles pass 1,314 tests and four AArch64 combinations type-check |
| Linear-double packed-3 four-interval tile | **Rejected before timing and rolled back** | Exact row/oracle, alias, tail, guard, and exhaustive arithmetic tests passed, but the linked-code gate failed; no benchmark or OpenCV command ran | The default leaf grew from `0x44f` to `0x194b`, reached 76.25 instructions per interval, and incurred 44 hot stack accesses. Native reached 36 instructions per interval but grew to `0x1e26` with 56 hot stack accesses. A two-interval retry was skipped because LLVM would likely reconstruct the same widened spill graph; production packed-3 was restored to the retained leaves |
| Dense nearest-Clamp remap scalar series | **Retained and archived; family still open** | Final run is 8/8 exact; frozen OpenCV 5 was reused with no C++ compile or OpenCV execution; OpenCV/Eidos geomean improved from the fresh-seal `0.284539x` to `0.616409x`, with 0/8 target wins | Original/final Eidos geomean `2.233513x`, every format improved `2.069893x`–`2.597391x`; the final increment over the checked-quantizer state is `1.156355x`. Retained work fuses round/Clamp/non-finite checks, reuses exact coherent-y intervals, uses an exact Q24 quantizer, and specializes packed-3 interior quantization plus a 2+1-byte copy behind the same facade. All 8 native feature profiles passed 1,228 tests; 5 AArch64 NEON/combined typechecks passed |
| Dense nearest remap coordinate arrays/run copies | **Rejected and rolled back** | Exact outputs, but Eidos old/new geomean `0.675907x` | The two-pass 128-point coordinate arrays and run-copy machinery made the candidate about `1.48x` slower; the later retained series keeps a fused one-pass loop |
| Dense nearest remap sequential-x predictor | **Rejected and rolled back** | Both timed candidates were 8/8 exact and reused the frozen 1,390-cell OpenCV reference; provenance records `cxx_invoked=false` and `run_opencv=not_run` | The initial checked predictor lost all formats at I5/candidate geomean `0.858465x`. Moving sampler construction out of the wide-image branch and outlining predictor misses improved codegen but lost all formats at `0.842049x` (range `0.819857x`–`0.904489x`). Production was restored byte-exact to nearest-Clamp SHA-256 `41f8a5b4560e27867ce40739084aecb0f86dbaaa507811011e9e6bc4b58d7046` and remap-sampling SHA-256 `78b283b8aa35dc0ca92d76dcb7f4dabccc8448fbc29e767c1df92d7c31450ead` |
| Packed binary morphology | **Rejected and rolled back** | 56/56 exact outputs, but Eidos old/new geomean `0.747801x` | Every measured variant regressed |
| Binary morphology direct byte-word row kernel | **Rejected and rolled back** | The frozen OpenCV reference was reused for the six-cell R8 sentinel; all outputs were exact. A second straight-line-load revision also preserved all six control checksums | Three/five vertically reduced source words plus byte-lane carry shifts looked attractive statically, but scalar canonicalization dominated. The first changed-operation control/candidate geomean was `0.293059x`; splitting full words from the tail and forcing fixed 3/5 loads only recovered it to `0.309903x`. The release closure remained 15,247 bytes, so production was restored byte-exact |
| Binary morphology canonical-input packing branch | **Rejected and rolled back** | Public arbitrary-nonzero tests passed and all six R8 sentinel checksums matched the control | Detecting canonical 0/255 lanes before bit compaction lost every sentinel cell; control/candidate geomean `0.904476x`, range `0.871953x`–`0.930533x`. The branch and transition test cost more than the saved normalization |
| Binary morphology row-hot packed publish | **Rejected and rolled back** | Packed radius-1/radius-2 facade, format, arbitrary-nonzero, padding, metrics, and configurable-kernel tests passed; all six R8 sentinel checksums matched control | Publishing each packed output row immediately instead of rereading a completed packed image lost at control/candidate geomean `0.973375x`, range `0.950616x`–`0.997104x`. The existing full-image pass remains. Facade and packed-kernel sources were restored byte-exact to the fresh-seal snapshot |
| Median 3x3 fixed sorted-column tile | **Rejected before timing and rolled back** | Correctness passed, but the required release codegen gate found scalar byte loads and compare/cmov groups instead of packed min/max and stores | A known scalarized candidate was not promoted to a misleading Myra timing run; production hashes were restored |
| Median 3x3 full-row sorted-rank planes | **Rejected after one diagnostic Eidos-only A/B/A bracket and rolled back** | The 20-cell bracket emitted 420 valid sample rows with seven samples per cell and matching output bytes across all legs. OpenCV 5 was neither compiled nor executed; the immutable reference was joined only after the decision. Candidate versus interpolated control was `1.003589x` by geomean but increased summed medians from `68.225 ms` to `68.255 ms`; exact work was `1.016956x`, native `1.015371x`, NV12 `0.999677x`, YUYV `1.037765x`, and packed `0.994776x`. Because the saved control binary lacks an exact paired source snapshot, this bracket is explicitly diagnostic rather than acceptance-grade | The linked scalar-profile loops passed the intended static gate: the vertical sorter plus selector fell from 68 to 49 instructions and from 30 to exactly 18 packed min/max operations, with 12 loads, four stores, no hot stack traffic, calls, byte work, or reconstruction shifts. Full-row scratch traffic erased that static gain in practice, so no second timing run was made. Correctness, all ten layouts, Rayon behavior, desktop feature checks, and AArch64 GNU/musl plus Armv7 cross-checks passed before all production source was restored byte-exact to the retained Median 5x5-era hashes |
| Median 3x3 adjacent-output-row scalar route | **Rejected before timing and rolled back** | The candidate passed 176/176 no-feature filter tests and produced an otherwise clean 32-output linked loop: eight source-vector loads, two stores, 48 packed min/max operations, and no hot calls, spills, bounds edges, scalar byte networks, or threshold work. The binding static model nevertheless failed: the retained loop normalizes to 106 instructions per 32 outputs, while the candidate needs 114 (`+7.55%`, instruction-only speedup `0.929825x`). No Eidos timing or OpenCV command ran | Even a deliberately optimistic projection from retained immutable data reached only `1.225154x` over all 20 cells and `1.352672x` over the eight exact cells, below the required `1.8x` aggregate and `2.2x` every-exact-route gates. The accepted Speckle loop remained shape-identical, candidate source was removed, and all four scoped production files were restored byte-exact before 174/174 post-revert tests passed |
| Speckle radius-1 adjacent-output-row scalar route | **Retained; exact subsection complete and frozen, packed work remains open** | The sole joint saved-binary Eidos control/candidate/control bracket contains 1,176 valid sample rows: 56 cells, seven samples per cell per leg, byte-identical manifests, and matching Eidos checksums/semantics. All eight changed native/NV12/YUYV cells are faster than both controls and beat the immutable OpenCV 5 corpus at `1.373086x` geomean (range `1.172538x`–`2.065556x`). The 12 packed cells are unchanged conversion-semantic work and are not mislabeled exact. OpenCV and C++ were not run | Interpolated control/candidate is `1.329147x` over the eight changed cells (range `1.289822x`–`1.351414x`). Exact radius-one Clamp dispatch emits two destinations from four source rows; YUYV uses a worker-local four-row luma ring, odd tails retain the single-row kernel, and Rayon uses the existing safe row-pair executor. The linked 32-output loop has 135 instructions, 54 packed min/max operations including thresholding, eight image loads, two stores, one backedge, no hot calls/bounds/rank traffic, and one spill pair. Scalar and feature-focused verification passed 219/219 test executions, with AArch64 NEON/Rayon combinations type-checking |
| Speckle radius-1 cardinal/rank preflight series | **Rejected before timing and rolled back** | Exact row oracles passed for the safe candidates, but five linked shapes failed the static cost gate and a sixth bounds-hoisting attempt was rejected by `unsafe_code = "deny"` before it could build. Neither Eidos nor OpenCV was timed | The best safe shape vectorized at 16 lanes and reduced weighted instructions by only 11.65%, while increasing image loads by 47.20% and conditional branches from one to about 7.35 per block at Myra's 52.100176% clean-block rate. Dirty blocks still needed nine loads, 33 min/max operations including thresholding, and seven bounds checks. Production `local_3x3.rs` and `median_speckle/mod.rs` were restored byte-exact to SHA-256 `be561339f4022987bc2c579f9ebcac6e049b7b8dba90f46201db8c0ad8ca3f17` and `3da82616387ad99d4bc226ef0bd5c5298ad3fbd3fe80f88b2c19ba7fbe854e5a` |
| Linear-double packed-3 paired rounding numerator | **Rejected before timing and rolled back** | Exhaustively bit-exact for all 1,042,441 reachable scalar top/bottom sums and passed packed facade tests, but the fat-LTO codegen gate failed | The packed-3 leaf grew from `0x44f` (1,103) to `0x4c9` (1,225) bytes and its hot loop grew rather than falling below the 117-instruction control; no benchmark was run and production was restored byte-exact to SHA-256 `3cfcd39e349ec453a0a885ae1bd57a13063399e91c50e448aecbaf0b478d352d` |
| Linear-double rolling horizontal-numerator cache | **Rejected after one Eidos-only timing run and rolled back** | All eight formats were exact; exhaustive 1,042,441-pair arithmetic, geometry/padding/source-integrity, Rayon crossover, desktop-profile, AArch64-profile, and corrected linked-codegen gates passed. The frozen OpenCV 5 corpus was reused with `cxx_invoked=false`, `compile_cpp=not_run`, and `run_opencv=not_run` | Replacing the retained fused row-pair arithmetic with a reusable `u16` row cache lost all eight cells: control/candidate slowdowns were 64.66%–130.18%, and OpenCV/Eidos geomean fell from `0.677170x` to `0.371500x`. Extra cache traffic and poorer BPP1/BPP3 native codegen overwhelmed the halved horizontal arithmetic. No second timing run was made; all four production files were restored byte-exact |
| Gaussian 3x3 bounds-hoisted interior | **Rejected and rolled back** | Candidate/control Eidos checksums were identical in all 20 cells under the canonical OpenCV compatibility key | Control/candidate geomean `0.345275x`, range `0.205235x`–`0.462376x`; 0/20 improved and 20/20 regressed; summed medians were `73.646/193.844 ms`; production Gaussian source was restored byte-for-byte to SHA-256 `59d8e75642412620e4d305d7aceac8e4dafd1e5e7d3261b27ef63d8a9fbeac80`, while `gaussian_radius_one_scalar_fenceposts_match_oracle_for_all_formats_and_strides` was retained |
| Median 5x5 sorted-column/load-codegen series | **Retained and archived; superseded exact baseline, packed work remains open** | The sole final saved-binary Eidos-only A/B/A bracket measured the preceding retained control before and after the final candidate. OpenCV 5 was neither compiled nor executed; the immutable reference was reused through trust-pinned manifest SHA-256 `63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`. All 420 sample rows, 20 cells, seven samples per leg, semantic fields, and cross-leg output bytes validate. Its frozen-reference join is 2/20 wins at `0.859636x` overall and 2/8 wins at `0.998250x` exact: native is 0/4 at `0.954933x`, NV12 0/2 at `0.944505x`, YUYV 2/2 at `1.152940x`, and packed conversion work 0/12 at `0.778093x` | The route robustly improves all 20 cells over both bracketed controls: `1.420349x` overall, `1.614883x` exact, `1.665389x` native, `1.623436x` NV12, `1.510418x` YUYV, and `1.303860x` packed; summed medians fall from `156.340 ms` to `112.897 ms`. Radius-two Clamp routes through a reusable frame-level sorted-column row kernel with one-time safe validation and private checked raw unaligned loads/stores. The baseline x86_64 scalar-codegen fence is not an optional x86 backend; generic and Arm paths remain available. Linked main-loop work falls from 325 to 192 instructions (`-40.9%`) while preserving the exact 104 packed min/max gates, one spill pair, and no hot calls or shifts. This remains the packed/strided fallback beneath the later tight adjacent-row route |
| Median 5x5 tight adjacent-output-row scalar route | **Retained; exact subsection complete and frozen, packed work remains open** | One saved-binary Eidos control/candidate/control bracket covers the six changed native/NV12 cells and two unchanged YUYV sentinels: 168 valid rows, eight cells, seven samples per leg, byte-identical cell manifests, and matching exact checksums/semantics throughout. The immutable OpenCV 5 corpus was reused at trust pin `63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`; OpenCV and C++ were not executed. Frozen OpenCV/candidate is 8/8 exact wins at `1.081304x` (range `1.008414x`–`1.301550x`); the six changed cells are 6/6 at `1.017959x`. The minimum frozen margin is 0.8414%, so this claim remains explicitly tied to the canonical corpus | Timestamp-weighted interpolated control/candidate is `1.024156x` over all eight cells and `1.033807x` over the six changed cells (range `1.028584x`–`1.040370x`); the sole bracket loss is unchanged YUYV/GREY noise. Tight Native/NV12 sources now dispatch once into a two-output-row driver. Each linked 16-lane vertical block has exactly six source loads, 26 packed min/max operations, ten rank stores, and no vector spill; the retained single-row hot prefix remains byte-identical. Exact proofs cover all 64 binary six-row states and 10,000 deterministic duplicate-heavy byte cases, plus tiny/even/odd borders, tails, scratch fallback, aliases, guards, source integrity, and reuse. Full scalar suites pass 179 frame tests with one ignored and 171 filter tests; 71 focused x86/SIMD/Rayon tests and both AArch64 SIMD+NEON+Rayon test-target checks pass |
| Earlier Median 5x5 scalar-word network | **Rejected and rolled back** | 20/20 cells emitted; 8/8 exact checksums | Eidos old/new geomean `0.117272x`; LLVM's prior array loop auto-vectorized far better |
| Hysteresis scalar-word state classifier | **Rejected and rolled back** | 8/8 exact checksums; same-session rolled-back control retained | Candidate/control geomean `0.725751x` exact and `0.655891x` on the six native cells |
| Quarter-turn luma loop reorder | **Rejected and rolled back** | 16/16 exact checksums; same-session rolled-back control retained | Luma candidate/control geomean `0.459523x`; source locality improved at the cost of much worse destination locality |
| Local-extrema/YUYV retained scratch series | **Rejected and rolled back** | Final v7 was 6/6 exact but lost all six cells; OpenCV/Eidos geomean `0.551909x` and YUYV geomean `0.597671x` | Codegen-sensitive candidates did not produce a stable win; the four source files are restored byte-exact |
| Local-extrema native mode/source-static dispatch | **Rejected and rolled back** | 18/18 affected R8/GREY/NV12 cells were exact in one Eidos-only A/B/A bracket; no OpenCV code was compiled or run | Splitting the 9,667-byte fused kernel into 3,568/3,568/2,358-byte native leaves preserved 16-byte horizontal and 32/32/16-byte vertical XMM loops, but lost all 18 cells: control/candidate geomean `0.979963x` (`0.989504x` Min, `0.991796x` Max, `0.958933x` Range). Production was restored byte-exact to local facade SHA-256 `f7dfd30ae00bfb3062461d8f26698da80a9838860066c3c5f5ef214f4f4f711f` and kernel SHA-256 `a4102165062a9deac7146e3b05d5f712b43be40df29c1853aed924dbe9c455b9` |
| Linear-double earlier mixed/inlined carry attempt | **Rejected and superseded** | 8/8 exact; packed-3 candidate/control `1.167920x`, packed-4 `1.092681x`, but untouched luma `0.936686x` | The luma regression reproduced against two baselines. The later retained experiment first outlined the packed-3 leaf, then changed only that isolated leaf and proved unaffected normalized codegen stable |
| Mask-combine 8-byte SWAR | **Rejected and rolled back** | The prior local bracket reported 16/16 exact checksums, but the raw bundle was lost in a `/tmp` reset | The prior result reported the candidate about `5.48x` slower; production code is restored and exhaustive normalization/tail tests remain |

The retained local 5x5 Min/Max/Range result and its preceding measured
control, paired source snapshots, linked codegen/assembly audits, row-pair
A/B evidence, and exact harness definitions are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-local5-scalar-native-20260727-v1.tar.zst`
(SHA-256
`49f09b7a3bdf842d1ddfefbb9e47612f173d8bf6e76e7da689c156a9b5f79703`).
Its 94-entry inner manifest, outer sidecar, zstd stream, independent
extraction, and stage-to-extraction comparison validate. The frozen OpenCV
corpus is not duplicated; the payload binds it to canonical manifest
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`.

The rejected local-extrema native dispatch A/B/A samples, saved candidate
binary, and before/after codegen audits are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-local5-native-static-rejected-20260727-v1.tar.zst`
(SHA-256
`f784a8a8875f63bd7c7dfb387d0bb3ff531368d84c39359f729e849ac4fba511`).

The shifted grayscale-arithmetic control, I1/I2/I3 matrices, three
saved-binary isolation brackets, source snapshots, codegen binaries, and
tooling are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-shifted-grayscale-arithmetic-scalar-20260727-v1.tar.zst`
(SHA-256
`108813c37d3cfdf324896605380f236ceea1d12b80dc478bd5ba38bc57c26e2f`).
Its 97-file outer manifest, all four inner run manifests, zstd stream, tar
extraction, and retained-source hashes validate.

The incremental I4–I9 series, final 100-cell frozen-reference verification,
saved-binary layout brackets, retained/rejected source, unstripped codegen,
feature-gate logs, and comparison tables are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-shifted-grayscale-arithmetic-scalar-20260727-v2.tar.zst`
(SHA-256
`dba111254ac1080d1c3d41b2fb6f2eaa5aa2ba9ce67cb581de442d4e7963a497`).
Its 156-entry payload manifest, four complete-run inner manifests, zstd stream,
tar listing, extracted payload, and stage-to-extraction comparison validate.

The retained fixed-threshold all-format run, source snapshot, candidate audit,
unstripped final-LTO consumer, symbol/disassembly evidence, and verification
summary are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-fixed-threshold-scalar-20260727-v1.tar.zst`
(SHA-256
`c93640ea025d50f42ef0d901ce0cf82f6a4ac4c059dc89878d97c8b46bb371b4`).
Its 32-entry payload manifest, 16-artifact benchmark manifest, zstd stream, tar
listing, full extraction, and stage-to-extraction comparison validate. The
retained run explicitly records that C++ compilation and OpenCV execution did
not occur.

The retained flip/rotate-180 implementation, accepted and rejected family
verifications, source snapshot, unstripped final-LTO consumer, disassembly,
candidate audit, and feature verification are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-flip-rotate180-scalar-20260727-v1.tar.zst`
(SHA-256
`420bf21def48ced03e0a1bc8584eac523eb693c67c52f357f84b32ec1a5a845c`).
Its 60-entry payload manifest, both 16-artifact benchmark manifests, zstd
stream, tar listing, full extraction, and stage-to-extraction comparison
validate. The accepted run records canonical reuse and no C++ compilation or
OpenCV execution.

The retained quarter-turn scalar series, sole formal family verification,
saved-binary Eidos-only luma and packed-4 brackets, retained/rejected codegen,
source snapshots, and feature proof are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-quarter-turn-scalar-20260727-v1.tar.zst`
(SHA-256
`a09dfadd327ad0aec93904033c2b2b741166175a6759b466ae05fd93df7bdc19`).
Its 85-entry payload manifest, 16-artifact formal-run manifest, both A/B CSV
manifests, zstd stream, tar listing, full extraction, and stage-to-extraction
comparison validate. OpenCV was not executed. The one formal comparison used
canonical reuse; subsequent luma and packed-4 decisions used exact saved Eidos
binaries only.

Durable channel-order and box-blur bracket evidence remains in the historical
`eidos-image-ops-current-20260714.tar.zst` archive from section 6 under members
`eidos-channel-swap-safe-swar-s7-cpu10-20260713-v2/`,
`eidos-box7-u16-allformats-s7-cpu10-20260714-v1/`, and
`eidos-box7-allformats-rollback-control-s7-cpu10-20260714-v1/`; every
12-artifact manifest validates. The completed box 3x3 scalar row-pair
subsection is preserved separately at
`../Eidos-metrics-archive-20260713/scalar-box-blur-3x3-rowpair-myra-s7-cpu10-20260727-v1.tar.zst`
(SHA-256
`ed9a9c63eef376922d4cca2070e8a428f7c092274badd3c04db48096e1d15c2f`).
Its 23 payload hashes, outer sidecar, zstd stream, safe-root tar listing,
independent extraction, JSON summary, and staged/extracted byte comparison
validate. It contains only the original control, final retained comparison,
exact source snapshots, and desktop/AArch64 verification; the immutable
1,390-cell OpenCV corpus is bound by manifest SHA-256
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`
instead of being duplicated.

The completed box 5x5 six-row scalar row-pair subsection is preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-box5-scalar-20260727-v1.tar.zst`
(SHA-256
`6a8043b9f54f1be1b2aa3a56aeb23d79e0a135f67d03b6211f8b66af009ef8e2`).
Its 56-entry payload manifest, formal 16-artifact manifest, outer sidecar,
zstd stream, safe single-root listing, clean extraction, byte-and-mode
stage/extraction comparison, and deterministic rebuild all validate. The
bundle contains the exact final kernel and test snapshots, compact
control/candidate CSV evidence, stripped and unstripped runners, linked
spill-free hot-loop disassembly, desktop/AArch64 verification, and the
comment-only final source correction with byte-identical runner proof. Formal
provenance records trust-pinned 20-of-1,390 canonical reuse with
`compile_cpp=not_run`, `cxx_invoked=false`, and `run_opencv=not_run`. After
sealing, 11 exploded Box5 evidence and build roots were removed, reclaiming
about 5.5 GiB; the immutable full OpenCV corpus was retained.

The retained hysteresis paired-row implementation and its stable saved-binary
A/B are preserved at
`../Eidos-metrics-archive-20260713/scalar-hysteresis-3x3-rowpair-myra-s7-cpu10-20260727-v1.tar.zst`
(SHA-256
`efaa76b9654a4b1e077a92c7e133a5b596e1da1f20fd3d939330f5b6b0171eaf`).
Its 54-payload-file manifest, 55 file members, zstd stream, safe-root listing,
and fresh extraction validate. The package contains the stable candidate and
control binaries and samples, frozen OpenCV joins, pre/post source, linked
codegen, and desktop/AArch64 gate summaries. It explicitly quarantines the
frequency-skewed first formal timing and bases retention only on the stable
saved-binary A/B. After sealing, 18 exploded roots and seven scratch files
were removed, reclaiming about 9.37 GiB and 16,537 paths.

The completed fixed-ternary Hysteresis bitplane subsection, layered on that
paired-row route, is preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-hysteresis-ternary-bitplane-scalar-20260727-v1.tar.zst`
(16,132,362 bytes; SHA-256
`6788a54096c2701ba2a9a51597b7ffa5ded00a50c99c2a43eb447f3dabc26991`).
Its 78-entry inner manifest and formal 16-artifact manifest pass, as do the
outer sidecar, zstd stream, safe single-root audit, clean byte-and-mode
extraction comparison, and byte-identical deterministic rebuild. The package
contains the control/final source, Eidos-only A/B/A samples, rejected static
candidate, linked hot-loop proof, desktop/AArch64 feature logs, and the sole
final 20-cell frozen-reference comparison. Provenance binds the immutable
1,390-cell OpenCV corpus by manifest SHA-256
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`
and records `compile_cpp=not_run`, `cxx_invoked=false`, and
`run_opencv=not_run`. The packaged accepted unstripped runner is SHA-256
`819cec2090841955a8ae5444a48703330d2bb8c2cc58fa16dee7a829a861f6d0`;
the separately retained stripped copy is
`a6feec3860b8191be255be6e96082a29f45c159efd78f52350a68d9803cb8ebb`.

The completed scalar Frame difference subsection is split into three
deterministic evidence packages:
`../Eidos-metrics-archive-20260713/eidos-image-ops-frame-difference-tight-scalar-20260728-v1.tar.zst`
(SHA-256
`ddd8f2b8b43c6ca9af93649721a77d5f2ebfd139eb8e1a8a80a95378a6e31c4f`),
`../Eidos-metrics-archive-20260713/eidos-image-ops-frame-difference-yuyv-scalar-20260728-v1.tar.zst`
(SHA-256
`cde9041e19e39677aab02aec28294eff011afdf6a515551e0293dc3ff43c3e4b`),
and
`../Eidos-metrics-archive-20260713/eidos-image-ops-frame-difference-packed-scalar-20260728-v1.tar.zst`
(3,006,988 bytes; SHA-256
`8cdd73f598a5b47c7b65c95368a12e335e890a99b5133fdfaf4e4c54f1e77e8e`).
Their inner manifests, sidecars, zstd streams, safe normalized member
listings, independent extractions, source/tree comparisons, and
byte-identical deterministic rebuilds validate. Together they preserve the
saved Eidos binaries and samples, selected trust-pinned OpenCV rows, retained
source and linked codegen, desktop/AArch64 verification, and the exact versus
conversion-semantic classification boundary. OpenCV was neither compiled nor
executed during these subsections.

The retained mask-combine scalar pass, its one authenticated 16-cell formal
run, exact source snapshots, Eidos-only development brackets, rejected
diagnostics, and linked code-generation evidence are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-mask-combine-scalar-pass1-20260727-v2.tar.zst`
(SHA-256
`ffde27e5958c6de5386eef3c4a983e7db143bfef8b2927fb025f71d4baa28e2b`).
Its payload manifest, formal 16-artifact manifest, outer sidecar, zstd stream,
safe-root listing, independent extraction, and stage-to-extraction comparison
validate. The formal provenance records 16/16 exact checksums, authenticated
canonical reuse, `compile_cpp=not_run`, `cxx_invoked=false`, and
`run_opencv=not_run`. The family remains open at 0/16 parity wins despite
improving all 16 cells against the fresh-seal source binary. Version 2 adds the
frame-level exhaustive test source, recorded verification commands, and exact
fresh-seal benchmark/source archive bindings. It explicitly labels development
A/B rows without retained candidate binaries as diagnostic rather than
standalone reproducible evidence.

The completed Gaussian binomial 5x5 current-state seal, rollback and rejected
candidate binaries/sources, fresh A/candidate/A samples, production
implementation/test snapshots, and canonical-reuse binding are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-gaussian5-scalar-20260727-v1.tar.zst`
(SHA-256
`75c365fafbe417049e91435e8b8e17e5dd97b2ac82d833811fdc77b705157953`).
Its 33-file inner manifest, formal 16-artifact manifest, outer sidecar, safe
member listing, deterministic rebuild, and independent clean extraction all
validate. The formal runner is byte-identical to the rollback control, the
production implementation snapshot has SHA-256
`59d8e75642412620e4d305d7aceac8e4dafd1e5e7d3261b27ef63d8a9fbeac80`,
and provenance records authenticated 20-of-1,390 canonical reuse with
`compile_cpp=not_run`, `cxx_invoked=false`, and `run_opencv=not_run`.

The retained Gaussian binomial 3x3 contiguous row-pair implementation, clean
final comparison, saved-binary control/candidate bracket, rejected first
formal run and spilling draft, exact source snapshots, linked codegen, and
desktop/AArch64 verification are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-gaussian3-scalar-20260727-v1.tar.zst`
(SHA-256
`699da336e327fbb7c6c4ccb41db82263d3b6079ef6a1babfbbbf50af15ae890f`).
Its 57-file inner manifest, formal 16-artifact manifest, outer sidecar, safe
single-root listing, independent extraction, stage-to-extraction comparison,
and deterministic rebuild all validate. The clean v2 formal directory is
unchanged; v1 is explicitly quarantined as invalid/slim. The package binds the
immutable reference by manifest SHA-256
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`;
OpenCV was neither compiled nor executed.

The median candidate/control/candidate/control
bracket is preserved separately at
`../Eidos-metrics-archive-20260713/eidos-image-ops-median3-bracket-20260727-v1.tar.zst`
(SHA-256 `85d064ac6a75f1508701fb81437cb7b83df5a59124da2be626d85275257dfb74`);
its four 12-artifact manifests and outer manifest validate. Retained median
production source is SHA-256
`b330ae201d5a7624de485ace23e0ab263a8f72a87782a85cd2287cc84624314b`.

The rejected Median 3x3 full-row sorted-rank-plane candidate, its sole
diagnostic saved-binary Eidos-only A/B/A bracket, candidate source, control and
candidate code-generation binaries, and decision notes are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-median3-sorted-columns-rejected-20260728-v1.tar.zst`
(1,762,039 bytes; SHA-256
`86b59eebac8ef5d7da530652d1326e4cfc2e68679a3bfb667b1f2e3ab5822de4`).
Its 19-entry inner manifest, outer sidecar, zstd stream, safe 40-entry
single-root listing, independent extraction, stage-to-extraction comparison,
and deterministic rebuild validate. The archive labels the missing paired
control-source snapshot explicitly and does not promote the bracket to
acceptance evidence. OpenCV was neither compiled nor executed.

The rejected Median 3x3 adjacent-output-row preflight is preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-median3-rowpair-preflight-rejected-20260728-v1.tar.zst`
(1,763,898 bytes; SHA-256
`91db431a44743e68129cf4615c6f2426d2a88576b25ec8c230447180ba260d78`).
Its 43-entry inner manifest, outer sidecar, zstd stream, safe 50-member
single-root listing, independent extraction, stage comparison, and
byte-identical deterministic rebuild validate. The archive contains the exact
control and rejected binaries, both source snapshots and diffs, complete
linked disassembly, isolated loop counts, retained-data performance model,
correctness logs, rollback hashes, and an explicit note that a concurrent
bench-source failure makes the attempted post-revert bench rebuild
non-authoritative. Neither Eidos nor OpenCV was timed.

The rejected Speckle radius-1 cardinal/rank preflight series is preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-speckle-cardinal-gate-rejected-20260728-v1.tar.zst`
(52,904 bytes; SHA-256
`01a1912bd6969d9daf7dc1f4638430f23dba5c7f6872fb2b6c27d068a4bd3173`).
Its 36-entry inner manifest and outer sidecar validate; the zstd stream,
safe 94-entry single-root listing, independent extraction,
stage-to-extraction comparison, and deterministic rebuild also pass. The
package contains control and candidate sources, six linked-codegen listings,
all omitted-binary identities, the missing-v2-source marker, the strict v5
cost audit, and the exact v6 lint rejection. No linked binary is duplicated
inside the compact archive. Neither Eidos nor OpenCV was timed, and production
was restored byte-exact before the 54 MB transient experiment tree was
removed.

The retained Median 5x5 sorted-column/load-codegen implementation, original
and v1 controls, final binary, both saved-binary Eidos-only A/B/A brackets,
exact source snapshots, linked code-generation audit, and desktop/cross-target
verification are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-median5-scalar-20260728-v1.tar.zst`
(SHA-256
`e25ae097715b9cf90d3cfdb5d0a83e0feac24b73b4d40a067ff33187d591f1fd`).
Its 43-entry inner manifest, outer sidecar, zstd stream, safe single-root
listing, independent extraction, stage-to-extraction comparison, and
deterministic rebuild validate. The package binds the immutable OpenCV
reference through manifest SHA-256
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`;
OpenCV was neither compiled nor executed. Retained frame median source is
SHA-256
`1810e272b033a865cf7fb684ae9696042af5dc49283fc7de72bcd0f57f10311b`.

The superseding tight adjacent-output-row Median 5x5 route is preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-median5-rowpair-scalar-20260728-v1.tar.zst`
(3,502,354 bytes; SHA-256
`1f2ebb7f86fcfc8f72fc974651c6d544cacb1f8a327691cb86f0fa02d7c6f309`).
Its 38-entry inner manifest, nested source and three-leg bracket bindings,
outer sidecar, zstd stream, safe 62-member single-root listing, independent
extraction, stage comparison, metric reduction, and byte-identical
deterministic rebuild validate. The compact archive includes both saved
binaries, pair and unchanged-single-row assembly, the five-file retained
source snapshot captured before later Speckle work, all 168 Eidos sample rows,
and the exact 56-row Median reference subset bound to canonical manifest
SHA-256
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`.
No OpenCV or C++ command ran for this bracket.

The retained packed-3 linear-double I0/I1 and saved-binary repeat evidence is
preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-linear-double-packed3-bracket-20260727-v1.tar.zst`
(SHA-256
`542d317877756f4847e8b98d994e93513406e056d0dfc2121d700b508b4ac912`);
its 43-file inner manifest, both complete reuse-run artifact manifests, outer
zstd stream, and sidecar checksum validate.
The retained safe-fixed-chunk I1/I2 evidence is preserved separately at
`../Eidos-metrics-archive-20260713/eidos-image-ops-linear-double-packed3-safe-chunks-20260727-v1.tar.zst`
(SHA-256
`5f01377383d624a8a577cfc09c9b609989e8d14c0034649a6c7e71574e5759df`);
its 26-file inner manifest, complete reuse-run artifact manifest, outer zstd
stream, and sidecar checksum validate.
The retained packed-4 outline/carry/fixed-chunk evidence is preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-linear-double-packed4-safe-chunks-20260727-v1.tar.zst`
(SHA-256
`b66ec376d4d261e529bbdd706b72a650b0859ae64b333a72fd4946bacf8020c2`);
its 43-file inner manifest, both complete reuse-run artifact manifests, outer
zstd stream, and sidecar checksum validate.
The rejected rolling horizontal-numerator cache, its sole eight-cell Eidos-only
timing run, retained-control comparison, exhaustive correctness proof, and
default/native linked-codegen audits are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-linear-double-rolling-cache-rejected-20260727-v1.tar.zst`
(SHA-256
`2c93e6e6b5f3dcd36c41a5488bddfa3806975489d4ba5e48b811fe195faf55ab`);
its 57-file inner manifest, outer sidecar, zstd stream, independent extraction,
and extracted manifest validation pass. The run reused canonical OpenCV
manifest
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`;
OpenCV was neither compiled nor executed.
The completed exact-2x scalar subsection is preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-linear-double-scalar-final-20260727-v1.tar.zst`
(SHA-256
`ff132ab96124dc662055a864dae71983fbdd98ab062b58485695e7eee1648f89`).
Its 36-entry inner manifest, 16-entry benchmark artifact manifest, outer
sidecar, zstd stream, tar listing, independent extraction, and
stage-to-extraction comparison validate. The package contains the sole final
eight-format Eidos measurement, selected frozen OpenCV rows, retained control,
default/native linked consumers, desktop/AArch64 gates, current source, and
the rejected packed-3 tile. Provenance records `cxx_invoked=false`,
`compile_cpp=not_run`, and `run_opencv=not_run`.
The completed exact-half Area/Linear and nearest-half scalar subsections are
preserved together at
`../Eidos-metrics-archive-20260713/eidos-image-ops-resize-half-scalar-final-20260727-v1.tar.zst`
(SHA-256
`2a70795dbac0c8577192123d2994d787276f46e1fa46c3c1a9c5c72b1a9caa8d`).
Its 63-entry inner manifest, both complete formal benchmark manifests, saved
BGR3 stability recheck, rejected contaminated run, four exact linked codegen
consumers, outer zstd stream, sidecar checksum, tar listing, independent
extraction, and extracted manifest validate. Both formal provenances record
`cxx_invoked=false`, `compile_cpp=not_run`, `run_opencv=not_run`, and
successful authenticated canonical reuse.
The required bare-minimum follow-up is preserved separately at
`../Eidos-metrics-archive-20260713/eidos-image-ops-resize-half-scalar-default-supplement-20260727-v1.tar.zst`
(SHA-256
`76f473da304b380917965d7715bcf493a8a3091f24d26d85f7fca71a1b99496a`).
Its 22-payload internal manifest, 24-cell formal manifest, sidecar, safe-path
listing, and fresh extraction validate. It records 24/24 exact checksums,
`target-cpu=default`, 13/24 wins overall, Area 2/8 at `0.898308x`, Linear 3/8
at `0.915039x`, and Nearest 8/8 at `1.956662x`. OpenCV was neither compiled
nor executed; the immutable reference was authenticated by manifest SHA-256
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`.
The represented formal output, packaging scratch, and Cargo target were
removed after verification, reclaiming about 328 MB and 752 paths.
The consolidated retained dense nearest-Clamp remap series is preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-remap-nearest-scalar-20260727-v1.tar.zst`
(SHA-256
`4de3b877f7d400cb8032d61c5802cad4e71d2d539e4564da3871e5553cb31942`);
its 116-file inner manifest, all six complete reuse-run artifact manifests,
outer zstd stream, tar comparison, and sidecar checksum validate.
The retained channel-order fixed-word bracket is preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-channel-swap-scalar-20260727-v1.tar.zst`
(SHA-256
`504eb16c42f6594d32461c7ebea04cd881e4e7638f23f1c43e322d5e1bcd6fee`);
its 52-entry inner manifest, both complete reuse-run artifact manifests,
measured and final codegen binaries, exact `.text` comparison, slim rejected
diagnostics, outer zstd stream, tar listing, and sidecar checksum validate.
Retained `channel_order.rs` is SHA-256
`f9d7520d40f5720ba4f0f254126fb9c45bc397d01d134a1b8b262f1aac06a659`.
The binary-morphology scalar control and slim rejected-candidate diagnostics
are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-binary-morphology-scalar-audit-20260727-v1.tar.zst`
(SHA-256
`b6a0a318e4fca67d1cfe72754387b7a9b2b14dd552b4fee9dc46e1ce6dfed4bb`);
its 28-entry inner manifest, zstd stream, tar listing, and sidecar checksum
validate. The five exploded benchmark/codegen trees were removed after sealing
to keep watcher and filesystem pressure low.
The retained exact sharpen control/candidate/final bracket, pre/post source,
and pre/post unstripped codegen are preserved at
`../Eidos-metrics-archive-20260713/eidos-image-ops-sharpen-scalar-20260727-v1.tar.zst`
(SHA-256
`e57349d5a12ea35b975b8487d141af5aec733aa212b779480e3e9551c85be3b0`);
its 63-file inner manifest, all three run manifests, extracted payload,
zstd stream, tar listing, and sidecar checksum validate. The exploded
control/candidate/final, source-backup, staging, and codegen trees were removed
after sealing.
Rejected brackets remain diagnostic records and are never included in current
seal figures. The old 8-byte-SWAR mask-combine bundle is absent and must not be
cited as durable raw evidence; pass 1 now preserves its own complete A/B
samples and rejected canonical-only diagnostic in the archive above.
Production `mask_morphology.rs` is retained at SHA-256
`8db400ad7dfd3958c499840e1c10447e31ad0960c7a8bcef3e3cdf249a62119e`;
the exhaustive normalization and tail-guard tests remain.

### Accepted motion scalar work — 2026-07-28 (recorded 2026-09-24)

Three motion subsections were accepted and ported on 2026-07-28 after the
board's last edit. All reused the frozen OpenCV 5 corpus (trust pin
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`); neither
C++ nor OpenCV was executed. Production sources match the pinned candidates:
`packed_luma_alpha.rs` SHA-256
`2be2f6972545b4754f65bb532f09838876522346881f8fecf27f84474e3f2bd2` and
`scalar_row_ops.rs` SHA-256
`c1dd3141768bb18e46fc76eac5f91e57f7876bf8bfd25a8e5256055912f09a9c`.

| Subsection | Change | Control gate | Frozen OpenCV 5 result |
| --- | --- | --- | --- |
| MotionHighlighter | Packed-word row plan, tight-plane contiguous serial facade, branch-light BPP3 replace, then two-block unroll with a cold zero path | Each step beat both controls in every changed cell (18/18, 6/6, 4/4, 4/4) | Exact additive 6/6 at `1.521983x`; replace BGRA/RGBA win, BPP3 replace 0/4 at `0.937368x` (5.1%–7.8% short); source-over is diagnostic only |
| AbsoluteDifference all-tight route | Tight serial Native/NV12, YUYV, and packed pairs take one whole-plane kernel call; backend telemetry is format-pair exact | 14/14 changed cells beat both controls at `1.017094x`; 6/6 native sentinels not slower | 0/20 timing leads at that stage; packed conversion-semantic cells `0.697763x` |
| AbsoluteDifference YUYV x86 leaf | `u8::abs_diff` on x86 replaces an 851-byte gather/pack lowering with a 176-byte loop; AArch64 output unchanged | 2/2 YUYV cells beat both controls at about `1.54x` | YUYV 2/2 wins at about `1.49x`; native 0/6 at `0.81x`–`0.95x` |

Remaining open motion work from these subsections: the six Native/NV12
AbsDiff exact cells, the four BPP3 highlighter replace cells, and the 12
packed AbsDiff conversion-semantic cells.

The evidence is sealed at
`../Eidos-metrics-archive-20260713/eidos-motion-highlighter-accepted-scalar-evidence-20260728-v1.tar.zst`
(SHA-256 `e1b4f3191d7fbec89f497c98e5175533d0c790fe0aa270f4848abe7508de82ff`),
`../Eidos-metrics-archive-20260713/eidos-motion-absdiff-all-tight-accepted-scalar-evidence-20260728-v1.tar.zst`
(52,242,224 bytes; SHA-256
`afe5678d6bad703e70de2c457fdc5eb1777f72e550ab06ed9aba9d98daeeae75`), and
`../Eidos-metrics-archive-20260713/eidos-motion-absdiff-yuyv-x86-accepted-scalar-evidence-20260728-v1.tar.zst`
(52,220,474 bytes; SHA-256
`2f57a3a911be6a0a3f2d6886661ccbf82b616c9dddef04e4cbe3fb61c69d09c4`). The two
AbsDiff sidecars were written on 2026-09-24 after the zstd streams, link-free
listings, and all four inner `artifacts.sha256` manifests validated. Their
`binary.sha256` files name `/tmp/eidos-bench` binaries that no longer exist;
the binary hashes are still recorded in each `DECISION.md`.

### Highest-priority exact-semantic kernel families

| Shared kernel family | Exact cells below `1.00x` | OpenCV/Eidos geomean | Primary leverage |
| --- | ---: | ---: | --- |
| Dense nearest remap | 8 / 8 | `0.616409x` in the retained current-source bracket (`0.284539x` in the fresh seal) | The fused scalar series is 2.233513x faster but still needs roughly 1.40x–1.99x by format to reach parity |
| Median 3x3 | 8 / 8 | `0.483741x` | Retained helper simplification improved its filtered bracket, but the fresh seal remains far below target. A full-row sorted-rank-plane design passed correctness and linked-codegen gates yet was timing-neutral overall; its extra scratch traffic makes that architecture a closed path |
| Speckle radius-1 threshold-16 | 0 / 8 in the retained current-source result (6 / 8 in the fresh seal) | `1.373086x` in the retained frozen-reference join (`0.922952x` in the fresh seal) | The adjacent-output-row route shares four source rows across two destinations and closes all eight native/NV12/YUYV exact cells. Exact scalar work is complete and frozen. The 12 packed conversion-semantic cells remain later all-cell work; rejected cardinal-gate shapes stay closed |
| Median 5x5 | 0 / 8 in the retained current-source result (8 / 8 in the fresh seal) | `1.081304x` in the retained frozen-reference join (`0.468807x` in the fresh seal) | The tight adjacent-row route closes all six remaining Native/NV12 cells while preserving the two YUYV wins. Exact scalar work is complete and frozen. Packed conversion work remains 0/12 at the prior `0.778093x` and belongs to the later all-cell gate |
| Mask combine | 16 / 16 | `0.914423x` after retained pass 1 (`0.842786x` in the fresh seal) | Whole-plane routing and exact compiler-vectorized 64-byte blocks improve every cell. The exact arbitrary-nonzero scalar algebra is instruction-minimal; remaining leverage is a sound mask-representation/provenance contract or explicit vector backends, not another generic loop shape |
| Channel-order conversion | 35 / 36 in the fresh seal | `0.776850x` in the retained current-source bracket (`0.694751x` in the fresh seal) | Unchecked fixed-word access now has 12/36 current-source wins; the remaining 24 cells are concentrated in packed-3 swaps and 3↔4 conversion |
| Shifted grayscale arithmetic | 11 / 40 in the retained current-source run (30 / 40 in the fresh seal) | `1.170650x` exact overall; `1.021952x` for native/NV12; `1.759613x` for YUYV | Whole-plane dispatch and mode-static 32/64-byte scalar-profile loops close every material exact loss. The 11 remaining native alias cells are all within 3.1% of parity; timing is frozen until the final whole-project seal |
| Fixed threshold | 4 / 24 close aliases in the retained current-source run (20 / 24 in the fresh seal) | `1.685481x` declared exact; `1.974183x` and 9/9 wins after physical de-aliasing | Fixed-stride and packed iterator/word leaves close every material exact loss. Packed-3 conversion-nonparity remains about 18% behind, but packed physical work is `0.997865x` overall; the subsection is frozen until the final whole-project seal |
| Flip and rotate-180 | 13 / 32 in the retained current-source run (31 / 32 in the fresh seal) | `1.010555x` declared exact; `1.035795x` after physical de-aliasing | Vertical and packed horizontal scalar work now meet the target. Remaining work is luma horizontal plus packed-3 flip-both/rotate-180; the retained scalar family is frozen until a distinct backend route or the final whole-project seal |
| Local min/max/range 5x5 | 7 / 24 close aliases in the retained current-source run (24 / 24 in the fresh seal) | `1.317889x` declared exact; `1.431288x` after physical de-aliasing | Rolling aligned row rings, paired output rows, and source/mode-static native Min/Max callbacks close every material exact loss. Physical Min/Max misses are only `0.981023x`–`0.989122x`; Range is 3/3 physical wins and packed conversion work is 12/12 physical wins. Scalar timing is frozen until backend work or the final whole-project seal |
| Linear half/double resize | Linear-half 5 / 8 at the default target; exact-2x default target still unsealed | Linear-half is `0.915039x` default and formally `1.237502x` native; exact-2x is `1.698266x` native | Native autovectorization is strong but does not satisfy the bare-minimum gate. The shared half kernel's packed-3 default loop remains the main constraint; four additional safe generic shapes failed linked codegen before timing |
| Area half resize | 6 / 8 at the default target | `0.898308x` default; `1.236075x` native | Default BPP1 wins, while packed-3 and packed-4 remain open. Preserve the shared Area/Linear facade and move gains into a genuinely better scalar leaf or an explicit backend rather than format conversion |
| Nearest half/quarter resize | 0 / 16 in retained current-source results (6 / 16 in the fresh seal) | Half is `1.956662x` default and `3.543047x` native; quarter is `1.301643695x` default | The paired safe packed-3 half leaf and sparse packed-4 quarter leaf close all six fresh-seal losses while leaving the public nearest-resize facade unchanged; scalar timing is frozen |
| Binary morphology | 56 / 56 | `0.649985x` in the current-source control (`0.647564x` in the fresh seal) | Pack/unpack is about 0.655 ms and 63%–76% of a simple call. Direct scalar byte words, canonical-input branches, and row-hot packed publish all regressed; meaningful parity now requires a different representation contract or a vector backend rather than more scalar route churn |
| Quarter turns | 6 / 16 in the retained current-source bracket (13 / 16 in the fresh seal); 4 luma aliases after the 2026-09-26 scalar follow-ups | `0.857313x` in the retained diagnostic bracket (`0.851355x` in the sole formal family run; `0.713315x` in the fresh seal) | All packed-3 and, since 2026-09-26, all four packed-4 cells win (see "Scalar attempts on width-bound families"). Remaining luma needs roughly 1.8x–2.0x and belongs to real portable/x86/NEON transpose kernels |

These priorities are shared implementation roots, not proposals for additional
public APIs. Filtered brackets must preserve fresh-seal checksums and rerun every
format cell in the affected family.

## 10. Required backend profiles

No fresh profile has yet been sealed across the full current operation/format
matrix. Old feature-token counts are routing heuristics and are not completion
evidence. Both desktop and aarch64 board orchestration now use the
`myra_ops_matrix` 111-variant/1,390-cell schema. The desktop driver builds all
eight required feature profiles, requires a separately supplied OpenCV 5
evidence root plus exact `artifacts.sha256` trust anchor, and has no fresh
OpenCV mode. Every profile must emit a byte-identical selected-cell manifest.
The legacy `myra_ops_bench` runner is no longer on this matrix path.

The typed expected-vs-actual route gate now models four selected-backend axes
(`scalar`, `portable-simd`, `x86`, and `neon`) and two executor axes (`serial`
and `rayon`) under a stable public-operation plus configured-variant identity.
That variant key lets one facade select different routes for modes, radii, or
policies without falsely crediting every configuration. Required, unsupported,
and inapplicable states are explicit; exclusions require reasons and never
earn coverage. Runtime metrics must match
operation, input, output, path, selected backend, executor, and worker
semantics (`serial == 1`, `rayon >= 2`), and undeclared telemetry fails closed.
`support_matrix --route-contract-manifest-out` and
`--route-contract-summary-out` emit the currently registered slice and its
de-aliased counts without running an operation benchmark. Conflicting backend
or executor declarations for the same variant/path fail manifest validation.
An optional runner sidecar now captures exactly one metrics snapshot after all
timed samples for each selected cell. It performs no operation call, owns no
timer, records compiled-feature precedence separately from the backend actually
selected, and leaves coverage explicitly `not-evaluated`. Missing, duplicate,
ambiguous, uncompiled, and invalid-worker observations fail closed. The
desktop, canonical OpenCV-reuse, and aarch64 board orchestrators validate and retain this
sidecar. Thirty-one focused route tests and seven matrix-runner tests pass in
both no-feature and `x86+simd+rayon` builds; the existing 29 Python
orchestrator tests also remain green. None of those gates runs a benchmark or
OpenCV.

The registered route slice now contains three explicit configured variants,
each with 20 declaration-derived format cells:
`motion/threshold_difference/low16_high32_hysteresis3x3`,
`filter/blur_median_radius2/median_5x5_clamp`, and
`filter/denoise_speckles/speckle_radius1_threshold16_clamp`.

| Registered route-contract slice | Count |
| --- | ---: |
| Public operations | 3 |
| Configured variants | 3 |
| Unique sidecar format declarations | 60 |
| Backend × executor contract rows | 480 |
| Fully required contract rows | 340 |
| De-aliased backend routes | 240: 180 required, 60 excluded |
| De-aliased executor routes | 120: 100 required, 20 excluded |

All 320 Median/Speckle combined rows are deliberately `Required`. Missing
Median vector routes, Median YUYV+Rayon, and packed backend/executor routes are
applicable owed work, so marking them `Unsupported` would incorrectly erase
the gap. `Required` is an obligation, not implementation or performance
credit: the live sidecar records current scalar/vector and serial/Rayon
selection but remains `coverage_evaluation=not-evaluated` until a later
expected-vs-actual profile seal.

### First exact backend wave: Median 5x5 and Speckle

The first backend implementation wave is deliberately limited to two
scalar-complete configured variants:
`blur_median_radius2/median_5x5_clamp` and
`denoise_speckles/speckle_radius1_threshold16_clamp`. Together they contain 40
declared format cells, but only 16 native/NV12/YUYV checksum-exact cells belong
to the first wave. The 24 packed conversion-semantic cells remain explicit
later work.

Median 5x5 now has portable-SIMD, x86 SSE2/AVX2, and AArch64 NEON row-pair
leaves plus a serial/Rayon adjacent-row executor route for every feature build
(2026-09-25; see "Median 5x5 backend implementation" below). Its aarch64 board profile
seal is still owed. Speckle now integrates its statically verified
portable-SIMD, x86 SSE2/AVX2, and AArch64 NEON row-pair leaves behind a
once-per-apply plan. Only radius-1 Clamp with a nonzero threshold on the eight
R8/GREY/NV12/YUYV cells is vector-eligible; architecture dispatch wins over
portable SIMD, while the 12 packed cells remain
`ScalarSpecialized + Serial`. The exact Speckle routes have now passed saved-
binary desktop and physical-aarch64-board profile seals; the packed routes remain
implementation-only work and earn no backend-performance credit.

| Exact-wave route scope | Implemented | Missing |
| --- | ---: | ---: |
| Backend leaf implementation slots | 5 / 8 | 3 |
| Public-facade-routed method/backend slots | 5 / 8 | 3 |
| Backend cell-routes | 40 / 64 | 24 |
| Executor cell-routes | 30 / 32 | 2 |
| Backend × executor routes | 78 / 128 | 50 |
| Desktop + Cortex-A76 profile-cell obligations | 156 / 256 | 100 |
| Formally sealed profile-cell obligations | 128 / 256 | 128 |

The implementation columns are current-source routing counts. All 128 Speckle
exact profile-cell obligations are formally sealed: eight exact cells under
each of eight desktop profiles and eight physical-aarch64-board profiles. Median 5x5
accounts for every one of the 128 still-unsealed obligations. The 28
implemented-but-unsealed Median profile routes do not receive performance
credit merely because they currently select a valid fallback.

The 50 missing combined routes are Median 5x5's 24 portable-SIMD/x86/NEON
backend cell-routes, each composed independently with serial and Rayon
execution, plus its two missing scalar+Rayon YUYV routes. Backend and executor
remain independent implementation units rather than fused `backend+rayon`
operations. Mixed Speckle profiles select the architecture backend over
portable SIMD.

The full 40-cell scope is much larger: 64/160 backend routes, 54/80 executor
routes, 102/320 combined routes, and 204/640 machine-profile obligations exist
today. Completing only the exact wave projects those figures to 88/160,
56/80, 152/320, and 304/640 respectively; 336 packed profile obligations
remain. Exact-backend completion therefore must not be mislabeled
all-format-backend completion. Formal evidence covers 128/640 full-scope
profile obligations; the other 512 comprise all 128 Median exact obligations
and all 384 packed obligations across the two methods.

The layering stays modular: the public one-call facade selects a backend plan
once, the source adapter borrows native/NV12 rows or fills a worker-local YUYV
ring, the existing serial/Rayon adjacent-row executor owns scheduling, and one
scalar/portable/x86/NEON row-pair leaf owns only pixel math. Route telemetry is
captured outside timed samples. The first Speckle leaf gate executed 10,268
unique oracle cases and 298,240 output-byte comparisons across portable SIMD,
SSE2, AVX2, and NEON; portable SIMD and NEON also ran under AArch64 QEMU. Every
linked vector loop has two stores, one backedge, and no call, spill, scalar
lane loop, or bounds/panic edge. The no-feature filter sources remain
byte-exact.

The sole desktop saved-binary control/candidate/control bracket reused the
immutable OpenCV 5 reference and did not compile or execute C++. Current scalar
Speckle remains 8/8 exact wins against OpenCV at `1.368178235x` geomean
(`1.170615054x`–`2.031548949x`). Every one of the 48 genuinely new vector
profile cells beats both timestamp controls. Against the interpolated scalar
control, portable SIMD is `1.316293045x`, portable SIMD plus Rayon is
`1.309308642x`, AVX2 is `1.975757895x`, AVX2 plus Rayon is `1.870738189x`,
mixed x86 plus portable SIMD is `2.032525640x`, and the mixed Rayon profile is
`1.980598628x`; each is 8/8 faster. Scalar plus Rayon is 6/8 at
`1.011463061x`. The scalar candidate/control reading of `0.989537985x` is
treated as layout/noise rather than a scalar speedup: its linked hot shape is
preserved byte-for-byte apart from three address displacements.

The physical Cortex-A76 seal contains 1,120 timed rows and 160 untimed route rows over
all eight Cortex-A76 profiles. All eight exact cells are faster than aarch64 board scalar
under every non-scalar profile: Rayon `1.496497315x`, portable SIMD
`1.383609992x`, portable SIMD plus Rayon `1.520531170x`, NEON
`1.346397539x`, NEON plus Rayon `1.488904260x`, mixed SIMD plus NEON
`1.325051877x`, and mixed SIMD plus NEON plus Rayon `1.489174308x`.
Telemetry proves architecture-over-portable precedence in mixed profiles and
four-thread Rayon selection only where expected. Portable SIMD is
`1.0276387x` faster than NEON overall in this one workload, while NEON wins
both YUYV cells; that is evidence for a future input-aware selector, not
permission to tune routing from a single run.

All 12 packed cells correctly remain scalar plus serial in every profile.
Their Cortex-A76 geomeans versus the scalar binary range from `0.979388886x` to
`1.003708713x`; none is counted as completed backend work. Median 5x5's three
vector leaves and its two YUYV plus Rayon routes are now implemented (below);
the remaining exact-wave work is their Cortex-A76 and full desktop profile seal. Speckle's later packed wave needs actual format-native
backend leaves rather than feature-binary timing noise.

The integrated source, all 16 desktop/aarch64-board-profile runners, linked codegen,
tests, AArch64/QEMU proof, manifests, and cleanup record are sealed at
`../Eidos-metrics-archive-20260713/eidos-image-ops-speckle-backend-integration-20260728-v1.tar.zst`
(8,096,229 bytes; SHA-256
`c6a863ae851fddb0d17499e799d67c570cdec6d921d5ff93b24ca7e8eb74fef5`).
The desktop saved-binary bracket is sealed separately at
`../Eidos-metrics-archive-20260713/eidos-image-ops-speckle-backends-profile-aba-20260728-v1.tar.zst`
(48,352 bytes; SHA-256
`7d1737796124b68a13fad7e3d3b28efdc3d84a167b064b927ac1ba2145aacb33`).
The physical-aarch64-board run is sealed at
`../Eidos-metrics-archive-20260713/eidos-image-ops-speckle-cm5-profiles-20260728-v1.tar.zst`
(9,461,193 compressed bytes; SHA-256
`ceb7c53d0008f3f1417ae69a89b61a98e10faf6c4cb1ba51b6138ee56b5abc89`).
Each archive and sidecar passed its outer checksum, zstd stream, safe
single-root/no-link listing, inner manifests, independent extraction, exact
stage comparison, and byte-identical deterministic rebuild. The Cortex-A76 result
root and packaging trees were then removed, reclaiming 195,097,952 bytes and
440 entries; all durable Speckle archives and the frozen OpenCV corpus were
revalidated afterward.

### Median 5x5 backend implementation — 2026-09-25

`eidos-frame::row_kernels::Median5x5RowPairPlan` selects one leaf once per
apply, with the same precedence as Speckle: AVX2 (width >= 32), SSE2, NEON,
then portable SIMD (width >= 16). Every leaf instantiates one generic copy of
the retained sorted-column schedule (`median5_backend::row_pair`): a vertical
pass writes ten clamp-padded rank planes into worker-local scratch, then a
selector pass reads five overlapping blocks per plane. A leaf declines rows
narrower than one vector or with mismatched clipping, and `execute` then
falls back to the scalar sorted-column oracle, so output is byte-identical in
every profile. The leaves avoid closures in the hot path: a closure is
compiled without the leaf's target features, and the first AVX2 build that used
them ran 35x slower than scalar with every intrinsic behind a call. The final
linked SSE2 and AVX2 leaves contain no calls except one cold, unreachable
`expect` in plane setup, and 224 inline `pminub`/`pmaxub` each.

Every Rayon or vector build now sends Native/NV12/YUYV through
`row_execution::for_each_visible_row_pair_mut_with_state` with a worker-local
rank/YUYV-ring scratch. This adds scalar+Rayon, vector+serial, and
vector+Rayon routes, including the two YUYV+Rayon routes. Packed color in
feature builds now uses the retained serial scalar sorted-column route instead
of the older per-row block kernel. The no-feature build is byte-for-byte the
sealed scalar route.

Correctness: brute-force oracle tests for each leaf over every width up to
three vectors plus five, duplicate-heavy and clamped-alias rows, and decline
cases; facade tests for R8/GREY/NV12/YUYV at odd/even heights across vector
boundaries, packed sources, and a 2-worker Rayon frame asserting executor and
backend telemetry. They pass on desktop x86 in all feature profiles, and NEON,
portable SIMD, and simd+neon+rayon pass under AArch64 QEMU (musl, static).

Desktop Eidos-only bracket (Myra 2160x2880, 7 samples, 5 warmups, 50 ms
minimum, CPU 10; Rayon on CPUs 8–15), against the frozen OpenCV 5 corpus and
the pre-change build of the same profile as control. Output checksums are
identical across all nine runs and match OpenCV on every exact cell:

| Profile | Exact cells vs scalar profile | Exact OpenCV/Eidos | Exact vs pre-change control | Packed OpenCV/Eidos |
| --- | ---: | ---: | ---: | ---: |
| `scalar` (unchanged) | `1.000x` | `1.081x`, 8/8 | — | `0.847x`, 4/12 |
| `x86` (AVX2) | `1.707x` | `1.845x`, 8/8 | `3.724x`, 8/8 beat both | `1.164x`, 12/12 |
| `simd` (portable) | `0.951x` | `1.027x`, 2/8 | `2.000x`, 8/8 beat both | `0.845x`, 4/12 |
| `x86+simd` | `1.689x` | `1.825x`, 8/8 | — | `1.170x`, 12/12 |
| `x86+rayon` | `8.215x` | `8.876x`, 8/8 | — | `1.186x`, 12/12 |
| `rayon` | `4.420x` | `4.776x`, 8/8 | — | `0.769x`, 0/12 |
| `simd+rayon` | `3.649x` | `3.942x`, 8/8 | — | `0.836x`, 2/12 |
| `x86+simd+rayon` | `8.578x` | `9.269x`, 8/8 | — | `1.176x`, 12/12 |

The portable leaf is about 5% slower than the scalar profile on x86-64: both
issue SSE2, and the scalar route keeps register-allocation fences that the
portable lane type lacks. It is a large gain over the pre-change `simd`
profile, but it is not scalar parity. Evaluate it on aarch64 board, where it competes
with NEON, before tuning selection. All eight desktop profiles are 8/8 exact
wins against frozen OpenCV 5; Rayon rows used CPUs 8–15 and were measured in a
second pass with the same binaries' checksums. This is implementation
evidence, not a formal 8+8 profile seal: the Cortex-A76 run is still owed.

The same work fixed a pre-existing out-of-bounds bug in
`filter/src/edges/neon.rs`: `while x < width - 2` wrapped for one-pixel rows,
which panicked in debug and read/wrote out of bounds in release. Both loops
now use `width.saturating_sub(2)`. CI only type-checks AArch64, so this was
never executed there.

The bracket CSVs, analysis, scripts, change diff, leaf sources, linked SSE2
and AVX2 assembly, binary hashes, and provenance are sealed at
`../Eidos-metrics-archive-20260713/eidos-image-ops-median5-backends-20260925-v1.tar.zst`
(41,078 bytes; SHA-256
`5a0ece9c5d243f69ccb8a0bf856c6fdf8eee61b30c3126b52b59f9f4a3f6443e`). Its
inner `artifacts.sha256` validated after independent extraction. The frozen
OpenCV corpus was reused under trust pin
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`; neither
C++ nor OpenCV was compiled or executed.

ThresholdDifference retains the only explicit exclusions in the registered
slice: its 20 required scalar backend routes and 20 required serial executor
routes are accompanied by 60 reasoned portable-SIMD/x86/NEON exclusions and 20
reasoned Rayon exclusions. Median and Speckle use no exclusions. Exactly 3 of
111 configured variants now have a complete Myra binding and post-sample live
telemetry hook; requesting a sidecar for any of the other 108 variants still
fails before measurement. No generic public-operation-name guess is allowed.

The untimed route evidence is sealed at
`../Eidos-metrics-archive-20260713/eidos-image-ops-median5-speckle-route-contracts-20260728-v1.tar.zst`
(53,445 bytes; SHA-256
`c6e08f8453701a0cab4f852a1761556620d2ce1e540b2ecfb00bcdb2f33e22e8`).
Its basename sidecar, zstd stream, 23-member safe single-root listing with no
symbolic or hard links, 12-entry inner manifest, source manifest, independent
extraction, stage comparison, and byte-identical deterministic rebuild all
validate. It contains the 480-row contract manifest, exact 3/3/60 summary,
support-matrix snapshot, report, and scoped source snapshots; it contains no
benchmark or OpenCV run and grants no sealed backend coverage. After promotion,
the exploded report, staging tree, independent extraction, deterministic
rebuild, and member list were removed: exactly 1,435,304 bytes and 54 entries.
The separately removed isolated Cargo target was 3.6 GB by its recorded rounded
`du -sh` value and is not included in that exact byte total. The durable archive
and sidecar were revalidated after deletion.

Desktop profiles:

1. `scalar`
2. `rayon`
3. `simd`
4. `simd+rayon`
5. `x86`
6. `x86+rayon`
7. `x86+simd`
8. `x86+simd+rayon`

aarch64 board profiles:

1. `scalar`
2. `rayon`
3. `simd`
4. `simd+rayon`
5. `neon`
6. `neon+rayon`
7. `simd+neon`
8. `simd+neon+rayon`

Each profile must record compiled features, CPU availability, selected backend,
executor, worker count, output equivalence, and timing. Unsupported combinations
must be explicit; silent scalar fallback is not backend coverage.

## 11. Eligible catalog identities missing from the performance matrix

- aruco (4): `decode_quad`, `detect_and_decode_quads`, `estimate_tag_pose`,
  `sample_bit_grid`.
- calibration (5): `calibrate_camera`, `estimate_pose`,
  `solve_fixed_intrinsics`, `solve_stereo`, `undistort_map`.
- color (12): `alpha_premultiply`, `alpha_unpremultiply`, `apply_mask`,
  `bayer_demosaic_to_rgb`, `bayer_to_luma`, `histogram_color`,
  `in_place_channel_swap`, `joint_histogram`, `measure_color_percentiles`,
  `measure_color_stats`, `merge_masks`, `threshold_color`.
- contour (8): `connected_component_boundaries`,
  `connected_component_external_boundaries`, `link_runs_ccomp_boundaries`,
  `link_runs_external_boundaries`, `raster_boundary_scan`,
  `suzuki_abe_ccomp_border_following`,
  `suzuki_abe_ccomp_border_following_release_scratch`,
  `suzuki_abe_external_border_following`.
- detectors (4): `aruco_mask_prep`, `detect_aruco`, `find_candidate_quads`,
  `run_pipeline`.
- draw (16): `draw_component_labels`, `draw_contours`, `draw_detections`,
  `draw_flow_vectors`, `draw_heat_map`, `draw_label_map`, `draw_pose_axes`,
  `draw_primitives`, `overlay_frame`, `overlay_frame_additive`,
  `overlay_frame_replace`, `overlay_frame_source_over`, `overlay_mask`,
  `overlay_mask_additive`, `overlay_mask_replace`, `overlay_mask_source_over`.
- filter (9): `compute_gradient`, `filter_fast_guided`,
  `integral_mean_stddev_normalize`, `non_max_suppression`,
  `row_ring_mean_stddev_normalize`, `tile_mean_gain_map_correction`,
  `tile_mean_stddev_fixed_point_normalize`, `tile_mean_stddev_normalize`,
  `tile_percentile_contrast_stretch`.
- geometry (5): `remap`, `remap_prepared_compact_fixed_point_linear`,
  `remap_prepared_fixed_point_linear`, `remap_prepared_translation_nearest`,
  `warp_affine_identity_copy`.
- mask (36): `apply_sparse`, `clear_border`,
  `component_stats_block2x2_run_length`,
  `component_stats_quad_like_candidates`, `component_stats_run_length`,
  `component_stats_run_length_release_workspace`, `connected_components`,
  `copy`, `distance_transform`, `distance_transform_chessboard`,
  `distance_transform_cityblock`, `distance_transform_l2`,
  `distance_transform_signed_l2_bias128`, `downscale`, `fill`, `fill_holes`,
  `filter_majority`, `flood_fill_luma_tolerance`, `flood_fill_seeded`,
  `gate_by_gradient`, `hit_or_miss`, `prepare_watershed`, `prune_sparse`,
  `reconstruct_morphology`, `remove_small_holes`, `remove_small_noise`,
  `skeletonize`, `skeletonize_zhang_suen`,
  `threshold_adaptive_mean_radius8`, `threshold_bradley_roth`,
  `threshold_hysteresis`, `threshold_integral_niblack`,
  `threshold_integral_sauvola`, `threshold_mean_sauvola_cascade`,
  `threshold_niblack`, `threshold_sauvola`.
- motion (4): `dense_block_matching`, `extract_regions`, `scene_change`,
  `sparse_lucas_kanade`.
- sampling (7): `extract_patch`, `sample_cell_grid_direct`, `sample_grid`,
  `sample_grid_direct`, `sample_homography_grid_direct`, `sample_remap`,
  `sample_remap_linear`.
- temporal (6): `fuse_observations`, `predict`, `smooth_detections`,
  `smooth_observations`, `smooth_pose_observations`, `stabilize_tracks`.

## 12. Provisional policy exclusions

These 12 public catalog identities are outside the intended benchmark whitelist
today:

- `frame/luma_access`.
- `contour/analyze_contours`.
- `contour/convex_hull`.
- `contour/convexity_defects`.
- `contour/enclosing_circle`.
- `contour/extract_quads`.
- `contour/filter_contours`.
- `contour/measure_contours`.
- `contour/rank_contours`.
- `contour/select_largest_contour`.
- `contour/shape_matching`.
- `contour/simplify_contours`.

They still count as unrepresented public API until each exclusion has a written
benchmark-policy justification or a suitable fixture and comparison are added.

## 13. Workspace and evidence policy

Generated performance evidence stays outside the watched source tree until a
sealed report is deliberately promoted. On 2026-07-13, stale detector metrics
were removed from the workspace and the checksum-verified historical archive
was moved to the sibling directory
`../Eidos-metrics-archive-20260713`. The repository now retains only
`metrics/current/.gitignore` and `metrics/current/README.md` under `metrics/`.

In the immediate post-cleanup snapshot, the workspace contained 17,022 files
and 4,171 directories, down from 166,338 files and 10,541 directories. Live
counts naturally change as builds run and are not roadmap invariants.

On 2026-07-14, two superseded benchmark-output trees, three stale experimental
build trees, and the superseded legacy OpenCV 4 final-report bundle were removed
from `target/`. This freed approximately 3.2 GB and 3,762 files. The OpenCV 5
source/build/install trees were retained, and the four current image-operation
evidence bundles were checksum-verified before being added to the sibling
archive above.

On 2026-07-27, the rebuilt median 3x3 four-run bracket was checksum-verified
and added to the same sibling archive directory as a separate 71,483,023-byte
bundle. It remains filtered decision evidence and is not spliced into the
current full-seal counts.

Also on 2026-07-27, the fresh 1,390-cell scalar seal and its exact dirty-worktree
source snapshot were checksum-archived as the paired benchmark/source bundles
named in section 6. Those two bundles, rather than the 2026-07-13 archive or
the filtered projection, are the reproducibility root for current scalar
figures.

The incremental shifted-grayscale-arithmetic I4–I9 evidence was then sealed in
the v2 archive named in section 9. After its outer manifest, four inner
manifests, zstd stream, extracted payload, and byte-for-byte stage comparison
passed, 3.3 GB of exploded arithmetic runs, build trees, source backups, and
validation staging were removed from `/tmp`. Only the durable sibling archive
and its checksum remain.

The fixed-threshold subsection was subsequently sealed in the archive named in
section 9. It contains the sole final 60-cell Eidos run, the reused canonical
OpenCV subset, source and codegen evidence, and the static candidate audit.
OpenCV was not executed. After archive validation, the exploded benchmark,
codegen, staging, and extraction trees are removed so watcher pressure does not
grow with each completed family.

The flip/rotate-180 subsection followed the same frozen-reference protocol.
Only Eidos candidates and controls were measured during development; the first
completed verification rejected a forward RGB24 route, and the corrected
family received one final canonical-reuse verification. The 60-file payload
and compact archive were then independently extracted and checksum-validated.
Its exploded accepted/rejected runs, codegen bundle, staging, cross-target
build, and extraction copy were removed after sealing.

The quarter-turn scalar series was then sealed in the archive named in section
9. It contains one canonical-reuse family comparison, two saved-binary
Eidos-only A/B brackets, exact retained/rejected codegen, and the desktop and
AArch64 feature proof. OpenCV was never compiled or executed. After independent
extraction and all 85 payload hashes passed, every exploded quarter-turn
benchmark, candidate binary, codegen, staging, validation, and isolated feature
target was removed; scalar quarter-turn timing is frozen until vector-backend
work or the final project seal.

The median, three linear-resize, dense-remap, and channel-order archive
checksums were then revalidated before deleting their redundant exploded
`/tmp/eidos-bench` copies. That removed another 893 MB and 462 filesystem
entries. The benchmark root keeps the reusable full baseline plus only
short-lived evidence for the operation currently under development; completed
Gaussian 3x3 evidence now lives in the sibling archive rather than an
accumulating watched tree.

After the box 3x3 subsection was sealed, its six exploded control/candidate
runs, three isolated feature-test targets, two codegen targets, and one scratch
study tree were removed from `/tmp`. That removed 13 roots totaling 5.8 GB.
The 32,521-byte validated archive and the shared canonical OpenCV reference are
the durable evidence; no exploded box3 metric tree remains.

After mask-combine pass 1 was archived and independently extracted, its formal
output, saved-binary A/B tree, two codegen targets, formal Cargo target,
packaging stage/extraction roots, and loose disassemblies were removed. This
reclaimed about 1.3 GiB; only the validated 20 MB archive and sidecar remain.

After the fixed-ternary Hysteresis subsection passed its archive and
deterministic-rebuild gates, its 7.7 GiB development/build tree, filtered formal
directory, staging and validation extractions, raw tar, deterministic rebuild,
and two member lists were removed. The eight allowlisted roots totaled about
7.9 GiB. The immutable 1,390-cell OpenCV corpus was preserved, and the final
archive sidecar was revalidated after cleanup.

On 2026-07-28, the retained Median 5x5 scalar series was sealed under the same
frozen-reference policy. Static code-generation and correctness gates preceded
two saved-binary Eidos-only A/B/A brackets; OpenCV was not rebuilt or rerun.
After the archive, outer checksum, safe-root listing, independent extraction,
inner manifest, stage-to-extraction comparison, and deterministic rebuild
passed, its 1.7 GiB / 4,862-entry exploded benchmark, candidate/control,
codegen, source-snapshot, staging, and extraction footprint was removed. The
immutable 1,390-cell reference remains in place. Median 5x5 scalar timing is
frozen until a distinct architecture or the final whole-project seal.

After the superseding row-pair archive and sidecar were reverified, six
remaining Median development roots—two evidence trees, two codegen/build
targets, the integrated target, and the feature-verification target—were
removed from `/tmp`. This reclaimed about 4.2 GiB while preserving both
validated Median archives and the immutable canonical reference.

The rejected Median 3x3 full-row sorted-rank-plane experiment was then sealed
as a compact 1,762,039-byte diagnostic archive. Its one Eidos-only A/B/A
bracket, source snapshot, and linked-codegen binaries validate independently;
OpenCV was not compiled or executed. After archive validation, its staging,
extraction, deterministic-rebuild, source-snapshot, bracket, and static-gate
trees were removed. The reusable `/tmp/eidos-codegen` target and immutable
1,390-cell reference were preserved.

The retained Speckle row-pair result and rejected channel-span diagnostic are
sealed together at
`../Eidos-metrics-archive-20260713/eidos-image-ops-speckle-rowpair-scalar-20260728-v1.tar.zst`
(SHA-256
`6ef1daa7700acd0e8abafde05800d5c2f6014b36e1ede9ee6615419d4b80f69e`).
Its sole 56-cell, seven-sample Eidos control/candidate/control bracket contains
1,176 sample rows; independent analysis passed 830 validation checks and binds
the reused OpenCV corpus to manifest
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`.
The 59,163,342-byte archive also carries both exact runners, retained Speckle
source and patch, rejected channel static/rollback evidence, linked codegen,
and the final 442-pass scalar frame/color/filter test log. Its outer checksum,
86-file inner manifest, safe-root listing, zstd stream, independent extraction,
stage comparison, and deterministic rebuild all validate. OpenCV and C++ were
not executed.

The isolated genuine Speckle backend-leaf wave is sealed separately at
`../Eidos-metrics-archive-20260713/eidos-speckle-backend-leaves-static-20260728-v1.tar.zst`
(952,838 bytes; SHA-256
`8411c6fa46976f3be191da0b283b26ba56fc958162d216395b99d487e919932f`).
Its 39-entry inner manifest, outer sidecar, zstd stream, safe 42-member
single-root listing, independent extraction, stage comparison, and
byte-identical deterministic rebuild validate. It retains exact host and
AArch64 linked harnesses, bounded disassembly and reproducible loop-count
script, portable/SSE2/AVX2/NEON source, cross-target oracle logs, no-feature
dependency proof, and complete hashes. This wave contains no filter
integration, timing, or OpenCV command and therefore earns leaf-implementation
credit only, not routed backend or performance credit.

The immediately following packed YCbCr static rejection is sealed separately
at
`../Eidos-metrics-archive-20260713/eidos-image-ops-ycbcr-span-preflight-rejected-20260728-v1.tar.zst`
(SHA-256
`a657c09964e3fe732a2e64f65f79add15d7fdc645597a92b8fb5713b0b264f2b`).
The 8,198,989-byte bundle contains the exact control/candidate binaries,
forward/reverse/full disassembly, rejected source delta, and restored source
hashes. Its 16-file inner manifest, outer checksum, safe-root listing,
independent extraction, and deterministic rebuild validate. The static gate
stopped the experiment before correctness timing or OpenCV work.

The packed-4 exact-half quotient/remainder SWAR rejection is sealed at
`../Eidos-metrics-archive-20260713/eidos-image-ops-packed4-half-swar-preflight-rejected-20260728-v1.tar.zst`
(SHA-256
`7c317c1db3afc77aca54f46aadd64bb59800160d3e650a8ff68740bb026f0355`).
The 1,648,657-byte archive contains the exact retained and rejected linked
binaries, bounded hot-loop disassembly, normalized counts, exact rejected
source and arithmetic proof, toolchain provenance, and the byte-restored
production source. Its 12-file inner manifest, outer checksum, zstd stream,
safe-root/no-symlink listing, independent extraction, stage comparison, and
byte-identical deterministic rebuild all validate. The static gate rejected
the candidate before timing or OpenCV work. Five archived staging, build,
validation, and rebuild roots were then removed from `/tmp`, reclaiming
555,560,761 bytes and 1,702 entries; the compact archive and immutable
1,390-cell reference were reverified afterward.

After both archive sidecars were reverified, 23 allowlisted Speckle,
channel-span, and YCbCr development roots were removed from `/tmp`: the joint
bracket, isolated codegen/build targets, source baselines, staging and
validation trees, deterministic rebuilds, and loose disassemblies. This
reclaimed 1,779,535,291 bytes and 4,624 filesystem entries. Both compact
archives and sidecars were revalidated after deletion; the immutable
1,390-cell OpenCV corpus and its manifest remained in place.
An immediate second pass removed two overlooked channel feature-build targets
and three already-archived cardinal-preflight staging files, reclaiming another
3,810,329,627 bytes and 6,340 entries. Combined cleanup was therefore 28 roots,
5,589,864,918 bytes, and 10,964 entries; all three affected archive sidecars
still validate. The independent seal audit then removed one zero-byte metadata
residue, bringing the final count to 29 roots and 10,965 entries with the byte
total unchanged.

The subsequent Median 3x3 adjacent-row static rejection was sealed before its
large isolated build tree was removed. After validating its outer checksum,
inner manifest, safe listing, independent extraction, stage comparison, and
deterministic rebuild, five allowlisted roots were deleted: the exploded
preflight/build tree, packaging stage, verification extraction, rebuild
archive, and a loose byte-identical duplicate of the already archived Median3
bracket. This reclaimed 400,304,317 bytes and 980 filesystem entries. Both
durable Median3 archives and the immutable 1,390-cell reference were
revalidated after cleanup.

The route-sidecar migration then removed its isolated verification target and
generated Python caches after all Rust/Python gates passed, reclaiming
approximately 2.2 GB without deleting benchmark evidence. The Speckle backend
leaf wave removed eight allowlisted build/harness roots and, after promoting
and independently re-extracting its durable archive, both exploded evidence
copies. Those ten roots reclaimed 2,003,209,945 bytes and 6,101 entries. The
952,838-byte archive sidecar and immutable OpenCV manifest were revalidated
afterward.

A later watcher-pressure pass revalidated the completed Gaussian 5x5 archive,
its sidecar, zstd stream, and byte-identical deterministic rebuild before
removing only its redundant `/tmp` formal copy, saved-binary bracket, desktop
and AArch64 profile targets, Cargo targets, packaging/extraction trees, member
lists, and rebuild archive. The 16 allowlisted paths reclaimed 8,102,560,567
bytes and 13,685 filesystem entries. The durable Gaussian archive still has
SHA-256
`75c365fafbe417049e91435e8b8e17e5dd97b2ac82d833811fdc77b705157953`,
and the immutable 1,390-cell reference trust pin remains
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`.

The four Myra benchmark drivers now default generated run trees to
`${EIDOS_BENCH_OUTPUT_ROOT:-/tmp}/eidos-bench` instead of repository `target/`.
An explicit `--output-dir` is unchanged. Cargo and OpenCV build-cache locations
remain separate and explicit.

The center-crop static/correctness preflight is durably sealed at
`../Eidos-metrics-archive-20260713/eidos-center-crop-span-preflight-20260728-v2.tar.zst`
(1,811,932 bytes; SHA-256
`b6083087a53a41e1442d9f474bf59fd5cd5222780bc8702315f051afa38155f8`).
Its basename sidecar, zstd stream, 32-member safe single-root listing with no
symbolic or hard links, 25-entry inner manifest, independent extraction, and
byte-identical deterministic rebuild validate. It contains control/final
linked binaries and bounded assembly, exact source snapshots and deltas,
no-feature/Rayon/AArch64 correctness logs, and the static-retain report; it
contains no timing run and does not duplicate or modify the immutable OpenCV
reference. The preflight had already removed 1,435,584,107 bytes across 4,121
isolated build entries. After promotion, only the redundant promotion
verification extraction and member list were removed, adding exactly
11,904,341 bytes and 33 entries of cleanup; total scoped cleanup is
1,447,488,448 bytes and 4,154 entries.

The one permitted follow-on CenterCrop scalar bracket is sealed separately at
`../Eidos-metrics-archive-20260713/eidos-image-ops-center-crop-span-scalar-20260728-v1.tar.zst`
(15,664 bytes; SHA-256
`0e0af50d96998a9b1c3b198a0fb472fd39ead567e93651af7c8fd34c0c314125`).
Its basename sidecar, zstd stream, safe 26-member single-root listing with no
links, 20-entry inner manifest, independent extraction, stage comparison, and
byte-identical deterministic rebuild validate. The compact payload contains
only the three raw Eidos legs, exact manifests, per-cell/aggregate analysis,
report, validation gates, and reference binding. That binding points to the
separate static archive above by path and SHA-256 and authenticates the reused
1,390-cell OpenCV corpus with trust pin
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`;
neither OpenCV nor C++ was rerun. After promotion, the exploded bracket/static
extraction plus packaging stage, independent verification extraction, and
deterministic-rebuild root were deleted. Those four exact roots reclaimed
12,219,360 bytes and 111 filesystem entries. Both CenterCrop archive sidecars
and the frozen reference pin were revalidated after cleanup.

The retained nearest-quarter scalar subsection is sealed at
`../Eidos-metrics-archive-20260713/eidos-image-ops-resize-nearest-quarter-scalar-20260728-v1.tar.zst`
(74,526,643 bytes; SHA-256
`ffb09e69e982acf698cdc4db102b01c7c7277a9adab2c4940664643af5cf8d9b`).
Its basename sidecar, zstd stream, 103-member safe single-root listing with no
links (73 files and 30 directories), 72-entry inner manifest, independent
extraction, stage comparison, and byte-identical deterministic rebuild
validate. The payload contains the
saved-binary control/candidate/control bracket, exact source snapshots,
linked-code audit, correctness and cross-target logs, per-cell analysis, and
the canonical-input/reference binding. The immutable OpenCV 5 corpus was
reused under trust pin
`63534039404ff5733fd581a24201cbc321b0e179d2d6d1014946129db836e259`;
neither C++ nor OpenCV was compiled or executed. After promotion and
independent verification, the redundant packaging, extraction, rebuild, and
build roots were removed, reclaiming about 2.278 GB and 2,024 filesystem
entries while preserving the archive, sidecar, and frozen reference.
