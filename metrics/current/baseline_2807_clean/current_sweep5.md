# ArUco Component Prefilter Total-Only Metrics

- source: `./input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 2042
- mode: total-only with lightweight stage timing

| Metric | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| detector_total | 1.42 ms | 1.36 ms | 1.98 ms | 2.35 ms | 5.98 ms |

| Count | Value |
| --- | ---: |
| detections | 2765 |
| detection_frames | 1674 |
| max_detections_per_frame | 3 |
| frames_over_2.5ms | 16 |
| frames_over_3.0ms | 9 |
| frames_over_3.5ms | 6 |
| frames_over_4.0ms | 5 |

| Stage | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| mask_prep | 714.16 us | 652.20 us | 1.21 ms | 1.43 ms | 4.67 ms |
| ccl_roi_select | 328.59 us | 320.61 us | 435.63 us | 492.17 us | 4.64 ms |
| roi_quads | 341.73 us | 326.50 us | 570.09 us | 751.22 us | 1.64 ms |
| decode_post | 37.10 us | 33.89 us | 66.87 us | 91.98 us | 189.39 us |
