# ArUco Component Prefilter Total-Only Metrics

- source: `./input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 2042
- mode: total-only with lightweight stage timing

| Metric | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| detector_total | 1.34 ms | 1.26 ms | 2.02 ms | 2.54 ms | 7.17 ms |

| Count | Value |
| --- | ---: |
| detections | 2878 |
| detection_frames | 1726 |
| max_detections_per_frame | 3 |
| frames_over_2.5ms | 23 |
| frames_over_3.0ms | 15 |
| frames_over_3.5ms | 9 |
| frames_over_4.0ms | 4 |

| Stage | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| mask_prep | 750.16 us | 694.20 us | 1.29 ms | 1.41 ms | 3.10 ms |
| ccl_roi_select | 332.83 us | 325.80 us | 442.04 us | 489.20 us | 1.21 ms |
| roi_quads | 214.71 us | 176.06 us | 393.00 us | 897.87 us | 6.09 ms |
| decode_post | 44.20 us | 42.06 us | 80.57 us | 105.13 us | 1.40 ms |

## Deep Timing

These are diagnostic timings on the same full-video path. Mask band timings are per-band worker elapsed time, so they explain thread balance but do not add up to the wall-clock mask stage.

| Detail | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| mask_band_0 | 332.83 us | 327.54 us | 375.00 us | 409.91 us | 1.98 ms |
| mask_band_1 | 344.69 us | 342.22 us | 376.96 us | 411.91 us | 880.54 us |
| mask_band_2 | 315.29 us | 311.07 us | 355.96 us | 406.74 us | 1.05 ms |
| mask_band_3 | 284.32 us | 279.65 us | 324.98 us | 361.94 us | 876.94 us |
| mask_column_init | 5.91 us | 5.37 us | 9.00 us | 14.31 us | 24.37 us |
| mask_column_update | 1.19 ms | 1.19 ms | 1.30 ms | 1.45 ms | 2.84 ms |
| mask_threshold_rows | 24.40 us | 23.52 us | 26.80 us | 32.80 us | 503.59 us |
| ccl_scan | 314.73 us | 308.46 us | 418.76 us | 464.59 us | 1.18 ms |
| ccl_finalize | 13.09 us | 12.35 us | 17.80 us | 41.31 us | 79.52 us |
| roi_materialize | 43.88 us | 41.83 us | 72.94 us | 93.53 us | 329.26 us |
| roi_trace | 229.52 us | 219.39 us | 388.54 us | 501.22 us | 961.96 us |
| roi_max_single | 68.03 us | 58.89 us | 124.15 us | 231.59 us | 820.11 us |

| Work Count | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| ccl_runs | 18726.75 | 18453 | 24271 | 26318 | 30940 |
| ccl_components | 3595.52 | 3545 | 5538 | 6407 | 8467 |
| ccl_kept_components | 7.09 | 7 | 12 | 14 | 17 |
| roi_count | 7.08 | 7 | 12 | 14 | 17 |
| roi_quads | 2.70 | 3 | 5 | 6 | 8 |
| roi_max_single_area | 4435.67 | 3315 | 11236 | 14640 | 30942 |
| roi_max_single_quads | 0.31 | 0 | 1 | 1 | 1 |
| mask_rows_processed | 800.00 | 800 | 800 | 800 | 800 |

### Worst Total Frames

| Frame | Total | Mask | CCL+ROI Select | CCL Scan | CCL Finalize | ROI Quads | ROI Materialize | ROI Trace | Decode | CCL Runs | CCL Components | ROIs |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 68 | 7.17 ms | 689.57 us | 338.72 us | 320.24 us | 13.63 us | 6.09 ms | 47.57 us | 255.89 us | 49.89 us | 18788 | 4337 | 9 |
| 1134 | 5.07 ms | 1.34 ms | 409.26 us | 388.63 us | 15.15 us | 3.22 ms | 84.15 us | 272.09 us | 95.89 us | 23595 | 5273 | 9 |
| 608 | 4.29 ms | 711.22 us | 336.35 us | 317.20 us | 12.65 us | 3.21 ms | 66.52 us | 426.57 us | 36.09 us | 18940 | 3883 | 6 |
| 1336 | 4.05 ms | 700.39 us | 386.39 us | 366.57 us | 14.67 us | 2.91 ms | 50.61 us | 232.54 us | 49.94 us | 22940 | 4454 | 8 |
| 1821 | 3.88 ms | 3.10 ms | 380.48 us | 360.80 us | 13.33 us | 371.31 us | 48.57 us | 307.20 us | 35.63 us | 21892 | 4907 | 9 |
| 1064 | 3.84 ms | 3.02 ms | 392.11 us | 364.44 us | 15.20 us | 315.76 us | 83.89 us | 339.17 us | 105.13 us | 19687 | 4483 | 8 |
| 952 | 3.84 ms | 739.17 us | 413.65 us | 394.07 us | 15.13 us | 2.63 ms | 63.19 us | 260.83 us | 48.20 us | 21893 | 4624 | 10 |
| 1546 | 3.76 ms | 671.68 us | 324.54 us | 307.35 us | 12.59 us | 2.69 ms | 45.57 us | 272.46 us | 73.28 us | 18625 | 3931 | 8 |

### Worst Mask Frames

| Frame | Total | Mask | CCL+ROI Select | CCL Scan | CCL Finalize | ROI Quads | ROI Materialize | ROI Trace | Decode | CCL Runs | CCL Components | ROIs |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1821 | 3.88 ms | 3.10 ms | 380.48 us | 360.80 us | 13.33 us | 371.31 us | 48.57 us | 307.20 us | 35.63 us | 21892 | 4907 | 9 |
| 1064 | 3.84 ms | 3.02 ms | 392.11 us | 364.44 us | 15.20 us | 315.76 us | 83.89 us | 339.17 us | 105.13 us | 19687 | 4483 | 8 |
| 1083 | 3.05 ms | 2.36 ms | 378.56 us | 359.04 us | 12.44 us | 273.91 us | 70.78 us | 289.83 us | 37.00 us | 17659 | 3311 | 7 |
| 1953 | 2.53 ms | 1.88 ms | 399.65 us | 380.91 us | 12.35 us | 208.78 us | 53.78 us | 286.37 us | 37.04 us | 19122 | 3681 | 9 |
| 1325 | 2.64 ms | 1.85 ms | 368.11 us | 346.26 us | 14.87 us | 346.06 us | 66.58 us | 260.83 us | 73.46 us | 20473 | 4732 | 10 |
| 1542 | 2.44 ms | 1.80 ms | 372.15 us | 353.31 us | 14.69 us | 197.65 us | 49.85 us | 228.67 us | 71.52 us | 20738 | 4858 | 7 |
| 1175 | 2.19 ms | 1.59 ms | 357.19 us | 338.76 us | 13.78 us | 186.96 us | 43.56 us | 251.98 us | 48.46 us | 21209 | 3842 | 7 |
| 801 | 2.55 ms | 1.58 ms | 525.35 us | 501.67 us | 19.11 us | 369.24 us | 60.02 us | 266.06 us | 70.17 us | 25606 | 6495 | 10 |

### Worst ROI Frames

| Frame | Total | Mask | CCL+ROI Select | CCL Scan | CCL Finalize | ROI Quads | ROI Materialize | ROI Trace | Decode | CCL Runs | CCL Components | ROIs |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 68 | 7.17 ms | 689.57 us | 338.72 us | 320.24 us | 13.63 us | 6.09 ms | 47.57 us | 255.89 us | 49.89 us | 18788 | 4337 | 9 |
| 1134 | 5.07 ms | 1.34 ms | 409.26 us | 388.63 us | 15.15 us | 3.22 ms | 84.15 us | 272.09 us | 95.89 us | 23595 | 5273 | 9 |
| 608 | 4.29 ms | 711.22 us | 336.35 us | 317.20 us | 12.65 us | 3.21 ms | 66.52 us | 426.57 us | 36.09 us | 18940 | 3883 | 6 |
| 1336 | 4.05 ms | 700.39 us | 386.39 us | 366.57 us | 14.67 us | 2.91 ms | 50.61 us | 232.54 us | 49.94 us | 22940 | 4454 | 8 |
| 1546 | 3.76 ms | 671.68 us | 324.54 us | 307.35 us | 12.59 us | 2.69 ms | 45.57 us | 272.46 us | 73.28 us | 18625 | 3931 | 8 |
| 952 | 3.84 ms | 739.17 us | 413.65 us | 394.07 us | 15.13 us | 2.63 ms | 63.19 us | 260.83 us | 48.20 us | 21893 | 4624 | 10 |
| 1682 | 3.37 ms | 705.93 us | 283.33 us | 269.04 us | 9.61 us | 2.36 ms | 36.76 us | 182.31 us | 23.59 us | 17519 | 2905 | 5 |
| 1338 | 3.37 ms | 702.95 us | 393.54 us | 376.57 us | 13.61 us | 2.23 ms | 29.70 us | 150.48 us | 42.85 us | 21649 | 4252 | 5 |
