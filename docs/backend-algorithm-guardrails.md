# Backend Algorithm Guardrails

Acceleration backends may change how a row, tile, or stencil is computed, but
must not silently change the public algorithm mode.

## Required Contract

| Rule | Practical Check |
| --- | --- |
| Scalar remains the correctness oracle. | Every x86/simd/neon row needs scalar parity coverage over non-vector widths and tails before benchmark acceptance. |
| Backend modules are implementation slots only. | `row_kernels::{scalar, simd, x86, neon}` cannot introduce a new algorithm name or public mode. |
| Algorithm mode is selected before backend. | Operation config/mode chooses Suzuki-Abe, Zhang-Suen, binomial Gaussian, bilinear Bayer, etc.; backend dispatch only chooses scalar/x86/simd/neon execution for that mode. |
| Metrics must reveal selected backend. | `CvBackendKind` records scalar-specialized, x86-sse2/ssse3/sse4.1/avx2, and rejected backend events. |
| Lossy math needs documented tolerance. | Color, sampling, geometry, and filter backends follow the tolerances in `docs/lossy-operation-tolerances.md` and `docs/color-conversion-tolerances.md`. |
| Unsupported backend is a fallback, not a mode change. | If CPU features are missing, metrics should show scalar or a backend rejection; output must still match scalar. |

## Explicit Non-Goals

- Do not replace Suzuki-Abe with connected components under a contour backend.
- Do not replace Zhang-Suen thinning with morphology skeletonization under an
  acceleration flag.
- Do not change interpolation, border, rounding, connectivity, or retrieval mode
  to improve benchmark numbers.
- Do not add fixture/data-shape shortcuts; input content is not an algorithm
  selector.

