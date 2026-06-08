# Weak Tile Summary Detector Diagnostic - 2026-06-02

## Artifact

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_tile_diag_20260602`
- sha256: `53fd2c0ba466cb1151f4b0fc89aa5cff30835eb5a5d0887c00defbb76dcca3fa`
- code path: `crates/benches/src/bin/video_aruco_component_prefilter.rs`
- switches:
  - `--weak-tile-summary`
  - `--weak-tile-summary-csv PATH`
  - `--weak-tile-summary-threshold N` default `88`
  - `--weak-tile-summary-tile N` default `16`
  - `--weak-tile-summary-min-count N` default `6`

This is a detector-binary diagnostic, not a second detector and not an accepted
fallback path. It measures whether the weak tile evidence found by the standalone
probe survives inside the real total-only detector executable.

## CM5 Robot Metrics

Remote output: `/tmp/eidos_weak_tile_diag/run_20260523_041822`

| Mode | Frames | Detections | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| baseline same artifact | 2042 | 3016 | 3.11 ms | 2.82 ms | 3.85 ms | 11.30 ms | 19.82 ms |
| weak tile summary enabled | 2042 | 3016 | 4.71 ms | 4.42 ms | 5.60 ms | 12.87 ms | 22.94 ms |
| weak tile summary stage | 2042 | n/a | 1.60 ms | 1.58 ms | 1.98 ms | 2.07 ms | 4.05 ms |

The scalar separate scan is too expensive as-is. The useful result is the
evidence signal, not this implementation shape.

## CM5 Full Still Metrics

Remote output: `/tmp/eidos_weak_tile_diag/all_stills_20260523_041915`

| Mode | Frames | Detections | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| baseline same artifact | 68 | 938 | 2617 us | 2364 us | 4684 us | 5616 us |
| weak tile summary enabled | 68 | 938 | 4188 us | 3980 us | 7442 us | 9531 us |

Detections are unchanged because this diagnostic only emits evidence boxes and
timing. It does not feed quads or decode.

## Selected Hard Stills

| Case | Total | Detections | Weak tile time | Components | Boxes |
| --- | ---: | ---: | ---: | ---: | --- |
| `n17` | 2134 us | 0 | 549 us | 3 | `80:128:208:224;384:128:224:224;0:432:32:48` |
| `n18` | 1639 us | 0 | 538 us | 3 | `80:144:208:208;384:144:224:224;0:448:32:32` |
| `n20` | 1836 us | 0 | 521 us | 3 | `0:160:80:144;192:112:288:304;0:352:112:128` |
| `n22` | 2179 us | 0 | 1100 us | 1 | `0:0:640:480` |
| `n23` | 2310 us | 0 | 1155 us | 1 | `0:0:640:480` |
| `n24` | 2300 us | 0 | 1113 us | 1 | `0:0:640:480` |
| `n25` | 2161 us | 0 | 1099 us | 1 | `0:0:640:480` |
| `c8` | 5015 us | 0 | 2438 us | 14 | includes a huge `0:0:992:720` component |
| `cap017` | 3730 us | 0 | 1602 us | 5 | `672:144:32:16;704:160:16:32;688:96:128:272;944:96:288:288;112:496:208:224` |

## Worst Offenders With Diagnostic Enabled

By total still time:

| Case | Total | Detections | Weak tile stage |
| --- | ---: | ---: | ---: |
| `cap018` | 9531 us | 7 | 6.08 ms |
| `j4` | 7766 us | 30 | 2.88 ms |
| `cap001` | 7745 us | 10 | 2.16 ms |
| `j2` | 7450 us | 3 | 3.64 ms |
| `j5` | 7442 us | 30 | 2.68 ms |
| `c4` | 6995 us | 21 | 3.43 ms |
| `c1` | 6659 us | 20 | 2.47 ms |
| `cap004` | 6521 us | 18 | 1.59 ms |
| `cap008` | 6220 us | 21 | 2.07 ms |
| `cap016` | 6181 us | 14 | 2.30 ms |
| `j1` | 6161 us | 32 | 1.45 ms |
| `c8` | 6058 us | 0 | 2.41 ms |

## Interpretation

- The weak tile evidence is real for `n17`, `n18`, `n20`, and `cap017`: it
  proposes localized regions around missed dim tags.
- `n22`, `n23`, `n24`, and `n25` collapse to full-frame weak components. That
  explains the zero-component class differently: the image is weak everywhere,
  so a naive tile summary cannot isolate tag-sized work.
- `c8` produces too much weak evidence and one huge component. It should not
  drive tuning.
- As a separate scalar full-frame pass, this is not acceptable for the time
  budget: robot p50 increases from `2.82 ms` to `4.42 ms`, and still p50 from
  `2364 us` to `3980 us`.

## Surviving Work

The viable next step is not "run weak tile as a fallback." It is to fuse the
same low-cost counters into work already done during mask/high-pass generation,
then use that data to guide existing ROI work. The acceptance bar for that fused
version is:

- video and still metrics reported together;
- artifact path and sha in the report;
- same detector binary path, no separate probe binary;
- no filename checks or resolution special-casing;
- no board prediction;
- no min-area-rect sacrifice of corner accuracy.
