# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.041 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 1.973 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.321 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.467 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.574 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.772 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.357 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.842 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.861 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.062 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.112 ms |
| geometry | remap | opencv_optimized_single_thread | 2.362 ms |
| geometry | warp | opencv_optimized_single_thread | 2.142 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.867 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.542 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.682 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.557 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.054 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.217 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.737 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.583 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.485 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.907 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.049 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.156 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.162 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.063 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.108 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.142 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.195 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.868 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.377 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.684 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.578 ms |
