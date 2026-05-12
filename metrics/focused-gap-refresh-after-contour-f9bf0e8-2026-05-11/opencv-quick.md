# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 30
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.045 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.000 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.349 ms |
| mask | downscale | opencv_optimized_single_thread | 0.090 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.483 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.591 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.834 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.404 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.832 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.825 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.067 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.117 ms |
| geometry | remap | opencv_optimized_single_thread | 2.546 ms |
| geometry | warp | opencv_optimized_single_thread | 2.035 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 8.160 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.546 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.696 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.559 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.049 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.218 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.903 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.070 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.605 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.503 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.981 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.111 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.138 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.148 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.057 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.106 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.016 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.088 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.836 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.662 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.683 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.590 ms |
