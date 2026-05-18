# Component Prefilter Zero-Quad ROI Count Cost Repeats

- device: CM5
- binary: `video_aruco_component_prefilter`
- target: `aarch64-unknown-linux-gnu`
- features: `neon`
- frames: 200
- input: `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- config: strict component prefilter, run-length CCL, Suzuki external ROI contours, box-high-pass mask, ROI timing diagnostics

## Stage Summary

| Run | Total Avg | Total P95 | Total Max | Mask Avg | CCL Avg | ROI Avg | ROI P95 | ROI Max |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 2.79 ms | 3.34 ms | 3.82 ms | 1.01 ms | 1.15 ms | 622.68 us | 1.04 ms | 1.59 ms |
| 2 | 2.79 ms | 3.30 ms | 4.89 ms | 1.01 ms | 1.15 ms | 624.44 us | 1.04 ms | 2.74 ms |
| 3 | 2.79 ms | 3.26 ms | 8.02 ms | 998.78 us | 1.15 ms | 641.99 us | 1.05 ms | 5.39 ms |

## Zero-Quad ROI Count Cost

| Run | Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1-3 | 45 | 115 | 329653 | 9.61 ms | 213.00 us | 83.00 us | 519.00 us |
| 1 | 4-7 | 125 | 672 | 1751330 | 53.77 ms | 430.00 us | 80.00 us | 1.15 ms |
| 1 | 8-11 | 29 | 259 | 639834 | 19.86 ms | 684.00 us | 76.00 us | 1.36 ms |
| 1 | 12+ | 1 | 12 | 26041 | 826.00 us | 826.00 us | 68.00 us | 826.00 us |
| 2 | 1-3 | 45 | 115 | 329653 | 9.54 ms | 212.00 us | 82.00 us | 512.00 us |
| 2 | 4-7 | 125 | 672 | 1751330 | 54.51 ms | 436.00 us | 81.00 us | 2.02 ms |
| 2 | 8-11 | 29 | 259 | 639834 | 19.83 ms | 683.00 us | 76.00 us | 1.37 ms |
| 2 | 12+ | 1 | 12 | 26041 | 828.00 us | 828.00 us | 69.00 us | 828.00 us |
| 3 | 1-3 | 45 | 115 | 329653 | 9.62 ms | 213.00 us | 83.00 us | 505.00 us |
| 3 | 4-7 | 125 | 672 | 1751330 | 53.39 ms | 427.00 us | 79.00 us | 823.00 us |
| 3 | 8-11 | 29 | 259 | 639834 | 24.43 ms | 842.00 us | 94.00 us | 5.13 ms |
| 3 | 12+ | 1 | 12 | 26041 | 831.00 us | 831.00 us | 69.00 us | 831.00 us |

## Notes

- The prior single slow run was load/timer noise, not a stable regression from the report-only code.
- Stable per-zero-quad-ROI cost is about 76-83 us for the common 1-11 ROI-count buckets.
- The 8-11 bucket in run 3 shows a large isolated ROI max spike; average total and P95 stayed close to the other runs.
- This supports implementing reusable ROI contour scratch/setup instrumentation before deeper contour algorithm changes.
