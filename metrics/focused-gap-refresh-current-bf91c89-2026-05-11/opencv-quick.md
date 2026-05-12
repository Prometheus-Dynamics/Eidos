# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 30
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.044 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.043 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.384 ms |
| mask | downscale | opencv_optimized_single_thread | 0.074 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.465 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.585 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.797 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.408 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.802 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.807 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.061 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.114 ms |
| geometry | remap | opencv_optimized_single_thread | 2.271 ms |
| geometry | warp | opencv_optimized_single_thread | 2.028 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.945 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.545 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.692 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.561 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.039 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.218 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.695 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.070 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.654 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.502 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.965 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.061 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.144 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.162 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.060 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.106 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.651 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.250 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.878 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.300 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.652 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.555 ms |
