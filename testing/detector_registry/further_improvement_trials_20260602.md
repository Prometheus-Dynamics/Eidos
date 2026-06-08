# Further Improvement Trials - 2026-06-02

Purpose: test small improvements against the current single universal detector
without introducing filename checks, board prediction, frame-size gates, or a
second detector. All candidates below are diagnostic unless explicitly accepted.

Current production failure classification:

- `testing/detector_registry/current_failure_classification_20260602.md`

Latest diagnostic branch:

- solved-region suppressed dark-ROI selector probe recorded in
  `testing/detector_registry/current_failure_classification_20260602.md`
- probe script:
  `testing/detector_registry/dark_roi_selector_probe.py`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_newids_20260602`
- sha256:
  `1d5c08be303a4cf76c18ef00e818b8b7ca5eb5cab8405afd7e01add7b6200640`
- verdict: do not promote yet. `cap010` can be recovered with one small
  pixel-only ROI, but selector cost is not included in the timing and the
  count-only still gate hides an existing `cap001` duplicate-id/missing-id
  quality issue.

Current measurement correction:

- `testing/cm5_universal_gate.sh` now records `unique_ids` and `duplicate_ids`
  for each still and treats duplicate still outputs as quality failures.
- duplicate-aware baseline output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_id_quality_20260602_work`
- same production artifact SHA:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- corrected still quality:
  `50 OK / 8 LOW / 4 HIGH / 6 DUPLICATE`
- duplicate cases:
  `j1`, `j4`, `cap001`, `cap002`, `cap003`, `cap004`

Duplicate-class follow-up:

- `cap002` source classification shows duplicate IDs are distinct false
  decodes from weak-rescue full-trace output, not simply overlapping duplicate
  quads.
- rejected follow-ups are recorded in
  `testing/detector_registry/current_failure_classification_20260602.md`:
  quality dedup, widened quality dedup, lower full-ROI split thresholds,
  disabling tile proposal, disabling boundary postdecode rescue, existing
  weak-rescue evidence filters, spatial overlap grouping, and global grid-score
  thresholds.
- next viable direction: source-local decode ambiguity/margin test, not
  post-hoc same-ID dedup or board-aware filtering.

## Artifact

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_tile_missing_only_20260602`
- sha256: `dd92fd5140dfdbb954c753f2f3b24b20fb46e9d5ebada58c042d6a5f9b13a765`
- profile: `cm5-universal-3000`
- robot dataset: `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- still dataset: `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest.csv`
- threads: `RAYON_NUM_THREADS=2`

## Horizontal Edge ROI Probe

Output: `/tmp/eidos_horizontal_edge_probe_20260523_054213`

Command shapes:

```text
--horizontal-edge-rois
--horizontal-edge-rois --horizontal-edge-min-run 16 --horizontal-edge-max-run 180 --horizontal-edge-pad 12 --horizontal-edge-x-slop 12 --horizontal-edge-max-rois 32
--horizontal-edge-rois --horizontal-edge-min-run 16 --horizontal-edge-max-run 220 --horizontal-edge-pad 16 --horizontal-edge-x-slop 20 --horizontal-edge-max-rois 64
```

Key targeted results:

| Case | Baseline | Default | Cap32 | Cap64/pad16 | Verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| `n17` | 2 / 2.96 ms | 2 / 10.98 ms | 2 / 5.51 ms | 2 / 16.20 ms | no recovery, slower |
| `n18` | 2 / 2.86 ms | 2 / 22.32 ms | 2 / 7.42 ms | 2 / 17.03 ms | no recovery, slower |
| `n20` | 1 / 3.97 ms | 1 / 4.26 ms | 1 / 4.23 ms | 1 / 4.35 ms | no recovery |
| `cap017` | 2 / 8.79 ms | 2 / 12.71 ms | 1 / 13.12 ms | 2 / 12.50 ms | no recovery, one regression |
| `c8` | 18 / 13.02 ms | 9 / 20.19 ms | 9 / 15.90 ms | 9 / 20.29 ms | count regression |
| `c9` | 19 / 15.35 ms | 15 / 31.02 ms | 19 / 20.30 ms | 16 / 23.69 ms | count/timing regression |
| `cap008` | 20 / 9.22 ms | 20 / 26.84 ms | 2 / 4.35 ms | 20 / 14.04 ms | severe regression in cap32 |
| `j1` | 32 / 13.90 ms | 16 / 10.47 ms | 32 / 21.44 ms | 32 / 26.66 ms | count/timing regression |

Verdict: reject. Pairing horizontal runs creates ROI pollution and does not
recover the dim/blur target class.

## Fixed-Dark Bbox Quad Probe

Output: `/tmp/eidos_fixed_dark_bbox_quad_probe_20260523_054314`

Command shapes:

```text
--fixed-dark-roi-evidence --fixed-dark-roi-threshold 88 --fixed-dark-roi-max-area-percent 20 --fixed-dark-roi-bbox-quads --fixed-dark-roi-bbox-only
--fixed-dark-roi-evidence --fixed-dark-roi-threshold 88 --fixed-dark-roi-max-area-percent 20 --fixed-dark-roi-bbox-quads
--fixed-dark-roi-tile-evidence --fixed-dark-roi-threshold 88 --fixed-dark-roi-tile-sample-x 4 --fixed-dark-roi-tile-sample-y 4 --fixed-dark-roi-max-area-percent 20 --fixed-dark-roi-bbox-quads --fixed-dark-roi-bbox-only
```

Key targeted results:

| Case | Baseline | Bbox-only | Bbox+ROI | Tile bbox-only | Verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| `n17` | 2 / 2.94 ms | 2 / 1.50 ms | 2 / 7.54 ms | 2 / 3.08 ms | bbox-only faster |
| `n18` | 2 / 2.88 ms | 2 / 1.45 ms | 2 / 6.84 ms | 2 / 2.96 ms | bbox-only faster |
| `n20` | 1 / 4.00 ms | 1 / 4.38 ms | 1 / 4.93 ms | 1 / 4.03 ms | no improvement |
| `cap017` | 2 / 8.76 ms | 2 / 9.82 ms | 2 / 12.71 ms | 2 / 9.30 ms | slower |
| `c8` | 18 / 16.50 ms | 4 / 3.34 ms | 10 / 16.79 ms | 18 / 13.72 ms | bbox paths lose detections |
| `c9` | 19 / 13.97 ms | 15 / 12.88 ms | 15 / 14.27 ms | 19 / 18.88 ms | count/timing regression |
| `cap008` | 20 / 9.40 ms | 20 / 3.91 ms | 20 / 4.58 ms | 20 / 9.42 ms | faster on this case only |
| `j1` | 32 / 15.22 ms | 15 / 5.15 ms | 15 / 6.19 ms | 32 / 14.11 ms | bbox paths lose detections |

`--detection-dedup-quality` did not fix the count loss:
`/tmp/eidos_fdbbox_dedup_quality_probe_20260523_054350`.

Verdict: reject. Direct bbox quads can reduce work in some cases, but they
poison detection quality/dedup on normal boards. They are not a deployable
shortcut.

## Tail Knob Targeted Probe

Output: `/tmp/eidos_tail_knob_probe_20260523_054417`

Command shapes:

```text
--tile-roi-rescue
--weak-rescue-disable-tile-proposal
--run-boundary-postdecode-rescue-min-rois-after-two-detections 9999
```

Targeted result:

- `--tile-roi-rescue` is rejected because it drops `j1` from `32` to `14` and
  `j4` from `30` to `22`.
- `--weak-rescue-disable-tile-proposal` preserved the targeted counts but did
  not show a strong targeted timing win.
- disabling boundary postdecode rescue preserved targeted still counts and
  slightly improved some robot/tail timings, so it was promoted to full-gate
  verification.

## Full Gate Verification

Baseline output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_baseline_weak_tile_missing_20260602_071727`

| Scope | Detections / quality | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| robot | 3016 detections | 3.111 ms | 2.801 ms | 3.909 ms | 20.112 ms |
| stills | 56 OK / 8 LOW / 4 HIGH | 8.256 ms | 6.936 ms | 17.460 ms | 21.125 ms |
| combined | 2110 frames | 3.277 ms | 2.809 ms | 4.422 ms | 21.125 ms |

Disable weak-rescue tile proposal output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_no_tile_proposal_20260602_071743`

| Scope | Detections / quality | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| robot | 3016 detections | 3.115 ms | 2.811 ms | 3.938 ms | 19.635 ms |
| stills | 52 OK / 12 LOW / 4 HIGH | 8.257 ms | 7.775 ms | 18.315 ms | 22.341 ms |
| combined | 2110 frames | 3.281 ms | 2.822 ms | 4.426 ms | 22.341 ms |

Verdict: reject. Same robot count, worse still quality and still timing.

Disable boundary postdecode rescue output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_no_boundary_post_20260602_071800`

| Scope | Detections / quality | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| robot | 3011 detections | 3.090 ms | 2.779 ms | 3.859 ms | 19.817 ms |
| stills | 56 OK / 8 LOW / 4 HIGH | 8.126 ms | 6.907 ms | 15.787 ms | 21.529 ms |
| combined | 2110 frames | 3.252 ms | 2.789 ms | 4.354 ms | 21.529 ms |

Repeat output:
`/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_no_boundary_post_repeat_20260602_071829`

| Scope | Detections / quality | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| robot | 3011 detections | 3.079 ms | 2.775 ms | 3.813 ms | 19.476 ms |
| stills | 56 OK / 8 LOW / 4 HIGH | 8.344 ms | 6.964 ms | 17.744 ms | 21.054 ms |
| combined | 2110 frames | 3.249 ms | 2.787 ms | 4.211 ms | 21.054 ms |

Verdict: not adopted yet. It consistently improves robot timing by about
`20-40 us` p50 and `50-100 us` p95, but loses 5 robot detections and the still
p95 improvement did not reproduce. This is too small to promote without a
specific reason to trade detections for a minor timing gain.

## Standing After These Trials

One bounded profile change is accepted from this batch after PGO verification:

```text
--weak-rescue-split-full-roi
--weak-rescue-split-full-roi-overlap 128
--weak-rescue-split-full-roi-min-area 1000000
```

This does not add a new detector or a fallback detector. It only splits a single
frame-like weak-rescue trace ROI when that ROI is above `1,000,000` pixels. The
same weak-rescue mask, quad extraction, decode, and postprocess path still runs;
the split only bounds pathological full-frame trace work.

The source profile was pinned in
`crates/benches/src/bin/video_aruco_component_prefilter.rs`:

- `CM5_UNIVERSAL_3000_PROFILE`
- `realtime_standard_args`
- profile-lock tests

Local tests:

```text
cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon cm5_universal_3000_profile_locks_rescue_and_speed_flags
cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings
```

Both pass. Running without `--features rayon` is not a valid verification for
this detector binary; the file already depends on rayon-gated compact-run
functions for the deployed path.

## Accepted PGO Verification

PGO artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256: `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- baseline output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_baseline_20260602_072417`
- split output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_split_o128_min1m_20260602_072432`

| Scope | Baseline | Split min1m/o128 | Result |
| --- | ---: | ---: | --- |
| robot detections | 3017 | 3017 | preserved |
| still quality | 56 OK / 8 LOW / 4 HIGH | 56 OK / 8 LOW / 4 HIGH | preserved |
| robot avg | 1.353 ms | 1.334 ms | improved |
| robot p50 | 1.057 ms | 1.043 ms | improved |
| robot p95 | 2.145 ms | 2.036 ms | improved |
| robot max | 16.406 ms | 16.294 ms | improved |
| still avg | 5.964 ms | 5.763 ms | improved |
| still p50 | 5.332 ms | 5.175 ms | improved |
| still p95 | 13.242 ms | 12.840 ms | improved |
| still max | 18.642 ms | 15.563 ms | improved |
| combined avg | 1.501 ms | 1.477 ms | improved |
| combined p50 | 1.068 ms | 1.055 ms | improved |
| combined p95 | 2.850 ms | 2.765 ms | improved |
| combined max | 18.642 ms | 16.294 ms | improved |

Worst still movement:

| Still | Baseline | Split min1m/o128 |
| --- | ---: | ---: |
| `j3` | 18.642 ms / 30 detections | 14.805 ms / 30 detections |
| `j2` | 16.857 ms / 30 detections | 15.563 ms / 30 detections |
| `c8` | 14.754 ms / 18 detections | 11.199 ms / 18 detections |
| `cap001` | 13.242 ms / 30 detections | 12.840 ms / 30 detections |

Verdict: accept as a profile-level tail reduction for the PGO production
artifact. It preserves detection counts and improves video, still, and combined
timing in the same full gate.

## Single-Detector Tooling Alignment

After accepting the PGO split profile, the local realtime and manager entry
points were checked for detector drift.

Realtime example:

- file: `crates/benches/src/bin/styx_aruco16h5_realtime.rs`
- before: stale metadata and status text could describe a hybrid fast/slow
  detector shape.
- after: uses `RealtimeComponentPrefilterDetector::new`, which is backed by
  `realtime_standard_args` and the `cm5-universal-3000` profile defaults.
- live capture metadata now writes:
  - `mode=SINGLE_DETECTOR_PROFILE`
  - `detector=RealtimeComponentPrefilterDetector::detect_luma`
  - `profile=cm5-universal-3000`
  - `hybrid_wrapper=false`

Detector manager:

- file: `crates/benches/src/bin/detector_manager.rs`
- deployable ID: `deployable-universal-profile-v2`
- deployable artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- deployable SHA:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`

## Dark Missing-Quad Root-Cause Probes

Target case: `cap010`, missing expected id `22` near center `(757,424)`.
These probes are diagnostic only. They are not production detector variants.

Injected quad probe:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_inject_quad_20260602`
- sha256:
  `7b008076ed04a3b9e4305a3002c1ce679020eeb145a02de4742d1b3621f1e31c`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_inject_quad_probe_20260602_work`
- result: the injected TL/TR/BR/BL quad decodes as id `22`, survives
  postprocess, and raises `cap010` to 30 ids (`0..29`).
- conclusion: decode, sampling, and final filtering are not the root cause.
  The first failure is candidate/quad generation.

Weak-rescue mask sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_weak_mask_sweep_20260602_work4`
- radius sweep: `15,31,51,81,111`
- offset sweep: `1,2,4,6,8,12,16`
- result: all cases remained at 29 detections and missed id `22`.
- conclusion: existing weak-rescue mask knob movement is not enough.

Local-dark mean mask probe:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_local_dark_20260602`
- sha256:
  `daa5b0b447823def15e8cb38ee35374c4a526b06fd483d4715d9f9951707fffe`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_local_dark_sweep_20260602_work`
- result: did not recover id `22`; targeted single-still time was about
  `25..29 ms`.
- verdict: reject. It is too slow and does not fix the target failure.

Blackhat mask probe:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_20260602`
- sha256 after deque cleanup:
  `a0e12d67df2ca753ba1ef08c888d492c57e9507f160d99d53f361dfedd94b847`
- outputs:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_blackhat_sweep_20260602_work`,
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_blackhat_sweep_optdeque_20260602_work`
- result: recovers id `22` through real contour, decoder, and postprocess.
- timing: full-frame scalar blackhat is about `62..64 ms` on the 1280x720
  still.
- verdict: reject for production. It proves the image evidence exists, but the
  full-frame implementation is far outside budget.

ROI-scoped blackhat probe:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_roi_20260602`
- sha256:
  `dd6315da0f235eeb05513f07bcccde6f8aa24a2df7efcfd2435e88ef63da10bf`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_blackhat_roi_probe_20260602_work`

| Case | Count | Has id22 | Time |
| --- | ---: | --- | ---: |
| control | 29 | no | 11.938 ms |
| full blackhat | 30 | yes | 64.784 ms |
| ROI120 `700:365:120:120` | 30 | yes | 13.442 ms |
| ROI160 | 30 | yes | 13.832 ms |
| ROI220 | 30 | yes | 15.115 ms |
| ROI320 | 30 | yes | 17.723 ms |
| ROI480 | 30 | yes | 25.639 ms |

Conclusion: blackhat cost scales with ROI area, and a tight ROI adds about
`1.5 ms` on this non-PGO diagnostic binary. This is still diagnostic because
the ROI was manually supplied.

Luma-tile ROI probe:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_component_rois_20260602`
- sha256:
  `9a5ee10fb4e23ddc1121c8c59ae1f89d5f3ff240346aac4842d97acb4fd7ab80`
- targeted outputs:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_blackhat_component_roi_probe_20260602_work`,
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_luma_tile_direct_probe_20260602_work`

Targeted `cap010` result:

| Case | Count | Has id22 | Time | Note |
| --- | ---: | --- | ---: | --- |
| control | 29 | no | 13.534 ms | baseline diagnostic binary |
| `--luma-tile-rois` | 30 | yes | 29.538 ms | recovered before blackhat |
| sensitive luma-tile | 30 | yes | 34.898 ms | recovered before blackhat |

Full gate for direct `--luma-tile-rois`:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_luma_tile_direct_20260602_work`
- command added detector arg: `--luma-tile-rois`
- robot: `3196` detections, avg `48.777 ms`, p50 `48.703 ms`,
  p95 `54.669 ms`, p99 `57.213 ms`, max `63.672 ms`
- stills: `48 OK / 15 LOW / 5 HIGH`, avg `22.979 ms`, p50 `15.502 ms`,
  p95 `43.531 ms`, p99 `60.952 ms`, max `60.952 ms`
- combined: `2110` frames, avg `47.945 ms`, p50 `48.586 ms`,
  p95 `54.580 ms`, p99 `57.213 ms`, max `63.672 ms`
- worst still failures include:
  `j3 LOW 21`, `j5 LOW 20`, `c1 HIGH 16`, `c2 HIGH 14`, `c3 LOW 14`,
  `c4 LOW 16`, `c6 LOW 16`, `c7 LOW 14`, `c8 LOW 10`, `c9 LOW 15`,
  `cap001 LOW 21`, `cap002 HIGH 32`, `cap009 LOW 17`,
  `cap014 HIGH 16`, `cap015 HIGH 15`, `cap021 LOW 22`.

Verdict: reject for production. `--luma-tile-rois` is useful evidence that
the dark missing-quad class can be recovered from image-derived ROIs, but this
implementation is pathologically expensive on the full workload and worsens
still quality.

Luma-tile proposal accounting:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_luma_tile_probe_20260602`
- sha256:
  `3e292032530baaffa2e4b827d4483aeef3d088113fda525df0f8c3557c3abdc3`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/luma_tile_probe_20260602_work`
- detector args: accepted production args only; `--luma-tile-rois` was not
  enabled. The env-only `EIDOS_LUMA_TILE_PROBE_CSV` measured proposal
  generation without appending proposals to detection.

| Scope | Proposal avg | Proposal P50 | Proposal P95 | ROIs P50/P95 | Area P50/P95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| robot | 3064.7 us | 3063 us | 3123 us | 25 / 28 | 1320512 / 1424256 |
| stills | 1924.8 us | 2591 us | 3580 us | 15 / 31 | 670784 / 1334144 |

Conclusion: the luma-tile proposal generator itself is already too expensive
for the target budget on robot frames, and its default proposals cover too much
of the image. The rejected full-gate timing was not only a contour/decode issue.

Coarse `cap010` luma-tile sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_luma_coarse_sweep_20260602_work`
- all cases below used `--luma-tile-rois` and recovered id `22`:

| Case | Total | Proposal | ROIs | Area |
| --- | ---: | ---: | ---: | ---: |
| default | 31.752 ms | 2610 us | 16 | 670784 |
| sample step 2 | 30.841 ms | 1096 us | 16 | 670784 |
| sample step 4 | 27.890 ms | 657 us | 16 | 678848 |
| tile 32 step 4 | 29.703 ms | 359 us | 20 | 786496 |

Conclusion: coarser sampling makes proposal generation much cheaper while still
recovering the dark missing quad on `cap010`, but normal ROI downstream work is
still much too expensive because the selected ROIs are large board regions.

Bounded `cap010` luma-tile sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_luma_cap_sweep_20260602_work`
- fixed args:
  `--luma-tile-rois --luma-tile-sample-step 4`

| Max ROIs | Count | Has id22 | Total | Proposal | Area |
| ---: | ---: | --- | ---: | ---: | ---: |
| 1 | 29 | no | 15.628 ms | 680 us | 63232 |
| 2 | 30 | yes | 16.846 ms | 662 us | 126464 |
| 4 | 30 | yes | 19.949 ms | 659 us | 246272 |
| 8 | 29 | no | 22.637 ms | 662 us | 460608 |
| 16 | 30 | yes | 28.041 ms | 673 us | 678848 |

Tight best case:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_luma_tight_sweep_20260602_work`
- args:
  `--luma-tile-rois --luma-tile-sample-step 4 --luma-tile-max-rois 2 --luma-tile-pad 0 --luma-tile-dilate 0`
- result: `30` detections, id `22` recovered, total `14.230 ms`,
  proposal `575 us`, `2` ROIs, area `71680`.
- proposal boxes: `992:16:256:160;720:320:192:160`.

Full gate for tight bounded luma:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_luma_tile_bounded_20260602_work`
- args:
  `--luma-tile-rois --luma-tile-sample-step 4 --luma-tile-max-rois 2 --luma-tile-pad 0 --luma-tile-dilate 0`
- robot: `3077` detections, avg `12.262 ms`, p50 `12.648 ms`,
  p95 `17.878 ms`, max `25.096 ms`
- stills: `54 OK / 11 LOW / 3 HIGH`, avg `9.329 ms`, p50 `8.744 ms`,
  p95 `17.499 ms`, max `22.675 ms`
- worst failures include `j3 LOW 2`, `j4 LOW 29`, `m6 LOW 21`,
  `c1 HIGH 20`, `c2 HIGH 17`, `c3 LOW 19`, `c4 LOW 19`,
  `cap016 LOW 0`.

Verdict: reject for production. Even two luma-tile ROIs per frame are too slow
and destabilize still quality when routed through the normal ROI contour path.

Tight luma-derived blackhat ROI probe:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_tight_blackhat_probe_20260602_work`
- tested manual ROIs from the tight luma proposals without enabling
  `--luma-tile-rois`.

| Case | ROIs | Count | Has id22 | Total |
| --- | --- | ---: | --- | ---: |
| tight1 | `720:320:192:160` | 29 | no | 11.898 ms |
| tight2 | `992:16:256:160;720:320:192:160` | 29 | no | 11.624 ms |
| pad8 second | `520:312:272:176` | 29 | no | 12.922 ms |
| pad8 two | `776:152:272:176;520:312:272:176` | 29 | no | 11.605 ms |

Verdict: reject. The luma recovery on `cap010` is not reproduced by simply
running blackhat over the same tight boxes.

Existing luma-source check:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_existing_luma_sources_20260602_work`

| Case | Count | Has id22 | Total |
| --- | ---: | --- | ---: |
| control | 29 | no | 11.576 ms |
| `--luma-subsample-mask-rois` | 29 | no | 11.551 ms |
| `--luma-subsample-mask-rois --luma-tile-sample-step 4` | 29 | no | 11.586 ms |
| `--luma-sampled-edge-rois` | 29 | no | 11.873 ms |
| `--luma-sampled-edge-rois --luma-tile-sample-step 4` | 29 | no | 12.936 ms |

Verdict: reject. Existing non-tile luma ROI sources do not recover the
`cap010` missing-quad failure.

Pre-luma weak-rescue planning probe:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_luma_plan_preluma_20260602`
- sha256:
  `a67c3757add190221c75db8ccd092100b0be446d49db749339744330d59c7f0b`
- env:
  `EIDOS_DEBUG_WEAK_RESCUE_PLAN_PRE_LUMA=1`
- candidate args:
  `--luma-tile-rois --luma-tile-sample-step 4 --luma-tile-max-rois 2 --luma-tile-pad 0 --luma-tile-dilate 0`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_luma_bounded_preluma_20260602_work`

Purpose: test whether luma ROIs can be candidate evidence without steering the
weak-rescue kind. The env switch makes weak-rescue planning use the pre-luma
ROI list while the later candidate path still sees luma ROIs.

Targeted still check:

| Still | Production-count diag | Bounded luma | Pre-luma plan |
| --- | ---: | ---: | ---: |
| `cap010` | 29, id22 missing | 30, id22 recovered | 30, id22 recovered |
| `j3` | 30 | 2 | 30 |
| `cap016` | 14 | 0 | 14 |

Full gate:

- robot: `3013` detections, avg `6.664 ms`, p50 `4.697 ms`,
  p95 `16.012 ms`, p99 `19.329 ms`, max `22.862 ms`
- stills: `50 OK / 14 LOW / 4 HIGH`, avg `9.098 ms`, p50 `8.494 ms`,
  p95 `17.720 ms`, max `22.754 ms`
- worst failures include `j1 LOW 4`, `j4 LOW 29`, `n12 LOW 2`,
  `n14 LOW 2`, `n15 LOW 2`, `n9 LOW 2`, `c1 HIGH 20`, `c2 HIGH 17`,
  `c3 LOW 19`, `c4 LOW 19`, `c6 LOW 19`, `c7 LOW 19`, `c8 LOW 18`,
  `cap022 LOW 2`.

Verdict: reject for production. The hypothesis is partly supported: keeping
luma ROIs out of weak-rescue planning fixes the specific `j3` and `cap016`
regressions while preserving `cap010` recovery. However, the candidate still
destroys full-suite quality and latency. Luma ROIs cannot be generally appended
to the active candidate path.

Deferred luma ROI probes:

Purpose: test whether luma tile ROIs can be isolated from initial ROI trace,
initial detection count, and weak-rescue planning, then traced after the normal
path. This checks if the luma signal can be supplemental without suppressing
the existing detector.

Diagnostics:

- defer-after-rescue binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_luma_defer_20260602`
- defer-after-rescue sha256:
  `dfc06c3099ce0e54520b1df29c1a105c242a4d5819f3301bd8d710a270dbdd74`
- defer weak-args binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_luma_defer_weakargs_20260602`
- defer weak-args sha256:
  `fcf57030ebbb84237e1a4b31a0b60d797744764d8118a0265e6a9806275aeed1`
- defer union binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_luma_defer_union_20260602`
- defer union sha256:
  `a99df4d8196de653a0e86e810925afbe97987093676d702dea186ba2437bcb53`
- common args:
  `--luma-tile-rois --luma-tile-sample-step 4 --luma-tile-max-rois 2 --luma-tile-pad 0 --luma-tile-dilate 0`

Targeted results:

| Case | Mode | Count | Has id22 | Notes |
| --- | --- | ---: | --- | --- |
| `cap010` | defer normal args | 29 | no | deferred luma decoded `18;23;4` |
| `cap010` | defer weak args | 29 | no | deferred luma decoded `18;23;4` |
| `cap010` | defer weak args + pre-luma ROI union | 29 | no | deferred union decoded 13 IDs, still not `22` |
| `j1` | defer weak args + union | 32 | yes | preserved count but duplicates remain in raw IDs |
| `cap022` | defer weak args + union | 18 | yes | still low vs expected 19 |
| `n12` | defer weak args + union | 9 | yes | within expected range |
| `j3` | defer weak args + union | 30 | yes | preserved |
| `cap016` | defer weak args + union | 14 | yes | preserved |

Verdict: reject. Deferring luma avoids the worst planning suppression, but it
does not recover the `cap010` missing id. The previous `cap010` recovery
depends on luma changing the weak-rescue proposal path itself, which is exactly
the entanglement that caused full-suite regressions and latency blowups.

## Weak-Trace Geometry Diagnostic

Purpose: determine whether the weak-trace duplicate/high-count class has a
simple quad-geometry signature. This is diagnostic only; production detector
selection remains the accepted PGO artifact above.

Geometry CSV artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_geometry_20260602`
- sha256: `acded9a4cbb830967018a1492e2b6daceeb0becabf58ef5381bd9db55a81fe84`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_geometry_diag_20260602_work`
- env: `EIDOS_WEAK_RESCUE_SOURCE_CSV`

Targeted result reproduced the known issue class:

| Case | Count | Status | Duplicate IDs |
| --- | ---: | --- | --- |
| `j1` | 32 | OK | `1;3` |
| `j2` | 30 | OK | |
| `j4` | 30 | OK | `4` |
| `c9` | 19 | OK | |
| `cap001` | 30 | OK | `5` |
| `cap002` | 30 | OK | `16;21;22;26;27;28` |
| `cap003` | 14 | OK | `12;13` |
| `cap004` | 18 | OK | `16;17` |
| `cap010` | 29 | LOW | |
| `cap020` | 12 | LOW | |
| `cap022` | 18 | LOW | |

Weak-trace geometry summary:

| Class | Rows | Side ratio avg / p50 | Diag ratio avg / p50 | Angle error avg / p50 | BBox fill avg / p50 |
| --- | ---: | ---: | ---: | ---: | ---: |
| non-duplicate weak-trace | 242 | 1.380 / 1.135 | 1.283 / 1.087 | 14.520 / 7.170 | 0.772 / 0.804 |
| duplicate weak-trace | 23 | 1.628 / 1.404 | 1.275 / 1.128 | 16.108 / 10.685 | 0.699 / 0.750 |

Filter simulation showed no broad safe scalar geometry cutoff. The best-looking
small signal was `bbox_fill < 0.49 && side_ratio > 1.6`, which removed 3/23
duplicate weak-trace rows and 0/242 non-duplicate weak-trace rows in simulation.

Actual diagnostic filter artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_geometry_filter_20260602`
- sha256: `ac15bf0dd353521f5d7772657304981b3dbbe07540a092217112560b8ad91443`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_geometry_filter_diag_20260602_work`
- env: `EIDOS_FILTER_WEAK_TRACE_LOW_FILL_DIAG=1`

Actual targeted filter result rejected the idea: `cap002` changed from `30 OK`
with 6 duplicate IDs to `29 LOW` with 5 duplicate IDs. Other duplicate cases
were unchanged. This means simple weak-trace geometry filtering is not a viable
production fix.

Conclusion: weak-trace duplicates are not explained by scalar geometry any more
than they were explained by luma, mask support, or bit stability. The next
diagnostic path should instrument contour/trace origin: contour id, source ROI,
contour/hull point counts, approximation shape, and whether multiple accepted
quads come from the same merged or split trace component.

## Weak-Trace ROI Provenance Diagnostic

Purpose: connect final duplicate IDs back to the trace ROI that produced the
weak-trace quad. This is diagnostic only. `EIDOS_WEAK_RESCUE_TRACE_ROI_PROVENANCE=1`
forces the weak-trace stage through serial provenance logging, so the run is not
a timing gate.

Artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_trace_roi_provenance_20260602`
- sha256: `d65299875e446ed8d5da27720882628d7fd8bc43473d33ea1fb6747545df40f3`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_roi_provenance_diag_20260602_work`
- env: `EIDOS_WEAK_RESCUE_SOURCE_CSV`, `EIDOS_WEAK_RESCUE_TRACE_ROI_PROVENANCE=1`

Targeted result reproduced the duplicate/high-count class:

| Case | Count | Status | Duplicate IDs |
| --- | ---: | --- | --- |
| `j1` | 32 | OK | `1;3` |
| `j2` | 30 | OK | |
| `j4` | 30 | OK | `4` |
| `c9` | 19 | OK | |
| `cap001` | 30 | OK | `5` |
| `cap002` | 30 | OK | `16;21;22;26;27;28` |
| `cap003` | 14 | OK | `12;13` |
| `cap004` | 18 | OK | `16;17` |
| `cap010` | 29 | LOW | |
| `cap020` | 12 | LOW | |
| `cap022` | 18 | LOW | |

Duplicate rows by source:

| Source | Duplicate rows |
| --- | ---: |
| `roi_only_trace` | 7 |
| `weak_rescue_run_boundary` | 8 |
| `weak_rescue_trace` | 23 |

Weak-trace duplicate rows by trace ROI:

| Case | Trace ROI | Duplicate rows |
| --- | --- | ---: |
| `cap001` | `0:0:1280:720` | 2 |
| `cap002` | `0:0:1280:720` | 12 |
| `cap003` | `995:251:192:142` | 1 |
| `cap003` | `1037:453:216:177` | 1 |
| `cap004` | `431:0:849:720` | 2 |
| `j1` | `163:136:709:824` | 3 |
| `j1` | `1066:442:68:74` | 1 |
| `j4` | `983:199:102:81` | 1 |

Hypothesis tested: lower `--weak-rescue-split-full-roi-min-area` so 1280x720
full-frame weak trace ROIs split instead of only ROIs above `1,000,000` px.

Targeted split sweep with the same detector args except min area:

| Min area | Result |
| ---: | --- |
| `900000` | no duplicate/count improvement |
| `800000` | no duplicate/count improvement |
| `700000` | no duplicate/count improvement |
| `600000` | no duplicate/count improvement |

Extra provenance check at `600000` confirmed split did happen for `cap002`:
the full ROI became `0:0:728:720` and `552:0:728:720`, but duplicate weak-trace
rows still appeared inside those split ROIs.

Verdict: reject split-threshold lowering as a duplicate fix. It bounds work but
does not address this failure class. The failure is now narrower: weak trace is
extracting stable, locally plausible but wrong quads inside trace ROIs. The next
useful diagnostic is per-contour/per-quad origin inside `CandidateQuadFinder`:
contour index, contour bbox, contour point count, hull/approx point counts,
accepted quad corners, and reject/accept path.
- deployable profile: `cm5-universal-3000`
- deployable extra args pinned for the old PGO artifact:
  - `--weak-rescue-split-full-roi`
  - `--weak-rescue-split-full-roi-overlap 128`
  - `--weak-rescue-split-full-roi-min-area 1000000`
  - `--mask-row-bands 4`

The old still hybrid remains available only as an explicit reference oracle and
continues to report `deployable=false`.

Verification:

```text
cargo check -p eidos-benches --features rayon --bin detector_manager
cargo run -q -p eidos-benches --features rayon --bin detector_manager -- candidate-provenance
cargo check -p eidos-benches --features 'rayon styx-realtime' --bin styx_aruco16h5_realtime
```

`candidate-provenance` output included the accepted artifact, SHA, profile, and
split args. This makes the deployable manager path traceable without relying on
memory of the earlier full-gate command.

## Non-PGO Split Diagnostics

Latest non-PGO artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_tile_missing_only_20260602`
- sha256: `dd92fd5140dfdbb954c753f2f3b24b20fb46e9d5ebada58c042d6a5f9b13a765`

Outputs:

- baseline deep: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_baseline_deep_20260602_072018`
- split overlap 128: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_split_full_o128_20260602_072217`
- split overlap 192: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_split_full_o192_20260602_072255`
- split overlap 128 min-area 1m: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_split_full_o128_min1m_20260602_072325`

The non-PGO min-area-1m split preserved counts and improved still p95/max, but
it slightly worsened robot/combined p95. It was not accepted from the non-PGO
numbers alone. The PGO artifact is the accepted evidence.

Useful evidence:

- Broad ROI injection is still the wrong shape, even with more geometric
  horizontal-run proposals.
- Direct bbox quads can be cheap but are not accurate enough; they reduce normal
  board counts before they solve the still-failure class.
- Boundary postdecode rescue may contain a tiny robot timing cost, but removing
  it is not currently worth losing detections.
- Splitting only huge frame-like weak-rescue trace ROIs is useful when bounded
  by min area. Splitting ordinary 720p full-frame weak ROIs or grid-splitting
  smaller tiles is not accepted.

Next work should stay focused on bounded, accuracy-preserving local evidence:
recover useful low-contrast candidates without sending broad weak regions or
cheap bbox quads into the normal decode/dedup stream.

## PGO Split Parameter Sweep - 2026-06-02 Work Pass

Purpose: test whether the accepted bounded full-ROI split has more timing room
without changing detector identity, artifact, profile, or detection quality.
This is the same PGO detector artifact with only the split overlap and min-area
arguments changed.

Artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256: `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- profile: `cm5-universal-3000`
- robot dataset: `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- still dataset: `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest.csv`
- threads: `RAYON_NUM_THREADS=2`

All runs preserved robot detections and still quality:

- robot detections: `3017`
- still quality: `56 OK / 8 LOW / 4 HIGH`

| Variant | Output | Robot avg | Robot p50 | Robot p95 | Robot max | Still avg | Still p50 | Still p95 | Still max | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| accepted repeat, o128/min1m | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_split_o128_min1m_repeat_20260602_work` | 1.346 ms | 1.046 ms | 2.070 ms | 16.468 ms | 5.820 ms | 5.308 ms | 12.892 ms | 16.784 ms | baseline repeat |
| o160/min1m | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_split_o160_min1m_20260602_work` | 1.342 ms | 1.057 ms | 2.052 ms | 17.717 ms | 5.846 ms | 5.206 ms | 13.474 ms | 15.818 ms | reject: still p95 worse |
| o192/min1m | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_split_o192_min1m_20260602_work` | 1.333 ms | 1.043 ms | 2.059 ms | 16.967 ms | 5.812 ms | 5.307 ms | 13.046 ms | 15.544 ms | reject: still p95 worse |
| o128/min750k | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_split_o128_min750k_20260602_work` | 1.339 ms | 1.051 ms | 2.006 ms | 13.867 ms | 5.799 ms | 5.223 ms | 12.973 ms | 17.238 ms | reject: still max worse |
| o160/min750k | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_split_o160_min750k_20260602_work` | 1.335 ms | 1.047 ms | 2.080 ms | 14.469 ms | 5.706 ms | 5.339 ms | 12.907 ms | 16.372 ms | diagnostic only |
| o160/min750k repeat | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_split_o160_min750k_repeat_20260602_work` | 1.352 ms | 1.053 ms | 2.128 ms | 15.239 ms | 5.831 ms | 5.369 ms | 13.139 ms | 15.923 ms | reject: repeat did not hold |
| o160/min875k | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_split_o160_min875k_20260602_work` | 1.319 ms | 1.039 ms | 2.020 ms | 14.305 ms | 5.656 ms | 5.249 ms | 11.020 ms | 17.081 ms | promising diagnostic |
| o160/min875k repeat | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_split_o160_min875k_repeat_20260602_work` | 1.340 ms | 1.048 ms | 2.047 ms | 14.887 ms | 5.657 ms | 5.115 ms | 10.757 ms | 17.243 ms | promising diagnostic |

`o160/min875k` is the only setting worth further investigation. It repeatably
improves still p95, still average, still p50, and robot max while preserving all
counts. It is not accepted because the still max shifts to `j2` at about
`17.1-17.2 ms`, worse than the accepted repeat and worse than the original
accepted PGO verification max.

Next focused question: why does `j2` remain the max outlier under `o160/min875k`
while p95 improves? If `j2` is a repeatable stage-specific outlier, the next
experiment should target that stage without changing the split profile for the
whole detector. Do not promote `o160/min875k` unless a repeat with deep timing
shows the `j2` max can be bounded or the max regression is proven external
noise.

## Near-Frame Split Width Diagnostic - 2026-06-02

Root cause for `j2` under the accepted split profile:

- `j2` weak-rescue trigger: `low_evidence_low_contrast_board`
- normal ROIs: `0`
- weak-rescue result: `30` detections from weak rescue
- weak-rescue ROI: `0:0:944:960`
- trace area: `906,240 px`
- accepted frame-like split rule: ROI width and height must each be at least
  `75%` of the frame.
- for `1280x960`, the width threshold is `960`, so `j2` misses the split by
  `16 px`.

Diagnostic source patch:

- added `--weak-rescue-split-full-roi-min-width-percent`
- added `--weak-rescue-split-full-roi-min-height-percent`
- defaults remain `75 / 75`, preserving current behavior unless the diagnostic
  flags are explicitly set.

Diagnostic artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_near_frame_split_diag_20260602`
- sha256: `022cb8518877489c71026bdb229acab5b747bd52475e73a85c1b0a7025fcb2f6`
- build: normal release, not PGO
- source behavior tested with:
  - `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon cm5_universal_3000_profile_locks_rescue_and_speed_flags`
  - `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings`

Full gate comparison, same diagnostic binary:

| Variant | Output | Robot det | Still quality | Robot p50 | Robot p95 | Robot max | Still avg | Still p50 | Still p95 | Still max | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| default split, 75% width, o128/min1m | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_near_frame_split_same_binary_default_20260602_work` | 3016 | 56/8/4 | 2.809 ms | 3.962 ms | 19.693 ms | 8.166 ms | 6.934 ms | 16.015 ms | 21.851 ms | baseline |
| near-frame split, 70% width, o160/min875k | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_near_frame_split_same_binary_near70_o160_min875k_20260602_work` | 3016 | 56/8/4 | 2.795 ms | 3.936 ms | 19.281 ms | 7.988 ms | 6.928 ms | 16.494 ms | 18.954 ms | reject: still p95 worse |

Worst-offender movement:

| Still | Default | Near-frame |
| --- | ---: | ---: |
| `j2` | 21.851 ms / 30 detections | 18.954 ms / 30 detections |
| `j3` | 16.982 ms / 30 detections | 18.032 ms / 30 detections |
| `j4` | 18.384 ms / 30 detections | 18.295 ms / 30 detections |
| `cap001` | 16.015 ms / 30 detections | 15.339 ms / 30 detections |
| `cap021` | 15.566 ms / 29 detections | 14.529 ms / 29 detections |

Deep timing check:

| Case | Variant | Total | Trace | Trace ROIs | Trace Area | Quads | Final ROIs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `j2` | default | 20.859 ms | 9.95 ms | 1 | 906,240 | 36 | `0:0:944:960` |
| `j2` | near-frame | 18.915 ms | 8.97 ms | 2 | 1,059,840 | 39 | `0:0:552:960;392:0:552:960` |
| `j3` | default | 17.316 ms | 7.39 ms | 2 | 1,351,680 | 38 | `0:0:704:960;576:0:704:960` |
| `j3` | near-frame | 17.910 ms | 7.98 ms | 2 | 1,382,400 | 38 | `0:0:720:960;560:0:720:960` |

Verdict: reject for production. Relaxing the frame-like width threshold fixes
part of the `j2` max, but it shifts cost into `j3` and worsens full-suite still
p95. The useful lesson is narrower: `j2` is a near-frame tall ROI just under the
current width threshold, but a global relaxed threshold is too blunt. A future
attempt would need a split geometry that reduces `j2` without increasing overlap
area on already-split full-frame `j` cases.

## Near-Frame Split With Accepted Overlap - 2026-06-02

Follow-up question: was the previous `near-frame` rejection caused by relaxing
the width threshold, or by also increasing overlap from `128` to `160`?

Command delta from the same diagnostic binary:

```text
--weak-rescue-split-full-roi-overlap 128
--weak-rescue-split-full-roi-min-area 875000
--weak-rescue-split-full-roi-min-width-percent 70
```

Targeted deep timing:

| Case | Variant | Total | Trace | Trace ROIs | Trace Area | Quads | Final ROIs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `j2` | default | 20.897 ms | 11.20 ms | 1 | 906,240 | 36 | `0:0:944:960` |
| `j2` | width70/o128 | 17.287 ms | 7.57 ms | 2 | 1,029,120 | 39 | `0:0:536:960;408:0:536:960` |
| `j3` | default | 17.349 ms | 7.37 ms | 2 | 1,351,680 | 38 | `0:0:704:960;576:0:704:960` |
| `j3` | width70/o128 | 19.353 ms | 8.97 ms | 2 | 1,351,680 | 38 | `0:0:704:960;576:0:704:960` |

Full gate:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_near_frame_split_same_binary_near70_o128_min875k_20260602_work`
- robot detections: `3016`
- still quality: `56 OK / 8 LOW / 4 HIGH`

| Scope | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| robot | 3.109 ms | 2.798 ms | 3.931 ms | 17.534 ms |
| stills | 8.004 ms | 7.153 ms | 15.419 ms | 22.560 ms |
| combined | 3.266 ms | 2.809 ms | 4.385 ms | 22.560 ms |

Worst stills:

| Still | Time | Detections |
| --- | ---: | ---: |
| `j4` | 22.560 ms | 30 |
| `j2` | 17.590 ms | 30 |
| `j3` | 17.034 ms | 30 |
| `j1` | 15.419 ms | 32 |
| `cap021` | 15.216 ms | 29 |

Verdict: reject for production. Keeping overlap at `128` makes the targeted
`j2` split cleaner and improves still p95 versus the same-binary default
(`16.015 ms -> 15.419 ms`), but it moves the worst still to `j4` at
`22.560 ms`. This fails the bounded max requirement. Split-threshold tuning is
not enough; the `j` tail needs a more local reduction in weak-rescue trace work
that does not just move the pathological frame to another board still.

`j4` follow-up deep timing:

| Variant | Total | Weak Rescue | Weak Mask | Weak Trace | Weak Decode | Trace ROIs | Trace Area | Quads |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| default | 18.621 ms | 14.30 ms | 4.15 ms | 5.38 ms | 168.56 us | 42 | 414,471 | 78 |
| width70/o128 | 18.593 ms | 14.31 ms | 4.14 ms | 5.31 ms | 169.33 us | 42 | 414,471 | 78 |

`j4` is not a full-frame split problem. Its weak-rescue ROIs are already many
small regions, and the cost is split between weak mask construction and tracing
42 ROIs. The next useful class is therefore `latency/pathological work:
many-small-weak-rescue-rois`, not additional full-frame split tuning.

## Mask Row Bands Sweep For Many-Small Weak-Rescue ROIs - 2026-06-02

Purpose: reduce weak-rescue mask and trace pressure for `many-small-weak-rescue-rois`
without changing the quad/decode path. This is a profile-level scheduling/granularity
change, not a second detector and not a fallback.

Artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256: `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- profile: `cm5-universal-3000`
- accepted split args retained:
  - `--weak-rescue-split-full-roi`
  - `--weak-rescue-split-full-roi-overlap 128`
  - `--weak-rescue-split-full-roi-min-area 1000000`
- tested row-band args:
  - `--mask-row-bands 3`
  - `--mask-row-bands 4`

Targeted deep timing showed `bands4` directly helps the `j` tail class while
preserving detections and weak-rescue quads:

| Case | Variant | Total | Detections | Weak Mask | Weak Trace | Trace ROIs |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `j2` | bands2 | 16.321 ms | 30 | 3.19 ms | 10.40 ms | 1 |
| `j2` | bands4 | 15.694 ms | 30 | 2.78 ms | 10.31 ms | 1 |
| `j3` | bands2 | 14.311 ms | 30 | 3.92 ms | 7.22 ms | 2 |
| `j3` | bands4 | 13.471 ms | 30 | 3.21 ms | 7.26 ms | 2 |
| `j4` | bands2 | 16.150 ms | 30 | 1.40 ms | 6.49 ms | 42 |
| `j4` | bands4 | 12.664 ms | 30 | 1.11 ms | 5.36 ms | 42 |

`bands3` was tested as a possible compromise, but it is rejected because it did
not improve the full still suite and moved several targeted cases the wrong way.

Full PGO gate comparison:

| Variant | Output | Robot det | Still quality | Robot avg | Robot p50 | Robot p95 | Robot max | Still avg | Still p50 | Still p95 | Still max | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| accepted split repeat, bands2 | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_split_o128_min1m_repeat_20260602_work` | 3017 | 56/8/4 | 1.346 ms | 1.046 ms | 2.070 ms | 16.468 ms | 5.820 ms | 5.308 ms | 12.892 ms | 16.784 ms | baseline |
| bands4 | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_mask_row_bands4_20260602_work` | 3017 | 56/8/4 | 1.349 ms | 1.058 ms | 2.068 ms | 16.482 ms | 5.558 ms | 5.120 ms | 12.379 ms | 15.512 ms | accepted |
| bands4 repeat | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_mask_row_bands4_repeat_20260602_work` | 3017 | 56/8/4 | 1.355 ms | 1.056 ms | 2.142 ms | 16.478 ms | 5.615 ms | 5.034 ms | 12.654 ms | 15.178 ms | accepted |
| bands3 | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_mask_row_bands3_20260602_work` | 3017 | 56/8/4 | 1.329 ms | 1.048 ms | 1.985 ms | 17.043 ms | 5.831 ms | 5.294 ms | 13.197 ms | 15.815 ms | reject: still p95 worse |

Robot-only paired repeats for `bands2` vs `bands4`:

| Variant | Repeat | Detections | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| bands2 | 1 | 3017 | 1.345 ms | 1.054 ms | 2.117 ms | 18.108 ms |
| bands2 | 2 | 3017 | 1.346 ms | 1.049 ms | 2.067 ms | 17.159 ms |
| bands2 | 3 | 3017 | 1.347 ms | 1.047 ms | 2.113 ms | 16.464 ms |
| bands4 | 1 | 3017 | 1.347 ms | 1.052 ms | 2.143 ms | 16.557 ms |
| bands4 | 2 | 3017 | 1.331 ms | 1.049 ms | 2.042 ms | 16.379 ms |
| bands4 | 3 | 3017 | 1.348 ms | 1.060 ms | 2.074 ms | 16.977 ms |

Robot-only interpretation: `bands4` does not create a meaningful robot
regression. Median robot p50 moves by roughly `3 us`, while median p95 and max
improve. The full gate still timing improves repeatably and counts are
unchanged.

Verdict: accept `--mask-row-bands 4` as a profile-level tail reduction. Source
profile and realtime defaults are pinned to `4`; the old PGO artifact's
deployable manager path explicitly appends `--mask-row-bands 4`.

Verification:

```text
cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon cm5_universal_3000_profile_locks_rescue_and_speed_flags
cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings
cargo check -p eidos-benches --features rayon --bin detector_manager
cargo run -q -p eidos-benches --features rayon --bin detector_manager -- candidate-provenance
```

`candidate-provenance` includes:

```text
profile_extra_arg=--mask-row-bands 4
```

## Still Identity Diagnostics - 2026-06-02

Purpose: stop treating still rows as correct when the count is in range but the
IDs are duplicated. This is evaluation/reporting only. The detector does not
read filenames, expected counts, the manifest, or board layout.

Tooling change:

- `detector_manager candidate-manifest` now writes ID uniqueness columns to
  `manifest_summary.csv`:
  - `id_unique`
  - `id_duplicate_count`
  - `duplicate_ids`
  - `observed_id_gaps`
- The rendered summary reports:
  - `id_duplicate_rows`
  - `id_observed_gap_rows`
  - `count_ok_duplicate_id_rows`

Important distinction: duplicate IDs are hard still-suite correctness evidence.
Observed gaps are diagnostic context only because some partial stills legitimately
show non-contiguous visible IDs.

Artifact and args:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256: `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- profile: `cm5-universal-3000`
- extra args:
  - `--weak-rescue-split-full-roi`
  - `--weak-rescue-split-full-roi-overlap 128`
  - `--weak-rescue-split-full-roi-min-area 1000000`
  - `--mask-row-bands 4`

Run:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_id_diag_v2_20260602`
- manifest summary:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_id_diag_v2_20260602/manifest_summary.csv`

Still metrics from this stricter report:

| Metric | Value |
| --- | ---: |
| stills | 68 |
| OK/LOW/HIGH by count | 56/8/4 |
| detections | 1097 |
| duplicate-ID rows | 6 |
| observed-gap rows | 39 |
| count-OK duplicate-ID rows | 6 |
| avg | 5.480 ms |
| p50 | 5.090 ms |
| p95 | 13.116 ms |
| max | 15.075 ms |

Duplicate-ID rows:

| Image | Count Status | Got | Duplicate IDs | Observed Gaps |
| --- | --- | ---: | --- | --- |
| `j1` | OK | 32 | `1;3` |  |
| `j4` | OK | 30 | `4` | `11` |
| `cap001` | OK | 30 | `5` | `28` |
| `cap002` | OK | 30 | `16;21;22;26;27;28` | `3;4;6;7;10` |
| `cap003` | OK | 14 | `12;13` | `5;6;10;11;15;16` |
| `cap004` | OK | 18 | `16;17` | `5;9;10;14;15;19;20` |

Interpretation: the still count metric was hiding real ID correctness failures.
The accepted detector path is not reclassified as better just because counts are
OK; duplicate-ID rows are now part of the standing worst-offender list.

Verification:

```text
cargo check -p eidos-benches --features rayon --bin detector_manager
cargo run -q -p eidos-benches --features rayon --bin detector_manager -- candidate-manifest --out /var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_id_diag_v2_20260602
```

## ID Decode Combination Sweep - 2026-06-02

Purpose: test whether existing decode/corner flags can reduce duplicate-ID
still failures without accepting a board-specific fallback or breaking counts.

Dataset:

- duplicate offenders: `j1`, `j4`, `cap001`, `cap002`, `cap003`, `cap004`
- low/count controls: `cap010`, `cap020`, `cap022`
- timing/quality controls: `j2`, `c9`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/id_combo_sweep_20260602_work`

Results:

| Variant | Count OK | Count Fail | Duplicate Rows | Avg | P95 | Max | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| baseline | 8/11 | 3 | 6 | 9.333 ms | 15.283 ms | 15.283 ms | baseline |
| `--decode-sample-mode mean3x3-best-hamming-perspective` | 7/11 | 4 | 5 | 9.401 ms | 15.113 ms | 15.113 ms | reject: fixes `j4`, loses `c9`, leaves cap duplicates |
| `--decode-quad-expand-x1000 20` + perspective sampler | 6/11 | 5 | 3 | 8.809 ms | 15.216 ms | 15.216 ms | reject: breaks `cap004` and `c9` |
| `--decode-quad-expand-x1000 40` + perspective sampler | 6/11 | 5 | 3 | 8.802 ms | 15.173 ms | 15.173 ms | reject: same count failures |
| `--predecode-refine-edges` + perspective sampler | 4/11 | 7 | 3 | 10.016 ms | 18.014 ms | 18.014 ms | reject: count regressions and tail worse |
| refine + expand20 + perspective sampler | 3/11 | 8 | 2 | 9.504 ms | 18.854 ms | 18.854 ms | reject: severe count regressions |

Detailed failures:

- baseline count lows: `cap010:29/30`, `cap020:12/14`, `cap022:18/19`.
- perspective sampler removes the `j4` duplicate but changes `c9` from 19 to 18.
- expand and refine variants remove some cap duplicates, but do it by losing
  real detections on `cap004`, `cap002`, `cap001`, or `j1`.

Verdict: no detector change accepted. These flags are useful evidence about the
failure mechanism, but they do not improve the full objective because they trade
ID correctness for missed detections and worse tail latency.

## Duplicate-ID Source Classification - 2026-06-02

Purpose: classify the count-OK duplicate-ID failures by first failing stage and
avoid treating them as a generic dedup problem.

Artifact and production args:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256: `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- profile: `cm5-universal-3000`
- extra args:
  - `--weak-rescue-split-full-roi`
  - `--weak-rescue-split-full-roi-overlap 128`
  - `--weak-rescue-split-full-roi-min-area 1000000`
  - `--mask-row-bands 4`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dup_source_ablation_20260602_work`

Target set:

- duplicate offenders: `j1`, `j4`, `cap001`, `cap002`, `cap003`, `cap004`
- low/count controls: `cap010`, `cap020`, `cap022`
- timing/quality controls: `j2`, `c9`

Results:

| Variant | Count OK | Count Fail | Duplicate Rows | Avg | P95 | Max | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| production | 8/11 | 3 | 6 | 9.477 ms | 15.088 ms | 15.088 ms | baseline |
| `--disable-weak-rescue` | 0/11 | 11 | 0 | 1.051 ms | 1.786 ms | 1.786 ms | diagnostic only: hard cases collapse |
| golden profile | 2/11 | 9 | 2 | 7.763 ms | 17.982 ms | 17.982 ms | diagnostic only: not the production path |

Key evidence:

- With weak rescue disabled, duplicate rows disappear but counts collapse:
  - `j1`: `32 -> 2`
  - `j4`: `30 -> 3`
  - `cap001`: `30 -> 2`
  - `cap002`: `30 -> 4`
  - `cap003`: `14 -> 0`
  - `cap004`: `18 -> 0`
- Those normal-path detections often share the IDs duplicated by production
  rescue output, so weak rescue is recovering the scene but also creating false
  decodes with IDs already present elsewhere.
- Same-ID pairs are not spatial duplicates. Center distances are hundreds of
  pixels:

| Image | Duplicate ID | Center Distance | Max Corner Distance |
| --- | ---: | ---: | ---: |
| `j1` | 1 | 571.8 px | 664.8 px |
| `j1` | 3 | 489.7 px | 564.3 px |
| `j4` | 4 | 481.9 px | 502.1 px |
| `cap001` | 5 | 314.4 px | 375.1 px |
| `cap002` | 28 | 770.7 px | 832.4 px |
| `cap003` | 13 | 803.2 px | 833.0 px |
| `cap004` | 17 | 796.1 px | 817.9 px |

Classification: `decode failure / false decode from weak-rescue candidate`.
This is not a spatial dedup failure. A global same-ID dedup would be invalid for
real scenes because arbitrary scenes can contain repeated IDs, and these pairs
are far apart.

## Candidate Quality Filter Sweeps - 2026-06-02

Purpose: test per-candidate evidence filters that are compatible with the real
objective: no filename logic, no expected counts, no board layout, no neighbor
assumptions.

Tested filters:

- `--detection-min-grid-score-x100`
- `--detection-max-border-mean`

Outputs:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/grid_quality_filter_sweep_20260602_work`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/border_quality_filter_sweep_20260602_work`

Grid-score sweep:

| Min Grid Score | Count OK | Count Fail | Duplicate Rows | Avg | P95 | Max | Verdict |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 0 | 8/11 | 3 | 6 | 9.393 ms | 15.046 ms | 15.046 ms | baseline |
| 5 | 8/11 | 3 | 6 | 9.586 ms | 15.308 ms | 15.308 ms | no change |
| 10 | 8/11 | 3 | 6 | 9.392 ms | 15.511 ms | 15.511 ms | no change |
| 15 | 7/11 | 4 | 6 | 9.516 ms | 16.049 ms | 16.049 ms | rejects real `c9` |
| 20 | 6/11 | 5 | 5 | 9.377 ms | 15.311 ms | 15.311 ms | rejects real `j4` and `c9` |
| 25 | 5/11 | 6 | 5 | 9.568 ms | 15.147 ms | 15.147 ms | rejects real `j2`, `c9`, `cap010` |
| 30 | 5/11 | 6 | 5 | 9.480 ms | 15.289 ms | 15.289 ms | reject |
| 35 | 4/11 | 7 | 5 | 9.469 ms | 15.467 ms | 15.467 ms | reject |
| 40 | 4/11 | 7 | 5 | 9.459 ms | 15.231 ms | 15.231 ms | reject |

Grid verdict: reject. The filter does not remove duplicate-ID rows at safe
thresholds. When it starts reducing duplicate rows, it has already deleted real
detections on controls.

Border-mean sweep:

| Max Border Mean | Count OK | Count Fail | Duplicate Rows | Avg | P95 | Max | Verdict |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 40 | 1/11 | 10 | 0 | 8.525 ms | 15.269 ms | 15.269 ms | rejects almost everything |
| 50 | 2/11 | 9 | 0 | 8.605 ms | 15.860 ms | 15.860 ms | reject |
| 60 | 2/11 | 9 | 0 | 8.599 ms | 15.094 ms | 15.094 ms | reject |
| 70 | 3/11 | 8 | 0 | 8.485 ms | 15.080 ms | 15.080 ms | reject |
| 80 | 4/11 | 7 | 0 | 8.681 ms | 16.038 ms | 16.038 ms | reject |
| 90 | 4/11 | 7 | 1 | 8.624 ms | 15.046 ms | 15.046 ms | reject |
| 100 | 4/11 | 7 | 1 | 8.651 ms | 15.849 ms | 15.849 ms | reject |
| 110 | 4/11 | 7 | 1 | 8.803 ms | 14.961 ms | 14.961 ms | reject |
| 120 | 4/11 | 7 | 1 | 8.715 ms | 15.106 ms | 15.106 ms | reject |

Border verdict: reject. It can remove false decodes, but it destroys real
detections immediately and is not a viable production filter.

Current standing after these sweeps:

- Production detector unchanged.
- Accepted full gate remains `cm5_gate_pgo_mask_row_bands4_repeat_20260602_work`:
  - robot: `3017` detections, avg `1.355 ms`, p50 `1.056 ms`, p95 `2.142 ms`, max `16.478 ms`
  - stills: `56/8/4`, avg `5.615 ms`, p50 `5.034 ms`, p95 `12.654 ms`, max `15.178 ms`
- Stricter still identity report remains
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_id_diag_v2_20260602`:
  - duplicate-ID rows: `6`
  - count-OK duplicate-ID rows: `6`

Next useful class: recover weak-rescue hard cases without creating
high-confidence false decodes. The failed filter sweeps suggest a simple
post-decode scalar threshold is too blunt; the next ideas should look before
decode at candidate generation/corner quality for weak-rescue quads.

## Additional Duplicate-ID Ablations - 2026-06-02

Purpose: continue probing the duplicate/high-count failure class without adding
filename logic, expected-count logic, board-layout prediction, same-ID global
dedup, or corner-damaging fallbacks.

Target set:

`j1`, `j4`, `cap001`, `cap002`, `cap003`, `cap004`, `cap010`, `cap020`,
`cap022`, `j2`, `c9`.

Baseline for these targeted runs:

- artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- artifact SHA:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- args:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`

Accepted full-gate context remains unchanged:

- video: `3017` detections, avg `1.355 ms`, p50 `1.056 ms`, p95 `2.142 ms`,
  max `16.478 ms`
- stills: `56/8/4`, avg `5.615 ms`, p50 `5.034 ms`, p95 `12.654 ms`,
  max `15.178 ms`
- known worst still timings: `j2 15.178 ms`, `j3 14.960 ms`,
  `cap001 12.900 ms`, `cap004 12.654 ms`, `j4 12.654 ms`

Run-boundary postdecode ablation:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/run_boundary_postdecode_ablation_20260602_work`
- baseline: `8/11` OK, `3` fail, duplicate rows unchanged at `6`
- removing normal-pass `--run-boundary-postdecode-rescue-rois`: duplicate rows
  unchanged; same duplicate IDs remain on every offender
- adding `--run-boundary-predecode-skip-rois`: makes `j4` LOW (`29`) and does
  not fix the broader duplicate class
- verdict: reject. Normal-pass run-boundary postdecode rescue is not the source.

Weak-rescue debug classification:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_debug_dup_20260602_work`
- `j1`: `low_evidence_bright_board`, weak rescue emitted `34` quads and `33`
  detections; final duplicate IDs `1;3`
- `cap002`: `tile_roi_sheet`, one rescue ROI emitted `40` quads and `36`
  weak-rescue detections; final duplicate IDs `16;21;22;26;27;28`
- `cap003`: `low_evidence_low_contrast_board`, final duplicate IDs `12;13`
- `cap004`: `close_or_dim_cluster`, final duplicate IDs `16;17`
- verdict: not a single trigger-kind bug. It is false decode from weak-rescue
  candidate generation across several rescue modes.

Decode sampling sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/decode_sampling_sweep_dup_20260602_work`

| Variant | OK | Fail | Duplicate Rows | Avg | Max | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| baseline | 8/11 | 3 | 6 | 9.394 ms | 15.151 ms | baseline |
| perspective | 8/11 | 3 | 5 | 9.464 ms | 15.134 ms | fixes only `j4` duplicate |
| sweep5 | 3/11 | 8 | 2 | 8.514 ms | 15.049 ms | deletes real detections |
| sweep7 | 4/11 | 7 | 2 | 8.553 ms | 14.962 ms | deletes real detections |
| minmax | 4/11 | 7 | 4 | 9.436 ms | 16.221 ms | deletes real detections |
| border | 5/11 | 6 | 4 | 9.810 ms | 15.372 ms | deletes real detections |
| border_sweep3 | 7/11 | 4 | 4 | 9.921 ms | 15.699 ms | makes `j4` LOW |

Verdict: reject. Sampling changes do not solve the duplicate class without
losing hard real detections.

Geometry minimum / edge sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/geometry_min_sweep_dup_20260602_work`

| Variant | OK | Fail | Duplicate Rows | Avg | Max | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| baseline | 8/11 | 3 | 6 | 9.537 ms | 15.007 ms | baseline |
| min side 30 | 7/11 | 4 | 6 | 9.060 ms | 15.298 ms | makes `cap002` LOW |
| min side 35 | 6/11 | 5 | 5 | 8.111 ms | 15.051 ms | makes `j4` and `cap002` LOW |
| min side 40 | 5/11 | 6 | 3 | 7.158 ms | 14.991 ms | deletes many real detections |
| min area 700 | 7/11 | 4 | 5 | 7.993 ms | 13.656 ms | makes `j4` LOW |
| min area 1000 | 5/11 | 6 | 4 | 6.975 ms | 13.284 ms | deletes real detections |
| edge margin 24 | 6/11 | 5 | 6 | 9.368 ms | 15.016 ms | makes `cap001`/`cap002` LOW |
| edge margin 40 | 6/11 | 5 | 5 | 8.499 ms | 14.992 ms | deletes real edge/crop detections |

Verdict: reject. Stricter geometry removes false decodes only by deleting valid
small, edge, or dim detections.

Weak-rescue policy sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_policy_sweep_dup_20260602_work`

| Variant | OK | Fail | Duplicate Rows | Avg | Max | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| baseline | 8/11 | 3 | 6 | 9.302 ms | 14.963 ms | baseline |
| force tile | 7/11 | 4 | 6 | 9.967 ms | 13.764 ms | no duplicate gain |
| disable tile | 7/11 | 4 | 6 | 9.207 ms | 15.050 ms | makes `cap002` LOW |
| edge tile | 8/11 | 3 | 5 | 13.316 ms | 36.961 ms | unacceptable tail |
| missing tile | 8/11 | 3 | 5 | 13.900 ms | 38.191 ms | unacceptable tail |
| weak merge 0 | 7/11 | 4 | 6 | 8.889 ms | 19.983 ms | makes `cap002` LOW |
| weak disable merge | 7/11 | 4 | 6 | 9.309 ms | 19.507 ms | makes `cap001` HIGH and `cap002` LOW |
| weak mask 11/off 2 | 7/11 | 4 | 5 | 8.838 ms | 14.572 ms | makes `cap001` LOW |
| weak mask 7/off 3 | 4/11 | 7 | 5 | 7.045 ms | 12.467 ms | deletes real detections |

Verdict: reject. Proposal-policy changes either keep the duplicate class,
delete hard real detections, or violate the tail-time budget.

Current standing:

- Production detector remains unchanged.
- The duplicate-ID failure class is still open.
- Existing post-decode scalar filters, sampling modes, stricter geometry, and
  rescue policy flags do not provide a production-safe fix.
- The next viable direction is not another global threshold. It needs
  source-level weak-rescue candidate diagnostics, then a pre-decode candidate
  quality rule tied to actual mask/corner evidence for the specific generated
  quad, while preserving corners and avoiding any board/filename assumptions.

## Weak-Rescue Source Attribution Diagnostic - 2026-06-02

Purpose: identify which weak-rescue quad source produces the duplicate/high-count
false decodes. This is diagnostic-only and not a production detector result.

Diagnostic source change:

- Added `EIDOS_WEAK_RESCUE_SOURCE_CSV=/path/out.csv` support to
  `video_aruco_component_prefilter`.
- The env var writes rows:
  `frame,stage,kind,source,id,rotation,hamming,corners`.
- When the env var is unset, detector behavior is unchanged.
- The diagnostic tracks labels through weak-rescue quad dedup so source rows do
  not silently drift after overlapping candidates are removed/replaced.

Diagnostic binary:

- local build:
  `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --bin video_aruco_component_prefilter --features rayon --target aarch64-unknown-linux-musl`
- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_source_20260602`
- SHA:
  `d32005b33df2d3642be1762ebcb16c2fbb1fe1b2ff484645685d6516b45b745f`
- production artifact untouched:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`

Diagnostic output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_source_diag_20260602_work`

Targeted diagnostic results:

| Image | Final Count | Status | Final Duplicate IDs | Source Occurrences |
| --- | ---: | --- | --- | --- |
| `j1` | 32 | OK | `1`, `3` | `1`: roi-only trace 1, run-boundary 1, weak trace 2; `3`: roi-only trace 1, weak trace 2 |
| `j4` | 30 | OK | `4` | weak trace 1, run-boundary 1 |
| `cap001` | 30 | OK | `5` | weak trace 2 |
| `cap002` | 30 | OK | `16`, `21`, `22`, `26`, `27`, `28` | each has weak trace 2; `16/22/26/27/28` also have roi-only trace 1 |
| `cap003` | 14 | OK | `12`, `13` | weak trace 1, run-boundary 2 |
| `cap004` | 18 | OK | `16`, `17` | weak trace 1, run-boundary 1 |

Controls:

- `j2`: no duplicate final IDs; weak-rescue trace produces the 30 real IDs.
- `c9`: no duplicate final IDs; weak-rescue trace produces the 19 real IDs.
- `cap010`, `cap020`, `cap022`: remain LOW controls; no duplicate final IDs.

Classification refinement:

- Duplicate/high-count false decodes are concentrated in weak-rescue ROI trace
  quads.
- Run-boundary weak-rescue quads are not the only source, but they create or
  reinforce cross-source duplicates on `j4`, `cap003`, and `cap004`.
- A blunt same-ID dedup remains invalid for production because arbitrary real
  scenes can contain repeated tag IDs.

Next surgical idea:

- Test a source-level weak-rescue run-boundary ablation first, because it can
  remove the cross-source duplicate branch without touching normal detection or
  board semantics.
- If that preserves counts, test a production-compatible rule: only add
  weak-rescue run-boundary quads for ROIs that did not already produce a decoded
  weak-rescue trace candidate nearby. This is image-evidence-based and
  source-local; it does not use filenames, expected counts, IDs, or board layout.
- Separately, the within-`weak_rescue_trace` duplicates still need candidate
  evidence work. The source diagnostic shows they are not fixable by disabling
  run-boundary alone.

## Run-Boundary Weak-Rescue Ablation - 2026-06-02

Purpose: test whether weak-rescue run-boundary quads are the source of the
duplicate/high-count class.

Diagnostic source change:

- Added env-gated ablation:
  `EIDOS_DISABLE_WEAK_RESCUE_RUN_BOUNDARY_QUADS=1`.
- Production behavior is unchanged when the env var is unset.

Diagnostic binary:

- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_source_ablate_rb_20260602`
- SHA:
  `8d37feee5499bdf72f63f902c243d69eeb8f1f8ff78e51d06d1008e540299029`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_run_boundary_ablation_20260602_work`

Targeted result:

| Image | Baseline Dup IDs | Ablated Count | Ablated Status | Ablated Dup IDs | Verdict |
| --- | --- | ---: | --- | --- | --- |
| `j1` | `1`, `3` | 32 | OK | `1`, `3` | unchanged |
| `j4` | `4` | 30 | OK | none | fixed |
| `cap001` | `5` | 30 | OK | `5` | unchanged |
| `cap002` | `16`, `21`, `22`, `26`, `27`, `28` | 30 | OK | `16`, `21`, `22`, `26`, `27`, `28` | unchanged |
| `cap003` | `12`, `13` | 14 | OK | `12`, `13` | unchanged |
| `cap004` | `16`, `17` | 18 | OK | `16`, `17` | unchanged |
| `j2` | none | 30 | OK | none | preserved |
| `c9` | none | 19 | OK | none | preserved |
| `cap010` | none | 29 | LOW | none | unchanged |
| `cap020` | none | 12 | LOW | none | unchanged |
| `cap022` | none | 18 | LOW | none | unchanged |

Verdict: partial only. Disabling weak-rescue run-boundary quads fixes `j4`
without deleting the control rows, but it does not solve the main
within-`weak_rescue_trace` duplicate class. Not enough to accept as a detector
improvement by itself.

## Grid-Score Threshold Sweep - 2026-06-02

Purpose: test whether the existing per-detection marker grid contrast score can
separate false weak-rescue decodes from valid hard detections.

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/grid_score_sweep_target_20260602_work`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/grid_score_sweep_high_target_20260602_work`

Targeted result:

- Thresholds `0..1200` did not remove any duplicate IDs.
- At threshold `1600`, real detections start dropping:
  `j4` becomes LOW at 28 and `c9` becomes LOW at 16, while all main duplicate
  rows still remain.
- At threshold `2000`, `j4` duplicate clears only after `j4` drops to 25 LOW;
  `cap001`, `cap002`, `cap003`, and `cap004` duplicates remain.
- At threshold `6000`, `cap002` still has duplicate IDs
  `16`, `21`, `22`, `26`, `27`, `28`, while many real rows are badly LOW.

Verdict: reject. Grid score does not separate false weak-rescue decodes from
real detections. It deletes known-good detections before touching the main bad
class.

## Decode Sample Mode Sweep - 2026-06-02

Purpose: test whether the false zero-hamming decodes are an artifact of the
current `mean3x3-best-hamming` sampler and whether another existing sampler can
recover the same detections with fewer false highs.

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/decode_mode_sweep_target_20260602_work`

Targeted result:

| Mode | Main Result | Verdict |
| --- | --- | --- |
| `point` | removes duplicates by making `j1`, `j2`, `j4`, `c9`, `cap001`, `cap002`, `cap003`, `cap010`, `cap020`, `cap022` LOW | reject |
| `cross5` | same failure pattern as `point`; `j2` and `cap002` drop to 0 | reject |
| `mean3x3` | same failure pattern as `point`; `j2` and `cap002` drop to 0 | reject |
| `mean3x3-border` | fixes `cap001`, but leaves `j1`, `cap002`, `cap003`, `cap004` duplicates and makes `j2`, `j4`, `c9` LOW | reject |
| `mean3x3-minmax` | reduces some duplicates, but makes `j2`, `j4`, `c9`, `cap002`, `cap010` LOW | reject |
| `mean3x3-best-hamming-perspective` | fixes `j4`, preserves `j2`, leaves `j1`, `cap001`, `cap002`, `cap003`, `cap004` duplicates | partial only |

Verdict: reject as a standalone fix. Perspective best-hamming is worth keeping
as a possible component because it fixes `j4` cleanly, but it does not address
the main weak-trace false decode class.

## Exact-Threshold Hit Robustness Diagnostic - 2026-06-02

Purpose: test whether false `best-hamming` decodes are fragile single-threshold
hits while real detections survive across multiple threshold splits.

Diagnostic source change:

- Added env-gated decoder test:
  `EIDOS_BEST_HAMMING_MIN_EXACT_THRESHOLD_HITS=N`.
- `N=1` is the current behavior and preserves the early exit path.
- `N>1` requires the same exact ID/rotation decode to appear across multiple
  threshold splits before accepting it.

Diagnostic binary:

- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_exact_hits_20260602`
- SHA:
  `5d9032fc0091dc60fe56555c5c47ddb2373ef63be60bc501f773de03950bf2f8`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/exact_threshold_hits_sweep_target_20260602_work`

Targeted result:

| Min Hits | Result | Verdict |
| ---: | --- | --- |
| 1 | baseline behavior; duplicate rows remain | baseline |
| 2 | duplicates mostly drop, but `j2` drops 30 to 19, `j4` drops 30 to 27, `cap001` drops 30 to 21, `cap002` drops 30 to 3 | reject |
| 3 | deletes most real detections; `j2` and `cap002` drop to 0 | reject |
| 4+ | all targeted detections drop to 0 | reject |

Verdict: reject. Exact-threshold robustness does not separate real from false
decodes. The false class is not simply a single fragile threshold hit, or the
real hard detections are equally threshold-fragile.

## Updated Standing

- Production detector is still unchanged.
- The only clean partial wins found today are:
  - disabling weak-rescue run-boundary quads fixes `j4` only;
  - perspective best-hamming fixes `j4` only.
- The main open class is still wrong zero-hamming weak-rescue trace decodes on
  real-looking but incorrect quads, especially `cap002`.
- Global thresholds, stricter geometry, simple sampler swaps, grid score, and
  exact-threshold robustness are rejected by evidence.
- Next work should target candidate generation quality before decode:
  the weak-rescue trace source is producing plausible quads over the wrong mask
  support. The rule needs to use source-local mask/edge evidence for the
  candidate quad itself, not filename, expected count, board layout, global
  same-ID dedup, or prediction.

## Weak-Trace Raw Evidence Diagnostic - 2026-06-02

Purpose: test whether cheap per-detection raw-frame evidence can separate the
wrong zero-hamming weak-rescue trace decodes from real hard detections.

Diagnostic source change:

- Extended `EIDOS_WEAK_RESCUE_SOURCE_CSV` rows with:
  `grid_score`, `border_mean`, `edge_contrast`, `area`, `center_x`,
  `center_y`, `min_side`, and `max_side`.
- This is diagnostic-only. Detector output is unchanged unless the source CSV
  env var is set.

Diagnostic binary:

- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_weak_evidence_20260602`
- SHA:
  `caa437297cb4a910b17cc6401cb9d1f0688fd1983c55c76688ff5bfd83e558fa`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_evidence_diag_20260602_work`

Targeted result:

| Image | Count | Status | Duplicate IDs |
| --- | ---: | --- | --- |
| `j1` | 32 | OK | `1`, `3` |
| `j2` | 30 | OK | none |
| `j4` | 30 | OK | `4` |
| `c9` | 19 | OK | none |
| `cap001` | 30 | OK | `5` |
| `cap002` | 30 | OK | `16`, `21`, `22`, `26`, `27`, `28` |
| `cap003` | 14 | OK | `12`, `13` |
| `cap004` | 18 | OK | `16`, `17` |
| `cap010` | 29 | LOW | none |
| `cap020` | 12 | LOW | none |
| `cap022` | 18 | LOW | none |

Evidence summary:

- Duplicate final-ID rows had strong raw-frame evidence, not obviously weak
  garbage:
  - duplicate rows: `n=38`, avg grid score `90.580`, grid min `16.296`,
    grid max `136.833`, avg border mean `112.496`, avg edge contrast `80.562`.
  - non-duplicate rows: `n=276`, avg grid score `82.188`, grid min `14.626`,
    grid max `188.704`, avg border mean `66.079`.
- The distributions overlap. Grid score was already rejected; this diagnostic
  explains why: false weak-trace decodes can score as well as real detections.

Filter simulation from the diagnostic CSV:

| Simulated Rule | OK Rows | Fail Rows | Remaining Duplicate Sum | Removed Detections | Verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| weak-source `border_mean > 80` removal | 3/12 | 9 | 0 | 111 | reject |
| weak-source `border_mean > 100` removal | 3/12 | 9 | 2 | 63 | reject |
| weak-source `border_mean > 120` removal | 3/12 | 9 | 3 | 34 | reject |
| weak-source `border_mean > 140` removal | 4/12 | 8 | 7 | 16 | reject |
| weak-source `edge_contrast < 60` removal | 1/12 | 11 | 10 | 111 | reject |
| weak-source `edge_contrast < 70` removal | 1/12 | 11 | 5 | 137 | reject |
| weak-source `border_mean > 100 OR edge_contrast < 60` | 1/12 | 11 | 2 | 156 | reject |
| weak-source `border_mean > 120 OR edge_contrast < 60` | 1/12 | 11 | 3 | 135 | reject |

Verdict: reject raw-frame scalar filters. Border/edge/grid evidence is not a
production-safe separator for the weak-trace duplicate class. The next useful
diagnostic needs candidate-generation evidence from the mask itself: how much
of each proposed quad edge and interior is actually supported by the weak
binary mask/run structure that created it. That keeps the work at the first
bad stage instead of trying to clean up after decode.

## Weak-Trace Compact-Run Mask Support Diagnostic - 2026-06-02

Purpose: test whether the weak binary evidence that feeds weak-rescue tracing
can separate false duplicate zero-hamming quads from real hard detections.

Diagnostic source change:

- Extended `EIDOS_WEAK_RESCUE_SOURCE_CSV` again with compact-run mask support:
  `mask_edge_on`, `mask_inner_on`, `mask_outer_on`, and `mask_payload_on`.
- The support sampler scores each decoded weak-rescue quad against the compact
  weak-run bands available at weak-rescue decode time. It works even when ROI
  tracing used the parallel compact-run path.
- This is diagnostic-only. Production output is unchanged when the source CSV
  env var is unset.

Diagnostic binary:

- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_mask_support_20260602`
- SHA:
  `d38abab9af4612ab476d13f6e2b691212b6426f03487f0bdbc5a89d71ab0721b`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_mask_support_diag_20260602_work`

Targeted result:

| Image | Count | Status | Duplicate IDs |
| --- | ---: | --- | --- |
| `j1` | 32 | OK | `1`, `3` |
| `j2` | 30 | OK | none |
| `j4` | 30 | OK | `4` |
| `c9` | 19 | OK | none |
| `cap001` | 30 | OK | `5` |
| `cap002` | 30 | OK | `16`, `21`, `22`, `26`, `27`, `28` |
| `cap003` | 14 | OK | `12`, `13` |
| `cap004` | 18 | OK | `16`, `17` |
| `cap010` | 29 | LOW | none |
| `cap020` | 12 | LOW | none |
| `cap022` | 18 | LOW | none |

Weak-trace-only evidence summary:

- Non-duplicate weak-trace rows:
  `n=242`, `mask_edge_avg=0.802`, edge range `0.435..1.000`,
  `mask_inner_avg=0.992`, `mask_outer_avg=0.026`, `mask_payload_avg=0.438`.
- Duplicate weak-trace rows:
  `n=23`, `mask_edge_avg=0.871`, edge range `0.569..1.000`,
  `mask_inner_avg=0.999`, `mask_outer_avg=0.037`, `mask_payload_avg=0.470`.

Interpretation:

- The false duplicate weak-trace decodes often have stronger compact-run support
  than real detections. They are not missing-mask or weak-mask candidates.
- This points away from scalar evidence filters and toward candidate geometry:
  weak trace is extracting real quads from real dark structure, but some quads
  correspond to the wrong physical tag/pattern and decode to an already-seen ID.

Filter simulation from the diagnostic CSV:

| Simulated Rule | OK Rows | Fail Rows | Remaining Duplicate Sum | Removed Detections | Verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| weak-trace `mask_edge_on < 0.50` | 5/12 | 7 | 14 | 6 | reject |
| weak-trace `mask_edge_on < 0.60` | 2/12 | 10 | 13 | 23 | reject |
| weak-trace `mask_edge_on < 0.70` | 1/12 | 11 | 11 | 55 | reject |
| weak-trace `mask_edge_on > 0.95` | 3/12 | 9 | 9 | 25 | reject |
| weak-trace `mask_outer_on > 0.05` | 1/12 | 11 | 10 | 48 | reject |
| weak-trace `mask_outer_on > 0.10` | 3/12 | 9 | 12 | 19 | reject |
| weak-trace `mask_payload_on < 0.35` | 1/12 | 11 | 11 | 56 | reject |
| weak-trace `mask_payload_on < 0.45` | 0/12 | 12 | 8 | 144 | reject |
| weak-trace `mask_edge_on < 0.70 OR mask_outer_on > 0.10` | 1/12 | 11 | 9 | 70 | reject |
| weak-trace `mask_edge_on > 0.95 OR mask_outer_on > 0.10` | 2/12 | 10 | 7 | 44 | reject |

Verdict: reject compact-run mask scalar filters. The binary evidence is real,
and the false class overlaps the real class. The next plausible root-cause path
is not “more evidence thresholding”; it is to inspect the geometry/ordering of
the weak-trace candidate quads and the sampled bit grid. Specifically, compare
the false duplicate quads to their nearest same-source physical neighbors and
look for corner ordering, perspective sampling, or candidate merging that turns
one real mask component into a different valid ID.

## Weak-Trace Bit-Stability Diagnostic - 2026-06-02

Purpose: test whether false weak-trace duplicate decodes are caused by fragile
payload thresholding or ambiguous bit grids.

Diagnostic source change:

- Extended `EIDOS_WEAK_RESCUE_SOURCE_CSV` with per-quad payload threshold
  diagnostics:
  `bit_reported_exact_hits`, `bit_other_exact_hits`, `bit_best_hamming`,
  `bit_exact_threshold_span`, and `bit_min_gap`.
- The diagnostic resamples the decoded quad payload cells, sweeps all unique
  thresholds plus `128`, and decodes each packed payload with the public
  dictionary decoder.
- This is diagnostic-only. It runs only when source CSV output is requested.

Diagnostic binary:

- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_bit_stability_20260602`
- SHA:
  `71b8faa876162bfe5ecac47a788c68b12e39c799b318c87cb1d236d6cfb02899`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_bit_stability_diag_20260602_work`

Targeted result:

| Image | Count | Status | Duplicate IDs |
| --- | ---: | --- | --- |
| `j1` | 32 | OK | `1`, `3` |
| `j2` | 30 | OK | none |
| `j4` | 30 | OK | `4` |
| `c9` | 19 | OK | none |
| `cap001` | 30 | OK | `5` |
| `cap002` | 30 | OK | `16`, `21`, `22`, `26`, `27`, `28` |
| `cap003` | 14 | OK | `12`, `13` |
| `cap004` | 18 | OK | `16`, `17` |
| `cap010` | 29 | LOW | none |
| `cap020` | 12 | LOW | none |
| `cap022` | 18 | LOW | none |

Weak-trace-only bit summary:

- Non-duplicate weak-trace rows:
  `n=242`, exact-hit avg `2.087`, exact-hit range `0..3`,
  other-exact avg `0.000`, best-hamming avg `0.004`, threshold-span avg
  `25.198`, span range `0..123`, min-gap avg `1.004`.
- Duplicate weak-trace rows:
  `n=23`, exact-hit avg `1.826`, exact-hit range `1..3`,
  other-exact avg `0.087`, best-hamming avg `0.000`, threshold-span avg
  `19.304`, span range `0..59`, min-gap avg `1.000`.

Interpretation:

- The false duplicate class is not simply "one fragile threshold".
- Some false duplicates are stable exact decodes across wide threshold spans.
- Some real/control detections also have low exact-hit or low span values.
- `other_exact_hits` is rare and only catches isolated cases; it is not a
  general separator.

Filter simulation from the diagnostic CSV:

| Simulated Rule | OK Rows | Fail Rows | Remaining Duplicate Sum | Removed Detections | Verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| weak-trace `exact_hits < 1` | 8/12 | 4 | 14 | 0 | no effect |
| weak-trace `exact_hits < 2` | 1/12 | 11 | 8 | 55 | reject |
| weak-trace `exact_hits < 3` | 0/12 | 12 | 0 | 184 | reject |
| weak-trace `threshold_span < 5` | 1/12 | 11 | 7 | 61 | reject |
| weak-trace `threshold_span < 10` | 1/12 | 11 | 5 | 81 | reject |
| weak-trace `threshold_span < 20` | 1/12 | 11 | 3 | 135 | reject |
| weak-trace `exact_hits < 2 OR threshold_span < 10` | 1/12 | 11 | 5 | 81 | reject |
| weak-trace `other_exact_hits > 0` | 7/12 | 5 | 13 | 1 | no useful effect |

Verdict: reject bit-stability scalar filters. Threshold stability explains
some individual weak cases, but it cannot safely remove the duplicate/high-count
class. The remaining plausible root cause is geometric: weak trace is
extracting valid-looking, strongly supported quads over real dark structure,
and those quads sometimes sample a stable but wrong valid ID. Next diagnostic
should compare duplicate quads spatially against nearby non-duplicate quads and
trace contour/quad generation details: contour points, hull/DP corners, corner
ordering, and whether multiple accepted quads are produced from one merged or
split component.

## 2026-06-02 Contour-Origin Diagnostic And ROI Shaping Sweeps

Production baseline remains unchanged:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`

Diagnostic source change:

- Added `EIDOS_WEAK_RESCUE_CONTOUR_ORIGIN_CSV`.
- When set, weak-trace serial processing writes accepted contour-origin rows:
  contour index, contour bounds, contour points, contour area/perimeter,
  candidate area/perimeter/score, quad index, and candidate corners.
- This is diagnostic-only. It also forces weak trace through the serial path
  only when the diagnostic CSV is requested, so production behavior is not
  changed.

Diagnostic binary:

- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_contour_origin_20260602`
- SHA:
  `b80af84659b9ae826f6c3701fe6db682bbdc60bf9ab094bf0be2390cdf299b7b`

Output:

- Contour/source diagnostic:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_contour_origin_diag_20260602_work`
- Full-frame grid split sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_grid_split_sweep_20260602_work`
- Large-ROI active-tile split sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_large_roi_split_sweep_20260602_work`
- Component-project trace ROI sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_component_project_sweep_20260602_work`

Targeted contour-origin reproduction:

| Image | Count | Status | Duplicate IDs |
| --- | ---: | --- | --- |
| `j1` | 32 | OK | `1`, `3` |
| `j2` | 30 | OK | none |
| `j4` | 30 | OK | `4` |
| `c9` | 19 | OK | none |
| `cap001` | 30 | OK | `5` |
| `cap002` | 30 | OK | `16`, `21`, `22`, `26`, `27`, `28` |
| `cap003` | 14 | OK | `12`, `13` |
| `cap004` | 18 | OK | `16`, `17` |
| `cap010` | 29 | LOW | none |
| `cap020` | 12 | LOW | none |
| `cap022` | 18 | LOW | none |

Contour-origin findings:

- Duplicate/high-count rows are accepted contour-derived quads, not random
  decode instability.
- `cap001` and `cap002` duplicates are dominated by full-frame weak-trace ROI
  `0:0:1280:720`.
- `cap003`, `cap004`, and `j4` duplicates are mostly from local component ROIs
  or run-boundary overlap.
- The false quads often have plausible contour/candidate scores and strong raw
  mask support, so scalar `candidate_score`, grid score, luma contrast, mask
  support, and bit-stability filters remain unsupported.

ROI-shaping sweep results on targeted 11-image set:

| Mode | LOW | HIGH | Duplicate Sum | Avg us | p50 us | p95 us | Max us | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| baseline diagnostic | 3 | 0 | 14 | 12847 | 12889 | 18955 | 18955 | control |
| full-frame grid `640x480` | 3 | 0 | 14 | 13137 | 13440 | 20356 | 20356 | reject |
| full-frame grid `512x512` | 3 | 0 | 14 | 13015 | 12803 | 20849 | 20849 | reject |
| full-frame grid `384x384` | 3 | 0 | 14 | 12775 | 13036 | 19089 | 19089 | reject |
| large ROI active-tile `40000/192` | 4 | 0 | 13 | 12930 | 12978 | 20581 | 20581 | reject |
| large ROI active-tile `20000/160` | 4 | 0 | 13 | 13203 | 13215 | 20827 | 20827 | reject |
| large ROI active-tile `10000/128` | 4 | 0 | 13 | 13185 | 12935 | 21947 | 21947 | reject |
| component-project trace ROIs | 3 | 0 | 14 | 12982 | 13808 | 19217 | 19217 | reject |
| component-project + grid `384x384` | 3 | 0 | 14 | 13106 | 13183 | 20637 | 20637 | reject |

Interpretation:

- Fixed grid splitting does not remove the duplicate/high-count class.
- Active-tile splitting removes only the `j4` duplicate by turning `j4` into
  LOW, so it is not an acceptable improvement.
- Component-projected trace ROIs do not change the duplicate count.
- The next useful code-level experiment should not be another scalar fallback.
  It should target contour generation itself: prevent weak trace from accepting
  quadrilateral approximations that are produced by internal tag/artifact
  contours rather than an outer fiducial boundary, while preserving dim/blurred
  local ROIs.

## 2026-06-02 Quiet-Zone Decode Validation Diagnostic

Production baseline remains unchanged:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`

Hypothesis:

- The best-hamming decoder samples payload cells only. A false internal/artifact
  quad can therefore decode as a stable exact ID even if the area immediately
  outside the tag border is not a real quiet zone.

Diagnostic source change:

- Added `quiet_contrast` to `EIDOS_WEAK_RESCUE_SOURCE_CSV`.
- Added diagnostic env gate `EIDOS_FILTER_WEAK_RESCUE_QUIET_CONTRAST_DIAG=1`
  with threshold `EIDOS_WEAK_RESCUE_QUIET_CONTRAST_MIN`.
- This was tested as weak-rescue-only post-decode filtering. It is diagnostic
  only and is not accepted into the production detector.

Diagnostic binary:

- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_quiet_zone_20260602`
- SHA:
  `bf3988682277790b01d2f4be90deae43bde4b738e07d2b7b08dfcbaa1fbc01b1`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_quiet_zone_sweep_20260602_work`

Targeted 11-image sweep:

| Mode | LOW | HIGH | Duplicate Sum | Avg us | p50 us | p95 us | Max us | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| control | 3 | 0 | 14 | 14161 | 14696 | 21034 | 21034 | control |
| quiet min `0` | 3 | 0 | 14 | 14076 | 14348 | 20665 | 20665 | reject |
| quiet min `4` | 3 | 0 | 14 | 14466 | 15403 | 20963 | 20963 | reject |
| quiet min `8` | 3 | 0 | 14 | 14476 | 15293 | 20907 | 20907 | reject |
| quiet min `12` | 3 | 0 | 14 | 14263 | 14481 | 22164 | 22164 | reject |
| quiet min `16` | 4 | 0 | 14 | 14390 | 14404 | 22724 | 22724 | reject |

Observed per-image effects:

- Duplicate IDs were unchanged at every threshold: `j1` `1;3`, `j4` `4`,
  `cap001` `5`, `cap002` `16;21;22;26;27;28`, `cap003` `12;13`,
  `cap004` `16;17`.
- `c9` dropped from 19 to 18 at thresholds `0..12`, then to 16 LOW at
  threshold `16`.
- `cap004` dropped from 18 to 17 at every quiet-zone threshold.

Verdict:

- Reject quiet-zone scalar filtering. It does not touch the duplicate/high
  class and removes real detections.
- This reinforces the earlier conclusion: the next attempt needs to alter the
  candidate generation/selection mechanism, not add another scalar post-decode
  filter.

## 2026-06-02 Hole/Inverse Candidate Generation Sweep

Production baseline remains unchanged:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`

Diagnostic binary used:

- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_quiet_zone_20260602`
- SHA:
  `bf3988682277790b01d2f4be90deae43bde4b738e07d2b7b08dfcbaa1fbc01b1`

Command/profile:

- Base args:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable --total-only`
- Each row below adds only the listed candidate-generation flags.

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_hole_inverse_sweep_20260602_work`

Targeted 11-image sweep:

| Mode | Added Flags | LOW | HIGH | Duplicate Sum | Avg us | p50 us | p95 us | Max us | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| control | none | 3 | 0 | 14 | 12966 | 13148 | 19162 | 19162 | control |
| hole quads | `--weak-rescue-hole-quads` | 3 | 0 | 14 | 13626 | 13482 | 22123 | 22123 | reject |
| hole cluster quads | `--weak-rescue-hole-cluster-quads` | 3 | 1 | 14 | 13481 | 13396 | 21110 | 21110 | reject |
| hole ROIs | `--weak-rescue-hole-rois` | 3 | 0 | 14 | 13008 | 13418 | 20244 | 20244 | reject |
| inverse contour | `--weak-rescue-inverse-contour-quads` | 3 | 0 | 14 | 17018 | 16334 | 26193 | 26193 | reject |
| hole ROIs + inverse | `--weak-rescue-hole-rois --weak-rescue-inverse-contour-quads` | 3 | 0 | 14 | 16901 | 16915 | 24809 | 24809 | reject |
| direct hole | `--direct-hole-quads` | 4 | 0 | 13 | 13827 | 13494 | 23119 | 23119 | reject |
| direct hole cluster | `--direct-hole-cluster-rois` | 8 | 0 | 7 | 10857 | 12180 | 20229 | 20229 | reject |

Observed:

- The hole/inverse paths do not recover the duplicate/high-count class.
- `direct-hole-quads` only removes the `j4` duplicate by making `j4` LOW.
- `direct-hole-cluster-rois` cuts duplicates but destroys recall on most
  targeted stills.
- `inverse-contour` costs too much on this targeted set without improving
  output.

Verdict:

- Reject existing hole/inverse candidate-generation modes for this failure
  class.
- The remaining useful direction is a selection mechanism that compares
  competing decoded candidates before final merge, because multiple locally
  plausible quads can survive for the same final output ID and neither scalar
  evidence nor alternate hole generation cleanly separates them.

## 2026-06-02 Geometric Decode Stability Sweep

Production baseline remains unchanged:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`

Diagnostic binary used:

- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_geo_stability_20260602`
- SHA:
  `24934db99b5262c0662634a7a2119bd504cc789be3eddc80941d52e9c114ee35`

Command/profile:

- Base args:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable --total-only`
- Diagnostic variants add:
  `EIDOS_FILTER_WEAK_RESCUE_GEOMETRIC_STABILITY_DIAG=1`
  and `EIDOS_WEAK_RESCUE_GEOMETRIC_STABILITY_MIN={1,2,3}`.

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_geo_stability_sweep_20260602_work`

Targeted 11-image sweep:

| Mode | LOW | HIGH | Duplicate Sum | Max us | Verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| control | 3 | 0 | 14 | 22499 | control |
| geo min `1` | 6 | 0 | 7 | 24104 | reject |
| geo min `2` | 6 | 0 | 6 | 24643 | reject |
| geo min `3` | 6 | 0 | 6 | 23887 | reject |

Observed:

- The filter deletes real weak detections on `cap001`, `cap002`, and `c9`.
- It still leaves duplicate classes on `j1`, `cap003`, and `cap004`.
- The false duplicate rows often remain geometrically stable under small quad
  scale perturbations, so this is not a separator.

Verdict:

- Reject geometric decode stability as a production filter.

## 2026-06-02 Spatial Duplicate Geometry Check

Using the control output from the geometric-stability sweep:

- Same-ID duplicate detections are not spatial duplicates.
- Every same-ID duplicate pair had zero bbox overlap.
- Center distances were large, from `314.4 px` to `803.2 px`.
- Distance normalized by smaller side length ranged from `5.58x` to `20.24x`.

Verdict:

- Reject same-ID NMS for this class. It would become a global ID-uniqueness
  assumption, which is invalid for arbitrary real-world scenes.

## 2026-06-02 Existing Refinement Knob Sweep

Production baseline remains unchanged.

Diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_geo_stability_20260602`
- SHA `24934db99b5262c0662634a7a2119bd504cc789be3eddc80941d52e9c114ee35`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/refinement_existing_knobs_sweep_20260602_work`

Targeted 11-image sweep:

| Mode | Added Flags | LOW | HIGH | Duplicate Sum | Avg us | Max us | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| control | none | 3 | 0 | 14 | 12821 | 19280 | control |
| refine grid | `--detection-refine-grid` | 3 | 0 | 14 | 15144 | 22878 | reject |
| refine border | `--detection-refine-border` | 3 | 0 | 14 | 12918 | 18823 | reject |
| refine edges | `--detection-refine-edges --detection-refine-search-px 8` | 3 | 0 | 14 | 13417 | 19535 | reject |
| refine edge side offsets | `--detection-refine-edges --detection-refine-side-offset --detection-refine-closest-strong --detection-refine-search-px 8` | 3 | 0 | 14 | 13279 | 19664 | reject |
| predecode refine edges | `--predecode-refine-edges --detection-refine-side-offset --detection-refine-closest-strong --detection-refine-search-px 8` | 3 | 0 | 14 | 13621 | 20969 | reject |

Observed:

- No existing refinement flag changed the duplicate/high or LOW still counts.
- `--detection-refine-grid` added the largest targeted cost without improving
  output.

Verdict:

- Reject existing refinement knobs for this failure class.

## 2026-06-02 Mask/ROI Knob Sweep

Production baseline remains unchanged.

Diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_geo_stability_20260602`
- SHA `24934db99b5262c0662634a7a2119bd504cc789be3eddc80941d52e9c114ee35`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/mask_roi_knobs_sweep_20260602_work`

Targeted 11-image sweep:

| Mode | Added Flags | LOW | HIGH | Duplicate Sum | Avg us | Max us | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| control | none | 3 | 0 | 14 | 12619 | 18530 | control |
| mask offset 7 | `--mask-offset 7` | 6 | 0 | 10 | 11361 | 21670 | reject |
| mask offset 11 | `--mask-offset 11` | 6 | 0 | 6 | 9303 | 18950 | reject |
| mask offset 13 | `--mask-offset 13` | 7 | 0 | 5 | 9265 | 19243 | reject |
| mask radius 3 | `--mask-radius 3` | 5 | 0 | 7 | 11087 | 19014 | reject |
| mask radius 7 | `--mask-radius 7` | 6 | 0 | 10 | 13701 | 26147 | reject |
| mask radius 9 | `--mask-radius 9` | 5 | 0 | 12 | 13947 | 21001 | reject |
| tile min pixels 2 | `--tile-roi-min-pixels 2` | 3 | 0 | 14 | 12820 | 19236 | reject |
| tile min rows 2 | `--tile-roi-min-rows 2` | 3 | 0 | 14 | 12805 | 19252 | reject |
| rescue mask r9 o0 | `--tile-roi-rescue-mask-radius 9 --tile-roi-rescue-mask-offset 0` | 3 | 0 | 14 | 12987 | 19219 | reject |
| rescue mask r13 o4 | `--tile-roi-rescue-mask-radius 13 --tile-roi-rescue-mask-offset 4` | 3 | 0 | 14 | 13044 | 20316 | reject |

Observed:

- Duplicate reductions from mask offset/radius changes came from deleting real
  detections and increasing LOW counts.
- Tile ROI gates and rescue-mask variants preserved the existing failures
  exactly.

Verdict:

- Reject these global mask/ROI knob changes. They either do nothing or trade
  duplicate reduction for recall loss.

## 2026-06-02 Boundary Alignment Diagnostic

Production baseline remains unchanged.

Diagnostic binaries:

- Boundary CSV/filter artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_boundary_alignment_20260602`
- SHA:
  `128cfacd3fff63f454e300f4377410d00496f72b1622573b6f4c08bc2890a696`
- Edge-arg follow-up artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_edge_arg_20260602`
- SHA:
  `e424c47735232f093c26d5ea5c2f2a070cd3d26dfcc53a75f370f8abed74dc22`

The boundary diagnostic added weak-source CSV columns:

- `boundary_best_mean`
- `boundary_best_min`
- `boundary_max_abs_offset`
- `boundary_rms_offset`

These measure whether the strongest side-edge evidence is actually near the
candidate perimeter.

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_boundary_alignment_sweep_20260602_work`

Targeted 11-image sweep:

| Mode | LOW | HIGH | Duplicate Sum | Avg us | Max us | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| control | 3 | 0 | 14 | 15961 | 22984 | control |
| score 0, max offset 2 | 5 | 0 | 13 | 16532 | 23072 | reject |
| score 0, max offset 4 | 3 | 0 | 13 | 16302 | 23855 | reject |
| score 0, max offset 6 | 3 | 0 | 13 | 16298 | 23387 | reject |
| score 4, max offset 4 | 3 | 0 | 13 | 16554 | 24085 | reject |
| score 8, max offset 4 | 3 | 0 | 13 | 16421 | 23082 | reject |
| score 12, max offset 4 | 5 | 0 | 13 | 16394 | 22952 | reject |

Observed:

- The only useful duplicate reduction is the already-known `j4` edge case.
- Main weak-trace duplicates on `j1`, `cap001`, `cap002`, `cap003`, and
  `cap004` remain.
- Strict thresholds create new LOWs.

Verdict:

- Reject boundary alignment as a production filter for the duplicate/high
  class.

## 2026-06-02 Component Candidate Low-Recovery Sweep

Production baseline remains unchanged.

Diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_boundary_alignment_20260602`
- SHA `128cfacd3fff63f454e300f4377410d00496f72b1622573b6f4c08bc2890a696`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/component_candidate_low_recovery_sweep_20260602_work`

Targeted 19-image sweep included duplicate/high controls, `cap010`,
`cap020`, `cap022`, and dim/blur labels `n17`, `n18`, `n20`, `n22`, `n23`,
`n24`, `n25`, `cap017`.

| Mode | LOW | HIGH | Duplicate Sum | Avg us | Max us | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| control | 3 | 0 | 14 | 8865 | 19338 | control |
| component bbox | 3 | 1 | 14 | 8920 | 19301 | reject |
| component boundary | 3 | 0 | 14 | 11322 | 24512 | reject |
| component boundary extrema | 3 | 0 | 14 | 9248 | 21518 | reject |
| component boundary line fit | 3 | 0 | 14 | 13909 | 29540 | reject |
| component project | 3 | 0 | 14 | 8975 | 19000 | reject |
| component project multi | 3 | 0 | 14 | 9138 | 20063 | reject |
| component perimeter | 3 | 1 | 15 | 8936 | 19388 | reject |
| component PCA | 3 | 1 | 15 | 8910 | 19438 | reject |
| component grid | 3 | 0 | 14 | 9013 | 21185 | reject |
| component lattice | 3 | 1 | 15 | 9006 | 20288 | reject |
| detection lattice | 3 | 1 | 14 | 8568 | 21126 | reject |

Observed:

- No mode recovers `cap010`, `cap020`, and `cap022` to OK.
- `cap010` remains missing id `22`.
- `cap020` remains missing ids `10` and/or `11`.
- `cap022` remains missing id `24`.
- Several modes add new HIGH failures.

Verdict:

- Reject existing component-candidate modes for this LOW class.

## 2026-06-02 Edge-Clipped Filter Root Cause

Production baseline remains unchanged.

Diagnostic source evidence from:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_boundary_alignment_sweep_20260602_work/control`

Findings:

- `cap010` missing id `22`: no weak-source decode row exists. First failing
  stage is before decode or at decode.
- `cap020` missing id `11`: weak rescue decodes it, but final edge-clipped
  filtering removes it. Its weak-source row has one boundary corner and
  `border_mean=82.929`, just above the hardcoded `80` cutoff.
- `cap020` missing id `10`: no weak-source decode row found in this diagnostic.
- `cap022` missing id `24`: weak rescue decodes it, but final edge-clipped
  filtering removes it. Its weak-source row has one boundary corner and
  `border_mean=88.000`.

This identified `dedup/filter removal` as the first failing stage for two
specific LOW detections, but not for the whole LOW class.

## 2026-06-02 Edge-Clipped Border Threshold Sweep

Diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_edge_filter_20260602`
- SHA `ac28c1e3c1f079a2365f991de9e4d0354d67b69e064cf1c9912c6e348d731a9f`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/edge_clipped_border_sweep_20260602_work`

Targeted 19-image sweep:

| Mode | LOW | HIGH | Duplicate Sum | Avg us | Max us | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| control | 3 | 0 | 14 | 8940 | 19523 | control |
| edge max 85 | 3 | 0 | 14 | 8904 | 19087 | no net quality improvement |
| edge max 90 | 2 | 0 | 14 | 8903 | 19644 | full-gate candidate |
| edge max 100 | 2 | 0 | 14 | 8894 | 18749 | full-gate candidate |
| edge max 120 | 2 | 0 | 14 | 8983 | 19854 | full-gate candidate |

Targeted effect:

- `edge max 90+` recovers `cap022` from LOW to OK.
- `cap020` improves from `12` to `13`, but remains LOW.
- `cap010` remains LOW.
- Duplicate sum is unchanged.

## 2026-06-02 Edge-Clipped Border Full Gate

Arg-based diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_edge_arg_20260602`
- SHA `e424c47735232f093c26d5ea5c2f2a070cd3d26dfcc53a75f370f8abed74dc22`

Commands:

- Same-binary control:
  `testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_edge_arg_20260602 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_edge_default_samebin_20260602_work --no-fail`
- Edge threshold 90:
  `testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_edge_arg_20260602 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_edge_border90_20260602_work --detector-arg --detection-edge-border-mean-max --detector-arg 90 --no-fail`

Full gate comparison, same binary:

| Mode | Robot Detections | Still OK/LOW/HIGH | Robot Avg | Robot P50 | Robot P95 | Robot Max | Still Avg | Still P50 | Still P95 | Still Max | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| default edge max 80 | 3016 | 56/8/4 | 3.092 ms | 2.785 ms | 3.851 ms | 20.597 ms | 7.711 ms | 6.356 ms | 16.465 ms | 18.755 ms | control |
| edge max 90 | 3016 | 52/7/9 | 3.113 ms | 2.799 ms | 3.904 ms | 19.415 ms | 7.677 ms | 6.217 ms | 15.952 ms | 18.202 ms | reject |

Why rejected:

- `edge max 90` improves two targeted boundary cases, but creates five new
  HIGH failures on `m1` through `m5`.
- The edge-clipped filter is preventing real false/high detections elsewhere.
- A broad threshold relaxation is not a general production fix.

Surviving information:

- The edge filter is a true first-failure stage for `cap020` id `11` and
  `cap022` id `24`.
- The next attempt must recover edge-visible true tags without admitting the
  `m*` high-count class. A global threshold is too blunt.

## 2026-06-02 Area-Gated Edge-Clipped Relaxation

Production baseline remains unchanged.

Diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_edge_area_20260602`
- SHA `4071fe8bf8f7e8a3bfe7c45a378a024eaa59f596de243c4209de022c50032b17`

Code behavior under test:

- Keep existing edge-clipped behavior for normal/small candidates:
  `border_mean <= 80`.
- If explicitly enabled with detector args, allow a relaxed edge-clipped
  border threshold only when the candidate quad area is large enough:
  `border_mean <= 90 && area >= 5000`.
- This is general image geometry, not filename/board logic.

Why this was tested:

- Recovered target rows:
  - `cap020` id `11`: `border_mean=82.929`, `area=7764`, min side `74.3`.
  - `cap022` id `24`: `border_mean=88.000`, `area=8194.5`, min side `86.4`.
- Rejected `m*` false rows:
  - `m1`-`m5` id `29`: `border_mean=86.1..86.6`, area about
    `2350..2450`, min side about `44..47`.
- The broad `edge max 90` threshold could not separate these cases, but area
  did on the inspected set.

Targeted output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/edge_area_gate_targeted_20260602_work`

Targeted 14-image sweep:

| Result | Value |
| --- | ---: |
| images | 14 |
| bad | 2 |
| duplicate sum | 14 |
| avg | 9.769 ms |
| max | 17.162 ms |

Targeted effects:

- `m1`-`m5` stay OK at 29 detections, blocking the false id `29`.
- `cap022` recovers from LOW to OK at 19 detections.
- `cap020` improves from 12 to 13 detections but remains LOW.
- `cap010` remains LOW.
- Duplicate/high controls are unchanged.

Full gate command:

`testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_edge_area_20260602 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_edge_area90_min5000_20260602_work --detector-arg --detection-edge-border-mean-max --detector-arg 90 --detector-arg --detection-edge-border-relaxed-min-area --detector-arg 5000 --no-fail`

Full gate result:

| Mode | Robot Detections | Still OK/LOW/HIGH | Robot Avg | Robot P50 | Robot P95 | Robot Max | Still Avg | Still P50 | Still P95 | Still Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| same-binary default edge max 80 | 3016 | 56/8/4 | 3.092 ms | 2.785 ms | 3.851 ms | 20.597 ms | 7.711 ms | 6.356 ms | 16.465 ms | 18.755 ms |
| area-gated edge max 90/min area 5000 | 3016 | 57/7/4 | 3.081 ms | 2.767 ms | 3.908 ms | 19.710 ms | 7.611 ms | 6.297 ms | 16.006 ms | 18.287 ms |

Review overlays:

- `testing/detector_registry/edge_area_overlays_20260602/cap020_13_detections.png`
- `testing/detector_registry/edge_area_overlays_20260602/cap022_19_detections.png`
- `testing/detector_registry/edge_area_overlays_20260602/m1_29_detections.png`
- `testing/detector_registry/edge_area_overlays_20260602/m2_29_detections.png`
- `testing/detector_registry/edge_area_overlays_20260602/m3_29_detections.png`
- `testing/detector_registry/edge_area_overlays_20260602/m4_29_detections.png`
- `testing/detector_registry/edge_area_overlays_20260602/m5_29_detections.png`

Corner review:

- `cap022` id `24` is recovered with one corner exactly on the right image
  boundary (`x=1279`). The full physical marker corner is not visible.
- `cap020` id `11` has the same edge-clipped pattern and still does not recover
  the image to OK.
- Crops/rendered overlays show these are partial frame-edge tags, not full
  markers with all physical corners visible.

Final verdict:

- Reject for production.
- The count/timing result is useful diagnostic evidence, but the recovered
  detections do not satisfy the accurate-corners requirement.
- The production-style detector args tested here were removed from local code
  after rejection to avoid creating another confusing detector configuration.
- Keep the edge-filter decision logger as diagnostic-only evidence collection.

## 2026-06-02 cap010 Missing id22 Local-Contrast Diagnostics

Production baseline remains unchanged.

Failure class:

- `cap010` is LOW because id `22` is missing from the dark central tag.
- Baseline weak trace ROI includes the target area, but no contour/quad is
  produced near the missing center. The first failing stage is candidate
  generation, not decode, dedup, or final filtering.
- Local crop review shows real image evidence after contrast normalization.

Local pixel evidence:

- Expected id `22` center from diagnostic neighbor interpolation:
  `(757.1, 423.9)`.
- 80x80 raw crop around expected center:
  mean `40.70`, std `18.41`, p05 `16`, p95 `71`.
- OpenCV diagnostic probes on the same raw pixels recovered a stable real quad:
  - adaptive Gaussian 51/C5: center `(757.5,423.2)`, area `3441.5`,
    side range `58.2..62.3`.
  - dark high-pass Gaussian 51/th4: same quad.
  - blackhat 45/th20: center `(755.8,423.8)`, area `3434.0`,
    side range `56.3..58.9`.

Decoder proof, diagnostic-only:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_inject_quad_20260602`
- SHA:
  `7b008076ed04a3b9e4305a3002c1ce679020eeb145a02de4742d1b3621f1e31c`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_inject_quad_probe_20260602_work`

Result:

- Injecting the diagnostic quad as `TL,TR,BR,BL` decodes as id `22` and
  survives normal postprocess.
- `cap010` becomes 30 detections with ids `0..29`.
- This proves the sampler/final filters can accept the correct tag if a real
  quad exists. It is not a detector result because the quad was injected.

Existing knob checks:

- Existing weak-rescue radius/offset sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_weak_mask_sweep_20260602_work4`
- Tested radii `15,31,51,81,111` and offsets `1,2,4,6,8,12,16`.
- All stayed at 29 detections and missed id `22`.
- Conclusion: the current box high-pass weak mask cannot recover this class by
  simple radius/offset tuning.

Rust detector-side local mean diagnostic:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_local_dark_20260602`
- SHA:
  `daa5b0b447823def15e8cb38ee35374c4a526b06fd483d4715d9f9951707fffe`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_local_dark_sweep_20260602_work`

Result:

- Scalar integral-image local mean mask did not recover id `22`.
- Timings were about `25..29 ms` for one 1280x720 still.
- Rejected for both quality and timing.

Rust detector-side blackhat diagnostic:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_20260602`
- SHA before deque cleanup:
  `ebb863a689a450c5557aef8e3fa7cf1f16e5119dcfc9e564d0c7c77a8fb46f57`
- SHA after deque cleanup:
  `a0e12d67df2ca753ba1ef08c888d492c57e9507f160d99d53f361dfedd94b847`
- Outputs:
  - `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_blackhat_sweep_20260602_work`
  - `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_blackhat_sweep_optdeque_20260602_work`

Best targeted effects:

| Mode | cap010 Count | Has id22 | Total |
| --- | ---: | ---: | ---: |
| radius 15 / threshold 16 | 30 | yes | 62.976 ms |
| radius 15 / threshold 20 | 30 | yes | 62.396 ms |
| radius 22 / threshold 16 | 30 | yes | 63.415 ms |
| radius 22 / threshold 20 | 30 | yes | 64.064 ms |
| radius 30 / threshold 20 | 30 | yes | 62.435 ms |

Verdict:

- Quality signal is strong: blackhat contour generation recovers the missing
  dark tag through the real detector decoder and postprocess.
- Production reject in current form: full-frame scalar grayscale morphology is
  roughly `62..64 ms` on a single 1280x720 still, far beyond the universal
  timing budget. A full robot/still gate was not run because this is already
  disqualified by single-frame timing.

Surviving idea:

- A local dark-contrast morphology source is the first tested route that
  recovers `cap010` id `22` without board prediction, filename logic, or
  injected corners.
- To become viable it must be reworked as a cheap source:
  - run only on compact candidate regions that are already weak/dark, not the
    whole frame;
  - reuse persistent scratch instead of allocating per frame;
  - emit compact runs directly instead of materializing a full mask where
    possible;
  - move row/column extrema filters to row kernels/NEON only after the region
    count and memory traffic are proven small enough.

## 2026-06-02 ROI-Scoped Blackhat Cost Probe

Production baseline remains unchanged.

Question:

- The full-frame blackhat diagnostic recovers the dark `cap010` id `22`, but
  costs about `62..64 ms`.
- This probe asks whether the cost is mostly full-frame work. It manually
  restricts blackhat to selected ROIs and traces only those ROIs.
- This is diagnostic-only because the ROI is manually supplied. It is not a
  production detector and does not solve ROI selection.

Diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_roi_20260602`
- SHA `dd6315da0f235eeb05513f07bcccde6f8aa24a2df7efcfd2435e88ef63da10bf`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap010_blackhat_roi_probe_20260602_work`

Command profile:

- Base detector args:
  `--raw-gray stills/cap010_1280x720.raw --width 1280 --height 720 --dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable --total-only`
- Blackhat env:
  `EIDOS_DEBUG_BLACKHAT_QUADS=1 EIDOS_DEBUG_BLACKHAT_RADIUS=15 EIDOS_DEBUG_BLACKHAT_THRESHOLD=20`
- ROI env examples:
  `EIDOS_DEBUG_BLACKHAT_ROIS=700:365:120:120`

Same-binary targeted results:

| Mode | ROI | cap010 Count | Has id22 | Total | Blackhat decoded ids |
| --- | --- | ---: | ---: | ---: | --- |
| control | none | 29 | no | 11.938 ms | n/a |
| full blackhat | full frame | 30 | yes | 64.784 ms | `0..29` |
| ROI120 | `700:365:120:120` | 30 | yes | 13.442 ms | `22` |
| ROI160 | `680:345:160:160` | 30 | yes | 13.832 ms | `22` |
| ROI220 | `650:330:220:220` | 30 | yes | 15.115 ms | `22;23;27` |
| ROI320 | `600:280:320:320` | 30 | yes | 17.723 ms | `16;17;18;21;22;23;26;27;28` |
| ROI480 | `520:220:480:480` | 30 | yes | 25.639 ms | `12;13;15;16;17;18;19;20;21;22;23;24;25;26;27;28;29` |

Verdict:

- ROI-scoped blackhat is not hopeless on cost. The narrow ROI adds roughly
  `1.5 ms` over same-binary control and recovers the missing id with one
  decoded blackhat detection.
- It is still not production because the ROI is manually selected.
- A production attempt is only justified if we can derive a very small set of
  candidate ROIs from general image evidence, not from filename, board layout,
  neighbors, or expected tag positions.

Next production-facing question:

- Can the detector cheaply propose `dark local-contrast candidate ROIs` from
  already available frame/weak-mask evidence?
- Any proposed selector must be measured by:
  - how often it includes the `cap010` id `22` region;
  - how many ROIs and total ROI area it emits on the full still suite and robot
    video;
  - whether blackhat inside those ROIs creates correct corners/IDs without new
    HIGH duplicates;
  - full video + still timing, not targeted timing only.

## 2026-06-02 Decode Stability and Fixed-Dark Followups

Production baseline remains unchanged.

Diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_decode_stability_20260602`
- SHA `d43d379d44182c74e2cf3fe60a35ecc011b6473bd8671d6d53e133c6df117ce4`

Shared production args:

`--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`

Decode threshold-stability filter probe:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/decode_stability_target_probe_20260602_work`
- target stills:
  `j1`, `j4`, `cap001`, `cap002`, `cap003`, `cap004`, `cap010`,
  `cap020`, `cap022`, `c3`, `c4`, `c6`, `c7`, `c8`, `j2`, `j3`,
  `n18`, `n20`, `n24`, `n25`
- variants tested:
  default env-gated filter, span thresholds `8/16`, gap thresholds `2/4`,
  span+gap, and minimum reported exact hits `2`.

Key results:

| Variant | Target OK/LOW/HIGH/DUP/LOW_UNIQUE/OTHER | Target avg | Target p50 | Target p95 | Verdict |
| --- | --- | ---: | ---: | ---: | --- |
| base | `6/8/0/6/0/0` | 11.318 ms | 12.439 ms | 18.466 ms | reference |
| default stability | `6/9/0/5/0/0` | 11.793 ms | 13.642 ms | 18.162 ms | rejects `cap001` by making it LOW; leaves `cap002` duplicates |
| span 8 | `3/16/0/1/0/0` | 10.290 ms | 11.532 ms | 17.898 ms | destroys real detections |
| span 16 | `3/17/0/0/0/0` | 10.407 ms | 11.483 ms | 18.924 ms | destroys real detections |
| gap 2 | `0/20/0/0/0/0` | 10.384 ms | 11.640 ms | 19.444 ms | deletes almost everything |
| reported exact hits 2 | `3/16/0/1/0/0` | 10.991 ms | 11.292 ms | 18.144 ms | destroys real detections |

Source-metric probe:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/decode_stability_source_probe_20260602_work`
- finding:
  several wrong duplicate decodes are not weak by local bit metrics. For
  example, `cap002` duplicate rows include `hamming=0`, high grid/quiet scores,
  `geo=3`, and stable exact threshold hits. Some long horizontal false quads
  have `geo=0`, but removing only those would leave the still LOW because the
  missing real IDs are still not recovered.

Verdict:

- Reject decode threshold stability as a production path. It is not a clean
  discriminator for the duplicate/high-count class.
- The duplicate class needs better candidate generation for missing real tags,
  not another blunt confidence gate.

Fixed-dark tile evidence probe:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fixed_dark_tile_target_probe_20260602_work`
- variants:
  `--fixed-dark-roi-tile-evidence` with max ROI area caps `1%`, `2%`, `5%`,
  plus `2%` with `--fixed-dark-roi-bbox-quads`.

Key results:

| Variant | Target OK/LOW/HIGH/DUP/LOW_UNIQUE/OTHER | Target avg | Target p50 | Target p95 | Result |
| --- | --- | ---: | ---: | ---: | --- |
| base | `6/8/0/6/0/0` | 10.825 ms | 11.914 ms | 17.199 ms | reference |
| tile cap 1% | `6/8/0/6/0/0` | 13.662 ms | 14.260 ms | 21.526 ms | no recovery, slower |
| tile cap 2% | `6/8/0/6/0/0` | 14.026 ms | 14.791 ms | 23.266 ms | no recovery, slower |
| tile cap 5% | `5/9/0/6/0/0` | 15.910 ms | 17.590 ms | 25.210 ms | regresses `j3`, slower |
| tile bbox cap 2% | `6/8/0/6/0/0` | 13.888 ms | 15.708 ms | 21.424 ms | no recovery, slower |

Verdict:

- Reject fixed-dark tile evidence in this form. It does not recover `cap010`,
  leaves duplicate offenders unchanged, and adds several milliseconds even on
  the targeted still subset.

Current direction:

- Stop spending time on decode-confidence gates for `cap002`; evidence says
  the false candidates can look too valid locally.
- The only quality-positive signal still standing is ROI-local blackhat on a
  very small, correctly selected ROI. The unsolved production problem is cheap,
  general ROI selection plus full-gate proof, not blackhat decoding itself.

## 2026-06-02 Rust Solved-Dark ROI Selector Probe

Production baseline remains unchanged.

Purpose:

- Move the best Python-only `mean1_max50k` dark selector into the Rust
  diagnostic path so selector cost is included in detector timing.
- The selector is still diagnostic and env-gated. Final detections still come
  from the existing blackhat mask, quad extraction, decode, and postprocess
  path. The ROI box is only a seed region.

Diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_solved_dark_roi_20260602`
- SHA `c1be38b7f70e3b885da082111ff167d06b00cb0322f442a9ef46bf763b0b24d6`

Note:

- The initial full targeted run below was taken before formatting-only source
  cleanup, with SHA
  `4655084c42d1c9526876e697cad11711d169c73c611415db7b6fd56af0f3ed2e`.
- The formatted binary was redeployed and rechecked with the compact scale
  sweep below. Use the formatted SHA for any future comparison.
- A later diagnostic build replaced the selector's naive rectangular close with
  the detector's existing separable sliding-extrema kernels. Use SHA
  `c1be38b7f70e3b885da082111ff167d06b00cb0322f442a9ef46bf763b0b24d6`
  for the latest selector-cost numbers.

New diagnostic env:

- `EIDOS_DEBUG_BLACKHAT_SOLVED_DARK_ROIS=1`
- defaults:
  scale `4`, kernel `7`, threshold `4`, max ROIs `1`, max ROI area `50000`,
  score `mean`, solved suppression pad `12`, suppression overlap `0.35`

Target output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_blackhat_target_probe_20260602_work`

Targeted result:

| Variant | OK/LOW/HIGH/DUP/LOW_UNIQUE/OTHER | Avg | P50 | P95 | Max | Selector Avg | ROI Area Avg |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| base | `8/8/0/6/0/0` | 10.944 ms | 11.306 ms | 19.326 ms | 19.329 ms | 0.000 ms | 0 |
| solved dark top1 | `9/7/0/6/0/0` | 23.166 ms | 24.864 ms | 36.407 ms | 37.021 ms | 11.343 ms | 8703 |
| solved dark top2 | `9/7/1/5/0/0` | 23.999 ms | 26.268 ms | 37.404 ms | 38.519 ms | 11.351 ms | 17898 |

Important targeted rows:

- `cap010` top1 recovered id `22` with ROI `700:372:112:108`, blackhat ids
  `22`, and final ids `0..29`.
- `cap010` top1 total was `28.306 ms`; selector alone was `12.228 ms`.
- `cap002` top1 stayed duplicate/high-quality-bad with duplicate ids
  `16;21;22;26;27;28`.
- `cap002` top2 regressed to `HIGH 31` by adding blackhat id `6`.

Verdict:

- Reject current Rust selector for production. It proves the selected ROI can be
  derived inside the detector and recover `cap010`, but the selector is much too
  slow and does not fix duplicates.

Coarser scale sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_scale_sweep_20260602_work`
- formatted-binary confirmation output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_scale_sweep_fmt_20260602_work`
- sliding-extrema selector output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_scale_sweep_sliding_20260602_work`
- target stills:
  `cap010`, `j2`, `j3`, `cap002`, `c3`, `c6`, `c7`, `c8`, `n12`, `cap016`

| Variant | OK/LOW/HIGH | Avg | P50 | Max | Selector Avg | ROI Area Avg | cap010 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| scale4/kernel7 | `6/4/0` | 26.325 ms | 25.253 ms | 41.067 ms | 12.472 ms | 7560 | recovered id22 |
| scale8/kernel5 | `6/4/0` | 17.058 ms | 16.099 ms | 27.239 ms | 3.056 ms | 16909 | recovered id22 |
| scale8/kernel7 | `6/4/0` | 18.167 ms | 18.040 ms | 25.763 ms | 4.150 ms | 22413 | recovered id22 |
| scale6/kernel5 | `6/4/0` | 17.985 ms | 17.061 ms | 26.742 ms | 4.462 ms | 9070 | recovered id22 |

Interpretation:

- The quality signal survives coarser downsampling. `scale8/kernel5` still
  recovers `cap010` with ROI `704:376:104:104`.
- Coarser selection reduces selector cost from about `12 ms` to about `3 ms`,
  but total still timing remains far outside the universal budget.
- This is an optimization lead, not a production candidate. A viable path would
  need both a cheaper selector and a cheaper ROI-local morphology/quad pass, and
  it must avoid `cap002`/duplicate regressions.

Formatted-binary confirmation:

| Variant | OK/LOW/HIGH | Avg | P50 | Max | Selector Avg | ROI Area Avg | cap010 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| scale8/kernel5 | `6/4/0` | 16.892 ms | 15.996 ms | 24.392 ms | 3.128 ms | 16909 | recovered id22, ROI `704:376:104:104` |
| scale4/kernel7 | `6/4/0` | 25.820 ms | 25.010 ms | 36.815 ms | 12.510 ms | 7560 | recovered id22, ROI `700:372:112:108` |

Sliding-extrema selector confirmation:

| Variant | OK/LOW/HIGH | Avg | P50 | Max | Selector Avg | ROI Area Avg | cap010 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| scale8/kernel5 | `6/4/0` | 15.712 ms | 15.125 ms | 22.553 ms | 2.445 ms | 16909 | recovered id22, ROI `704:376:104:104` |
| scale4/kernel7 | `6/4/0` | 19.488 ms | 20.628 ms | 27.199 ms | 5.853 ms | 7560 | recovered id22, ROI `700:372:112:108` |

Verdict after selector optimization:

- Keep rejecting as production. The obvious morphology optimization reduces
  selector cost but does not bring total still timing close to budget.
- The remaining cost is not just selector morphology; the auxiliary ROI-local
  blackhat/quad/decode path and the already-expensive diagnostic base path still
  dominate.

Blackhat radius/threshold sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_blackhat_radius_sweep_20260602_work`
- fixed selector:
  `EIDOS_DEBUG_SOLVED_DARK_SCALE=8 EIDOS_DEBUG_SOLVED_DARK_KERNEL=5`
- target stills:
  `cap010`, duplicate offenders, hard controls, `n12`, `cap016`

| Variant | OK/LOW/HIGH/DUP/LOW_UNIQUE/OTHER | Avg | P50 | Max | Selector Avg | cap010 |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| base | `4/5/0/6/0/0` | 13.051 ms | 12.968 ms | 18.577 ms | 0.000 ms | LOW 29 |
| radius5/threshold12 | `4/5/0/6/0/0` | 16.784 ms | 16.992 ms | 24.306 ms | 2.495 ms | LOW 29 |
| radius7/threshold14 | `4/5/0/6/0/0` | 16.491 ms | 16.254 ms | 25.176 ms | 2.513 ms | LOW 29 |
| radius9/threshold16 | `4/5/0/6/0/0` | 16.891 ms | 17.529 ms | 23.747 ms | 2.558 ms | LOW 29 |
| radius11/threshold18 | `5/4/0/6/0/0` | 16.492 ms | 16.322 ms | 23.592 ms | 2.531 ms | recovered id22 |
| radius15/threshold20 | `5/4/0/6/0/0` | 16.536 ms | 17.037 ms | 24.941 ms | 2.546 ms | recovered id22 |

Interpretation:

- The smallest tested blackhat setting that recovered `cap010` was
  `radius11/threshold18`.
- Smaller radii `5/7/9` did not recover id `22`.
- Lowering radius from `15` to `11` helps slightly but does not change the
  production rejection. Duplicate offenders remain duplicate.

ROI area-cap sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_area_cap_sweep_20260602_work`
- fixed blackhat:
  `radius11/threshold18`

| Max ROI Area | OK/LOW/HIGH/DUP/LOW_UNIQUE/OTHER | Avg | P50 | Max | Selector Avg | ROI Area Avg | cap010 |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 50000 | `5/4/0/6/0/0` | 16.520 ms | 17.367 ms | 24.278 ms | 2.512 ms | 17745 | recovered id22 |
| 20000 | `5/4/0/6/0/0` | 16.234 ms | 16.320 ms | 22.770 ms | 2.507 ms | 11255 | recovered id22 |
| 14000 | `5/4/0/6/0/0` | 15.972 ms | 16.598 ms | 23.149 ms | 2.521 ms | 7010 | recovered id22 |
| 12000 | `5/4/0/6/0/0` | 16.153 ms | 16.221 ms | 24.497 ms | 2.574 ms | 6588 | recovered id22 |
| 11000 | `5/4/0/6/0/0` | 16.011 ms | 16.329 ms | 22.862 ms | 2.538 ms | 6588 | recovered id22 |

Interpretation:

- Area caps reduce wasted auxiliary ROI area and keep the `cap010` recovery down
  to `11000` max ROI area, where the recovered ROI is `704:376:104:104`
  (`10816 px`).
- Timing barely moves because the base diagnostic path is already expensive and
  selector/decode overhead remain. This is not enough to justify promotion.
## Weak-Rescue Run-Boundary Source Grid-High Filter - 2026-06-02

Purpose: test whether the contour-origin CSV signal for `weak_rescue_run_boundary`
can remove cross-source duplicate rows without touching the main weak-trace path.
This is diagnostic-only and does not change production behavior unless the env
var is set.

Diagnostic source change:

- Added env-gated post-decode filter:
  `EIDOS_FILTER_WEAK_RESCUE_RUN_BOUNDARY_GRID_HIGH_DIAG=1`.
- The filter maps each weak-rescue detection back to its quad source and only
  applies to source `weak_rescue_run_boundary`.
- Threshold env:
  `EIDOS_WEAK_RESCUE_RUN_BOUNDARY_GRID_MAX`, default `94.81`.

Diagnostic binary:

- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_rb_grid_high_20260602`
- SHA:
  `4bab19c59501c541d2654949a425bbc17435ac2314a52a3f8d1dc0c01571e4fa`
- Env wrapper:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_rb_grid_high_wrapper_20260602`
- No-env control wrapper:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_rb_grid_high_noenv_wrapper_20260602`

Outputs:

- Env filter:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_diag_rb_grid_high_20260602_work`
- Same binary, env off:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_diag_rb_grid_high_noenv_20260602_work`

No-env control quality:

- robot detections: `3016`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/OTHER: `50/8/4/6/0/0`
- duplicate offenders remain:
  `j1`, `j4`, `cap001`, `cap002`, `cap003`, `cap004`
- timing is not production-comparable because this is a rebuilt non-PGO
  diagnostic binary, not the accepted PGO artifact.

Env-filter quality:

- robot detections: `3016`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/OTHER: `39/21/3/5/0/0`
- timing is not production-comparable for the same non-PGO reason.

Changed still rows:

| Label | No-env | Env filter | Result |
| --- | --- | --- | --- |
| `cap003` | `14/12/12;13/DUPLICATE` | `13/12/12/DUPLICATE` | still duplicate, loses one |
| `cap004` | `18/16/16;17/DUPLICATE` | `14/14/-/OK` | fixes duplicate by dropping four |
| `cap013` | `13/13/-/OK` | `12/12/-/OK` | loses one but range still OK |
| `cap015` | `16/16/-/HIGH` | `14/14/-/OK` | fixes high by dropping two |
| `cap017` | `2/2/-/OK` | `1/1/-/LOW` | regression |
| `cap019` | `6/6/-/OK` | `4/4/-/LOW` | regression |
| `j5` | `30/30/-/OK` | `8/8/-/LOW` | severe regression |
| `n10` | `9/9/-/OK` | `7/7/-/OK` | loses two but range still OK |
| `n13` | `4/4/-/OK` | `2/2/-/LOW` | regression |
| `n14` | `4/4/-/OK` | `2/2/-/LOW` | regression |
| `n15` | `4/4/-/OK` | `2/2/-/LOW` | regression |
| `n16` | `2/2/-/OK` | `1/1/-/LOW` | regression |
| `n17` | `2/2/-/OK` | `1/1/-/LOW` | regression |
| `n4` | `9/9/-/OK` | `4/4/-/LOW` | regression |
| `n5` | `9/9/-/OK` | `8/8/-/LOW` | regression |
| `n6` | `9/9/-/OK` | `8/8/-/LOW` | regression |
| `n7` | `9/9/-/OK` | `8/8/-/LOW` | regression |
| `n9` | `9/9/-/OK` | `5/5/-/LOW` | regression |

Verdict: reject. The offline contour-origin simulation found a real
run-boundary duplicate signal, but the real full still suite shows the same
source also carries many valid detections. This does not touch the main
`cap002` weak-trace duplicate class and creates too many LOW regressions.

## Production Artifact Border-Mean Probe For `cap002` Side-Sheet Duplicates - 2026-06-02

Production artifact:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`

Command:

`testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_border140_20260602_work --rayon-threads 2 --profile cm5-universal-3000 --detector-arg --weak-rescue-split-full-roi --detector-arg --weak-rescue-split-full-roi-overlap --detector-arg 128 --detector-arg --weak-rescue-split-full-roi-min-area --detector-arg 1000000 --detector-arg --mask-row-bands --detector-arg 4 --detector-arg --detection-max-border-mean --detector-arg 140 --no-fail`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_border140_20260602_work`

Result:

- combined frames: `2110`
- robot frames: `2042`
- robot detections: `3017`
- still frames: `68`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/OTHER: `50/13/4/1/0/0`
- robot avg/p50/p95/p99/max:
  `1.342 / 1.046 / 2.103 / 8.407 / 16.516 ms`
- still avg/p50/p95/p99/max:
  `5.465 / 4.943 / 12.562 / 15.691 / 15.691 ms`
- combined avg/p50/p95/p99/max:
  `1.475 / 1.054 / 2.591 / 9.950 / 16.516 ms`

Worst quality regressions:

- `cap002`: `30` with duplicates in baseline to `2 LOW`.
- `j3`: `30 OK` to `17 LOW`.
- `cap001`: `30 DUPLICATE` to `27 LOW`.
- `j4`: `30 DUPLICATE` to `29 LOW`.
- `j1`: `32 DUPLICATE` to `31 LOW`.

Interpretation:

- The `cap002` overlay shows the duplicate IDs include real-looking detections
  on a second tag sheet at the left image edge plus the main board detections.
- Those side-sheet detections have very high `border_mean` in the source CSV,
  but a global `--detection-max-border-mean 140` is far too blunt and deletes
  many valid hard detections.

Verdict: reject. Border evidence explains part of the `cap002` scene, but
global post-decode border filtering is not production-safe.

## Spatial Duplicate Metric In Rust Manager - 2026-06-02

Purpose: stop treating every repeated ID as the same detector failure. This is
measurement/reporting only; it does not change detector behavior.

Implementation:

- `crates/benches/src/bin/detector_manager.rs` now parses final detection
  corners and computes same-ID bbox overlap.
- Same-region duplicate threshold:
  `intersection / min(area_a, area_b) >= 0.45`.
- The summary keeps old repeated-ID fields and adds:
  `same_region_duplicate_pair_count`, `same_region_duplicate_ids`,
  `repeated_distinct_id_pair_count`, and `repeated_distinct_ids`.

Production artifact:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`

Command:

`cargo run -q -p eidos-benches --bin detector_manager -- candidate-manifest --out /var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_spatial_dup_20260602`

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_spatial_dup_20260602`
- summary CSV:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_spatial_dup_20260602/manifest_summary.csv`

Result:

- detector ID: `deployable-universal-profile-v2`
- mode: `SINGLE_ARTIFACT_UNIFORM_ARGS`
- profile: `cm5-universal-3000`
- profile args:
  `--weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4`
- stills: `68`
- status using current manifest labels: `56 OK / 8 LOW / 4 HIGH`
- detections: `1097`
- repeated-ID rows: `6`
- same-region duplicate rows: `0`
- repeated-distinct-ID rows: `6`
- observed-gap rows: `39`
- count-OK repeated-ID rows: `6`
- still avg/p50/p95/max:
  `5.487 / 5.113 / 12.458 / 15.106 ms`

Repeated-ID rows:

| Label | Repeated IDs | Same-region duplicate IDs | Repeated-distinct IDs |
| --- | --- | --- | --- |
| `j1` | `1;3` | none | `1;3` |
| `j4` | `4` | none | `4` |
| `cap001` | `5` | none | `5` |
| `cap002` | `16;21;22;26;27;28` | none | `16;21;22;26;27;28` |
| `cap003` | `12;13` | none | `12;13` |
| `cap004` | `16;17` | none | `16;17` |

Benchmark-label issue found during this pass:

- Remote manifest still expects `30..30` for `c3`, `c4`, `c6`, and `c7`.
- Production output is `c3=19`, `c4=19`, `c6=18`, `c7=19`.
- User review said these are not true LOW rows; `19` seems right. These rows
  should be corrected or annotated before using them to drive detector tuning.

Verdict: accept the metric, not a detector change. The accepted baseline has no
same-region duplicate rows under this spatial definition. The repeated-ID rows
remain important report data, but the next detector-facing work should focus on
bad corners, frame-edge/partial tags, dark no-component misses, or source-local
false decodes with evidence independent of filenames, layout, or expected IDs.

## Cheap Tile/Ring Dark ROI Selector Probe - 2026-06-02

Purpose: test whether the `cap010` dark no-quad class can be proposed with a
cheaper selector than the solved-dark blackhat morphology selector. This is
diagnostic only and does not change the production detector.

Script:

- `testing/detector_registry/dark_tile_ring_selector_probe.py`

Inputs:

- local fixture images:
  `testing/aruco16h5_webcam_cases/*.pgm`
- production detection CSVs pulled from:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_spatial_dup_20260602`

Important setup note:

- The local `c*` fixtures are `640x480`, while the pulled CM5 `c*` detection
  CSVs are from the `1280x720` still manifest. Those `c*` suppression-control
  rows are invalid and were discarded.
- The dimension-matched `cap*` rows are valid for this probe.

Selector under test:

- tile mean grid, tile size `8`
- inner window `9` tiles
- ring `3` tiles
- threshold `2`
- suppress accepted detection boxes with `12 px` pad
- merge overlapping ROIs and keep top `3`
- no filenames, expected IDs, board layout, or neighbor prediction

Selector result on valid `cap*` rows:

| Label | Selected Area | cap010 Target Hit | Selected ROIs |
| --- | ---: | --- | --- |
| `cap010` | `27648 px` | yes | `732:580:96:96;1092:620:96:96;708:380:96:96` |
| `cap001` | `27648 px` | n/a | `252:92:96:96;92:396:96:96;708:28:96:96` |
| `cap002` | `27648 px` | n/a | `68:444:96:96;100:396:96:96;508:484:96:96` |
| `cap016` | `27648 px` | n/a | `172:52:96:96;612:588:96:96;324:92:96:96` |

Ranking detail:

- On `cap010`, the target-overlapping ROI ranked `36` by raw score but survived
  overlap merging into the top `3`.
- Top `1` is not enough. This selector only works if it feeds multiple small
  dark ROIs downstream.

ROI injection diagnostic:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_solved_dark_roi_20260602`
- SHA:
  `c1be38b7f70e3b885da082111ff167d06b00cb0322f442a9ef46bf763b0b24d6`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_tile_ring_roi_inject_20260602_work`
- env:
  `EIDOS_DEBUG_BLACKHAT_QUADS=1 EIDOS_DEBUG_BLACKHAT_RADIUS=11 EIDOS_DEBUG_BLACKHAT_THRESHOLD=18 EIDOS_DEBUG_BLACKHAT_ROIS=<selector-rois>`
- detector args:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`

Injection result:

| Label | Base Count | Inject Count | Base Total | Inject Total | Effect |
| --- | ---: | ---: | ---: | ---: | --- |
| `cap010` | `29` | `30` | `12.274 ms` | `13.547 ms` | recovered id `22` |
| `cap001` | `30` | `30` | `16.057 ms` | `17.866 ms` | duplicate id `5` unchanged |
| `cap002` | `30` | `30` | `13.312 ms` | `15.904 ms` | duplicate IDs unchanged |
| `cap016` | `14` | `14` | `11.490 ms` | `12.912 ms` | count unchanged |

Interpretation:

- The cheap tile/ring selector can produce a small ROI set that recovers
  `cap010` id `22` through real ROI-local blackhat, quad extraction, decode,
  and postprocess.
- It requires top `3` ROIs; top `1` selects the wrong dark region.
- The downstream auxiliary pass still adds about `1.3..2.6 ms` on these rows,
  and the selector cost is not included in the injection timing.
- Because this would run on arbitrary frames and still leaves total timing far
  above budget, it is not a production candidate.

Verdict: reject for production, keep as an optimization lead. The selector side
is becoming smaller and more plausible, but the ROI-local morphology/decode path
is still too expensive. The next useful experiment should attack that cost
directly, for example by replacing ROI-local blackhat mask materialization with
a cheaper ROI-local contour/corner source or by proving an early gate that runs
the auxiliary pass only when image-derived evidence warrants it.

## ROI-Local Blackhat Timing Breakdown - 2026-06-02

Purpose: identify where the auxiliary ROI-local blackhat path spends time after
the cheap tile/ring selector reduced candidate area to three `96x96` ROIs.
This is diagnostic only.

Timing-breakdown diagnostic:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_timing_20260602`
- SHA:
  `8d806b10bfbb92f1e8731491a00a598761ced5e00b15d170801a44404cb67dd2`
- build command:
  `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --bin video_aruco_component_prefilter --features rayon --target aarch64-unknown-linux-musl`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_tile_ring_roi_timing_20260602_work`

Diagnostic args/env:

- profile args:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`
- env:
  `EIDOS_DEBUG_BLACKHAT_QUADS=1 EIDOS_DEBUG_BLACKHAT_LOG=1 EIDOS_DEBUG_BLACKHAT_RADIUS=11 EIDOS_DEBUG_BLACKHAT_THRESHOLD=18 EIDOS_DEBUG_BLACKHAT_ROIS=<selector-rois>`

Breakdown result:

| Label | Total | Materialize | Quad Find | Decode | Quads | Aux Detections | Effect |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `cap010` | `13.316 ms` | `1.436 ms` | `0.140 ms` | `0.004 ms` | `1` | `1` | recovered id `22` |
| `cap001` | `18.156 ms` | `1.654 ms` | `0.111 ms` | `0.003 ms` | `1` | `0` | unchanged |
| `cap002` | `16.684 ms` | `1.554 ms` | `0.133 ms` | `0.000 ms` | `0` | `0` | unchanged |
| `cap016` | `12.776 ms` | `1.660 ms` | `0.142 ms` | `0.004 ms` | `1` | `0` | unchanged |

No-full-clear diagnostic:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_roi_noclear_20260602`
- SHA:
  `d95dde9d70515febbcebefe1b4c611539309de91117f6d231294263df2ede2ab`
- change:
  ROI blackhat materialization skips the full-frame mask clear. Every pixel
  inside each explicit ROI is still overwritten before ROI quad extraction.
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_tile_ring_roi_noclear_20260602_work`

No-full-clear result:

| Label | Total | Materialize | Quad Find | Decode | Quads | Aux Detections | Effect |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `cap010` | `13.243 ms` | `1.338 ms` | `0.120 ms` | `0.004 ms` | `1` | `1` | recovered id `22` |
| `cap001` | `18.032 ms` | `1.494 ms` | `0.110 ms` | `0.003 ms` | `1` | `0` | unchanged |
| `cap002` | `15.062 ms` | `1.339 ms` | `0.139 ms` | `0.000 ms` | `0` | `0` | unchanged |
| `cap016` | `12.711 ms` | `1.352 ms` | `0.134 ms` | `0.003 ms` | `1` | `0` | unchanged |

Interpretation:

- The auxiliary cost is dominated by ROI blackhat materialization, not quad
  extraction or decode.
- Removing the full-frame clear only saves about `0.1..0.2 ms`; the remaining
  `1.3..1.5 ms` is mostly the four sliding-extrema passes over the ROI crops.
- Since the selector cost is still not included here, this path is still not
  close to the production budget even after the obvious no-clear cleanup.

Verdict: reject current ROI-local blackhat path for production. The next useful
dark-class experiment must replace the ROI-local blackhat materializer itself,
reduce the number/size of morphology passes, or find a cheaper corner source
from the already selected dark ROI.

## ROI-Local Mean-Dark Mask Probe - 2026-06-02

Purpose: test whether a cheaper local-mean dark contrast mask can replace the
ROI-local blackhat materializer for the `cap010` dark no-quad class. This is
diagnostic only.

Diagnostic implementation:

- Added env-gated `EIDOS_DEBUG_LOCAL_DARK_ROI_QUADS`.
- Reads ROIs from `EIDOS_DEBUG_LOCAL_DARK_ROIS`.
- Uses the same local mean criterion as the existing full-frame
  `EIDOS_DEBUG_LOCAL_DARK_QUADS` path:
  `pixel + delta < local_mean(radius)`.
- Runs real ROI quad extraction and decode after mask materialization.

Diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_local_dark_roi_20260602`
- SHA:
  `971ed496d826ad1b34d8e316aab3e10163c69ee1c6bc38fa2c275b0bc98b950b`
- build command:
  `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --bin video_aruco_component_prefilter --features rayon --target aarch64-unknown-linux-musl`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/local_dark_roi_sweep_20260602_work`

Shared detector args:

`--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`

`cap010` sweep on cheap tile/ring ROIs
`732:580:96:96;1092:620:96:96;708:380:96:96`:

| Variant | Total | Materialize | Quad Find | Decode | Quads | Aux Detections | Effect |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `radius11/delta5` | `17.996 ms` | `4.349 ms` | `0.164 ms` | `0.010 ms` | `3` | `0` | no id22 |
| `radius15/delta5` | `16.478 ms` | `4.450 ms` | `0.131 ms` | `0.010 ms` | `3` | `0` | no id22 |
| `radius21/delta5` | `17.541 ms` | `5.106 ms` | `0.234 ms` | `0.013 ms` | `3` | `0` | no id22 |
| `radius25/delta5` | `16.583 ms` | `4.197 ms` | `0.152 ms` | `0.012 ms` | `3` | `0` | no id22 |
| `radius25/delta8` | `16.425 ms` | `4.376 ms` | `0.177 ms` | `0.011 ms` | `3` | `0` | no id22 |
| `radius31/delta5` | `17.452 ms` | `5.236 ms` | `0.168 ms` | `0.015 ms` | `3` | `0` | no id22 |

Control rows at `radius25/delta5`:

| Label | Total | Materialize | Quad Find | Decode | Quads | Aux Detections | Effect |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `cap001` | `21.680 ms` | `4.933 ms` | `0.094 ms` | `0.011 ms` | `3` | `0` | unchanged |
| `cap002` | `18.489 ms` | `4.450 ms` | `0.195 ms` | `0.009 ms` | `3` | `0` | unchanged |
| `cap016` | `17.166 ms` | `4.636 ms` | `0.127 ms` | `0.012 ms` | `3` | `0` | unchanged |

Interpretation:

- ROI-local mean-dark mask does not recover `cap010` id `22` at the tested
  radii/deltas.
- It is slower than ROI-local blackhat in the current implementation because it
  builds a full-frame integral before writing only the selected ROIs.
- Even if the integral were localized, the no-recovery result makes this path
  lower priority than changing blackhat materialization itself.

Verdict: reject. The only proven recovery signal for `cap010` remains
ROI-local blackhat; local-mean dark contrast is not a viable replacement in this
form.

## Single-ROI Edge-Weighted Dark Selector Probe - 2026-06-02

Purpose: determine whether the cheap tile/ring selector can rank the
`cap010` missing tag as top `1`, so ROI-local blackhat only runs on one small
ROI instead of three.

Diagnostic script update:

- `testing/detector_registry/dark_tile_ring_selector_probe.py` now supports
  `--rank-mode`.
- Best observed ranking mode on the valid `cap*` diagnostic subset:
  `--rank-mode contrast-edge`.
- Rank formula:
  `ring_contrast * distance_from_image_edge`.
- This uses only image-derived ROI features and does not use filenames,
  expected IDs, board layout, or neighboring-tag prediction.

Selector command:

`python3 testing/detector_registry/dark_tile_ring_selector_probe.py --det-dir /tmp/eidos_prod_dets_20260602 --labels cap010,cap001,cap002,cap016 --tile 8 --inner 9 --ring 3 --threshold 2 --max-rois 1 --rank-mode contrast-edge`

Selector output:

| Label | Top ROI | Selected Area | Notes |
| --- | --- | ---: | --- |
| `cap010` | `708:380:96:96` | `9216 px` | overlaps target id `22` region |
| `cap001` | `756:388:96:96` | `9216 px` | control |
| `cap002` | `508:484:96:96` | `9216 px` | control |
| `cap016` | `444:276:96:96` | `9216 px` | control |

ROI-local blackhat injection:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_roi_noclear_20260602`
- SHA:
  `d95dde9d70515febbcebefe1b4c611539309de91117f6d231294263df2ede2ab`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_edge_rank_top1_blackhat_20260602_work`
- env:
  `EIDOS_DEBUG_BLACKHAT_QUADS=1 EIDOS_DEBUG_BLACKHAT_LOG=1 EIDOS_DEBUG_BLACKHAT_RADIUS=11 EIDOS_DEBUG_BLACKHAT_THRESHOLD=18 EIDOS_DEBUG_BLACKHAT_ROIS=<top-roi>`

Injection result:

| Label | Total | Materialize | Quad Find | Decode | Quads | Aux Detections | Effect |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `cap010` | `12.253 ms` | `0.460 ms` | `0.045 ms` | `0.002 ms` | `1` | `1` | recovered id `22` |
| `cap001` | `19.834 ms` | `0.512 ms` | `0.076 ms` | `0.000 ms` | `0` | `0` | unchanged |
| `cap002` | `13.798 ms` | `0.438 ms` | `0.041 ms` | `0.000 ms` | `0` | `0` | unchanged |
| `cap016` | `11.879 ms` | `0.493 ms` | `0.070 ms` | `0.000 ms` | `0` | `0` | unchanged |

Interpretation:

- A single correctly ranked `96x96` ROI is enough to recover `cap010` id `22`.
- ROI-local blackhat materialization drops from about `1.3..1.5 ms` for three
  ROIs to about `0.44..0.51 ms` for one ROI.
- Quad finding and decode remain cheap.
- The selector cost itself is not yet measured inside Rust/CM5 for this
  edge-weighted rank mode, and the validation subset is only four
  dimension-matched `cap*` rows.

Verdict: surviving diagnostic lead, not production. The next step is to port or
instrument the edge-weighted tile/ring selector inside Rust, measure selector
cost on CM5, then run at least the full still suite before considering any full
video/still gate. A production candidate still needs the same binary/profile,
full workload timing, and corner review.

## Rust Tile/Ring Selector Diagnostic - 2026-06-02

Purpose: test whether the edge-weighted tile/ring selector remains useful when
implemented inside the Rust detector, with its selector cost included.

Implementation:

- Added env-gated diagnostic selector:
  `EIDOS_DEBUG_BLACKHAT_TILE_RING_ROIS=1`.
- Selector defaults:
  `tile=8`, `inner=9`, `ring=3`, `threshold=2`, `pad=12`,
  `suppress_pad=12`, `max_rois=1`, `merge_overlap=0.35`.
- Score:
  `ring_contrast * distance_from_image_edge`.
- Final detections still come from the normal blackhat ROI mask, quad finder,
  decoder, and postprocess path. This does not use filenames, expected counts,
  board layout, or neighbor prediction.

Initial port:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_tile_ring_selector_20260602`
- SHA after fixing selector timing:
  `8c88407912648b44e8bd976ae170521b44356eff11a5d947044264f1bcf0da0f`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_ring_selector_diag_20260602_work2`

Targeted result:

| Label | ROI | Selector | Materialize | Quad | Aux IDs | Effect |
| --- | --- | ---: | ---: | ---: | --- | --- |
| `cap010` | `708:380:96:96` | `4.989 ms` | `0.461 ms` | `0.050 ms` | `22` | recovered id `22` |
| `cap001` | `756:388:96:96` | `4.656 ms` | `0.481 ms` | `0.077 ms` | `` | unchanged |
| `cap002` | `508:484:96:96` | `4.579 ms` | `0.418 ms` | `0.042 ms` | `` | unchanged |
| `cap016` | `444:276:96:96` | `3.679 ms` | `0.475 ms` | `0.072 ms` | `` | unchanged |

Optimization:

- Replaced repeated tile-window scans with prefix sums.
- Fixed suppression prefix inclusion/exclusion so ranking matches the original
  selector.
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_tile_ring_selector_prefixfix_20260602`
- SHA:
  `96a83d127d855d88dd727c7402c2f30417ee169cf729ca4c6b22d19b71f993b5`
- targeted output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_ring_selector_prefixfix_20260602_work`

Optimized targeted result:

| Label | ROI | Selector | Materialize | Quad | Aux IDs | Effect |
| --- | --- | ---: | ---: | ---: | --- | --- |
| `cap010` | `708:380:96:96` | `1.896 ms` | `0.464 ms` | `0.053 ms` | `22` | recovered id `22` |
| `cap001` | `756:388:96:96` | `1.913 ms` | `0.472 ms` | `0.075 ms` | `` | unchanged |
| `cap002` | `508:484:96:96` | `1.907 ms` | `0.410 ms` | `0.044 ms` | `` | unchanged |
| `cap016` | `444:276:96:96` | `1.768 ms` | `0.482 ms` | `0.074 ms` | `` | unchanged |

Full diagnostic video + still gate:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_ring_selector_fullgate_diag_20260602_work`
- env:
  `EIDOS_DEBUG_BLACKHAT_QUADS=1 EIDOS_DEBUG_BLACKHAT_TILE_RING_ROIS=1 EIDOS_DEBUG_BLACKHAT_RADIUS=11 EIDOS_DEBUG_BLACKHAT_THRESHOLD=18`
- args:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`

Metrics:

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `6.298 ms` | `5.906 ms` | `7.248 ms` | `15.627 ms` | `26.073 ms` |
| robot | `2042` | `3016` detections | `6.189 ms` | `5.904 ms` | `6.914 ms` | `14.107 ms` | `22.811 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `9.564 ms` | `8.214 ms` | `19.105 ms` | `26.073 ms` | `26.073 ms` |

Still selector timing:

- `68` stills
- selector avg/p50/p95/max:
  `1.220 / 1.582 / 2.272 / 2.781 ms`

Worst stills:

| Label | Status | Total | Selector | Aux IDs |
| --- | --- | ---: | ---: | --- |
| `j2` | `OK` | `26.073 ms` | `2.103 ms` | `` |
| `j3` | `OK` | `22.818 ms` | `2.781 ms` | `` |
| `j4` | `DUPLICATE` | `19.985 ms` | `2.317 ms` | `` |
| `cap001` | `DUPLICATE` | `19.105 ms` | `1.983 ms` | `` |
| `cap021` | `OK` | `17.403 ms` | `1.885 ms` | `` |
| `c3` | `LOW` | `16.752 ms` | `1.659 ms` | `` |
| `c4` | `LOW` | `16.360 ms` | `1.638 ms` | `` |
| `cap014` | `HIGH` | `16.049 ms` | `1.893 ms` | `` |

Quality delta versus accepted duplicate-aware baseline:

- `cap010` is recovered: still quality improves from
  `50 OK / 8 LOW / 4 HIGH / 6 DUP` to
  `51 OK / 7 LOW / 4 HIGH / 6 DUP`.
- Robot detections drop from `3017` to `3016`.
- Timing is unacceptable: combined P50 rises from about `1.071 ms` to
  `5.906 ms`.

Verdict: reject as production. It proves the dark `cap010` root cause can be
fixed with one correctly ranked ROI, and the selector can be optimized from
about `5 ms` to about `2 ms`, but adding this path to every frame destroys the
global timing budget. The useful surviving work is the scoring signal and the
fact that a single small ROI is enough; the next attempt must source equivalent
dark-corner evidence from data already computed by the detector, or make the ROI
proposal incremental/near-free.

### Tile/Ring Sparse Sampling Follow-Up

Purpose: test whether the selector cost floor is mainly full-pixel tile mean
calculation, by adding diagnostic strided sampling:
`EIDOS_DEBUG_TILE_RING_SAMPLE_X/Y`.

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_tile_ring_sample_20260602`
- SHA:
  `0ee33c3a8a215cc6d54a0e95b52d4dda40642cc4aa7c920f0a8f1d40ac4b2480`
- targeted output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_ring_sample_sweep_20260602_work`

Targeted sample sweep:

| Sample X/Y | `cap010` ROI | `cap010` Selector | `cap010` Aux IDs | Control Notes |
| ---: | --- | ---: | --- | --- |
| `1` | `708:380:96:96` | `1.977 ms` | `22` | controls unchanged |
| `2` | `708:380:96:96` | `1.051 ms` | `22` | controls unchanged |
| `4` | `708:380:96:96` | `0.786 ms` | `22` | controls unchanged; slight control ROI shifts |
| `8` | `708:380:96:96` | `0.711 ms` | `22` | controls unchanged; slight control ROI shifts |

Full diagnostic video + still gate with `sample=8`:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_ring_sample8_fullgate_diag_20260602_work`
- env:
  `EIDOS_DEBUG_BLACKHAT_QUADS=1 EIDOS_DEBUG_BLACKHAT_TILE_RING_ROIS=1 EIDOS_DEBUG_TILE_RING_SAMPLE_X=8 EIDOS_DEBUG_TILE_RING_SAMPLE_Y=8 EIDOS_DEBUG_BLACKHAT_RADIUS=11 EIDOS_DEBUG_BLACKHAT_THRESHOLD=18`
- args:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`

Metrics:

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `5.187 ms` | `4.751 ms` | `6.788 ms` | `14.499 ms` | `21.627 ms` |
| robot | `2042` | `3016` detections | `5.069 ms` | `4.746 ms` | `6.133 ms` | `12.944 ms` | `21.382 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `8.739 ms` | `7.223 ms` | `18.429 ms` | `21.627 ms` | `21.627 ms` |

Selector still timing:

- `68` stills
- selector avg/p50/p95/max:
  `0.471 / 0.505 / 0.888 / 1.308 ms`

Worst stills:

| Label | Status | Total | Selector | Aux IDs |
| --- | --- | ---: | ---: | --- |
| `j2` | `OK` | `21.627 ms` | `0.695 ms` | `` |
| `j4` | `DUPLICATE` | `19.213 ms` | `0.806 ms` | `` |
| `c3` | `LOW` | `19.135 ms` | `0.617 ms` | `` |
| `cap001` | `DUPLICATE` | `18.429 ms` | `0.879 ms` | `2` |
| `j3` | `OK` | `18.189 ms` | `1.308 ms` | `3` |
| `cap021` | `OK` | `14.823 ms` | `0.725 ms` | `` |
| `c4` | `LOW` | `14.814 ms` | `0.567 ms` | `` |
| `c1` | `HIGH` | `14.720 ms` | `0.675 ms` | `6` |

Interpretation:

- Sparse sampling is a real selector optimization: still selector P50 drops
  from `1.582 ms` to `0.505 ms`.
- It preserves the `cap010` recovery and the full-suite quality delta
  (`51 OK / 7 LOW / 4 HIGH / 6 DUP`).
- It is still not close to production because the auxiliary blackhat path is
  still evaluated across the whole workload. Combined P50 remains `4.751 ms`
  and robot P50 remains `4.746 ms`.

Verdict: reject as production; keep as evidence. The selector can be made
sub-millisecond, but the total detector remains too slow unless the same dark
ROI evidence can be folded into an existing pass and the ROI-local blackhat work
is avoided or made much cheaper.

### Ring-Dark Materializer Replacement Probe

Purpose: test whether the ROI-local blackhat materializer can be replaced by a
single-pass center-vs-ring contrast mask. This keeps the same selected ROIs and
still feeds the real contour quad finder and decoder.

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_ring_dark_20260602`
- SHA:
  `0e05aac37fdd55db5c4d3c70c90be466141d849ffbe9485b27b49f793ae9f2a5`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/ring_dark_target_sweep_20260602_work`
- diagnostic env:
  `EIDOS_DEBUG_BLACKHAT_RING_APPROX=1`
- shared selector env:
  `EIDOS_DEBUG_BLACKHAT_TILE_RING_ROIS=1 EIDOS_DEBUG_TILE_RING_SAMPLE_X=8 EIDOS_DEBUG_TILE_RING_SAMPLE_Y=8`
- tested labels:
  `cap010`, `cap001`, `cap002`, `cap016`
- sweep:
  radius `7/11/15/19`, threshold `10/14/18/22`

Best outcome:

| Mode | Radius/Threshold | `cap010` Det Count | `cap010` Aux ID `22` | Materialize |
| --- | --- | ---: | --- | ---: |
| blackhat | `r11/t10..22` | `30` | recovered | `0.439..0.448 ms` |
| ring-dark | all tested | `29` | not recovered | mostly `0.101..0.106 ms` |

Interpretation:

- The ring-dark mask is much cheaper than blackhat for one `96x96` ROI.
- It does not preserve the needed contour/corner evidence. Several settings
  produced quads, but none decoded id `22`.
- This is not a count-only rejection: the downstream real quad/decode path did
  not recover the missing tag.

Verdict: reject. The blackhat-equivalent morphology is doing something the
simple sparse ring contrast does not reproduce. The next materializer attempt
needs to preserve connected marker border geometry, not just detect local dark
pixels.

### Scaled ROI-Blackhat Materializer Probe

Purpose: test whether the ROI-local blackhat work can be done on a smaller ROI
grid and upsampled back to the original ROI before real contour quad extraction
and decode. This preserves the blackhat-like connected-border signal better
than the ring-dark approximation while reducing the four sliding-extrema passes.

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_scaled_blackhat_20260602`
- SHA:
  `a5e98920fa4be31b58e7b406144f07f5082b208a97a0cfbfedc032d8677cfe08`
- targeted output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/scaled_blackhat_target_sweep_20260602_work`
- full diagnostic output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/scaled_blackhat_s4_fullgate_diag_20260602_work`

Targeted sweep:

- labels:
  `cap010`, `cap001`, `cap002`, `cap016`
- scales:
  `1/2/3/4`
- radius:
  `11/15/19`
- threshold:
  `10/14/18/22`
- shared selector env:
  `EIDOS_DEBUG_BLACKHAT_TILE_RING_ROIS=1 EIDOS_DEBUG_TILE_RING_SAMPLE_X=8 EIDOS_DEBUG_TILE_RING_SAMPLE_Y=8`

Targeted result:

| Scale | `cap010` Recovery | Typical Materialize | Notes |
| ---: | --- | ---: | --- |
| `1` | recovered id `22` | `0.42..0.58 ms` | baseline blackhat |
| `2` | recovered id `22` | `0.17..0.23 ms` | controls mostly quiet |
| `3` | recovered id `22` | `0.11..0.16 ms` | controls mostly quiet |
| `4` | recovered id `22` | `0.08..0.12 ms` | controls mostly quiet |

Corner spot-check for `cap010` id `22`:

| Mode | Corners |
| --- | --- |
| scale `1`, target `r19/t14` | `776:460|719:444|734:389|791:401` |
| scale `4`, target `r19/t14` | `779:459|720:447|736:388|791:400` |
| scale `4`, full gate `r19/t14` | `779:459|720:447|736:388|791:400` |

Full diagnostic video + still gate:

- env:
  `EIDOS_DEBUG_BLACKHAT_QUADS=1 EIDOS_DEBUG_BLACKHAT_TILE_RING_ROIS=1 EIDOS_DEBUG_TILE_RING_SAMPLE_X=8 EIDOS_DEBUG_TILE_RING_SAMPLE_Y=8 EIDOS_DEBUG_BLACKHAT_ROI_SCALE=4 EIDOS_DEBUG_BLACKHAT_RADIUS=19 EIDOS_DEBUG_BLACKHAT_THRESHOLD=14`
- args:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`

Metrics:

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `4.757 ms` | `4.345 ms` | `5.815 ms` | `14.015 ms` | `21.279 ms` |
| robot | `2042` | `3016` detections | `4.637 ms` | `4.343 ms` | `5.415 ms` | `12.579 ms` | `21.279 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `8.357 ms` | `6.865 ms` | `17.541 ms` | `20.579 ms` | `20.579 ms` |

Diagnostic still stage timing:

- selector avg/p50/p95/max:
  `0.483 / 0.500 / 0.913 / 1.315 ms`
- materialize avg/p50/p95/max:
  `0.091 / 0.087 / 0.116 / 0.132 ms`
- quad avg/p50/p95/max:
  `0.036 / 0.032 / 0.066 / 0.132 ms`

Worst stills:

| Label | Status | Total | Selector | Materialize | Quad | Aux IDs |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| `j2` | `OK` | `20.579 ms` | `0.706 ms` | `0.117 ms` | `0.066 ms` | `` |
| `j4` | `DUPLICATE` | `18.502 ms` | `0.813 ms` | `0.112 ms` | `0.052 ms` | `` |
| `j3` | `OK` | `17.911 ms` | `1.315 ms` | `0.104 ms` | `0.041 ms` | `3` |
| `cap001` | `DUPLICATE` | `17.541 ms` | `0.913 ms` | `0.132 ms` | `0.061 ms` | `` |
| `c3` | `LOW` | `15.608 ms` | `0.652 ms` | `0.096 ms` | `0.041 ms` | `3` |
| `c4` | `LOW` | `15.332 ms` | `0.549 ms` | `0.105 ms` | `0.043 ms` | `3` |
| `c1` | `HIGH` | `14.604 ms` | `0.704 ms` | `0.102 ms` | `0.032 ms` | `` |
| `cap021` | `OK` | `14.585 ms` | `0.749 ms` | `0.081 ms` | `0.027 ms` | `3` |

Interpretation:

- This is the strongest dark-path optimization so far:
  scale `4` preserves `cap010` id `22`, keeps nearby corners close to scale
  `1`, and cuts ROI materialization below `0.1 ms` p50.
- The total diagnostic path remains far outside production because the selector
  is still a separate frame scan and the auxiliary path is still evaluated
  broadly. Combined P50 is `4.345 ms`, not near `1 ms`.
- The robot count drops from `3017` baseline to `3016`.

Verdict: reject as production, keep as a strong diagnostic lead. The materializer
cost is no longer the main dark-path blocker. The next useful work should avoid
paying this auxiliary path on every frame by folding the ROI evidence into
existing detector data, or by replacing the selector with an already-computed
signal while preserving the scale-4 blackhat corner behavior.

#### New-IDs-Only Merge Control

Purpose: test whether the remaining full-workload cost comes from extending
duplicate auxiliary detections into the final detections and making downstream
postprocess expensive.

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_scaled_blackhat_20260602`
- SHA:
  `a5e98920fa4be31b58e7b406144f07f5082b208a97a0cfbfedc032d8677cfe08`
- targeted output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/scaled_blackhat_newids_target_20260602_work`
- full diagnostic output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/scaled_blackhat_s4_newids_fullgate_diag_20260602_work`
- added env:
  `EIDOS_DEBUG_BLACKHAT_NEW_IDS_ONLY=1`

Targeted result:

| Label | Total | Final Count | Aux IDs | Effect |
| --- | ---: | ---: | --- | --- |
| `cap010` | `13.064 ms` | `30` | `22` | recovered id `22` |
| `cap001` | `17.401 ms` | `30` | `` | unchanged |
| `cap002` | `14.209 ms` | `30` | `` | unchanged |
| `cap016` | `13.247 ms` | `14` | `` | unchanged |

Full diagnostic metrics:

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `4.783 ms` | `4.341 ms` | `6.405 ms` | `14.500 ms` | `21.400 ms` |
| robot | `2042` | `3016` detections | `4.658 ms` | `4.336 ms` | `5.633 ms` | `13.001 ms` | `21.400 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `8.517 ms` | `7.065 ms` | `17.740 ms` | `19.812 ms` | `19.812 ms` |

Diagnostic still stage timing:

- selector avg/p50/p95/max:
  `0.477 / 0.505 / 0.923 / 1.317 ms`
- materialize avg/p50/p95/max:
  `0.102 / 0.089 / 0.120 / 0.622 ms`
- quad avg/p50/p95/max:
  `0.036 / 0.028 / 0.076 / 0.166 ms`

Interpretation:

- New-IDs-only merge control preserves `cap010` recovery.
- It does not materially improve full-workload timing versus the scale-4
  diagnostic without it (`combined P50 4.341 ms` vs `4.345 ms`).
- Therefore, the remaining global cost is not primarily duplicate auxiliary
  detections entering postprocess. It is the separate auxiliary selector/path
  being paid across the workload.

Verdict: reject as production. This is valid duplicate hygiene but does not
address the budget. The next useful direction remains replacing the separate
selector with already-computed evidence or integrating the dark ROI source into
the main detector path.

#### Existing ROI Reuse: Component, Weak-ROI, and Weak-Tile Diagnostics

Purpose: test whether the `cap010` dark id `22` recovery can reuse evidence the
detector already computed, instead of paying the independent full-frame tile-ring
selector.

Artifacts:

- component/weak-ROI diagnostic:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_weakroi_scaled_blackhat_20260602`
- SHA:
  `d19ea5b37341aa4848b0a16bd1e9afe807d38f6316ec95bc70d58712d58ddac3`
- weak-tile corrected no-fallback diagnostic:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_weaktile_scaled_blackhat_nofallback_20260602`
- SHA:
  `c0b9bccb3fafd5ca560567f363f260fe2271a3db1f008397db0d6ca654328218`

New diagnostic switches:

- `EIDOS_DEBUG_BLACKHAT_COMPONENT_ROIS=1`
- `EIDOS_DEBUG_BLACKHAT_WEAK_RESCUE_ROIS=1`
- `EIDOS_DEBUG_BLACKHAT_WEAK_TILE_RING_ROIS=1`

Component ROI result:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/component_scaled_blackhat_target_20260602_work`
- `cap010` selected `0` component ROIs under tested caps and stayed `29`, id
  `22` missing.
- Conclusion: current component ROIs do not represent the dark missing tag, so
  component-ROI reuse is not the source for this failure.

Weak-rescue ROI result:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weakroi_scaled_blackhat_target_20260602_work`
- tight caps selected `0` ROIs and did not recover `cap010`.
- allowing the large existing weak ROI `384:0:896:720` recovered id `22`, but
  cost about `4.8 ms` materialize plus `2.9..3.0 ms` quad extraction on
  `cap010`.
- Conclusion: existing weak-rescue ROI evidence contains the missed tag, but
  using the large ROI directly is far outside budget.

Weak-tile selector inside weak-rescue ROIs:

- targeted output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weaktile_nofallback_cap010_20260602_work`
- full output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weaktile_scaled_blackhat_nofallback_fullgate_20260602_work`
- env:
  `EIDOS_DEBUG_BLACKHAT_WEAK_TILE_RING_ROIS=1 EIDOS_DEBUG_TILE_RING_MAX_ROIS=1 EIDOS_DEBUG_TILE_RING_SAMPLE_X=8 EIDOS_DEBUG_TILE_RING_SAMPLE_Y=8 EIDOS_DEBUG_BLACKHAT_ROI_SCALE=4 EIDOS_DEBUG_BLACKHAT_RADIUS=19 EIDOS_DEBUG_BLACKHAT_THRESHOLD=14 EIDOS_DEBUG_BLACKHAT_NEW_IDS_ONLY=1`

Targeted `cap010` result:

- final count `30`, ids `0..29`
- auxiliary ROI `708:380:96:96`
- auxiliary ids `22`
- stage timing: selector `0.804 ms`, materialize `0.089 ms`, quad `0.042 ms`,
  decode `0.005 ms`

Corrected full diagnostic metrics:

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `4.224 ms` | `3.800 ms` | `5.347 ms` | `13.889 ms` | `21.260 ms` |
| robot | `2042` | `3016` detections | `4.090 ms` | `3.795 ms` | `4.911 ms` | `12.239 ms` | `21.260 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `8.256 ms` | `7.095 ms` | `17.312 ms` | `20.885 ms` | `20.885 ms` |

Robot diagnostic parse:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weaktile_nofallback_robot_log_20260602_work`
- blackhat lines: `2042`
- ROI-positive frames: `2011`
- auxiliary detection-positive frames: `0`
- average auxiliary cost across robot frames: selector `0.868 ms`,
  materialize `0.081 ms`, quad `0.044 ms`, decode `0.003 ms`
- same artifact with no auxiliary env:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weaktile_nofallback_noenv_robot_20260602_work`
  robot avg/p50/p95/p99/max:
  `3.095 / 2.770 / 3.926 / 11.358 / 20.762 ms`

Important correction:

- Before the no-fallback fix, an enabled selector that returned no ROIs fell
  through to full-frame blackhat because `None` meant "no ROI override".
- The corrected diagnostic maps "selector enabled but selected nothing" to an
  empty ROI list, avoiding accidental full-frame blackhat.

Verdict: reject as production. Weak-rescue ROI state is useful evidence and can
recover `cap010` through a real small ROI, but the weak-tile selector fires on
almost every robot frame and produces zero robot auxiliary detections. The next
viable direction is not another fallback; it is either a much cheaper
already-computed dark/tile signal or a stricter image-derived gate that prevents
the auxiliary selector from running on ordinary video frames while still
triggering on the dark no-quad class.

#### Weak-Pixel Pre-Gate for Weak-Tile Selector

Purpose: test whether a cheap sampled weak-tile statistic can prevent the
tile-ring selector from running on normal video frames while preserving the
`cap010` dark id `22` recovery.

Artifact:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_weakpixel_gate_20260602`
- SHA:
  `da89e5abf9d56a035e60c36bfbfc51bb13b7290ecd9056ae1a9340be7230bfe4`

Added diagnostic env:

- `EIDOS_DEBUG_BLACKHAT_WEAK_TILE_MIN_SUMMARY_PIXELS=N`

Signal checks:

- selector-score diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_tile_score_log_20260602`
- SHA:
  `438909873d625e4cb340936d4ad414c89b7616c6592b57441aa1fe060533e9d0`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_selector_score_gate_20260602_work`
- `cap010` selected ROI:
  `708:380:96:96`, score `4975.25`, contrast `17.039`, inner mean `35.37`
- robot selected candidates:
  `2011/2042` frames selected a candidate, score p50 `4791.36`, p95
  `8622.76`, max `14855.8`
- score alone is not a usable gate: `941` robot frames had score `>=5000`.
- selected-candidate inner mean separates `cap010` from robot in this dataset:
  robot minimum inner mean was `44.568`, but this is known only after paying the
  tile-ring selector, so it cannot save selector cost.

Weak-summary sample sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weakpixel_gate_sample_sweep_20260602_work`

| Sample | Robot weak P50 | Robot max weak pixels | `cap010` weak pixels | `cap010` weak time |
| ---: | ---: | ---: | ---: | ---: |
| `4` | `236 us` | `25909` | `37607` | `523 us` |
| `8` | `133 us` | `6467` | `9410` | `403 us` |
| `12` | `102 us` | `2857` | `4185` | `396 us` |
| `16` | `87 us` | `1598` | `2358` | `405 us` |

Targeted `cap010`, sample `16`, threshold `2000`:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weakpixel_gate_cap010_20260602_work`
- final count `30`, ids `0..29`
- weak pixels `37607` for sample `4`; sample `16` sweep showed `2358`
- auxiliary ROI `708:380:96:96`
- auxiliary ids `22`

Full diagnostic, sample `4`, threshold `30000`:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weakpixel_gate_fullgate_20260602_work`
- robot weak pixels above threshold:
  `0`
- combined avg/p50/p95/p99/max:
  `3.574 / 3.088 / 5.323 / 13.542 / 21.995 ms`
- robot detections:
  `3016`
- robot avg/p50/p95/p99/max:
  `3.417 / 3.078 / 4.415 / 11.497 / 19.748 ms`
- stills:
  `51 OK / 7 LOW / 4 HIGH / 6 DUP`

Full diagnostic, sample `16`, threshold `2000`, no weak CSV timing:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weakpixel_gate_s16_fullgate_nocsv_20260602_work`
- combined avg/p50/p95/p99/max:
  `3.371 / 2.901 / 5.017 / 13.505 / 19.879 ms`
- robot detections:
  `3016`
- robot avg/p50/p95/p99/max:
  `3.214 / 2.894 / 4.030 / 11.217 / 19.597 ms`
- stills:
  `51 OK / 7 LOW / 4 HIGH / 6 DUP`
- still avg/p50/p95/p99/max:
  `8.079 / 6.928 / 16.691 / 19.879 / 19.879 ms`

Interpretation:

- The weak-pixel pre-gate is a real improvement over the broad weak-tile
  selector (`robot P50 2.894 ms` vs `3.795 ms` on the same diagnostic family).
- It preserves the `cap010` id `22` recovery and avoids running the selector on
  robot frames for the sampled thresholds tested.
- It is still rejected as production:
  - this is still a separate weak-summary pass;
  - same-artifact no-aux robot P50 was `2.770 ms`, so sample `16` still adds
    roughly `0.12 ms` robot P50 before PGO/fusion work;
  - full combined P50 remains `2.901 ms` on this non-PGO diagnostic artifact;
  - quality remains `51 OK / 7 LOW / 4 HIGH / 6 DUP`.

Verdict: keep as a surviving optimization lead, not a production detector. The
useful shape is to fuse a coarse weak-pixel counter into existing mask/high-pass
work, then only run the scaled ROI-blackhat path on frames whose image evidence
actually crosses the dark/no-quad threshold. Do not run the tile-ring selector
broadly.

#### Copy-Time Fused Weak-Pixel Gate

Purpose: remove the separate weak-summary pass from the previous weak-pixel
gate by counting sampled dark pixels while the raw gray frame is already being
copied into the detector `LumaFrame`.

Artifact:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_fused_weak_gate_20260602`
- SHA:
  `ea5f0d25aab7114e05b9202e6b4463b378fb0b9aaf83241faf35e5309ec64671`

New diagnostic env:

- `EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_GATE=1`
- `EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_THRESHOLD=88`
- `EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_X=16`
- `EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_Y=16`
- `EIDOS_DEBUG_BLACKHAT_WEAK_TILE_MIN_SUMMARY_PIXELS=2500`

Targeted calibration:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fused_weak_gate_threshold_cal_20260602_work`
- `cap010` recovers id `22` at thresholds `500..2500`.
- `cap010` fails at threshold `3000`, so its fused sampled weak count is in
  `[2500, 2999]`.

Robot threshold calibration:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fused_weak_gate_robot_threshold_cal_20260602_work`

| Threshold | Robot detections | Robot P50 | Robot P95 | ROI-positive frames | Aux detections |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `2000` | `3016` | `2.841 ms` | `3.905 ms` | `0` | `0` |
| `2250` | `3016` | `2.844 ms` | `3.924 ms` | `0` | `0` |
| `2500` | `3016` | `2.838 ms` | `3.942 ms` | `0` | `0` |
| `2750` | `3016` | `2.846 ms` | `4.013 ms` | `0` | `0` |

Full diagnostic, threshold `2500`, no weak-summary pass:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fused_weak_gate_fullgate_20260602_work`
- command/profile:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`
- env:
  `EIDOS_DEBUG_BLACKHAT_QUADS=1 EIDOS_DEBUG_BLACKHAT_WEAK_TILE_RING_ROIS=1 EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_GATE=1 EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_THRESHOLD=88 EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_X=16 EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_Y=16 EIDOS_DEBUG_BLACKHAT_WEAK_TILE_MIN_SUMMARY_PIXELS=2500 EIDOS_DEBUG_TILE_RING_MAX_ROIS=1 EIDOS_DEBUG_TILE_RING_SAMPLE_X=8 EIDOS_DEBUG_TILE_RING_SAMPLE_Y=8 EIDOS_DEBUG_BLACKHAT_ROI_SCALE=4 EIDOS_DEBUG_BLACKHAT_RADIUS=19 EIDOS_DEBUG_BLACKHAT_THRESHOLD=14 EIDOS_DEBUG_BLACKHAT_NEW_IDS_ONLY=1`

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `3.242 ms` | `2.803 ms` | `4.214 ms` | `12.846 ms` | `20.233 ms` |
| robot | `2042` | `3016` detections | `3.096 ms` | `2.796 ms` | `3.839 ms` | `11.438 ms` | `19.367 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `7.640 ms` | `6.314 ms` | `16.249 ms` | `20.233 ms` | `20.233 ms` |

Same-artifact robot baseline without the fused env:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fused_weak_gate_noenv_robot_20260602_work`
- robot detections:
  `3016`
- robot avg/p50/p95/p99/max:
  `3.099 / 2.788 / 3.932 / 10.980 / 19.403 ms`

Interpretation:

- The fused copy-time gate preserves `cap010` recovery while removing the
  separate weak-summary pass.
- On robot, threshold `2500` produces zero selector/auxiliary work. Compared to
  the same artifact without the fused env, robot P50 changes only from
  `2.788 ms` to `2.796 ms`.
- Full workload still rejects as production because this is a non-PGO
  diagnostic family and combined P50 is `2.803 ms`, not near the target.
- Quality is unchanged from the previous dark-path diagnostics except `cap010`
  is recovered: `51 OK / 7 LOW / 4 HIGH / 6 DUP`.

Verdict: strongest surviving implementation shape for the `cap010` dark
no-quad class. Next step is to promote this out of env-debug into the single
managed detector/profile path, build a comparable PGO/musl artifact, and run the
standard universal gate. It is still not accepted production until that happens.

#### Explicit Profile Dark-Weak Blackhat

Purpose: remove the hidden `EIDOS_DEBUG_BLACKHAT_*` dependency from the fused
weak-pixel path. The detector profile now names the branch and its parameters
directly with `--dark-weak-blackhat...` args.

Local build:

- command:
  `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_explicit_rt_20260602`
- SHA:
  `9d2c17befa740659f229a92bcef6faddd272d5da58dc3750dac966594e404b04`

Full gate, no `EIDOS_DEBUG_*` env:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_explicit_rt_fullgate_20260602_work`
- command/profile:
  `testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_explicit_rt_20260602 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_explicit_rt_fullgate_20260602_work --rayon-threads 2 --profile cm5-universal-3000 --no-fail`

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `3.248 ms` | `2.791 ms` | `4.417 ms` | `13.044 ms` | `20.118 ms` |
| robot | `2042` | `3016` detections | `3.102 ms` | `2.784 ms` | `3.966 ms` | `10.946 ms` | `19.360 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `7.619 ms` | `6.365 ms` | `16.071 ms` | `20.118 ms` | `20.118 ms` |

Slowest stills:

- `j2 OK 20.118 ms`
- `j4 DUP 17.197 ms`
- `cap001 DUP 16.983 ms`
- `j3 OK 16.071 ms`
- `c3 LOW 14.588 ms`
- `cap021 OK 13.641 ms`
- `c4 LOW 13.564 ms`
- `c9 OK 13.428 ms`
- `cap012 OK 13.386 ms`
- `cap010 OK 13.247 ms`
- `j5 OK 13.204 ms`
- `c1 HIGH 13.116 ms`

Still quality failures:

`j1, j4, c1, c2, c3, c4, c6, c7, c8, cap001, cap002, cap003, cap004, cap014, cap015, cap020, cap022`.

Interpretation:

- The explicit profile reproduces the env-gated fused result: `cap010` is
  recovered as `30/30` with unique IDs.
- This is a real cleanup of detector identity. The command/profile now fully
  describes the branch; env variables are no longer required to get the result.
- It is still not accepted production. This artifact is a normal release musl
  build, not a comparable PGO artifact, and the timing remains outside the full
  workload budget.
- The surviving next step is a PGO build of this explicit profile, followed by
  the same duplicate-aware universal gate. If PGO does not bring combined/video
  timing back near the accepted baseline, the dark branch remains a diagnostic
  quality lead rather than deployable code.

#### Explicit Dark-Weak PGO Verification

Purpose: test whether the explicit dark-weak branch can be accepted as
production after full-workload PGO.

Training:

- instrumented binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_pgo_gen_20260602`
- SHA:
  `d1920d483f2c6ca6de7d0b0ed8bd181b69251a7c0a95616e95694b992b801f03`
- profile files:
  `69` `.profraw` files from robot video plus all stills.
- merged profile:
  `/tmp/eidos_darkweak_pgo/darkweak_explicit_20260602.profdata`
- important correction:
  the first attempt to train through `testing/cm5_universal_gate.sh` produced
  zero `.profraw` files because the local `LLVM_PROFILE_FILE` did not propagate
  through SSH. The accepted training data came from a direct remote script that
  set `LLVM_PROFILE_FILE` in each CM5 detector process.

PGO-use build:

- command:
  `RUSTFLAGS='-Cprofile-use=/tmp/eidos_darkweak_pgo/darkweak_explicit_20260602.profdata' CARGO_TARGET_DIR=target/pgo-darkweak-use CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_pgo_use_20260602`
- SHA:
  `8acab86c6b2ad62e3b0fd8987765494280b34e6246287d4e9934683741c0fc0d`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_pgo_fullgate_20260602_work`

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `4.338 ms` | `3.877 ms` | `5.375 ms` | `14.789 ms` | `22.383 ms` |
| robot | `2042` | `3016` detections | `4.185 ms` | `3.874 ms` | `4.909 ms` | `13.123 ms` | `20.638 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `8.938 ms` | `7.747 ms` | `18.026 ms` | `22.383 ms` | `22.383 ms` |

A76 PGO-use sanity check:

- command:
  `RUSTFLAGS='-Ctarget-cpu=cortex-a76 -Cprofile-use=/tmp/eidos_darkweak_pgo/darkweak_explicit_20260602.profdata' CARGO_TARGET_DIR=target/pgo-darkweak-use-a76 CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_pgo_a76_20260602`
- SHA:
  `82dbad9fce0ab1344dea7f3b2cdc9a93d3a744923a787a14709155fa32097b3c`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_pgo_a76_fullgate_20260602_work`

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `4.372 ms` | `3.906 ms` | `5.405 ms` | `14.693 ms` | `22.662 ms` |
| robot | `2042` | `3016` detections | `4.218 ms` | `3.900 ms` | `4.952 ms` | `13.453 ms` | `20.955 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `8.990 ms` | `8.110 ms` | `18.110 ms` | `22.662 ms` | `22.662 ms` |

Verdict:

- Reject as a production/default profile change.
- Keep only as an explicit diagnostic/experiment arg. It recovers `cap010`, but
  it is far outside the full-workload timing budget even after full-workload PGO
  and A76 codegen.
- The `cm5-universal-3000` profile and realtime default must not enable
  `--dark-weak-blackhat`.
