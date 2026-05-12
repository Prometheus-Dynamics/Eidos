# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 160
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.044 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.060 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.584 ms |
| mask | downscale | opencv_optimized_single_thread | 0.061 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.471 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.587 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.931 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.431 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.841 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.858 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.059 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.119 ms |
| geometry | remap | opencv_optimized_single_thread | 3.092 ms |
| geometry | warp | opencv_optimized_single_thread | 2.202 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 8.156 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.654 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.684 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.567 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.036 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.279 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.890 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.062 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.613 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.512 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.113 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.245 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.196 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.212 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.053 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.115 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.707 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.173 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 8.280 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.675 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.686 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.563 ms |
