# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.059 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.036 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.433 ms |
| mask | downscale | opencv_optimized_single_thread | 0.091 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.475 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.579 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.950 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.393 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.847 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.834 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.060 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.115 ms |
| geometry | remap | opencv_optimized_single_thread | 2.209 ms |
| geometry | warp | opencv_optimized_single_thread | 2.056 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 8.031 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.678 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.683 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.565 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.053 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.219 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.713 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.070 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.593 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.506 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.124 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.086 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.155 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.155 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.057 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.109 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.255 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.061 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.990 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.840 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.713 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.558 ms |
