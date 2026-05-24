# ArUco Component Prefilter Total-Only Metrics

- source: `./input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 2042
- mode: total-only with lightweight stage timing

| Metric | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| detector_total | 1.31 ms | 1.23 ms | 1.94 ms | 2.79 ms | 5.72 ms |

| Count | Value |
| --- | ---: |
| detections | 2878 |
| detection_frames | 1726 |
| max_detections_per_frame | 3 |
| frames_over_2.5ms | 27 |
| frames_over_3.0ms | 19 |
| frames_over_3.5ms | 13 |
| frames_over_4.0ms | 8 |

| Stage | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| mask_prep | 724.95 us | 662.04 us | 1.23 ms | 1.45 ms | 3.57 ms |
| ccl_roi_select | 333.63 us | 325.04 us | 447.30 us | 493.28 us | 3.82 ms |
| roi_quads | 208.63 us | 178.57 us | 381.46 us | 717.54 us | 3.98 ms |
| decode_post | 44.24 us | 42.39 us | 81.04 us | 106.50 us | 234.13 us |
