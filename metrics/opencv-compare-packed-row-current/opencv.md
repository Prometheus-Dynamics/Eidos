# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 30
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.051 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.013 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.456 ms |
| mask | downscale | opencv_optimized_single_thread | 0.077 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.490 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.594 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.965 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.451 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.856 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.858 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.072 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.123 ms |
| geometry | remap | opencv_optimized_single_thread | 2.747 ms |
| geometry | warp | opencv_optimized_single_thread | 2.122 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 8.287 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.828 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.717 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.569 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.049 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.323 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 3.003 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.070 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.626 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.517 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.352 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.199 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.196 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.216 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.064 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.112 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.587 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.277 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 8.255 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.740 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.705 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.568 ms |
