# ArUco Component Prefilter Total-Only Metrics

- source: `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 2042
- mode: total-only with lightweight stage timing

| Metric | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| detector_total | 1.28 ms | 1.14 ms | 1.91 ms | 4.09 ms | 5.89 ms |

| Count | Value |
| --- | ---: |
| detections | 2995 |
| detection_frames | 1760 |
| max_detections_per_frame | 3 |
| frames_over_2.5ms | 41 |
| frames_over_3.0ms | 35 |
| frames_over_3.5ms | 26 |
| frames_over_4.0ms | 22 |

| Stage | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| mask_prep | 712.74 us | 589.93 us | 1.17 ms | 2.17 ms | 5.16 ms |
| ccl_roi_select | 297.37 us | 287.52 us | 402.07 us | 485.28 us | 4.34 ms |
| roi_quads | 230.00 us | 189.00 us | 411.44 us | 1.08 ms | 4.04 ms |
| decode_post | 43.89 us | 40.72 us | 73.93 us | 113.35 us | 226.50 us |
