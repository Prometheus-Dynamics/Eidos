# ArUco Component Prefilter Total-Only Metrics

- source: `./input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 2042
- mode: total-only; no stage timing, no per-stage stats, no frame attribution
- command: `RAYON_NUM_THREADS=2 ./bin/video_aruco_component_prefilter_robust --raw-gray ./input/recording_7d7ca24f_1280x800_gray.raw --width 1280 --height 800 --total-only --roi-ccl run-length --mask-mode box-high-pass --binary-path compact-runs --run-bands-direct --roi-contour-algorithm suzuki-external --min-width 20 --min-height 20 --min-area 300 --min-extent-percent 25 --max-extent-percent 90 --max-aspect-x100 220 --roi-pad 0 --roi-pad-max 0 --merge-gap 8 --mask-row-bands 2 --mask-radius 5 --decode-sample-mode mean3x3-best-hamming --detection-corners-top-left`

| Metric | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| detector_total | 1.44 ms | 1.38 ms | 1.96 ms | 2.57 ms | 5.62 ms |

| Count | Value |
| --- | ---: |
| detections | 2878 |
| detection_frames | 1726 |
| max_detections_per_frame | 3 |
| frames_over_2.5ms | 23 |
| frames_over_3.0ms | 16 |
| frames_over_3.5ms | 9 |
| frames_over_4.0ms | 6 |
