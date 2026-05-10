# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 50
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.039 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 1.960 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.298 ms |
| mask | downscale | opencv_optimized_single_thread | 0.062 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.459 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.565 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.720 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.336 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.791 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.793 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.057 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.111 ms |
| geometry | remap | opencv_optimized_single_thread | 2.128 ms |
| geometry | warp | opencv_optimized_single_thread | 2.114 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.815 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.283 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.651 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.540 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.037 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.164 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.664 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.065 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.572 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.494 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.881 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.008 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.112 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.151 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.052 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.106 ms |
| geometry | remap | opencv_scalarish_single_thread | 1.970 ms |
| geometry | warp | opencv_scalarish_single_thread | 1.976 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.737 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.254 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.651 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.540 ms |
