# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 160
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.046 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.062 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.587 ms |
| mask | downscale | opencv_optimized_single_thread | 0.061 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.490 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.594 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 4.011 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.445 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.853 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.836 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.060 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.119 ms |
| geometry | remap | opencv_optimized_single_thread | 3.476 ms |
| geometry | warp | opencv_optimized_single_thread | 2.113 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 8.028 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.660 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.695 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.568 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.037 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.244 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.825 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.060 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.591 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.504 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.178 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.138 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.186 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.193 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.052 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.113 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.269 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.117 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 8.005 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.565 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.682 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.566 ms |
