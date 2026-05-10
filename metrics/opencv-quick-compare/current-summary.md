# Current OpenCV Quick Compare

- Size: 1920x1080
- Iterations: 20
- OpenCV: 4.11.0, single thread
- Eidos metrics: `metrics/opencv-quick-compare/eidos-current`
- OpenCV metrics: `metrics/opencv-quick-compare/opencv-current.md`

OpenCV rows are one canonical input per operation. Eidos rows report best and worst supported format paths in the same operation family, so worst-case ratios often include packed or derived-luma inputs.

| Operation | OpenCV optimized | OpenCV scalarish | Eidos best | Eidos worst | Scratch range | Read |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| threshold | 0.051 ms | 0.042 ms | 0.051 ms | 1.610 ms | 0 B | Native path is matched; packed luma path is still the gap. |
| threshold_adaptive_mean | 2.095 ms | 2.179 ms | 4.020 ms | 5.760 ms | 7.50-20.68 KiB | About 1.9x-2.8x OpenCV. |
| threshold_adaptive_gaussian | 2.451 ms | 2.686 ms | 4.400 ms | 6.210 ms | 7.50-20.68 KiB | Much improved, still about 1.8x-2.5x OpenCV. |
| downscale | 0.058 ms | 0.058 ms | 0.526 ms | 0.537 ms | 0 B | Still a major gap for area downscale. |
| blur_gaussian | 0.472 ms | 0.577 ms | 1.700 ms | 2.890 ms | 1.88 KiB | Native is about 3.6x OpenCV. |
| blur_median | 0.574 ms | 0.538 ms | 0.553 ms | 2.330 ms | 9 B-11.25 KiB | Native is competitive; packed derived luma is slower. |
| filter_bilateral | 3.813 ms | 5.982 ms | 13.930 ms | 16.240 ms | 8.66 KiB | Still 3.7x-4.3x OpenCV. |
| difference_of_gaussians | 1.370 ms | 2.093 ms | 4.380 ms | 6.060 ms | 60.07-69.48 KiB | Improved, still 3.2x-4.4x OpenCV. |
| unsharp_mask | 0.821 ms | 1.152 ms | 3.200 ms | 3.440 ms | 86.50 KiB | About 3.9x-4.2x OpenCV. |
| high_boost_sharpen | 0.803 ms | 1.141 ms | 3.220 ms | 3.400 ms | 86.50 KiB | Similar gap to unsharp. |
| absolute_difference / difference | 0.059 ms | 0.052 ms | 0.159 ms | 4.880 ms | 0 B | Native is close-ish; packed derived paths dominate worst case. |
| scene_change | 0.114 ms | 0.108 ms | 0.322 ms | 3.800 ms | 0 B | Native is about 2.8x OpenCV; packed derived paths need work. |
| remap | 2.226 ms | 2.103 ms | 1.410 ms | 2.150 ms | 0 B | Identity remap path is now ahead of OpenCV quick case. |
| warp | 2.025 ms | 2.047 ms | 0.069 ms | 0.236 ms | 0 B | Eidos identity fast path wins; not representative of arbitrary affine warp. |
| rgb_to_lab | 7.790 ms | 7.839 ms | 28.500 ms | 29.920 ms | 0 B | Large remaining color gap, about 3.7x. |
| lab_to_rgb | 8.317 ms | 8.382 ms | 19.300 ms | 19.840 ms | 0 B | About 2.3x OpenCV. |
| bayer_demosaic_to_rgb | 0.663 ms | 0.676 ms | 8.100 ms | 8.910 ms | 0 B | Still the biggest color gap, about 12x. |
| connected_component_boundaries | 0.555 ms | 0.562 ms | 16.680 ms | 17.060 ms | 9.16 MiB | Biggest overall gap; memory pressure is also high. |

Highest-priority remaining pre-acceleration targets:

1. `connected_component_boundaries`: both time and `9.16 MiB` scratch are out of family with the rest.
2. `bayer_demosaic_to_rgb`: zero allocation, but still ~12x OpenCV.
3. `rgb_to_lab` / `lab_to_rgb`: pure compute gap with no scratch pressure.
4. `filter_bilateral`, `difference_of_gaussians`, `unsharp_mask`, `high_boost_sharpen`: shared filter-row structure and packed luma costs remain likely opportunities.
5. Packed/derived-luma motion and threshold paths: native paths are strong; format-specific fast paths matter for video workloads.
