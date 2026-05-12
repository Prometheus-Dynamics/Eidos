# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 30
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.045 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.081 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.538 ms |
| mask | downscale | opencv_optimized_single_thread | 0.061 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.478 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.590 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 4.043 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.415 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.834 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.854 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.065 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.118 ms |
| geometry | remap | opencv_optimized_single_thread | 3.179 ms |
| geometry | warp | opencv_optimized_single_thread | 2.158 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 8.037 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.648 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.686 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.566 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.050 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.260 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.769 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.063 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.589 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.510 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.060 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.097 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.164 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.195 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.055 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.109 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.216 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.053 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 8.024 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.711 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.709 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.580 ms |
