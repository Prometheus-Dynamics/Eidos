# OpenCV vs Eidos Quick Comparison

- Size: 1920x1080
- Iterations: 20
- OpenCV: 4.11.0 from system `pkg-config`, single-thread, optimized enabled
- Eidos: current release support-matrix subset in `metrics/opencv-quick-compare/eidos-release`
- OpenCV 4.13.0 path is still source-only in this workspace; no built 4.13 libraries were found.

| Crate | Operation | Eidos | OpenCV | Eidos / OpenCV |
| --- | --- | ---: | ---: | ---: |
| mask | threshold | 49.18 us | 46.00 us | 1.1x slower |
| mask | threshold_adaptive_mean | 6.35 ms | 2.00 ms | 3.2x slower |
| mask | threshold_adaptive_gaussian | 6.87 ms | 2.53 ms | 2.7x slower |
| filter | blur_gaussian | 2.16 ms | 467.00 us | 4.6x slower |
| filter | blur_median | 551.29 us | 583.00 us | 1.1x faster |
| filter | filter_bilateral | 13.50 ms | 3.79 ms | 3.6x slower |
| filter | difference_of_gaussians | 5.67 ms | 1.41 ms | 4.0x slower |
| filter | unsharp_mask | 5.48 ms | 830.00 us | 6.6x slower |
| filter | high_boost_sharpen | 5.47 ms | 833.00 us | 6.6x slower |
| motion | absolute_difference | 80.85 us | 68.00 us | 1.2x slower |
| motion | scene_change | 835.56 us | 112.00 us | 7.5x slower |
| geometry | remap | 3.23 ms | 2.65 ms | 1.2x slower |
| geometry | warp | 50.45 us | 2.10 ms | 41.6x faster |
| color | rgb_to_lab | 28.90 ms | 8.07 ms | 3.6x slower |
| color | lab_to_rgb | 18.51 ms | 8.61 ms | 2.1x slower |
| color | bayer_demosaic_to_rgb | 8.84 ms | 688.00 us | 12.8x slower |
| contour | connected_component_boundaries | 17.12 ms | 570.00 us | 30.0x slower |
| contour | raster_boundary_scan | 5.75 ms | 570.00 us | 10.1x slower |

## Takeaways

The recent pre-acceleration passes materially changed the comparison. Adaptive mean threshold moved from about 35 ms to about 6.4 ms on native luma and about 13.4 ms on packed RGB/RGBA formats. Scene-change sum-only is now under 1 ms on native and YUYV luma paths. The new `raster_boundary_scan` contour mode is about 5.8 ms with 253.58 KiB scratch, while the full connected-component boundary path remains about 17 ms with 9.17 MiB scratch.

The biggest remaining OpenCV gaps are now connected-component contours, Bayer demosaic, LAB conversion, Gaussian-family sharpening, and bilateral on derived luma formats. Native 3x3 bilateral is now about 13.5 ms with no scratch allocation, but derived YUYV/RGB/RGBA paths are still 56-65 ms because they recompute luma repeatedly inside the neighborhood loop.

`raster_boundary_scan` is not Suzuki-Abe and only reports external boundary groups; it is included to track the lighter algorithmic mode, not as a direct replacement for full hierarchy contour tracing. `warp` remains a special case: the Eidos benchmark uses an identity fast path, while the OpenCV reference calls `warpAffine`, so the comparison is useful as a path check but not as proof that general warps are faster.
