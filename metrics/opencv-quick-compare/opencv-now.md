# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.054 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.058 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.460 ms |
| mask | downscale | opencv_optimized_single_thread | 0.072 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.482 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.606 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.774 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.350 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.804 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.832 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.060 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.111 ms |
| geometry | remap | opencv_optimized_single_thread | 2.024 ms |
| geometry | warp | opencv_optimized_single_thread | 2.013 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.847 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.291 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.662 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.553 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.051 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.174 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.664 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.059 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.576 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.482 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.833 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.018 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.158 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.130 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.065 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.104 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.083 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.010 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.761 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.324 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.650 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.550 ms |
