# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.051 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 1.968 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.304 ms |
| mask | downscale | opencv_optimized_single_thread | 0.068 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.462 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.566 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.739 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.392 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.793 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.796 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.070 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.111 ms |
| geometry | remap | opencv_optimized_single_thread | 2.044 ms |
| geometry | warp | opencv_optimized_single_thread | 2.020 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.716 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.364 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.685 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.569 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.051 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.167 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.658 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.061 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.578 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.481 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.841 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.069 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.184 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.143 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.072 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.110 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.012 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.012 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.777 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.332 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.657 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.543 ms |
