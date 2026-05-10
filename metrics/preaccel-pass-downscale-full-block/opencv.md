# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 50
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.039 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 1.972 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.326 ms |
| mask | downscale | opencv_optimized_single_thread | 0.057 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.455 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.567 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.741 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.347 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.831 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.834 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.059 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.116 ms |
| geometry | remap | opencv_optimized_single_thread | 2.157 ms |
| geometry | warp | opencv_optimized_single_thread | 2.022 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.733 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.264 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.661 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.541 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.042 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.167 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.657 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.065 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.573 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.482 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.858 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.011 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.172 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.125 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.051 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.106 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.032 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.016 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.839 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.383 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.662 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.540 ms |
