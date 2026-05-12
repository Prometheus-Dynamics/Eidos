# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 160
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.037 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 1.984 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.379 ms |
| mask | downscale | opencv_optimized_single_thread | 0.059 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.466 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.588 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.883 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.403 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.822 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.857 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.059 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.117 ms |
| geometry | remap | opencv_optimized_single_thread | 2.751 ms |
| geometry | warp | opencv_optimized_single_thread | 2.044 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.830 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.427 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.663 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.551 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.037 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.198 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.705 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.062 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.573 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.481 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.899 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.070 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.152 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.151 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.049 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.108 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.029 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.058 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.873 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.431 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.679 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.560 ms |
