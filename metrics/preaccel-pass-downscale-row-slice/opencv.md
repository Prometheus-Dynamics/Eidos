# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.049 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.008 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.395 ms |
| mask | downscale | opencv_optimized_single_thread | 0.093 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.477 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.582 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.852 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.378 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.818 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.820 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.070 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.113 ms |
| geometry | remap | opencv_optimized_single_thread | 2.111 ms |
| geometry | warp | opencv_optimized_single_thread | 2.039 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 8.112 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.676 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.683 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.561 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.047 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.202 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.688 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.060 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.581 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.489 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.975 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.141 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.151 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.154 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.063 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.106 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.176 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.027 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 8.150 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.397 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.669 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.572 ms |
