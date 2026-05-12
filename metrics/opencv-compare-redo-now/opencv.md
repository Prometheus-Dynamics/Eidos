# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.045 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.002 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.437 ms |
| mask | downscale | opencv_optimized_single_thread | 0.090 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.471 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.578 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.879 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.406 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.813 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.808 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.066 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.111 ms |
| geometry | remap | opencv_optimized_single_thread | 2.739 ms |
| geometry | warp | opencv_optimized_single_thread | 2.116 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.989 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.749 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.699 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.638 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.047 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.305 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.716 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.059 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.590 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.493 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.071 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.136 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.217 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.206 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.070 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.114 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.345 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.043 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.985 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.402 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.668 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.554 ms |
