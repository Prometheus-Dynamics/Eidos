# ArUco Component Prefilter Total-Only Metrics

- source: `./input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 2042
- mode: total-only with lightweight stage timing

| Metric | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| detector_total | 1.44 ms | 1.37 ms | 1.99 ms | 2.48 ms | 5.44 ms |

| Count | Value |
| --- | ---: |
| detections | 2878 |
| detection_frames | 1726 |
| max_detections_per_frame | 3 |
| frames_over_2.5ms | 20 |
| frames_over_3.0ms | 15 |
| frames_over_3.5ms | 13 |
| frames_over_4.0ms | 8 |

| Stage | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| mask_prep | 710.66 us | 651.06 us | 1.19 ms | 1.32 ms | 4.58 ms |
| ccl_roi_select | 327.43 us | 322.43 us | 437.02 us | 480.50 us | 1.28 ms |
| roi_quads | 349.02 us | 327.09 us | 577.63 us | 769.50 us | 4.32 ms |
| decode_post | 50.45 us | 46.65 us | 90.94 us | 113.78 us | 321.11 us |
