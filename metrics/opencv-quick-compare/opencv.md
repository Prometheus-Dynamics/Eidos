# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.046 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 1.998 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.533 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.467 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.583 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.789 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.411 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.830 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.833 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.068 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.112 ms |
| geometry | remap | opencv_optimized_single_thread | 2.651 ms |
| geometry | warp | opencv_optimized_single_thread | 2.101 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 8.067 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.609 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.688 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.570 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.054 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.199 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.705 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.583 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.487 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.034 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.051 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.137 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.142 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.066 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.105 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.268 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.058 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.968 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.502 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.689 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.562 ms |
