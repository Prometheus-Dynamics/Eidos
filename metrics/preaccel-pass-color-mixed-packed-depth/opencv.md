# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.051 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 1.977 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.334 ms |
| mask | downscale | opencv_optimized_single_thread | 0.079 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.464 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.570 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.779 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.334 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.797 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.798 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.071 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.112 ms |
| geometry | remap | opencv_optimized_single_thread | 2.047 ms |
| geometry | warp | opencv_optimized_single_thread | 1.994 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.805 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.280 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.660 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.552 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.047 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.170 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.648 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.059 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.575 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.480 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.863 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.038 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.144 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.118 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.058 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.105 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.076 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.146 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.945 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.280 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.656 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.545 ms |
