# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 120
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.037 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.012 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.456 ms |
| mask | downscale | opencv_optimized_single_thread | 0.060 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.469 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.579 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.857 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.412 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.823 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.826 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.056 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.116 ms |
| geometry | remap | opencv_optimized_single_thread | 2.429 ms |
| geometry | warp | opencv_optimized_single_thread | 2.016 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.925 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.506 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.693 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.594 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.039 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.195 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.740 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.061 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.578 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.486 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 5.947 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.072 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.146 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.159 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.049 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.109 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.448 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.058 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 8.052 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.505 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.668 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.563 ms |
