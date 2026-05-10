# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.044 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 1.961 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.310 ms |
| mask | downscale | opencv_optimized_single_thread | 0.068 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.464 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.568 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.739 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.342 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.796 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.795 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.062 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.111 ms |
| geometry | remap | opencv_optimized_single_thread | 2.069 ms |
| geometry | warp | opencv_optimized_single_thread | 2.008 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.742 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.238 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.660 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.564 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.051 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.231 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.665 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.072 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.574 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.482 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.800 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.005 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.112 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.112 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.062 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.105 ms |
| geometry | remap | opencv_scalarish_single_thread | 1.976 ms |
| geometry | warp | opencv_scalarish_single_thread | 1.970 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.707 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.286 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.666 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.545 ms |
