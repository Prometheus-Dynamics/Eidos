# Eidos Release Review - 2026-07-12

## Verdict

**No-go for 1.0.** The workspace now builds across its advertised feature surface, but
several correctness, packaging, and product-contract issues remain release blockers.
V651 remains the accepted source performance baseline; V652-V654 are diagnostic PGO
builds and are not reproducible release baselines.

## Closed In This Pass

- Restored `eidos-aruco` without Rayon by keeping the parallel split closures and
  `rayon::join` inside the `rayon` feature boundary.
- Fixed running-variance SIMD tail indexing. Public-path tests cover widths 5, 7, 9,
  and 17 in SIMD-enabled and scalar builds.
- Removed circular resize and scene glob re-exports that were future-incompatible.
- Reconciled four stale `eidos-mask` assertions with the current emitter, provisional
  label, and interior-fill contracts. The full mask suite is green: 731/731.
- Repaired all stale benchmark targets. Both `cargo check --workspace` and
  `cargo check --workspace --all-targets --all-features` now pass.
- Fixed the full-word frontend split panic for frames shorter than one mask tile and
  pinned every height from 0 through 96.
- Fixed temporal duplicate IDs advancing a track more than once per frame while
  preserving last-observation-wins behavior. Quaternion smoothing now aligns `q` and
  `-q` before interpolation. The temporal suite is green: 38/38.
- Added exact V651 still/video fixtures and made payload hashes part of benchmark
  qualification. Candidate trials can no longer qualify by matching another wrong
  trial or merely exceeding an old detection count.
- Fixed the CM5 still harness mutating `SUMMARY.txt` after hashing it into the archive
  manifest.

## Accepted Detector Baseline

| Workload | Exact output | Payload SHA-256 | V651 CM5 wall p95 |
|---|---:|---|---:|
| 78 hostile stills | 1368 | `b8995ffe0f2390f...` | 1.894 / 1.967 / 1.866 ms |
| 2042-frame video | 3149 on 1795 frames | `9e701d0a8d48f665...` | 1.811 / 1.870 / 1.806 ms |

The still p95 values are individual repeated trials, not an average percentile. The
video maximum is three detections per frame. Exact fixtures live in
`fixtures/benchmarks/`.

V652 still-trained PGO improved still averages but regressed video. V653 video-trained
PGO improved mean video p95 by about 53 us. V654 combined PGO improved mean video p95
by about 22 us. Trial/order variance is large enough that none replaces V651 without a
checked-in profile generation/use pipeline and stronger interleaved testing.

## Release Blockers

1. **Canonical detector is not the public default.** V651 depends on roughly 254
   environment defaults installed by unpublished `tools/fastedge-env`; the facade
   exposes a different detector stack. Replace this with a typed, immutable runtime
   configuration and make the reviewed detector directly constructible.
2. **Family independence is not qualified.** The accepted video returns zero for
   wrong 25h9 and 36h10 dictionaries, but still aliases 1692 detections as 16h5 and
   12289 as ArUco 4x4_50. Dictionary selection must not silently reinterpret the same
   scene at those rates.
3. **Calibration math is not release-correct.** The current calibration package does
   not implement the advertised Zhang/bundle-adjustment solution, builds the
   undistortion map in the wrong direction, uses `p1` where fisheye `k4` is required,
   and exposes a matrix that is not a fundamental matrix.
4. **Frame/draw alpha composition is incorrect.** Straight-alpha source-over does not
   account for destination alpha. Odd-width YUYV validation also permits a layout that
   later performs invalid chroma access.
5. **Sampling border contracts are wrong or panic-prone.** Reflect101 and Mirror are
   reversed, and malformed public layouts can reach unchecked indexing.
6. **Mask CCL has a dimension hazard.** Packed coordinates narrow `x` to `u16`.
7. **Packaging is not publishable.** Styx is a Git development dependency, and
   geometry/test-fixtures form a packaging cycle. Publish dry-runs need to pass from a
   clean checkout.

## Package Matrix

| Package | Status | Highest-priority action |
|---|---|---|
| `eidos` | Hold | Point facade at the reviewed detector and typed config. |
| `eidos-aruco` | Improved | Small-height split fixed; remove hidden env contract. |
| `eidos-benches` | Improved | Split/retire the obsolete 60k-line detector clone. |
| `eidos-calibration` | Blocked | Correct camera model, solver, and map semantics. |
| `eidos-color` | Review | Consolidate conversion ownership and validate SIMD tails. |
| `eidos-contour` | Review | Keep contour geometry ownership; remove duplicated run types. |
| `eidos-core` | Review | Narrow public contracts and centralize runtime config. |
| `eidos-detectors` | Hold | Make V651 orchestration the single product path. |
| `eidos-draw` | Blocked | Correct straight-alpha source-over. |
| `eidos-filter` | Review | Tighten feature and scratch ownership. |
| `eidos-frame` | Blocked | Reject odd-width YUYV and correct alpha semantics. |
| `eidos-geometry` | Improved | Future-incompatible exports fixed; resolve packaging cycle. |
| `eidos-io` | Review | Exercise failure paths and blocking behavior. |
| `eidos-macros` | Review | Add expansion/compile-fail coverage. |
| `eidos-mask` | Hold | Fix dimension hazards; make it sole CCL/run owner. |
| `eidos-motion` | Improved | SIMD tail fixed and 59/59 tests pass. |
| `eidos-sampling` | Blocked | Correct border modes and validate layouts before indexing. |
| `eidos-scratch` | Review | Clarify lifetime/reset contracts and cap retained memory. |
| `eidos-temporal` | Improved | Duplicate-ID and quaternion fixes pass 38/38 tests. |
| `eidos-test-fixtures` | Hold | Break geometry packaging cycle. |
| `eidos-examples` | Review | Keep examples on supported public APIs only. |
| `eidos-fastedge-env` | Blocked | Replace env installer with typed product configuration. |

## Performance Direction

The dominant remaining cost is emit/CC, especially on video: about 13,128 retained
runs and 1,657 temporary labels per frame versus about 5,286 runs and 303 labels on
the still suite. The next experiments should preserve exact fixture hashes and use
ABBA/BAAB ordering on CM5.

1. Establish a genuinely reportless CCL path. Production CCL still executes clocks
   and copies diagnostics when timing features are disabled.
2. Measure a `u32` root-area store in place of `usize` on AArch64.
3. Cold-split rejected/diagnostic branches from the production CCL call site.
4. Test an aligned 64-bit compact run record only after exact payload equivalence is
   machine-enforced.

Each experiment gets one V-number, fresh control/candidate binaries, exact still and
video hashes, per-trial percentiles, device frequency/temperature/IRQ provenance, and
retention only after repeated interleaved wins. Inclusive stage timings must not be
summed as if they were disjoint.

## Verification

Passing in this pass:

```text
cargo check -p eidos-aruco --no-default-features
cargo check -p eidos-aruco --features rayon
cargo test -p eidos-motion --all-features       # 59 passed
cargo test -p eidos-motion --no-default-features
cargo test -p eidos-mask --all-features         # 731 passed
cargo test -p eidos-temporal --all-features     # 38 passed
cargo check --workspace
cargo check --workspace --all-targets --all-features
cargo fmt --all -- --check
bash -n scripts/cm5-fastedge-run.sh scripts/cm5-video-secondary-test.sh
python3 -m py_compile tools/summarize_detector_stream.py
```

Not yet run after these release-only changes: a fresh CM5 V651 still/video execution.
The detector hot path was not changed, but the updated qualification harness should be
proved once on-device before the next V-numbered performance experiment.
