# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 30
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.052 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.274 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.484 ms |
| mask | downscale | opencv_optimized_single_thread | 0.078 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.486 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.589 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.988 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.430 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.852 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.848 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.059 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.117 ms |
| geometry | remap | opencv_optimized_single_thread | 2.715 ms |
| geometry | warp | opencv_optimized_single_thread | 2.326 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 8.375 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.850 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.717 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.567 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.044 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.327 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 3.030 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.069 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.590 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.509 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.070 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.093 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.164 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.194 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.064 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.117 ms |
| geometry | remap | opencv_scalarish_single_thread | 3.210 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.198 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.930 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.573 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.669 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.550 ms |
