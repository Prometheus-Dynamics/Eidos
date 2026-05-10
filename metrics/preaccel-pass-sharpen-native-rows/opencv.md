# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.052 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.004 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.465 ms |
| mask | downscale | opencv_optimized_single_thread | 0.090 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.488 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.595 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.813 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.385 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.815 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.828 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.075 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.117 ms |
| geometry | remap | opencv_optimized_single_thread | 2.576 ms |
| geometry | warp | opencv_optimized_single_thread | 2.052 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.960 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.600 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.704 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.579 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.046 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.263 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.845 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.074 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.603 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.507 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.060 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.119 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.180 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.170 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.066 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.110 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.544 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.056 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.888 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.445 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.668 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.548 ms |
