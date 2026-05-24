# Golden Speed V1 - 2026-05-23

Accepted quality baseline: `current_best_hamming`.

This pass keeps the accepted detector output exactly the same by full-video detection CSV comparison, then tightens ROI selection so fewer low-value low-extent regions reach contour tracing.

## Command Delta

Add these flags to the accepted golden command:

```bash
--min-extent-percent 30 \
--rescue-min-extent-percent 25 \
--rescue-min-side 40
```

Keep the rest unchanged:

```bash
RAYON_NUM_THREADS=2 ./bin/video_aruco_component_prefilter_robust \
  --raw-gray ./input/recording_7d7ca24f_1280x800_gray.raw \
  --width 1280 --height 800 \
  --total-only --total-stage-timing \
  --roi-ccl run-length \
  --mask-mode box-high-pass \
  --binary-path compact-runs \
  --run-bands-direct \
  --roi-contour-algorithm suzuki-external \
  --min-width 20 --min-height 20 --min-area 300 \
  --min-extent-percent 30 \
  --rescue-min-extent-percent 25 \
  --rescue-min-side 40 \
  --max-extent-percent 90 --max-aspect-x100 220 \
  --roi-pad 0 --roi-pad-max 0 \
  --merge-gap 8 \
  --mask-row-bands 2 \
  --mask-radius 5 \
  --decode-sample-mode mean3x3-best-hamming \
  --detection-corners-top-left
```

## CM5 Result

| Run | Detection CSV | Detections | Frames | Avg | P50 | P95 | P99 | Max | Mask | CCL/ROI Select | ROI Quads | Decode |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| accepted golden | reference | 2878 | 1726 | 1.43 ms | 1.38 ms | 1.92 ms | 2.29 ms | 5.14 ms | 710.50 us | 327.96 us | 340.38 us | 50.38 us |
| speed v1 | identical | 2878 | 1726 | 1.35 ms | 1.30 ms | 1.84 ms | 2.42 ms | 5.10 ms | n/a | n/a | n/a | n/a |
| speed v1 with stages | identical by CSV check | 2878 | 1726 | 1.34 ms | 1.30 ms | 1.72 ms | 2.04 ms | 5.35 ms | 691.13 us | 328.36 us | 271.68 us | ~50 us |

Notes:

- `current_best_hamming` and speed-v1 detections CSVs were byte-identical over the full 2042-frame video.
- The win comes from rejecting low-extent components by default while rescuing only low-extent components with at least a 40 px minor side.
- This reduces ROI contour work by about 68-75 us/frame without changing accepted output.

## Negative Results

| Test | Result |
| --- | --- |
| `mask-row-bands` 3/4/5/6/8 | Preserved detections but did not beat 2 bands consistently. |
| `merge-gap=10` | Preserved detections; only noise-level timing movement. |
| ROI split | `split15k` lost detections; `split25k` did not materially improve timing. |
| `mask-offset` 8/9+ | Faster but dropped accepted detections; rescue could not recover all cheaply. |
| bitmask representation | Preserved detections but slower: about 1.70 ms avg due mask + CCL cost. |
| mask cleanup | Not viable here: 6-12 ms and zero detections for tested cleanup modes. |
| static musl A76 build | Preserved detections but slower than current GNU binary: about 1.47 ms avg. |

## Current Hot Spots

| Stage | Current Speed-V1 Avg | Comment |
| --- | ---: | --- |
| mask prep | ~690 us | Main remaining cost; two Rayon workers are already useful. One worker is about 1.20 ms mask time. |
| CCL/ROI select | ~328 us | Mostly compact run CCL scan; filter tuning does not reduce scan cost. |
| ROI quads | ~272 us | Back near the older fast range after rescue filtering. |
| decode/post | ~50 us | Not the main target. |

## Next Speed Leads

1. Build a production GNU AArch64 binary with a real cross linker and test `-C target-cpu=cortex-a76`; the lld-only GNU attempt produced an invalid entry point, and musl was slower.
2. Attack mask prep directly: radius-5 compact-run NEON kernel, run emission, and column update are the largest remaining cycle target.
3. Reduce CCL scan cost by changing the representation or CCL algorithm, not by tuning component filters. The filters only reduce ROI work after CCL already paid the scan cost.
4. Investigate a run-native ROI quad extractor so selected ROIs do not need repeated mask materialization before Suzuki tracing.
