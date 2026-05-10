# Refreshed OpenCV vs Eidos Quick Compare

- Size: 1920x1080
- Iterations: 20
- OpenCV: system OpenCV 4.11.0, single thread
- Eidos metrics: `metrics/opencv-quick-compare-redo/eidos`
- OpenCV metrics: `metrics/opencv-quick-compare-redo/opencv.md`

OpenCV rows use one canonical input per operation. Eidos rows report best and worst supported format paths, so worst-case rows usually include packed or derived-luma inputs.

| Operation | OpenCV optimized | OpenCV scalarish | Eidos best | Eidos worst | Scratch | Read |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| threshold | 53 us | 52 us | 47 us | 1.55 ms | 0 B | Native is matched/slightly faster; packed threshold remains the gap. |
| threshold_adaptive_mean | 2.01 ms | 2.22 ms | 4.10 ms | 5.54 ms | 7.50-20.68 KiB | About 2.0x-2.8x OpenCV. |
| threshold_adaptive_gaussian | 2.37 ms | 2.74 ms | 4.47 ms | 6.09 ms | 7.50-20.68 KiB | About 1.9x-2.6x OpenCV. |
| downscale | 92 us | 62 us | 309 us | 309 us | 0 B | Still a clear scalar gap. |
| blur_gaussian | 475 us | 606 us | 1.69 ms | 2.89 ms | 1.88 KiB | Native is about 3.6x OpenCV. |
| blur_median | 579 us | 507 us | 572 us | 2.39 ms | 9 B-11.25 KiB | Native is competitive; packed derived luma is slower. |
| filter_bilateral | 3.90 ms | 6.10 ms | 12.55 ms | 14.22 ms | 3.00-8.66 KiB | Still about 3.2x-3.6x OpenCV. |
| difference_of_gaussians | 1.39 ms | 2.07 ms | 3.74 ms | 5.22 ms | 30.07-39.48 KiB | About 2.7x-3.7x OpenCV. |
| unsharp_mask | 820 us | 1.15 ms | 3.35 ms | 3.49 ms | 86.50 KiB | About 4.1x OpenCV. |
| high_boost_sharpen | 825 us | 1.15 ms | 3.34 ms | 3.43 ms | 86.50 KiB | Same gap family as unsharp. |
| absolute_difference | 73 us | 68 us | 80 us | 2.91 ms | 0 B | Native is close; packed same-layout paths remain the worst case. |
| scene_change | 116 us | 110 us | 314 us | 2.95 ms | 0 B | Native is about 2.7x OpenCV; packed paths dominate worst case. |
| remap | 2.32 ms | 2.39 ms | 1.43 ms | 1.79 ms | 0 B | Eidos identity nearest remap is ahead of this OpenCV quick case. |
| warp | 2.07 ms | 2.07 ms | 54 us | 203 us | 0 B | Eidos identity fast path wins; not representative of arbitrary affine warp. |
| rgb_to_lab | 7.99 ms | 8.02 ms | 28.95 ms | 30.67 ms | 0 B | About 3.6x-3.8x OpenCV. |
| lab_to_rgb | 8.56 ms | 8.57 ms | 19.27 ms | 19.94 ms | 0 B | About 2.3x OpenCV. |
| bayer_demosaic_to_rgb | 710 us | 689 us | 7.87 ms | 8.72 ms | 0 B | Still about 11x-12x OpenCV. |
| connected_component_boundaries | 564 us | 562 us | 11.78 ms | 12.19 ms | 8.16 MiB | Biggest direct gap and biggest scratch pressure. |

Additional Eidos directional edge rows without direct OpenCV rows in this harness:

| Operation | Eidos best | Eidos worst | Scratch | Read |
| --- | ---: | ---: | --- | --- |
| sobel_edges | 9.64 ms | 12.88 ms | 0 B-1.98 MiB | Packed luma scratch brings packed rows near target; native luma is still above target. |
| prewitt_edges | 9.92 ms | 13.54 ms | 0 B-1.98 MiB | Same scratch tradeoff as Sobel. |
| scharr_edges | 11.92 ms | 15.04 ms | 0 B-1.98 MiB | Still above target for all rows. |
| compute_gradient | 22.38 ms | 24.85 ms | 1.98-3.96 MiB | Luma scratch helped packed rows, but per-pixel orientation math dominates. |

Highest-priority pre-acceleration improvements:

1. `connected_component_boundaries`: reduce 8.16 MiB scratch and rework the scanline/flood-fill data structures before touching SIMD or parallelism.
2. `bayer_demosaic_to_rgb`: add more row-specialized bilinear paths and remove remaining per-pixel branch/offset costs; no allocation issue, pure scalar gap.
3. `rgb_to_lab` / `lab_to_rgb`: continue table/range compression and integer-domain fast paths; no scratch pressure, but big compute gap.
4. `filter_bilateral`: specialize the remaining radius-1 fixed-weight accumulation, especially native luma; current gap is not mainly luma materialization anymore.
5. `difference_of_gaussians`, `unsharp_mask`, `high_boost_sharpen`: share and fuse Gaussian/sharpen row passes where possible, and reduce the 30-86 KiB scratch families.
6. `compute_gradient`: add an operating mode for quantized orientation sectors when downstream only needs NMS-style bins; full-angle `atan2` should remain available and named.
7. Packed `threshold`, `absolute_difference`, and `scene_change`: add optional reusable luma scratch or same-layout packed direct paths, depending on memory budget.
