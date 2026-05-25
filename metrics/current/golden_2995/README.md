# CM5 Golden 2995 Detector Profile

This is the current golden native 1280x800 AprilTag36h11 detector profile for
`video_aruco_component_prefilter`. The golden contract is the 2995-detection
full-video output, not one specific noisy timing sample.

Use the named profile instead of copying the full detector flag set by hand:

```bash
env RAYON_NUM_THREADS=2 /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter \
  --raw-gray /var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw \
  --width 1280 --height 800 \
  --profile cm5-golden-2995 \
  --total-only
```

Equivalent detector flags expanded by `--profile cm5-golden-2995`:

```text
--roi-ccl run-length
--mask-mode box-high-pass
--binary-path compact-runs
--run-bands-direct
--roi-contour-algorithm suzuki-external
--quad-proposal-mode dp-fallback-run-boundary-extrema
--max-extent-percent 90
--max-aspect-x100 220
--roi-pad 0
--roi-pad-max 0
--roi-pad-divisor 8
--mask-row-bands 2
--mask-split-y 376
--mask-radius 5
--decode-sample-mode mean3x3-best-hamming
--detection-corners-top-left
--min-width 25
--min-height 27
--min-area 360
--min-extent-percent 25
--merge-gap 0
--rayon-threads 2
--roi-quads-parallel
--roi-quad-workers 2
--roi-quads-local-mask
```

Locked golden contract on the CM5 full video:

| Width | Height | Frames | Detections | Detection Frames | Max Detections/Frame |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1280 | 800 | 2042 | 2995 | 1760 | 3 |

Current source reference timing, measured with `--total-only` on the CM5 full
video after the compact-band CCL previous-empty-row fast path. This run
preserved the golden CSV byte-for-byte:

| Detections | Detection Frames | Avg | P50 | P95 | P99 | Max |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2995 | 1760 | 1.21 ms | 1.12 ms | 1.75 ms | 3.25 ms | 7.94 ms |

Earlier same-output verification samples were 1.22/1.14 ms, 1.25/1.15 ms, and
1.23/1.14 ms avg/p50. The CSV output, not a single noisy timing sample, is the
golden identity.

Rejected same-output speed candidates from this pass:

| Candidate | Detections | P50 | Result |
| --- | ---: | ---: | --- |
| no ROI local mask | 2995 | 1.14 ms | worse P95/tail than golden profile |
| CCL row merge gap 1 | 2995 | 1.34 ms | much slower |
| 4 mask row bands on 2 threads | 2995 | 1.17 ms | slower |
| 3 mask row bands on 2 threads | 2995 | 1.13 ms | not better than current |
| CCL parallel bands, 2 bands | 2995 | 1.14 ms | tail improved, p50 not better |
| `target-cpu=cortex-a76` | 2995 | 1.16 ms | slower p50 |
| `panic=abort` | 2995 | 1.13 ms | neutral/slower p50 |
| fat LTO | 2995 | 1.14 ms | neutral/slower p50 |
| release-size profile | 2995 | 1.75 ms | much slower |
| CCL `u16` label specialization | 2995 | 1.13 ms | no p50 win; worse avg/P95 in back-to-back run |
| mask split-y 360 | 2995 | 1.13-1.14 ms | noisy avg sample improved, deep p50 did not |
| ROI no-report quad extraction | 2995 | 1.15 ms | slower than current reporting path |
| row-pair NEON radius-5 mask kernel | 2995 | 1.25 ms | much slower from register pressure/setup cost |

Rejected lower-robustness candidates:

| Candidate | Detections | P50 | Result |
| --- | ---: | ---: | --- |
| run-boundary-extrema only | 1656 | 985.20 us | reaches sub-1 ms but loses too many detections |
| run-boundary-hull-dp only | 1638 | 1.09 ms | loses too many detections |
| bitmask path | 2878 | 1.60 ms | slower and loses detections |

Evidence files:

- `metrics/current/golden_2995/contract.toml`
- `metrics/current/visual_2995/eidos_2995_report.md`
- `metrics/current/visual_2995/eidos_2995_detections.csv`
- `metrics/current/visual_2995/eidos_2995_detections_overlay.mp4`
