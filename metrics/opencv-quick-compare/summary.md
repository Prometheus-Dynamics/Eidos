# OpenCV vs Eidos Quick Comparison

- Size: 1920x1080
- Iterations: 20
- OpenCV: 4.11.0 from system `pkg-config`, single-thread, optimized enabled
- Eidos: current release support-matrix subset in `metrics/opencv-quick-compare/eidos-release`
- OpenCV 4.13.0 path is still source-only in this workspace; no built 4.13 libraries were found.

| Crate | Operation | Eidos | OpenCV | Eidos / OpenCV |
| --- | --- | ---: | ---: | ---: |
| mask | threshold | 59.55 us | 46.00 us | 1.3x slower |
| mask | threshold_adaptive_mean | 6.24 ms | 2.00 ms | 3.1x slower |
| mask | threshold_adaptive_gaussian | 6.87 ms | 2.53 ms | 2.7x slower |
| filter | blur_gaussian | 2.33 ms | 467.00 us | 5.0x slower |
| filter | blur_median | 550.44 us | 583.00 us | 1.1x faster |
| filter | filter_bilateral | 16.61 ms | 3.79 ms | 4.4x slower |
| filter | difference_of_gaussians | 6.12 ms | 1.41 ms | 4.3x slower |
| filter | unsharp_mask | 4.99 ms | 830.00 us | 6.0x slower |
| filter | high_boost_sharpen | 5.01 ms | 833.00 us | 6.0x slower |
| motion | absolute_difference | 93.07 us | 68.00 us | 1.4x slower |
| motion | scene_change | 309.36 us | 112.00 us | 2.8x slower |
| geometry | remap | 3.18 ms | 2.65 ms | 1.2x slower |
| geometry | warp | 59.34 us | 2.10 ms | 35.4x faster |
| color | rgb_to_lab | 28.34 ms | 8.07 ms | 3.5x slower |
| color | lab_to_rgb | 19.52 ms | 8.61 ms | 2.3x slower |
| color | bayer_demosaic_to_rgb | 8.92 ms | 688.00 us | 13.0x slower |
| contour | connected_component_boundaries | 16.32 ms | 570.00 us | 28.6x slower |
| contour | raster_boundary_scan | 5.53 ms | 570.00 us | 9.7x slower |

## Takeaways

The recent pre-acceleration passes materially changed the comparison. Adaptive mean threshold moved from about 35 ms to about 6.2 ms on native luma and about 13.7-14.1 ms on packed RGB/RGBA formats. Scene-change sum-only now uses an unrolled native-luma absolute-difference sum and is about 0.31 ms on native R8/GREY/NV12 with zero scratch or temp allocation; YUYV remains about 0.93 ms and packed RGB/RGBA remains about 3.55-3.65 ms. The new `raster_boundary_scan` contour mode is about 5.5 ms with 253.58 KiB scratch, while the full connected-component boundary path remains about 16.0 ms with 9.16 MiB scratch.

The latest bilateral passes keep the same 3x3 bilateral algorithm and fixed-weight range/spatial weighting, but cache YUYV and packed-color luma rows before the neighborhood loop and collapse duplicated fixed-weight tables to the three unique 3x3 spatial classes: corner, side, and center. Derived-luma bilateral remains about 16.4-18.5 ms. Reusable bilateral scratch is now about 3.00 KiB for fixed weights on native paths and 8.66 KiB when the three-row luma cache is active, down from 9.00 KiB and 14.66 KiB respectively.

The latest Bayer pass keeps the `3x3 Bayer neighborhood-average demosaic` algorithm but removes generic interior dispatch for RGBA/BGRA rows and uses explicit 2/4/5-sample average helpers in the hot path. The focused 1080p Bayer run is now 8.54-9.29 ms across Bayer patterns and packed outputs with no scratch or temp allocation; 4-channel outputs are no longer the clear worst rows.

The latest Gaussian-family sharpening pass keeps the `separable Gaussian unsharp mask` and `separable Gaussian high-boost sharpening` algorithms unchanged for the common radius-1 clamp mode, but streams the 3x3 binomial blur directly into the blend step. Timings remain around 5 ms, while reusable scratch drops from the full blurred 1080p frame footprint to 86.50 KiB.

The latest contour pass keeps the full `flood-fill connected components, boundary pixels, background-component hole hierarchy` algorithm intact, but skips boundary marking once a background component is known to touch the frame border. The external-only connected-component mode now avoids the full u32 label plane and uses the boundary bitset as visited state, reducing 1080p reusable scratch from about 8.91 MiB to 1.25 MiB. That external-only mode is not a direct OpenCV `findContours` hierarchy comparison; it is a lower-memory operating mode for callers that only need external component boundaries.

The latest Lab pass keeps the `CIE Lab D65 encoded sRGB inverse transform` algorithm and static lookup-table policy, but hoists the encoded Lab and linear-sRGB table handles out of the per-pixel conversion wrapper for row kernels. The refreshed 1080p comparison shows `lab_to_rgb` at about 19.1 ms and `rgb_to_lab` at about 28.4 ms, still with no scratch or temp allocation.

The biggest remaining OpenCV gaps are now connected-component contours, Bayer demosaic, LAB conversion, Gaussian-family sharpening, and bilateral. The bilateral gap is no longer primarily repeated luma derivation; the remaining gap is in the scalar per-pixel 3x3 weighted accumulation versus OpenCV's highly tuned implementation.

`raster_boundary_scan` is not Suzuki-Abe and only reports external boundary groups; it is included to track the lighter algorithmic mode, not as a direct replacement for full hierarchy contour tracing. `warp` remains a special case: the Eidos benchmark uses an identity fast path, while the OpenCV reference calls `warpAffine`, so the comparison is useful as a path check but not as proof that general warps are faster.
