# OpenCV vs Eidos Quick Comparison

- Size: 1920x1080
- Iterations: 20
- OpenCV: 4.11.0 from system `pkg-config`, single-thread, optimized enabled
- Eidos: current release support-matrix subset in `metrics/opencv-quick-compare/eidos-release`
- OpenCV 4.13.0 path is still source-only in this workspace; no built 4.13 libraries were found.

| Crate | Operation | Eidos | OpenCV | Eidos / OpenCV |
| --- | --- | ---: | ---: | ---: |
| mask | threshold | 59.55 us | 46.00 us | 1.3x slower |
| mask | threshold_adaptive_mean | 3.91 ms | 2.00 ms | 2.0x slower |
| mask | threshold_adaptive_gaussian | 6.87 ms | 2.53 ms | 2.7x slower |
| filter | blur_gaussian | 2.37 ms | 467.00 us | 5.1x slower |
| filter | blur_median | 550.09 us | 583.00 us | 1.1x faster |
| filter | filter_bilateral | 16.57 ms | 3.79 ms | 4.4x slower |
| filter | difference_of_gaussians | 6.04 ms | 1.41 ms | 4.3x slower |
| filter | unsharp_mask | 5.01 ms | 830.00 us | 6.0x slower |
| filter | high_boost_sharpen | 4.98 ms | 833.00 us | 6.0x slower |
| motion | absolute_difference | 83.83 us | 68.00 us | 1.2x slower |
| motion | scene_change | 310.55 us | 112.00 us | 2.8x slower |
| geometry | remap | 3.14 ms | 2.65 ms | 1.2x slower |
| geometry | warp | 56.85 us | 2.10 ms | 37.0x faster |
| color | rgb_to_lab | 29.07 ms | 8.07 ms | 3.6x slower |
| color | lab_to_rgb | 18.90 ms | 8.61 ms | 2.2x slower |
| color | bayer_demosaic_to_rgb | 8.78 ms | 688.00 us | 12.8x slower |
| contour | connected_component_boundaries | 15.55 ms | 570.00 us | 27.3x slower |
| contour | raster_boundary_scan | 5.61 ms | 570.00 us | 9.8x slower |

## Takeaways

The recent pre-acceleration passes materially changed the comparison. Adaptive mean threshold moved from about 35 ms to about 6.2 ms on native luma and about 13.7-14.1 ms on packed RGB/RGBA formats. Scene-change sum-only now uses an unrolled native-luma absolute-difference sum and is about 0.31 ms on native R8/GREY/NV12 with zero scratch or temp allocation; YUYV remains about 0.91 ms and packed RGB/RGBA remains about 3.58-3.59 ms. The `raster_boundary_scan` contour mode now uses an interior-only boundary predicate on its hot path and is about 5.39 ms with 253.58 KiB scratch, while the full connected-component boundary path remains about 16.5 ms with 9.16 MiB scratch.

The latest adaptive mean threshold pass keeps the `box-window local mean adaptive threshold` algorithm, but splits the common radius-3 row kernel into fixed edge and interior spans after the small packed-color luma ring has been populated. The focused 1080p run in `metrics/preaccel-pass-adaptive-mean-radius3-row-split` puts native luma at about 3.91-4.03 ms, YUYV at about 5.25-5.29 ms, and packed RGB/RGBA at about 5.62-5.87 ms. Packed-color scratch remains 20.68 KiB for the bounded 7-row cache, native/YUYV scratch remains 7.50 KiB, and temp/output allocation remains zero. OpenCV's optimized reference remains about 2.00 ms.

The latest adaptive Gaussian threshold pass keeps the `Gaussian-weighted local adaptive threshold` algorithm for the radius-3 separable-binomial fast path, but uses row slices from the packed-color luma ring while building vertical weighted sums instead of recalculating ring offsets for every column. The focused 1080p run in `metrics/preaccel-pass-adaptive-gaussian-packed-row-slices` keeps native luma at about 6.80-6.97 ms and YUYV at about 9.41-9.42 ms, while packed RGB/RGBA drops to about 5.85-6.14 ms. Packed-color scratch remains 20.68 KiB, temp/output allocation remains zero, and OpenCV's optimized reference remains about 2.53 ms.

The latest bilateral passes keep the same 3x3 bilateral algorithm and fixed-weight range/spatial weighting, but cache YUYV and packed-color luma rows before the neighborhood loop, collapse duplicated fixed-weight tables to the three unique 3x3 spatial classes, use bounded `u32` accumulation, and seed the center sample's fixed zero-difference weight directly in the hot path. The focused 1080p pass in `metrics/preaccel-pass-bilateral-center-weight` is about 14.78-14.90 ms on native luma and 13.87-15.90 ms on derived luma, versus OpenCV's 3.79 ms optimized single-thread reference. Reusable bilateral scratch remains about 3.00 KiB for fixed weights on native paths and 8.66 KiB when the three-row luma cache is active, down from 9.00 KiB and 14.66 KiB respectively.

The latest speckle-denoise pass keeps the `3x3 local median speckle denoise` algorithm, but routes the radius-1 clamp mode through direct contiguous rows and a reusable three-row derived-luma cache instead of per-pixel generic luma sampling. The focused 1080p run in `metrics/preaccel-pass-speckle-row-cache` is about 625-662 us on native luma, about 694 us on YUYV, and about 2.29-2.30 ms on packed RGB/RGBA. Scratch is 9 B for the native median window reservation and 11.25 KiB for derived-luma row caching, with no temp or output allocation. There is no direct OpenCV speckle reference in the quick compare; this now lands near the OpenCV median-blur reference at about 583 us on native luma.

The latest Gaussian blur pass keeps the `separable binomial Gaussian blur, clamp border` algorithm, but moves source-format dispatch out of the per-pixel 3-tap horizontal sum loop. The focused 1080p run in `metrics/preaccel-pass-gaussian-row-kind` is about 1.70-1.72 ms on native luma and 5.70-6.31 ms on packed-color derived luma, down from the comparison snapshot's 2.31-2.37 ms native and 7.76-7.97 ms packed-color rows. Scratch remains 1.88 KiB with no temp or output allocation. OpenCV's optimized reference is still about 467 us.

The latest Bayer passes keep the `3x3 Bayer neighborhood-average demosaic` algorithm but remove generic interior dispatch for RGBA/BGRA rows, use explicit 2/4/5-sample average helpers, const-dispatch RGB/BGR row writes, and advance 3-channel interior output by byte offset instead of recomputing the destination offset per pixel. The focused 1080p Bayer run in `metrics/preaccel-pass-bayer-3ch-row-offsets` is now about 8.05-8.84 ms across Bayer patterns and packed outputs, with the 3-channel outputs generally landing around 8.05-8.45 ms. Scratch and temp allocation remain zero. OpenCV remains much faster at about 688 us, so this is still a major post-scalar gap.

The latest Gaussian-family sharpening pass keeps the `separable Gaussian unsharp mask` and `separable Gaussian high-boost sharpening` algorithms unchanged for the common radius-1 clamp mode, streams the 3x3 binomial blur directly into the blend step, and moves source-format dispatch out of the per-pixel horizontal 3-tap loop. The focused 1080p run in `metrics/preaccel-pass-sharpen-row-kind` is about 3.20-3.34 ms for unsharp and 3.19-3.29 ms for high-boost, down from about 5.0 ms in the comparison snapshot. Reusable scratch remains 86.50 KiB, down from the earlier full blurred-frame footprint, with no temp or output allocation.

The latest Difference of Gaussians pass keeps the `separable binomial difference of Gaussians` algorithm for the radius-1/radius-2 clamp fast path, but fuses radius-1 and radius-2 horizontal sums for contiguous luma rows so native and packed-color paths no longer walk the cached luma row twice. The focused 1080p run in `metrics/preaccel-pass-dog-fused-horizontal` is about 4.33-4.49 ms on native luma, about 5.20 ms on YUYV, and about 6.00-6.04 ms on packed RGB/RGBA. Scratch remains 60.07 KiB for native/YUYV and 69.48 KiB for packed paths, with no temp or output allocation. OpenCV's optimized reference remains about 1.41 ms, so there is still a scalar kernel gap even after removing the avoidable row walk.

The latest contour passes keep the full `flood-fill connected components, boundary pixels, background-component hole hierarchy` algorithm intact, skip boundary marking once a background component is known to touch the frame border, and build the per-apply row table with inline `SmallVec` storage for common video heights. The focused 1080p run in `metrics/preaccel-pass-contour-smallvec-rows` puts the full hierarchy path at about 15.55-15.70 ms with 9.16 MiB scratch, external-only connected-component boundaries at about 16.24-16.29 ms with 1.25 MiB scratch, and `raster_boundary_scan` at about 5.61-5.77 ms with 253.58 KiB scratch. The external-only mode still is not a direct OpenCV `findContours` hierarchy comparison; it is a lower-memory operating mode for callers that only need external component boundaries.

The latest Lab pass keeps the `CIE Lab D65 encoded sRGB inverse transform` algorithm and static lookup-table policy, but hoists the encoded Lab and linear-sRGB table handles out of the per-pixel conversion wrapper for row kernels. The refreshed 1080p comparison shows `lab_to_rgb` at about 19.1 ms and `rgb_to_lab` at about 28.4 ms, still with no scratch or temp allocation.

The biggest remaining OpenCV gaps are now connected-component contours, Bayer demosaic, LAB conversion, Gaussian-family sharpening, and bilateral. The bilateral gap is no longer primarily repeated luma derivation; the remaining gap is in the scalar per-pixel 3x3 weighted accumulation versus OpenCV's highly tuned implementation.

`raster_boundary_scan` is not Suzuki-Abe and only reports external boundary groups; it is included to track the lighter algorithmic mode, not as a direct replacement for full hierarchy contour tracing. `warp` remains a special case: the Eidos benchmark uses an identity fast path, while the OpenCV reference calls `warpAffine`, so the comparison is useful as a path check but not as proof that general warps are faster.
