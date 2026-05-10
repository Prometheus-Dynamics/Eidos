# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.050 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 1.958 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.292 ms |
| mask | downscale | opencv_optimized_single_thread | 0.091 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.462 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.577 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.761 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.345 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.798 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.799 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.059 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.110 ms |
| geometry | remap | opencv_optimized_single_thread | 2.028 ms |
| geometry | warp | opencv_optimized_single_thread | 2.014 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.699 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.305 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.671 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.570 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.050 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.170 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.640 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.073 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.576 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.480 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.857 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.020 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.127 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.121 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.060 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.106 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.001 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.001 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.699 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.226 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.653 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.546 ms |
