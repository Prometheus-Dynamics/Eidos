# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 160
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.043 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.025 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.493 ms |
| mask | downscale | opencv_optimized_single_thread | 0.062 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.479 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.579 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.986 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.433 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.861 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.845 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.056 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.117 ms |
| geometry | remap | opencv_optimized_single_thread | 2.724 ms |
| geometry | warp | opencv_optimized_single_thread | 2.112 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.958 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.501 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.672 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.556 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.036 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.260 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.741 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.060 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.581 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.486 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.031 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.087 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.163 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.151 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.050 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.109 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.527 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.113 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.964 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.554 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.670 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.560 ms |
