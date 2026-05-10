# OpenCV vs Eidos Quick Comparison

- Size: 1920x1080
- Iterations: 20
- OpenCV: 4.11.0 from system `pkg-config`, single-thread, optimized enabled
- Eidos: current release support-matrix subset in `metrics/opencv-quick-compare/eidos-release`
- OpenCV 4.13.0 path is still source-only in this workspace; no built 4.13 libraries were found.

| Crate | Operation | Eidos | OpenCV | Eidos / OpenCV |
| --- | --- | ---: | ---: | ---: |
| mask | threshold | 65.07 us | 46.00 us | 1.4x slower |
| mask | threshold_adaptive_mean | 35.10 ms | 2.00 ms | 17.6x slower |
| mask | threshold_adaptive_gaussian | 7.29 ms | 2.53 ms | 2.9x slower |
| filter | blur_gaussian | 2.16 ms | 467.00 us | 4.6x slower |
| filter | blur_median | 585.22 us | 583.00 us | 1.0x slower |
| filter | filter_bilateral | 56.30 ms | 3.79 ms | 14.9x slower |
| filter | difference_of_gaussians | 6.19 ms | 1.41 ms | 4.4x slower |
| filter | unsharp_mask | 5.66 ms | 830.00 us | 6.8x slower |
| filter | high_boost_sharpen | 5.77 ms | 833.00 us | 6.9x slower |
| motion | absolute_difference | 96.67 us | 68.00 us | 1.4x slower |
| motion | scene_change | 2.78 ms | 112.00 us | 24.8x slower |
| geometry | remap | 3.27 ms | 2.65 ms | 1.2x slower |
| geometry | warp | 68.35 us | 2.10 ms | 30.7x faster |
| color | rgb_to_lab | 29.25 ms | 8.07 ms | 3.6x slower |
| color | lab_to_rgb | 19.08 ms | 8.61 ms | 2.2x slower |
| color | bayer_demosaic_to_rgb | 9.68 ms | 688.00 us | 14.1x slower |
| contour | connected_component_boundaries | 16.28 ms | 570.00 us | 28.6x slower |

## Takeaways

The recent pre-acceleration passes materially changed the comparison. `difference_of_gaussians` is now in the single-digit millisecond range, median blur is effectively even with OpenCV on the 3x3 luma fixture, adaptive Gaussian threshold is under 10 ms for native luma, and contour boundary extraction is down to about 16 ms.

The biggest remaining OpenCV gaps are now contour boundaries, scene-change scoring, adaptive mean threshold, bilateral filter, and Bayer demosaic. LAB conversion is closer than before but still not near OpenCV, and Gaussian-family sharpening is consistently around 6-7x slower.

`warp` remains a special case: the Eidos benchmark uses an identity fast path, while the OpenCV reference calls `warpAffine`, so the comparison is useful as a path check but not as proof that general warps are faster.
