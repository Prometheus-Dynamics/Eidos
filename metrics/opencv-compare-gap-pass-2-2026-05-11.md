# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 160
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.039 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.053 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.429 ms |
| mask | downscale | opencv_optimized_single_thread | 0.063 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.480 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.586 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.932 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.438 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.832 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.834 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.060 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.119 ms |
| geometry | remap | opencv_optimized_single_thread | 3.053 ms |
| geometry | warp | opencv_optimized_single_thread | 2.165 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 8.110 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.700 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.708 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.607 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.045 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.263 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.921 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.061 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.589 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.496 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.140 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.128 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.217 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.183 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.051 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.113 ms |
| geometry | remap | opencv_scalarish_single_thread | 3.468 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.297 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 8.167 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.687 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.701 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.583 ms |
