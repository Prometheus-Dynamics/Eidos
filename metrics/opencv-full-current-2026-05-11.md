# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.063 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.059 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.424 ms |
| mask | downscale | opencv_optimized_single_thread | 0.058 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.467 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.582 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.878 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.445 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.817 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.841 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.065 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.114 ms |
| geometry | remap | opencv_optimized_single_thread | 2.745 ms |
| geometry | warp | opencv_optimized_single_thread | 2.117 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.924 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.608 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.675 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.562 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.045 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.232 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.719 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.070 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.597 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.485 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.029 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.101 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.160 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.162 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.091 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.107 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.076 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.019 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.883 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.674 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.677 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.556 ms |
