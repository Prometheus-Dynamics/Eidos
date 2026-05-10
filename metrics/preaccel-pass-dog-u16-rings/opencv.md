# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.046 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.019 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.357 ms |
| mask | downscale | opencv_optimized_single_thread | 0.086 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.485 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.591 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.883 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.420 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.845 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.847 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.063 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.114 ms |
| geometry | remap | opencv_optimized_single_thread | 2.320 ms |
| geometry | warp | opencv_optimized_single_thread | 2.054 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.890 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.680 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.699 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.569 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.049 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.252 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 3.536 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.074 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.619 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.498 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.206 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.109 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.179 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.175 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.054 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.109 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.143 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.181 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.876 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.548 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.669 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.553 ms |
