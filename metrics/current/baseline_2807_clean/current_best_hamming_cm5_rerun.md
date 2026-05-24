# ArUco Component Prefilter Total-Only Metrics

- source: `./input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 2042
- mode: total-only with lightweight stage timing
- command: `RAYON_NUM_THREADS=2 ./bin/video_aruco_component_prefilter_robust --raw-gray ./input/recording_7d7ca24f_1280x800_gray.raw --width 1280 --height 800 --total-only --total-stage-timing --roi-ccl run-length --mask-mode box-high-pass --binary-path compact-runs --run-bands-direct --roi-contour-algorithm suzuki-external --min-width 20 --min-height 20 --min-area 300 --min-extent-percent 25 --max-extent-percent 90 --max-aspect-x100 220 --roi-pad 0 --roi-pad-max 0 --merge-gap 8 --mask-row-bands 2 --mask-radius 5 --decode-sample-mode mean3x3-best-hamming --detection-corners-top-left`

| Metric | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| detector_total | 1.43 ms | 1.38 ms | 1.92 ms | 2.29 ms | 5.14 ms |

| Count | Value |
| --- | ---: |
| detections | 2878 |
| detection_frames | 1726 |
| max_detections_per_frame | 3 |
| frames_over_2.5ms | 10 |
| frames_over_3.0ms | 6 |
| frames_over_3.5ms | 4 |
| frames_over_4.0ms | 4 |

| Stage | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| mask_prep | 710.50 us | 652.26 us | 1.21 ms | 1.36 ms | 4.62 ms |
| ccl_roi_select | 327.96 us | 321.72 us | 437.33 us | 489.65 us | 1.98 ms |
| roi_quads | 340.38 us | 325.52 us | 572.93 us | 729.63 us | 1.24 ms |
| decode_post | 50.38 us | 46.35 us | 90.22 us | 113.65 us | 634.33 us |
