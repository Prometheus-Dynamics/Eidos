# OpenCV Quick Compare

- OpenCV version: 4.11.0
- Size: 1920x1080
- Iterations: 20
- Threads: 1

| Crate | Operation | Mode | Time/iter |
| --- | --- | --- | ---: |
| mask | threshold | opencv_optimized_single_thread | 0.047 ms |
| mask | threshold_adaptive_mean | opencv_optimized_single_thread | 2.040 ms |
| mask | threshold_adaptive_gaussian | opencv_optimized_single_thread | 2.444 ms |
| mask | downscale | opencv_optimized_single_thread | 0.059 ms |
| filter | blur_gaussian | opencv_optimized_single_thread | 0.484 ms |
| filter | blur_median | opencv_optimized_single_thread | 0.583 ms |
| filter | filter_bilateral | opencv_optimized_single_thread | 3.894 ms |
| filter | difference_of_gaussians | opencv_optimized_single_thread | 1.422 ms |
| filter | unsharp_mask | opencv_optimized_single_thread | 0.829 ms |
| filter | high_boost_sharpen | opencv_optimized_single_thread | 0.830 ms |
| motion | absolute_difference | opencv_optimized_single_thread | 0.071 ms |
| motion | scene_change | opencv_optimized_single_thread | 0.117 ms |
| geometry | remap | opencv_optimized_single_thread | 2.133 ms |
| geometry | warp | opencv_optimized_single_thread | 2.097 ms |
| color | rgb_to_lab | opencv_optimized_single_thread | 7.974 ms |
| color | lab_to_rgb | opencv_optimized_single_thread | 8.731 ms |
| color | bayer_demosaic_to_rgb | opencv_optimized_single_thread | 0.715 ms |
| contour | connected_component_boundaries | opencv_optimized_single_thread | 0.597 ms |
| mask | threshold | opencv_scalarish_single_thread | 0.055 ms |
| mask | threshold_adaptive_mean | opencv_scalarish_single_thread | 2.312 ms |
| mask | threshold_adaptive_gaussian | opencv_scalarish_single_thread | 2.986 ms |
| mask | downscale | opencv_scalarish_single_thread | 0.059 ms |
| filter | blur_gaussian | opencv_scalarish_single_thread | 0.595 ms |
| filter | blur_median | opencv_scalarish_single_thread | 0.494 ms |
| filter | filter_bilateral | opencv_scalarish_single_thread | 6.112 ms |
| filter | difference_of_gaussians | opencv_scalarish_single_thread | 2.155 ms |
| filter | unsharp_mask | opencv_scalarish_single_thread | 1.193 ms |
| filter | high_boost_sharpen | opencv_scalarish_single_thread | 1.149 ms |
| motion | absolute_difference | opencv_scalarish_single_thread | 0.057 ms |
| motion | scene_change | opencv_scalarish_single_thread | 0.108 ms |
| geometry | remap | opencv_scalarish_single_thread | 2.737 ms |
| geometry | warp | opencv_scalarish_single_thread | 2.086 ms |
| color | rgb_to_lab | opencv_scalarish_single_thread | 7.819 ms |
| color | lab_to_rgb | opencv_scalarish_single_thread | 8.430 ms |
| color | bayer_demosaic_to_rgb | opencv_scalarish_single_thread | 0.690 ms |
| contour | connected_component_boundaries | opencv_scalarish_single_thread | 0.558 ms |
