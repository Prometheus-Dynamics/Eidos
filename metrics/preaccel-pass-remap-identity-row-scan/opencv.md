# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 50
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.046 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 1.993 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.301 ms |
| mask | downscale | opencv_optimized_single_thread | 0.072 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.462 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.568 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.740 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.340 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.794 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.793 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.064 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.112 ms |
| geometry | remap | opencv_optimized_single_thread | 2.123 ms |
| geometry | warp | opencv_optimized_single_thread | 1.983 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.816 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.314 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.653 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.542 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.037 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.195 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.653 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.065 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.577 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.484 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.900 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.029 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.122 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.119 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.050 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.107 ms |
| geometry | remap | opencv_scalarish_single_thread | 1.967 ms |
| geometry | warp | opencv_scalarish_single_thread | 1.970 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.729 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.372 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.649 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.541 ms |
