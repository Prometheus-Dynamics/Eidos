# Weak Tile Sampling and ROI Feed - 2026-06-02

## Goal

Test whether the weak-tile evidence signal can move toward the production target:

- one detector path;
- p50 near `1 ms` across accepted workloads;
- at least 90% expected detections, ideally 100%;
- no corner shortcuts;
- no board, filename, or dataset assumptions.

These runs are diagnostics only.

## Sampled Weak-Tile Summary

Artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_tile_sample_diag_20260602`
- sha256: `8b356b630698975b42ac4a5f3c4306068d6249284cc5e2cf7b7b420b4be82839`
- CM5 output: `/tmp/eidos_weak_tile_sample_diag/run_20260523_044719`

Robot video:

| Mode | Detector P50 | Detector P95 | Weak Stage P50 | Weak Stage P95 |
| --- | ---: | ---: | ---: | ---: |
| `1x1`, min-count 6 | 4.77 ms | 5.95 ms | 1.95 ms | 2.30 ms |
| `2x2`, min-count 2 | 3.40 ms | 4.52 ms | 595.96 us | 735.63 us |
| `4x4`, min-count 1 | 3.06 ms | 4.24 ms | 238.70 us | 307.11 us |

Hard still evidence at `4x4`:

| Case | Detections | Weak Time | Components | Notes |
| --- | ---: | ---: | ---: | --- |
| `n17` | 0 | 141 us | 3 | preserves useful boxes |
| `n18` | 0 | 134 us | 3 | preserves useful boxes |
| `n20` | 0 | 156 us | 3 | box shifted but still near target |
| `n22` | 0 | 258 us | 1 | full-frame weak component |
| `n23` | 0 | 274 us | 1 | full-frame weak component |
| `n24` | 0 | 249 us | 1 | full-frame weak component |
| `n25` | 0 | 243 us | 1 | full-frame weak component |
| `c8` | 0 | 528 us | 14 | too much weak evidence |
| `cap017` | 0 | 345 us | 5 | preserves useful boxes |

Interpretation: `4x4` sampling keeps the useful dim-tag evidence while making
the weak evidence stage cheap enough to consider fusing into existing work. As
an added pass it is still too expensive for the production p50 target.

## Weak Tile ROI Feed

Artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_tile_roi_diag_20260602`
- sha256: `4d2d6c69d5b0b46238ce1c3b21d55b85cde0e8e3c0e7afe6fe73e18138254572`
- CM5 hard still output: `/tmp/eidos_weak_tile_roi_diag/run_20260523_045007`
- CM5 full output: `/tmp/eidos_weak_tile_roi_diag/full_20260523_045034`

Hard still recovery with `4x4` weak ROIs:

| Case | Detections | IDs | Total | Quads | Result |
| --- | ---: | --- | ---: | ---: | --- |
| `n17` | 2 | `10;11` | 2138 us | 2 | recovers |
| `n18` | 2 | `10;11` | 1669 us | 2 | recovers |
| `n20` | 1 | `10` | 1850 us | 4 | partial |
| `n22` | 0 | | 2476 us | 1 | not solved |
| `n23` | 0 | | 1673 us | 1 | not solved |
| `n24` | 0 | | 1426 us | 0 | not solved |
| `n25` | 0 | | 1414 us | 0 | not solved |
| `c8` | 3 | `8;13;18` | 8641 us | 13 | too expensive |
| `cap017` | 1 | `18` | 3222 us | 2 | partial |

Full robot/still metrics with unfiltered weak ROIs:

| Workload | Detections | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| robot video | 3036 | 29.55 ms | 38.50 ms | 47.38 ms |
| full still suite | 986 | 3803 us | 9909 us | 12959 us |

Interpretation: feeding weak boxes into the normal ROI path can recover real
decoded tags, which proves the boxes can be actionable. But broad ROI feeding is
not a viable production shape; it explodes `roi_quads` and `decode_post`.

## Filtered Weak Tile ROI Feed

Artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_tile_roi_filter_diag_20260602`
- sha256: `c0dce8462d31b264c2344452e85c340be658c7d7e43879e776e4c29058d03325`
- CM5 output: `/tmp/eidos_weak_tile_roi_filter_diag/run_20260523_045336`
- flags: `--weak-tile-summary-roi-max-area-percent 20 --weak-tile-summary-roi-max-count 4`

Robot:

| Metric | Value |
| --- | ---: |
| detector p50 | 3.34 ms |
| detector p95 | 11.52 ms |
| detector max | 19.99 ms |
| weak stage p50 | 238.20 us |
| detections | 13896 |

Hard stills:

| Case | Detections | IDs | Total | Result |
| --- | ---: | --- | ---: | --- |
| `n17` | 2 | `10;11` | 2148 us | recovers |
| `n18` | 2 | `10;11` | 2011 us | recovers |
| `n20` | 0 | | 1683 us | regression vs unfiltered ROI feed |
| `n22` | 0 | | 1349 us | not solved |
| `n23` | 0 | | 1322 us | not solved |
| `n24` | 0 | | 1320 us | not solved |
| `n25` | 0 | | 1508 us | not solved |
| `c8` | 1 | `8` | 3449 us | partial, still not guiding |
| `cap017` | 1 | `18` | 3217 us | partial |

Interpretation: the area/count filter reduces the worst runtime but creates an
invalid robot result: `13896` detections means duplicate/false-positive behavior
is completely uncontrolled. This branch is not acceptable.

## Surviving Conclusions

- Weak-tile evidence at `4x4` sampling is a useful signal: about `239 us` p50
  as a separate diagnostic pass on the robot, and it preserves boxes for
  `n17`, `n18`, `n20`, and `cap017`.
- Feeding weak boxes directly into ROI/quad/decode is not viable. It either
  explodes runtime (`29.55 ms` robot p50 unfiltered) or explodes detections
  (`13896` filtered).
- The unresolved class `n22`/`n23`/`n24`/`n25` is not solved by weak-tile boxes:
  those images collapse into full-frame weak components.

## Next Direction

Do not add weak-tile ROI feed to the production detector.

The useful path is narrower:

- fuse cheap sampled weak evidence into existing mask/high-pass work, if possible;
- use it as an evidence statistic, not as broad ROI input;
- find a separate root cause for full-frame weak images (`n22`-`n25`);
- avoid sending broad weak regions to generic ROI quad extraction;
- if weak evidence is used for recovery, it needs a bounded quad seeding method
  that cannot create duplicate explosions and still preserves corner accuracy.

## Luma Tile ROI Diagnostic

Artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_tile_roi_filter_diag_20260602`
- sha256: `c0dce8462d31b264c2344452e85c340be658c7d7e43879e776e4c29058d03325`
- CM5 output: `/tmp/eidos_luma_tile_diag/run_20260523_045612`

Three existing luma-tile ROI modes were tested with a 300-frame robot sample and
the hard stills:

| Mode | Robot 300-frame P50 | Robot 300-frame P95 | Robot 300-frame Detections | Hard-still result |
| --- | ---: | ---: | ---: | --- |
| local mean contrast | 33.80 ms | 38.61 ms | 440 | only `n22` gets 1 tag; dim cases still fail |
| contrast grid | 33.58 ms | 38.77 ms | 440 | only `n17` gets 1 tag; dim cases still fail |
| high-pass samples | 33.99 ms | 39.41 ms | 441 | hard cases still fail |

Interpretation: luma-tile ROI feeding is also not production-shaped. It creates
too much ROI/quad/decode work and does not recover the important dim stills.
This reinforces the same conclusion as weak-tile ROI feed: broad ROI injection is
the wrong shape for a sub-1ms detector.
