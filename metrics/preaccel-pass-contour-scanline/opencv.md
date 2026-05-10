# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.052 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.007 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.486 ms |
| mask | downscale | opencv_optimized_single_thread | 0.086 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.483 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.612 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.819 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.367 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.810 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.816 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.065 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.115 ms |
| geometry | remap | opencv_optimized_single_thread | 2.553 ms |
| geometry | warp | opencv_optimized_single_thread | 2.070 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.854 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.590 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.679 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.568 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.048 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.197 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.706 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.072 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.579 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.487 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.894 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.035 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.135 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.167 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.061 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.111 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.307 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.089 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.894 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.408 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.671 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.565 ms |
