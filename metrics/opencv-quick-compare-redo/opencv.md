# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.053 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.009 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.365 ms |
| mask | downscale | opencv_optimized_single_thread | 0.092 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.475 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.579 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.897 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.393 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.820 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.825 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.073 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.116 ms |
| geometry | remap | opencv_optimized_single_thread | 2.323 ms |
| geometry | warp | opencv_optimized_single_thread | 2.074 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.992 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.557 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.710 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.564 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.052 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.224 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.742 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.062 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.606 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.507 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.097 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.071 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.147 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.150 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.068 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.110 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.392 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.074 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 8.019 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.566 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.689 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.562 ms |
