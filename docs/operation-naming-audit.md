# Operation Naming Audit

This audit checks benchmark/support-matrix operation names against the rule that the public operation, mode, or metrics row must expose the algorithmic contract when the implementation choice matters. Generic names are acceptable only when the method column names the algorithm or the operation is a simple data movement/write primitive.

## Guardrail

- Support-matrix markdown carries a `Method` column for every catalog row.
- `support_matrix_operation_methods_are_named` fails if a catalog row falls back to `not benchmarked`.
- `algorithm_sensitive_operation_methods_name_the_algorithm` pins representative rows where a short operation name would hide the concrete algorithm, kernel shape, interpolation, or contour mode.
- This is intentionally stricter for benchmarked operations than for public API names: metrics must reveal the exact algorithm even where the Rust type keeps a shorter ergonomic name.

## Current Named Algorithms

| Crate | Operation family | Algorithm detail exposed |
| --- | --- | --- |
| `mask` | thresholding | fixed scalar threshold, Otsu between-class variance, Zack-Rogers-Latt triangle, box-window adaptive mean, Gaussian-weighted adaptive, Sauvola, Niblack, two-level hysteresis |
| `mask` | topology/regions | run-length connected components, run-length border cleanup, seeded 4-connected flood fill, geodesic reconstruction, Zhang-Suen thinning |
| `mask` | distance/state | two-pass L1, two-pass chessboard/Chebyshev, Felzenszwalb-Huttenlocher squared Euclidean distance transform |
| `filter` | local filters | separable sliding box, separable binomial Gaussian, 3x3 median/rank, radius-1 disc bilateral, Sobel/Prewitt/Scharr, CLAHE |
| `filter` | combined Gaussian family | separable binomial DoG, Gaussian plus 3x3 Laplacian, Gaussian unsharp/high-boost |
| `color` | conversion | BT.601 luma/YCbCr, encoded HSV, CIE Lab D65 encoded sRGB, straight-alpha premultiply/unpremultiply |
| `color` | Bayer | raw Bayer luma copy, green-smoothed 3x3 demosaic, standard 3x3 bilinear demosaic |
| `contour` | extraction | scanline four-connected boundary extraction, raster boundary scan, Suzuki-Abe external border following, Suzuki-Abe CCOMP border following |
| `contour` | analysis | monotonic-chain convex hull, Douglas-Peucker simplification/quad extraction, Hu-moment shape matching, Ritter-style enclosing circle |
| `geometry` | sampling/warp | nearest downscale, nearest/linear remap, identity/translation/general affine warp with explicit interpolation |
| `draw` | rasterization/blend | Bresenham primitive rasterization, polyline contour draw, replace/source-over/additive overlay modes |
| `motion` | frame differencing | absolute luma difference, threshold hysteresis mask, running mean/variance background models, block-matching/Lucas-Kanade planning |
| `aruco` | marker path | perspective-correct bit sampling, ArUco dictionary Hamming decode, planar pose estimate |

## Public Config Evidence

The public API can keep short ergonomic operation names when the selectable config or mode names the algorithm:

| Crate | Public selector | Algorithm detail |
| --- | --- | --- |
| `contour` | `ContourFinderConfig.algorithm: ContourTraceAlgorithm` | scanline components, raster boundary scan, Suzuki-Abe external, or Suzuki-Abe CCOMP |
| `mask` | `SkeletonizeConfig.algorithm: SkeletonizeAlgorithm` | iterative morphology or Zhang-Suen thinning |
| `color` | `BayerDemosaicToRgb::new_with_algorithm(BayerDemosaicAlgorithm)` | green-smoothed 3x3 or standard bilinear 3x3 demosaic |
| `mask` | `DistanceMetric` / distance transform configs | L1, chessboard/Chebyshev, or Felzenszwalb-Huttenlocher squared Euclidean |
| `geometry` | interpolation and border-policy configs | nearest versus bilinear remap/warp with clamp border |
| `filter` | filter configs and benchmark operation ids | box, binomial Gaussian, median/rank, bilateral radius/support, and CLAHE modes |

## Watchlist / Non-Blocking Follow-Ups

| Area | Issue | Proposed fix |
| --- | --- | --- |
| Public contour extraction API | Short names can still obscure whether callers get scanline components, Suzuki-Abe external, or Suzuki-Abe CCOMP behavior. | Keep ergonomic constructors, but route them through explicit `ContourTraceAlgorithm` variants matching the support-matrix method names. |
| Generic `skeletonize` | The support row says iterative binary morphology skeletonization, while `skeletonize_zhang_suen` is explicit. | Keep `skeletonize` only as the morphology mode, and keep Zhang-Suen as a named config/constructor everywhere it is selectable through `SkeletonizeAlgorithm`. |
| `filter_local` / `denoise_speckles` | The names describe the task more than the exact 3x3 rank/median rule. | Prefer mode names such as `local_median_3x3` in configs and keep current user-facing aliases only as wrappers. |
| `motion::sparse_lucas_kanade` / `dense_block_matching` | The benchmark rows currently identify planning stubs, not full optical-flow execution. | When implementation expands, split planning/setup rows from executed tracking rows so metrics do not imply full OpenCV parity prematurely. |
| Detector pipeline rows | `detect_aruco` and `run_pipeline` are intentionally composite. | Keep stage-level metrics for adaptive threshold, contour/quad extraction, decode, and pose so the composite name never hides the algorithmic stage. |

## Naming Rule For New Rows

New benchmark rows should prefer `operation_algorithm_mode` names when an operation has multiple valid algorithms. If the public operation name remains short, the metrics `Method` value must still name the algorithm, border policy, interpolation policy, connectivity, and fixed kernel size where those choices affect correctness or OpenCV comparability.
