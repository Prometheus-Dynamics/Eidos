# OpenCV Chase Pass

- Size: 1920x1080
- Eidos: release benches, 20 iterations
- OpenCV reference: system OpenCV 4.11.0, single-thread optimized rows from `metrics/opencv-quick-compare/opencv.md`
- Constraint: no explicit SIMD, NEON, Rayon, or parallel work in Eidos changes.

| Operation | Before Eidos | After Eidos | OpenCV | Remaining Gap |
| --- | ---: | ---: | ---: | ---: |
| `difference_of_gaussians` R8 | 346.44 ms | 70.08 ms | 1.357 ms | 51.6x slower |
| `difference_of_gaussians` packed | ~400 ms | ~75-76 ms | n/a | n/a |
| `threshold_adaptive_gaussian` R8 | 98.26 ms | 26.72 ms | 2.321 ms | 11.5x slower |
| `blur_gaussian` R8 | 12.77 ms | 3.76 ms | 0.467 ms | 8.1x slower |
| `blur_gaussian` packed | ~58-62 ms | ~20-22 ms | n/a | n/a |
| `unsharp_mask` R8 | 10.82 ms | 5.97 ms | 0.842 ms | 7.1x slower |
| `high_boost_sharpen` R8 | 10.39 ms | 5.86 ms | 0.861 ms | 6.8x slower |
| `connected_component_boundaries` R8 | 70.38 ms | 27.80 ms | 0.557 ms | 49.9x slower |

## Tradeoffs

- `difference_of_gaussians` now materializes a reusable luma plane before the two separable Gaussian passes. This costs about one extra 1080p luma buffer, but removes repeated generic luma sampling.
- `threshold_adaptive_gaussian` now uses a reusable full-frame luma scratch plane. At 1080p this reports about 1.98 MiB scratch and drops the operation by roughly 3.7x.
- `blur_gaussian`, `unsharp_mask`, and `high_boost_sharpen` now use separable 3x3 Gaussian work for the radius-1 clamp path.
- `connected_component_boundaries` now materializes the mask once and does flood-fill passes over contiguous bytes. Scratch rises to about 14.11 MiB at 1080p, mostly existing label/mark buffers plus the mask copy.

## Remaining Pre-Acceleration Work

- DoG still needs a row/ring-buffer implementation to avoid full-frame Gaussian buffers and reduce memory traffic.
- Adaptive Gaussian threshold should move from full-frame luma materialization plus per-row weighted sums toward separable/ring-buffer local means.
- Contour needs a real border-following implementation for the operation it should become; the current flood-fill boundary collector cannot get close to OpenCV `findContours` without changing the algorithmic shape.
- Bayer demosaic and Lab conversions remain large color gaps and need lookup/table or fixed-point paths before SIMD.
