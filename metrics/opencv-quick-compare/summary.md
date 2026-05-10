# OpenCV vs Eidos Quick Comparison

- Size: 1920x1080
- Iterations: 20
- OpenCV: 4.11.0 from system `pkg-config`, single-thread, optimized enabled
- Eidos: current release support-matrix subset in `metrics/opencv-quick-compare/eidos-release`
- OpenCV 4.13.0 path is still source-only in this workspace; no built 4.13 libraries were found.

| Crate | Operation | Eidos | OpenCV | Eidos / OpenCV |
| --- | --- | ---: | ---: | ---: |
| mask | threshold | 44.87 us | 46.00 us | 1.0x faster |
| mask | threshold_adaptive_mean | 6.29 ms | 2.00 ms | 3.1x slower |
| mask | threshold_adaptive_gaussian | 6.87 ms | 2.53 ms | 2.7x slower |
| filter | blur_gaussian | 2.16 ms | 467.00 us | 4.6x slower |
| filter | blur_median | 549.03 us | 583.00 us | 1.1x faster |
| filter | filter_bilateral | 16.01 ms | 3.79 ms | 4.2x slower |
| filter | difference_of_gaussians | 5.25 ms | 1.41 ms | 3.7x slower |
| filter | unsharp_mask | 5.19 ms | 830.00 us | 6.3x slower |
| filter | high_boost_sharpen | 5.21 ms | 833.00 us | 6.3x slower |
| motion | absolute_difference | 80.85 us | 68.00 us | 1.2x slower |
| motion | scene_change | 856.17 us | 112.00 us | 7.6x slower |
| geometry | remap | 3.13 ms | 2.65 ms | 1.2x slower |
| geometry | warp | 47.27 us | 2.10 ms | 44.4x faster |
| color | rgb_to_lab | 28.59 ms | 8.07 ms | 3.5x slower |
| color | lab_to_rgb | 18.31 ms | 8.61 ms | 2.1x slower |
| color | bayer_demosaic_to_rgb | 8.56 ms | 688.00 us | 12.4x slower |
| contour | connected_component_boundaries | 16.95 ms | 570.00 us | 29.7x slower |
| contour | raster_boundary_scan | 5.49 ms | 570.00 us | 9.6x slower |

## Takeaways

The recent pre-acceleration passes materially changed the comparison. Adaptive mean threshold moved from about 35 ms to about 6.2 ms on native luma and about 13.7-14.1 ms on packed RGB/RGBA formats. Scene-change sum-only is now under 1 ms on native and YUYV luma paths. The new `raster_boundary_scan` contour mode is about 5.5 ms with 253.58 KiB scratch, while the full connected-component boundary path remains about 17 ms with 9.17 MiB scratch.

The latest bilateral pass keeps the same 3x3 bilateral algorithm and fixed-weight range/spatial weighting, but caches YUYV and packed-color luma rows before the neighborhood loop. Derived-luma bilateral dropped from 56-65 ms to about 15.7-17.8 ms. The benchmark now also reports reusable bilateral scratch: about 9.00 KiB for fixed weights on native paths and 14.66 KiB when the three-row luma cache is active.

The latest Bayer pass keeps the `3x3 Bayer neighborhood-average demosaic` algorithm but removes generic interior dispatch for RGBA/BGRA rows and uses explicit 2/4/5-sample average helpers in the hot path. The focused 1080p Bayer run is now 8.54-9.29 ms across Bayer patterns and packed outputs with no scratch or temp allocation; 4-channel outputs are no longer the clear worst rows.

The biggest remaining OpenCV gaps are now connected-component contours, Bayer demosaic, LAB conversion, Gaussian-family sharpening, and bilateral. The bilateral gap is no longer primarily repeated luma derivation; the remaining gap is in the scalar per-pixel 3x3 weighted accumulation versus OpenCV's highly tuned implementation.

`raster_boundary_scan` is not Suzuki-Abe and only reports external boundary groups; it is included to track the lighter algorithmic mode, not as a direct replacement for full hierarchy contour tracing. `warp` remains a special case: the Eidos benchmark uses an identity fast path, while the OpenCV reference calls `warpAffine`, so the comparison is useful as a path check but not as proof that general warps are faster.
