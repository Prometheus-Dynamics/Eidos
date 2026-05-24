# ArUco Component Prefilter Total-Only Metrics

- source: `./input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 2042
- mode: total-only with lightweight stage timing

| Metric | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| detector_total | 1.32 ms | 1.24 ms | 1.94 ms | 2.57 ms | 5.19 ms |

| Count | Value |
| --- | ---: |
| detections | 2878 |
| detection_frames | 1726 |
| max_detections_per_frame | 3 |
| frames_over_2.5ms | 23 |
| frames_over_3.0ms | 16 |
| frames_over_3.5ms | 11 |
| frames_over_4.0ms | 5 |

| Stage | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| mask_prep | 736.25 us | 662.00 us | 1.26 ms | 1.51 ms | 4.61 ms |
| ccl_roi_select | 332.96 us | 325.33 us | 442.72 us | 499.57 us | 2.31 ms |
| roi_quads | 207.80 us | 182.50 us | 364.56 us | 707.61 us | 3.34 ms |
| decode_post | 43.76 us | 42.46 us | 79.13 us | 101.78 us | 157.78 us |

## Deep Timing

These are diagnostic timings on the same full-video path. Mask band timings are per-band worker elapsed time, so they explain thread balance but do not add up to the wall-clock mask stage.

| Detail | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| mask_band_0 | 315.19 us | 309.09 us | 358.20 us | 407.28 us | 1.62 ms |
| mask_band_1 | 329.11 us | 326.37 us | 363.78 us | 406.80 us | 1.24 ms |
| mask_band_2 | 298.97 us | 293.72 us | 344.00 us | 396.56 us | 1.46 ms |
| mask_band_3 | 267.26 us | 261.83 us | 310.02 us | 367.80 us | 1.26 ms |
| ccl_scan | 315.65 us | 308.06 us | 421.72 us | 474.22 us | 2.29 ms |
| ccl_finalize | 12.83 us | 12.37 us | 17.56 us | 36.93 us | 49.11 us |
| roi_materialize | 44.85 us | 42.15 us | 77.17 us | 100.67 us | 395.09 us |
| roi_trace | 229.89 us | 220.44 us | 389.39 us | 493.72 us | 1.82 ms |
| roi_max_single | 68.37 us | 59.35 us | 124.63 us | 206.81 us | 1.56 ms |

| Work Count | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| ccl_runs | 18726.75 | 18453 | 24271 | 26318 | 30940 |
| ccl_components | 3595.52 | 3545 | 5538 | 6407 | 8467 |
| ccl_kept_components | 7.09 | 7 | 12 | 14 | 17 |
| roi_count | 7.08 | 7 | 12 | 14 | 17 |
| roi_quads | 2.70 | 3 | 5 | 6 | 8 |
| roi_max_single_area | 4458.19 | 3328 | 11250 | 14640 | 30942 |
| roi_max_single_quads | 0.31 | 0 | 1 | 1 | 1 |

### Worst Total Frames

| Frame | Total | Mask | CCL+ROI Select | CCL Scan | CCL Finalize | ROI Quads | ROI Materialize | ROI Trace | Decode | CCL Runs | CCL Components | ROIs |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 497 | 5.19 ms | 4.61 ms | 251.31 us | 237.87 us | 9.22 us | 296.98 us | 49.00 us | 232.63 us | 32.35 us | 15717 | 1908 | 7 |
| 2034 | 5.02 ms | 4.28 ms | 424.56 us | 403.31 us | 14.93 us | 263.65 us | 41.17 us | 205.18 us | 50.56 us | 24718 | 5292 | 7 |
| 1817 | 4.51 ms | 3.61 ms | 384.69 us | 362.80 us | 15.13 us | 437.02 us | 77.43 us | 338.89 us | 73.19 us | 21660 | 5241 | 9 |
| 1618 | 4.31 ms | 631.41 us | 262.78 us | 251.78 us | 7.44 us | 3.34 ms | 40.44 us | 153.84 us | 72.39 us | 14556 | 1781 | 5 |
| 1312 | 4.06 ms | 3.58 ms | 310.46 us | 293.13 us | 13.00 us | 133.61 us | 35.19 us | 151.65 us | 36.44 us | 17135 | 3961 | 5 |
| 680 | 3.94 ms | 3.50 ms | 241.41 us | 226.91 us | 10.78 us | 165.96 us | 42.57 us | 197.46 us | 28.98 us | 13340 | 2534 | 4 |
| 1915 | 3.93 ms | 717.78 us | 420.33 us | 399.61 us | 14.87 us | 2.76 ms | 19.83 us | 89.78 us | 23.65 us | 22568 | 4801 | 3 |
| 1886 | 3.56 ms | 2.85 ms | 474.94 us | 443.93 us | 21.28 us | 186.85 us | 34.76 us | 139.07 us | 41.81 us | 25103 | 5944 | 2 |

### Worst Mask Frames

| Frame | Total | Mask | CCL+ROI Select | CCL Scan | CCL Finalize | ROI Quads | ROI Materialize | ROI Trace | Decode | CCL Runs | CCL Components | ROIs |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 497 | 5.19 ms | 4.61 ms | 251.31 us | 237.87 us | 9.22 us | 296.98 us | 49.00 us | 232.63 us | 32.35 us | 15717 | 1908 | 7 |
| 2034 | 5.02 ms | 4.28 ms | 424.56 us | 403.31 us | 14.93 us | 263.65 us | 41.17 us | 205.18 us | 50.56 us | 24718 | 5292 | 7 |
| 1817 | 4.51 ms | 3.61 ms | 384.69 us | 362.80 us | 15.13 us | 437.02 us | 77.43 us | 338.89 us | 73.19 us | 21660 | 5241 | 9 |
| 1312 | 4.06 ms | 3.58 ms | 310.46 us | 293.13 us | 13.00 us | 133.61 us | 35.19 us | 151.65 us | 36.44 us | 17135 | 3961 | 5 |
| 680 | 3.94 ms | 3.50 ms | 241.41 us | 226.91 us | 10.78 us | 165.96 us | 42.57 us | 197.46 us | 28.98 us | 13340 | 2534 | 4 |
| 830 | 3.51 ms | 2.99 ms | 352.67 us | 334.48 us | 13.41 us | 135.30 us | 39.93 us | 162.89 us | 37.30 us | 18692 | 3619 | 6 |
| 488 | 3.40 ms | 2.96 ms | 260.26 us | 247.44 us | 9.37 us | 146.17 us | 37.11 us | 187.17 us | 33.17 us | 15892 | 2462 | 6 |
| 1886 | 3.56 ms | 2.85 ms | 474.94 us | 443.93 us | 21.28 us | 186.85 us | 34.76 us | 139.07 us | 41.81 us | 25103 | 5944 | 2 |

### Worst ROI Frames

| Frame | Total | Mask | CCL+ROI Select | CCL Scan | CCL Finalize | ROI Quads | ROI Materialize | ROI Trace | Decode | CCL Runs | CCL Components | ROIs |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1618 | 4.31 ms | 631.41 us | 262.78 us | 251.78 us | 7.44 us | 3.34 ms | 40.44 us | 153.84 us | 72.39 us | 14556 | 1781 | 5 |
| 1915 | 3.93 ms | 717.78 us | 420.33 us | 399.61 us | 14.87 us | 2.76 ms | 19.83 us | 89.78 us | 23.65 us | 22568 | 4801 | 3 |
| 1041 | 3.55 ms | 655.67 us | 361.63 us | 345.83 us | 11.83 us | 2.50 ms | 57.72 us | 271.59 us | 36.06 us | 19728 | 3752 | 10 |
| 1043 | 3.55 ms | 666.41 us | 387.35 us | 369.76 us | 14.54 us | 2.46 ms | 41.95 us | 209.46 us | 33.93 us | 22523 | 4841 | 8 |
| 1291 | 3.21 ms | 712.54 us | 443.28 us | 423.57 us | 15.56 us | 2.01 ms | 64.70 us | 310.56 us | 40.85 us | 24190 | 5247 | 6 |
| 1757 | 2.99 ms | 717.67 us | 377.31 us | 348.96 us | 13.89 us | 1.87 ms | 39.63 us | 210.94 us | 26.50 us | 21170 | 3929 | 4 |
| 970 | 3.32 ms | 1.05 ms | 408.80 us | 386.52 us | 13.43 us | 1.80 ms | 174.30 us | 1.82 ms | 63.98 us | 20682 | 3856 | 12 |
| 690 | 2.78 ms | 683.87 us | 365.13 us | 346.85 us | 14.33 us | 1.70 ms | 45.26 us | 207.43 us | 32.94 us | 17774 | 4547 | 6 |
