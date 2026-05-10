# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.051 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.095 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.451 ms |
| mask | downscale | opencv_optimized_single_thread | 0.058 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.472 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.574 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.813 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.370 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.821 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.803 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.059 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.114 ms |
| geometry | remap | opencv_optimized_single_thread | 2.226 ms |
| geometry | warp | opencv_optimized_single_thread | 2.025 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.790 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.317 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.663 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.555 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.042 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.179 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.686 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.058 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.577 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.538 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.982 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.093 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.152 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.141 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.052 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.108 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.103 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.047 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.839 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.382 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.676 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.562 ms |
